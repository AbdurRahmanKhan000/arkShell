//! The read-understand-run loop.

use crate::brand;
use crate::commands;
use crate::config::Config;
use crate::console::{self, ConsoleControl, Guard};
use crate::editor::{phrase_opening, CompletionSource};
use crate::history::History;
use crate::interface::{self, Outcome as CmdOutcome};
use crate::platform;
use crate::registry::{CommandSpec, PatTok, Registry, Risk};
use crate::risk::{self, Question};
use crate::runner::{self, Internal, Route, SystemLookup, Via};
use crate::template;
use crate::tools::{SystemTools, Tools};
use crate::ui::{self, Io, Style, Theme};
use crate::understand::{self, Args, Match, Outcome};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Result of a command: nothing, or a message for the user.
pub type CmdResult = Result<(), String>;

/// One running shell: its console, settings, history and current folder.
pub struct Session<'a> {
    pub io: &'a mut dyn Io,
    pub reg: Registry,
    pub config: Config,
    pub history: History,
    /// The current folder. Kept here, not in the process, so that every
    /// command and every child program uses the same one.
    pub folder: PathBuf,
    pub previous_folder: Option<PathBuf>,
    pub folder_stack: Vec<PathBuf>,
    /// Where settings and history are kept. `None` keeps nothing on disk.
    pub data_dir: Option<PathBuf>,
    /// Set by tests to point `clean temp` at a folder of their own.
    pub temp_override: Option<PathBuf>,
    pub exit_requested: bool,
    pub last_exit_code: i32,
    /// How the last command ended, for its time-and-result note.
    pub last_outcome: CmdOutcome,
    /// Time spent waiting for the user to answer a question during
    /// the current command; not counted in its duration.
    confirm_wait: Duration,
    /// The Windows tools the commands use. Tests put prepared answers here.
    pub tools: Box<dyn Tools>,
    /// The exact item a command found while it looked at the situation
    /// (a package id, a service name), kept for the step after the question.
    pub picked: Option<String>,
    /// The console window, for the code that keeps its font and code page.
    pub console: Box<dyn ConsoleControl>,
    /// How the console looked at the start, and the font the user chose.
    pub guard: Guard,
}

impl<'a> Session<'a> {
    pub fn new(
        io: &'a mut dyn Io,
        data_dir: Option<PathBuf>,
        folder: PathBuf,
    ) -> Result<Session<'a>, String> {
        let mut reg = Registry::embedded().map_err(|e| e.join("\n"))?;
        apply_brand(&mut reg);
        let config = data_dir.as_deref().map(Config::load).unwrap_or_default();
        let history = History::open(data_dir.as_deref(), config.history_limit);
        Ok(Session {
            io,
            reg,
            config,
            history,
            folder,
            previous_folder: None,
            folder_stack: Vec::new(),
            data_dir,
            temp_override: None,
            exit_requested: false,
            last_exit_code: 0,
            last_outcome: CmdOutcome::Ok,
            confirm_wait: Duration::ZERO,
            tools: Box::new(SystemTools),
            picked: None,
            console: Box::new(console::NoConsole),
            guard: Guard::default(),
        })
    }

    /// Gives the shell its console window. The look of the window at this
    /// moment is what the shell keeps for the whole session. A font kept
    /// in the settings is applied here, and only when the user asked for
    /// that with `keep_font`.
    pub fn attach_console(&mut self, console: Box<dyn ConsoleControl>) {
        self.console = console;
        self.guard = Guard::begin(self.console.as_mut());
        if !self.config.keep_font {
            return;
        }
        let Some(mut wish) = self.guard.start_font().cloned() else {
            return;
        };
        if !self.config.font.is_empty() {
            wish = console::renamed(&wish, &self.config.font);
        }
        if self.config.font_size != 0 && wish.is_truetype() {
            wish.height = self.config.font_size;
            wish.width = 0;
        }
        if self
            .guard
            .start_font()
            .is_some_and(|start| !start.same_look(&wish))
        {
            // A font that is no longer installed leaves the window as it is.
            let _ = self.guard.choose_font(self.console.as_mut(), &wish);
        }
    }

    /// Puts back the font, code page or colour mode when a program that
    /// just ran changed them.
    pub fn keep_console(&mut self) -> console::Repair {
        self.guard.check(self.console.as_mut())
    }

    /// True when the session runs in the custom window.
    pub fn in_window(&self) -> bool {
        self.io.is_window()
    }

    pub fn theme(&self) -> Theme {
        ui::theme_by_name(&self.config.theme).unwrap_or(ui::THEMES[0])
    }

    pub fn paint(&self, style: Style, text: &str) -> String {
        self.theme().paint(style, text, self.io.colour())
    }

    /// Prints one line, indented like every message of the shell.
    pub fn say(&mut self, text: &str) {
        self.io.write(&format!("  {text}\n"));
    }

    pub fn say_styled(&mut self, style: Style, text: &str) {
        let painted = self.paint(style, text);
        self.say(&painted);
    }

    pub fn blank(&mut self) {
        self.io.write("\n");
    }

    /// Saves the settings. A failure is reported but does not stop the shell.
    pub fn save_config(&mut self) {
        if let Some(dir) = self.data_dir.clone() {
            if let Err(e) = self.config.save(&dir) {
                self.say(&format!("The settings could not be saved: {e}."));
            }
        }
    }

    /// The user's home folder.
    pub fn home(&self) -> Option<PathBuf> {
        let name = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    }

    /// Turns what the user typed into a full path: quotes are removed,
    /// `%NAME%` and `~` are filled in, and a relative path starts at the
    /// current folder.
    pub fn resolve(&self, typed: &str) -> PathBuf {
        let text = typed.trim().trim_matches('"');
        let text = runner::expand_variables(text, &|name| std::env::var(name).ok());
        let mut path = PathBuf::from(&text);
        if let Some(rest) = text.strip_prefix('~') {
            if rest.is_empty() || rest.starts_with(['/', '\\']) {
                if let Some(home) = self.home() {
                    path = home.join(rest.trim_start_matches(['/', '\\']));
                }
            }
        }
        if path.is_relative() {
            path = self.folder.join(path);
        }
        runner::tidy_path(&path)
    }

    /// Changes the current folder. The message is ready for the user.
    pub fn change_folder(&mut self, target: &Path) -> CmdResult {
        if !target.exists() {
            return Err(format!(
                "The folder \"{}\" does not exist.",
                target.display()
            ));
        }
        if !target.is_dir() {
            return Err(format!("\"{}\" is a file, not a folder.", target.display()));
        }
        if std::fs::read_dir(target).is_err() {
            return Err(format!(
                "The folder \"{}\" cannot be opened. Windows did not allow access.",
                target.display()
            ));
        }
        if target != self.folder {
            self.previous_folder = Some(std::mem::replace(&mut self.folder, target.to_path_buf()));
        }
        Ok(())
    }

    /// Writes the start banner, unless it is switched off. The banner
    /// is the pixel ARK logo with the name, version, tagline, current
    /// folder and hint beside it, on the page in the custom window
    /// exactly as in the console face. It follows the theme and the
    /// window width.
    pub fn show_banner(&mut self) {
        if !self.config.banner {
            return;
        }
        let look = ui::BannerLook {
            colour: self.io.colour(),
            blocks: self.io.blocks(),
            width: self.io.width(),
        };
        let banner = ui::banner(&self.theme(), look, &self.folder);
        self.io.write(&banner);
    }

    /// Clears the window and its scroll-back, then puts the banner back at
    /// the top. With the banner switched off the window is left empty.
    pub fn clear_screen(&mut self) {
        // The banner must be drawn for the font that will stay.
        let _ = self.keep_console();
        self.io.write(platform::clear_screen());
        self.show_banner();
    }

    /// Runs the shell until the user leaves.
    pub fn run(&mut self) {
        self.show_banner();
        // What Tab can complete: every command name and the opening
        // words of every phrasing, plus the group names for `help`.
        let mut phrases: Vec<String> = Vec::new();
        for command in &self.reg.commands {
            phrases.push(command.name.clone());
            for pattern in &command.patterns {
                let opening = phrase_opening(pattern);
                if !opening.is_empty() {
                    phrases.push(opening);
                }
            }
        }
        phrases.sort();
        phrases.dedup();
        let mut groups: Vec<String> = vec!["all".to_string()];
        groups.extend(self.reg.groups.iter().map(|g| g.id.clone()));
        groups.sort();
        groups.dedup();
        self.io.note_folder(&self.folder.clone());
        while !self.exit_requested {
            // Settings changed in the window's panel join this session
            // before the next prompt, so a later save keeps them.
            while let Some(patch) = self.io.take_config_patch() {
                patch.apply(&mut self.config);
            }
            let prompt = if self.io.is_window() {
                let git = interface::git_info(&self.folder);
                ui::window_prompt(&self.theme(), self.io.colour(), &self.folder, git.as_ref())
            } else {
                ui::prompt(&self.theme(), self.io.colour(), &self.folder)
            };
            let source = CompletionSource {
                phrases: phrases.clone(),
                groups: groups.clone(),
                folder: self.folder.clone(),
                history: self.history.commands(),
                history_timed: self.history.timed_entries().to_vec(),
            };
            match self.io.read_command(&prompt, &source) {
                Some(line) => self.execute_line(&line),
                None => {
                    self.io.write("\n");
                    break;
                }
            }
        }
    }

    /// Understands one typed line and acts on it. Afterwards the console
    /// is given back the look it had, should a program have changed it.
    pub fn execute_line(&mut self, line: &str) {
        self.last_exit_code = 0;
        self.last_outcome = CmdOutcome::Ok;
        self.confirm_wait = Duration::ZERO;
        let started = Instant::now();
        self.dispatch_line(line);
        if !line.trim().is_empty() {
            if self.last_outcome == CmdOutcome::Ok && self.last_exit_code != 0 {
                self.last_outcome = CmdOutcome::Exit(self.last_exit_code);
            }
            let took = started.elapsed().saturating_sub(self.confirm_wait);
            let outcome = self.last_outcome;
            self.io.command_finished(took, outcome);
        }
        self.io.note_folder(&self.folder.clone());
        let repair = self.keep_console();
        // `chcp 65001` typed by the user is undone like any other change
        // of the code page; that deserves a word of explanation.
        let (word, rest) = runner::first_word(line.trim());
        if let (Some((page, _)), true) = (
            repair.code_pages,
            word.eq_ignore_ascii_case("chcp") && !rest.trim().is_empty(),
        ) {
            self.say_styled(
                Style::Dim,
                &format!(
                    "The code page of this window stays at {page}, so that its font and text size do not change."
                ),
            );
        }
    }

    fn dispatch_line(&mut self, line: &str) {
        let line = line.trim();
        if line.is_empty() {
            return;
        }
        self.history.add(line);
        // A Ctrl+C pressed during an earlier command must not stop this one.
        platform::take_interrupt();

        // `cmd: ...` and `ps: ...` send a line straight to Windows.
        for (prefix, via) in [("cmd:", Via::Cmd), ("ps:", Via::PowerShell)] {
            if line.len() > prefix.len() && line[..prefix.len()].eq_ignore_ascii_case(prefix) {
                let rest = line[prefix.len()..].trim();
                if runner::clears_screen(rest) {
                    // Windows' own clear would take the banner away too.
                    self.clear_screen();
                } else if !rest.is_empty() {
                    self.run_windows(rest, via);
                }
                return;
            }
        }

        let (word, rest) = runner::first_word(line);
        // `ping -t host` and `shutdown /s /t 0` are Windows' own forms:
        // they go to Windows unchanged (through the watch-list).
        if runner::raw_windows_form(word, rest) {
            return self.run_windows(line, Via::Cmd);
        }
        if runner::clears_screen(line) {
            return self.clear_screen();
        }
        if let Some(outcome) = understand::exact(&self.reg, line) {
            return self.act_on(outcome);
        }
        let bare_windows_command =
            rest.is_empty() && runner::WORKS_ALONE.contains(&word.to_lowercase().as_str());
        if !bare_windows_command {
            if let Some(outcome) = understand::partial(&self.reg, line) {
                return self.act_on(outcome);
            }
        }

        let lookup = SystemLookup {
            folder: self.folder.clone(),
        };
        match runner::classify(line, &lookup) {
            Route::Internal(action) => self.run_internal(action),
            Route::Cmd => self.run_windows(line, Via::Cmd),
            Route::PowerShell => self.run_windows(line, Via::PowerShell),
            // A dangerous Windows command is always stopped and explained,
            // even when its program could not be found from this folder.
            Route::NotFound if risk::watch_hit(&self.reg, line).is_some() => {
                self.run_windows(line, Via::Cmd)
            }
            Route::NotFound => match understand::fuzzy(&self.reg, line) {
                Some(outcome) => self.act_on(outcome),
                None => self.unknown(line),
            },
        }
    }

    fn act_on(&mut self, outcome: Outcome) {
        match outcome {
            Outcome::Run(m) => self.run_match(&m),
            Outcome::Corrected(m) => {
                let shown = self.describe(&m);
                let note = self.paint(Style::Dim, &format!("Understood as: {shown}"));
                self.say(&note);
                self.run_match(&m);
            }
            Outcome::Choices(list) => self.ask_choices(list),
            Outcome::Incomplete(index) => self.show_usage(index),
        }
    }

    /// The command as the user could have typed it, for example
    /// `delete report.txt`.
    pub fn describe(&self, m: &Match) -> String {
        let command = &self.reg.commands[m.index];
        if !m.complete {
            return command.name.clone();
        }
        let position = command
            .patterns
            .iter()
            .position(|p| *p == m.args.phrase)
            .unwrap_or(0);
        command.parsed[position]
            .iter()
            .map(|token| match token {
                PatTok::Lit(word) => word.clone(),
                PatTok::Slot(name) => {
                    let value = m.args.get(name).unwrap_or_default();
                    if value.contains(char::is_whitespace) {
                        format!("\"{value}\"")
                    } else {
                        value.to_string()
                    }
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn show_usage(&mut self, index: usize) {
        let command = self.reg.commands[index].clone();
        self.say(&format!(
            "{} needs a little more. {}",
            self.paint(Style::Accent, &command.name),
            command.summary
        ));
        self.say(&format!("How to type it: {}", command.usage));
        if let Some(example) = command.examples.first() {
            self.say(&format!("Example: {example}"));
        }
    }

    fn ask_choices(&mut self, list: Vec<Match>) {
        let chosen = if let [only] = list.as_slice() {
            let shown = self.describe(only);
            let question = format!(
                "  Did you mean: {}? (yes/no): ",
                self.paint(Style::Accent, &shown)
            );
            self.io.write(&question);
            match self.io.read_line() {
                Some(reply) if risk::is_yes(&reply) => Some(only.clone()),
                _ => None,
            }
        } else {
            self.say("Did you mean:");
            let width = list
                .iter()
                .map(|m| self.describe(m).chars().count())
                .max()
                .unwrap_or(0);
            for (number, m) in list.iter().enumerate() {
                let shown = ui::fit(&self.describe(m), width);
                let summary = self.reg.commands[m.index].summary.clone();
                let line = format!(
                    "  {}. {}  {}",
                    number + 1,
                    self.paint(Style::Accent, &shown),
                    self.paint(Style::Dim, &summary)
                );
                self.say(&line);
            }
            self.io.write("  Type a number, or press Enter to cancel: ");
            self.io
                .read_line()
                .and_then(|reply| reply.trim().parse::<usize>().ok())
                .and_then(|n| n.checked_sub(1))
                .and_then(|i| list.get(i).cloned())
        };
        match chosen {
            None => {
                self.last_outcome = CmdOutcome::Cancelled;
                self.say_styled(Style::Dim, "Nothing was run.")
            }
            Some(m) if m.complete => self.run_match(&m),
            Some(m) => {
                // The command was named without its details. Run it when it
                // can run alone, otherwise show how to type it.
                let command = &self.reg.commands[m.index];
                let alone = command
                    .parsed
                    .iter()
                    .position(|p| p.iter().all(|t| matches!(t, PatTok::Lit(_))));
                match alone {
                    Some(position) => {
                        let args = Args::for_phrase(&command.patterns[position]);
                        self.run_match(&Match {
                            index: m.index,
                            args,
                            edits: 0,
                            complete: true,
                        });
                    }
                    None => self.show_usage(m.index),
                }
            }
        }
    }

    /// Asks a warning question, keeping the waiting time out of the
    /// command's duration note.
    fn confirm(&mut self, question: &Question) -> bool {
        let theme = self.theme();
        let started = Instant::now();
        let agreed = risk::confirm(self.io, &theme, question);
        self.confirm_wait += started.elapsed();
        agreed
    }

    /// Runs one of the shell's own commands, asking first when it is risky.
    pub fn run_match(&mut self, m: &Match) {
        let command: CommandSpec = self.reg.commands[m.index].clone();
        let handler = commands::handler(&command.id);
        if handler.is_none() && command.run.is_none() {
            self.last_outcome = CmdOutcome::Exit(1);
            self.say(&format!(
                "The command \"{}\" is not available in this version.",
                command.name
            ));
            return;
        }

        self.picked = None;
        let looked = match handler {
            Some(handler) => match handler.preview {
                Some(preview) => preview(self, &m.args),
                None => Ok(None),
            },
            // A command written in the list: its values are checked here,
            // before anything is asked or run.
            None => template::preview(self, &command, &m.args),
        };
        let detail = match looked {
            Ok(detail) => detail,
            Err(message) => {
                self.last_outcome = CmdOutcome::Exit(1);
                self.say(&message);
                return;
            }
        };

        if command.risk != Risk::Safe {
            let title = self.describe(m);
            let warning = risk::fill(command.warning.as_deref().unwrap_or_default(), &m.args);
            let question = Question {
                risk: command.risk,
                title: &title,
                detail: detail.as_deref(),
                warning: &warning,
                confirm_word: command.confirm_word.as_deref(),
                admin: command.admin && !platform::is_elevated(),
            };
            if !self.confirm(&question) {
                self.last_outcome = CmdOutcome::Cancelled;
                return;
            }
        }

        let result = match handler {
            Some(handler) => (handler.run)(self, &m.args),
            None => template::run(self, &command, &m.args),
        };
        if let Err(message) = result {
            if self.last_exit_code == 0 {
                self.last_exit_code = 1;
            }
            self.last_outcome = CmdOutcome::Exit(self.last_exit_code);
            self.say(&message);
        }
    }

    fn run_internal(&mut self, action: Internal) {
        let result = match action {
            Internal::ShowFolder => {
                let text = self.folder.display().to_string();
                self.say(&text);
                Ok(())
            }
            Internal::ChangeFolder(target) => {
                let path = self.resolve(&target);
                self.change_folder(&path)
            }
            Internal::ChangeDrive(letter) => {
                let path = PathBuf::from(format!("{letter}:\\"));
                self.change_folder(&path)
                    .map_err(|_| format!("Drive {letter}: is not available."))
            }
            Internal::SetVariable(name, value) => {
                // The shell is single-threaded here, and child programs
                // inherit the changed variable, exactly as in cmd.
                if value.is_empty() {
                    std::env::remove_var(&name);
                } else {
                    std::env::set_var(&name, &value);
                }
                Ok(())
            }
            Internal::PushFolder(target) => {
                let path = self.resolve(&target);
                let before = self.folder.clone();
                self.change_folder(&path)
                    .map(|()| self.folder_stack.push(before))
            }
            Internal::PopFolder => match self.folder_stack.pop() {
                Some(path) => self.change_folder(&path),
                None => Ok(()),
            },
        };
        if let Err(message) = result {
            self.last_outcome = CmdOutcome::Exit(1);
            self.say(&message);
        }
    }

    /// Hands a line to Windows, after the watch-list check.
    fn run_windows(&mut self, line: &str, via: Via) {
        if let Some(entry) = risk::watch_hit(&self.reg, line).cloned() {
            let question = Question {
                risk: entry.risk,
                title: &entry.title,
                detail: Some(&format!("You typed: {line}")),
                warning: &entry.warning,
                confirm_word: entry.confirm_word.as_deref(),
                admin: false,
            };
            if !self.confirm(&question) {
                self.last_outcome = CmdOutcome::Cancelled;
                return;
            }
        }
        let folder = self.folder.clone();
        match self.tools.raw(via, line, &folder) {
            Ok(code) => {
                self.last_exit_code = code;
                self.last_outcome = CmdOutcome::Exit(code);
            }
            Err(e) => {
                self.last_outcome = CmdOutcome::Exit(1);
                let shell = match via {
                    Via::Cmd => "the Windows command processor",
                    Via::PowerShell => "PowerShell",
                };
                self.say(&format!("{} could not start {shell}: {e}.", brand::NAME));
            }
        }
    }

    fn unknown(&mut self, line: &str) {
        self.last_outcome = CmdOutcome::Exit(1);
        let (word, _) = runner::first_word(line);
        self.say(&format!(
            "\"{word}\" is not a command of {}, and Windows has no command or program with that name.",
            brand::NAME
        ));
        let close = understand::suggestions(&self.reg, line, 3);
        if close.is_empty() {
            let hint = format!(
                "Type {} to see every command.",
                self.paint(Style::Accent, "help")
            );
            self.say(&hint);
        } else {
            let names: Vec<String> = close
                .iter()
                .map(|i| self.paint(Style::Accent, &self.reg.commands[*i].name))
                .collect();
            self.say(&format!("Closest commands: {}.", names.join(", ")));
            let hint = format!(
                "Type {} followed by a command name to see how it is used.",
                self.paint(Style::Accent, "help")
            );
            self.say(&hint);
        }
    }
}

/// Puts the product name into the texts of the command lists.
fn apply_brand(reg: &mut Registry) {
    let swap = |text: &mut String| {
        if text.contains(brand::PLACEHOLDER) {
            *text = text.replace(brand::PLACEHOLDER, brand::NAME);
        }
    };
    for group in &mut reg.groups {
        swap(&mut group.summary);
    }
    for command in &mut reg.commands {
        swap(&mut command.summary);
        swap(&mut command.behind);
        swap(&mut command.usage);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::ScriptIo;

    /// A pretend custom window: colours and block characters on, wide
    /// enough for the logo and its text, as the real window reports.
    fn window_io() -> ScriptIo {
        ScriptIo {
            colour: true,
            blocks: true,
            width: Some(120),
            window: true,
            ..ScriptIo::default()
        }
    }

    fn folder() -> PathBuf {
        PathBuf::from("C:\\Users\\Ali\\Projects")
    }

    /// The output without its colour codes.
    fn strip(text: &str) -> String {
        let mut out = String::new();
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                for d in chars.by_ref() {
                    if d == 'm' {
                        break;
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    #[test]
    fn the_window_banner_shows_the_big_logo_on_the_page() {
        let mut io = window_io();
        {
            let mut session = Session::new(&mut io, None, folder()).unwrap();
            session.show_banner();
        }
        // The five logo rows: 39 filled pixels, two characters each,
        // in the theme's colour run.
        assert_eq!(io.output.matches('\u{2588}').count(), 2 * 39);
        assert!(io.output.contains("\x1b[38;2;"));
        let text = strip(&io.output);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 7, "{text}");
        assert!(lines[1].ends_with(&format!("{} {}", brand::NAME, crate::VERSION)));
        assert!(lines[2].ends_with(brand::TAGLINE));
        assert!(lines[4].ends_with("C:\\Users\\Ali\\Projects"));
        assert!(lines[5].ends_with("Type help to see what you can do, or exit to close."));
    }

    #[test]
    fn the_banner_toggle_hides_the_logo_in_the_window() {
        let mut io = window_io();
        {
            let mut session = Session::new(&mut io, None, folder()).unwrap();
            session.config.banner = false;
            session.show_banner();
        }
        assert!(io.output.is_empty());
    }

    #[test]
    fn clear_keeps_the_logo_at_the_top_in_the_window() {
        let mut io = window_io();
        {
            let mut session = Session::new(&mut io, None, folder()).unwrap();
            session.clear_screen();
        }
        assert!(io.output.starts_with(platform::clear_screen()));
        assert_eq!(io.output.matches('\u{2588}').count(), 2 * 39);
        assert!(strip(&io.output).contains(brand::TAGLINE));
    }
}
