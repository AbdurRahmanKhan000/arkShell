//! The developer-friendly face of the shell (0.8.0): the two-line
//! prompt with its Git branch, syntax colours while typing, the ghost
//! suggestion from history, the Ctrl+R history search, and the small
//! time-and-result note beside each finished command.
//!
//! Everything that decides is plain code here, so it is tested on
//! every system; the window only paints what this module works out.

use crate::platform::LocalTime;
use std::path::{Path, PathBuf};
use std::time::Duration;

// ---------------------------------------------------------------- Git

/// The Git state shown in the prompt: `git:main`, or `git:main*`
/// when the working tree has changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitInfo {
    pub branch: String,
    pub dirty: bool,
}

impl GitInfo {
    pub fn label(&self) -> String {
        if self.dirty {
            format!("git:{}*", self.branch)
        } else {
            format!("git:{}", self.branch)
        }
    }
}

/// The branch named by a `.git/HEAD` file. A detached HEAD shows the
/// short commit id, as Git itself does.
pub fn parse_head(text: &str) -> Option<String> {
    let text = text.trim();
    if let Some(rest) = text.strip_prefix("ref:") {
        let rest = rest.trim();
        let branch = rest.strip_prefix("refs/heads/").unwrap_or(rest);
        if branch.is_empty() {
            None
        } else {
            Some(branch.to_string())
        }
    } else if text.len() >= 7 && text.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(text[..7].to_string())
    } else {
        None
    }
}

/// Finds the `.git` folder for `folder`, walking up to the drive root.
/// A `.git` file (worktrees and submodules) points at the real folder.
pub fn find_git_dir(folder: &Path) -> Option<PathBuf> {
    let mut current = Some(folder);
    while let Some(dir) = current {
        let candidate = dir.join(".git");
        if candidate.is_dir() {
            return Some(candidate);
        }
        if candidate.is_file() {
            if let Ok(text) = std::fs::read_to_string(&candidate) {
                if let Some(rest) = text.trim().strip_prefix("gitdir:") {
                    let pointed = PathBuf::from(rest.trim());
                    let pointed = if pointed.is_absolute() {
                        pointed
                    } else {
                        dir.join(pointed)
                    };
                    if pointed.is_dir() {
                        return Some(pointed);
                    }
                }
            }
            return None;
        }
        current = dir.parent();
    }
    None
}

/// Whether the working tree has changes, asked of Git itself. Gives
/// up quietly (clean) when Git is missing or too slow, so the prompt
/// never waits on it.
fn working_tree_dirty(folder: &Path) -> bool {
    use std::process::{Command, Stdio};
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(folder)
        .args(["status", "--porcelain=v1", "--untracked-files=normal"])
        .env("GIT_OPTIONAL_LOCKS", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: never flash a console for a prompt check.
        command.creation_flags(0x0800_0000);
    }
    let Ok(mut child) = command.spawn() else {
        return false;
    };
    // Poll briefly; a huge repository must not hold the prompt up.
    for _ in 0..120 {
        match child.try_wait() {
            Ok(Some(_)) => {
                use std::io::Read;
                let mut out = String::new();
                if let Some(mut pipe) = child.stdout.take() {
                    let _ = pipe.read_to_string(&mut out);
                }
                return !out.trim().is_empty();
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(5)),
            Err(_) => return false,
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    false
}

/// The Git state of `folder`, or `None` outside a repository.
pub fn git_info(folder: &Path) -> Option<GitInfo> {
    let git_dir = find_git_dir(folder)?;
    let head = std::fs::read_to_string(git_dir.join("HEAD")).ok()?;
    let branch = parse_head(&head)?;
    Some(GitInfo {
        branch,
        dirty: working_tree_dirty(folder),
    })
}

// ------------------------------------------------------- syntax colour

/// What one piece of the typed line is, for colouring it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpanKind {
    /// The command itself (a whole plain-word phrasing counts).
    Command,
    /// A value: a number, a quoted text, or a path.
    Argument,
    /// A switch such as `--oneline`, `-3` or `/s`.
    Flag,
    /// Ordinary words.
    Plain,
}

/// One coloured piece of the typed line, in character positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub kind: SpanKind,
}

fn is_number(token: &str) -> bool {
    let token = token.trim_end_matches(['s', 'm', 'h']);
    !token.is_empty()
        && token.chars().all(|c| c.is_ascii_digit() || c == '.')
        && token.chars().any(|c| c.is_ascii_digit())
}

fn is_flag(token: &str) -> bool {
    if token.len() < 2 {
        return false;
    }
    if let Some(rest) = token.strip_prefix("--") {
        return rest.chars().next().is_some_and(|c| c.is_alphabetic());
    }
    if let Some(rest) = token.strip_prefix('-') {
        return rest
            .chars()
            .next()
            .is_some_and(|c| c.is_alphabetic() || c.is_ascii_digit());
    }
    if let Some(rest) = token.strip_prefix('/') {
        // `/s` is a Windows switch; `/path` is a path, not a switch.
        return rest.len() <= 3 && rest.chars().all(|c| c.is_alphabetic());
    }
    false
}

fn is_path(token: &str) -> bool {
    token.contains('\\')
        || (token.contains('/') && token.len() > 2)
        || token.rsplit_once('.').is_some_and(|(stem, ext)| {
            !stem.is_empty()
                && (1..=5).contains(&ext.len())
                && ext.chars().all(|c| c.is_alphanumeric())
                && stem.chars().any(|c| c.is_alphabetic())
        })
}

/// Splits the typed line into coloured pieces. `phrases` are the
/// opening words of the shell's own commands, so `who uses port` is
/// coloured as one command and `3000` as its value.
pub fn classify(line: &str, phrases: &[String]) -> Vec<Span> {
    let chars: Vec<char> = line.chars().collect();
    // Tokens with their character positions; quoted text stays whole.
    let mut tokens: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        if chars[i] == '"' {
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                i += 1;
            }
            if i < chars.len() {
                i += 1;
            }
        } else {
            while i < chars.len() && !chars[i].is_whitespace() {
                i += 1;
            }
        }
        tokens.push((start, i));
    }
    if tokens.is_empty() {
        return Vec::new();
    }
    // The longest command phrasing the line starts with.
    let lower = line.to_lowercase();
    let mut command_end = tokens[0].1;
    for phrase in phrases {
        let wanted = phrase.to_lowercase();
        if wanted.is_empty() || wanted.chars().count() <= command_end {
            continue;
        }
        if lower.starts_with(&wanted) {
            let after = lower[wanted.len()..].chars().next();
            if after.is_none_or(|c| c.is_whitespace()) {
                command_end = wanted.chars().count();
            }
        }
    }
    let mut spans = vec![Span {
        start: tokens[0].0,
        end: command_end,
        kind: SpanKind::Command,
    }];
    for &(start, end) in &tokens {
        if end <= command_end {
            continue;
        }
        let token: String = chars[start..end].iter().collect();
        let kind = if token.starts_with('"') || is_number(&token) || is_path(&token) {
            SpanKind::Argument
        } else if is_flag(&token) {
            SpanKind::Flag
        } else {
            SpanKind::Plain
        };
        spans.push(Span { start, end, kind });
    }
    spans
}

// ------------------------------------------------------ ghost suggestion

/// The rest of the newest history line that starts with what is
/// typed, shown faintly after the cursor. Right arrow accepts it.
/// `None` when nothing matches or the line is already complete.
pub fn ghost(typed: &str, history: &[String]) -> Option<String> {
    if typed.is_empty() {
        return None;
    }
    let wanted = typed.to_lowercase();
    history.iter().rev().find_map(|entry| {
        if entry.chars().count() > typed.chars().count()
            && entry.to_lowercase().starts_with(&wanted)
        {
            Some(entry.chars().skip(typed.chars().count()).collect())
        } else {
            None
        }
    })
}

// ------------------------------------------------------- history search

/// One remembered command and when it ran (seconds since 1970), when
/// that is known. Lines saved by older versions have no time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub command: String,
    pub at: Option<i64>,
}

/// The Ctrl+R history search: type a fragment, choose with Up and
/// Down, Enter fills the prompt (nothing runs), Esc puts back what
/// was typed before.
#[derive(Debug, Clone)]
pub struct HistorySearch {
    entries: Vec<HistoryEntry>,
    original: String,
    pub query: String,
    selected: usize,
}

impl HistorySearch {
    /// Opens the search over `entries` (oldest first). What is
    /// already typed becomes the first fragment.
    pub fn open(entries: Vec<HistoryEntry>, typed: &str) -> HistorySearch {
        HistorySearch {
            entries,
            original: typed.to_string(),
            query: typed.trim().to_string(),
            selected: 0,
        }
    }

    /// Matching commands, newest first, each command once.
    pub fn matches(&self) -> Vec<&HistoryEntry> {
        let wanted = self.query.to_lowercase();
        let mut seen: Vec<String> = Vec::new();
        let mut out = Vec::new();
        for entry in self.entries.iter().rev() {
            if !wanted.is_empty() && !entry.command.to_lowercase().contains(&wanted) {
                continue;
            }
            let key = entry.command.to_lowercase();
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            out.push(entry);
        }
        out
    }

    pub fn selected(&self) -> usize {
        let count = self.matches().len();
        if count == 0 {
            0
        } else {
            self.selected.min(count - 1)
        }
    }

    pub fn type_char(&mut self, c: char) {
        if !c.is_control() {
            self.query.push(c);
            self.selected = 0;
        }
    }

    pub fn backspace(&mut self) {
        self.query.pop();
        self.selected = 0;
    }

    /// Down moves to older matches; it stops at the oldest.
    pub fn move_down(&mut self) {
        let count = self.matches().len();
        if count > 0 {
            self.selected = (self.selected() + 1).min(count - 1);
        }
    }

    /// Up moves back to newer matches; it stops at the newest.
    pub fn move_up(&mut self) {
        self.selected = self.selected().saturating_sub(1);
    }

    /// The command Enter would put on the prompt.
    pub fn chosen(&self) -> Option<String> {
        self.matches()
            .get(self.selected())
            .map(|entry| entry.command.clone())
    }

    /// What Esc puts back: the line as it was before the search.
    pub fn cancelled(&self) -> String {
        self.original.clone()
    }
}

/// "today 16:02", "yesterday", or "12 Dec" for a history entry.
pub fn history_time_label(at: LocalTime, now: LocalTime) -> String {
    if (at.year, at.month, at.day) == (now.year, now.month, now.day) {
        format!("today {:02}:{:02}", at.hour, at.minute)
    } else if is_yesterday(at, now) {
        "yesterday".to_string()
    } else {
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let month = MONTHS
            .get(at.month.saturating_sub(1) as usize)
            .copied()
            .unwrap_or("");
        if at.year == now.year {
            format!("{} {}", at.day, month)
        } else {
            format!("{} {} {}", at.day, month, at.year)
        }
    }
}

fn is_yesterday(at: LocalTime, now: LocalTime) -> bool {
    // Day numbers since an epoch, so month and year edges are exact.
    fn day_number(t: LocalTime) -> i64 {
        let y = i64::from(t.year) - i64::from(t.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let mp = (i64::from(t.month) + 9) % 12;
        let doy = (153 * mp + 2) / 5 + i64::from(t.day) - 1;
        era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy
    }
    day_number(now) - day_number(at) == 1
}

// --------------------------------------------------------- timing note

/// How one command ended, for its note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Ok,
    Exit(i32),
    /// The user said no at a warning, or cancelled the question.
    Cancelled,
}

/// A short duration: `0.4 s`, `12.6 s`, `1m 05s`, `1h 02m`.
pub fn format_duration(duration: Duration) -> String {
    let seconds = duration.as_secs_f64();
    if seconds < 60.0 {
        format!("{seconds:.1} s")
    } else if seconds < 3600.0 {
        let total = seconds.round() as u64;
        format!("{}m {:02}s", total / 60, total % 60)
    } else {
        let total = seconds.round() as u64;
        format!("{}h {:02}m", total / 3600, (total % 3600) / 60)
    }
}

/// The note beside a finished command and whether it failed:
/// `0.4 s · ok`, `3.1 s · exit 1`, `0.2 s · cancelled`.
pub fn timing_note(duration: Duration, outcome: Outcome) -> (String, bool) {
    let time = format_duration(duration);
    match outcome {
        Outcome::Ok | Outcome::Exit(0) => (format!("{time} · ok"), false),
        Outcome::Exit(code) => (format!("{time} · exit {code}"), true),
        Outcome::Cancelled => (format!("{time} · cancelled"), false),
    }
}

// --------------------------------------------------------- context menu

/// One right-click menu entry and what choosing it does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Copy,
    Paste,
    SelectAll,
    Clear,
    Find,
    HistorySearch,
    NewTab,
    CloseTab,
}

impl MenuAction {
    pub fn label(self) -> &'static str {
        match self {
            MenuAction::Copy => "Copy",
            MenuAction::Paste => "Paste",
            MenuAction::SelectAll => "Select all",
            MenuAction::Clear => "Clear",
            MenuAction::Find => "Find in output",
            MenuAction::HistorySearch => "Search history",
            MenuAction::NewTab => "New tab",
            MenuAction::CloseTab => "Close tab",
        }
    }

    /// The menu in order; `None` is a separator line. Copy needs a
    /// selection and Paste needs the prompt, so they can be greyed.
    pub fn menu(
        has_selection: bool,
        at_prompt: bool,
        can_paste: bool,
    ) -> Vec<Option<(MenuAction, bool)>> {
        vec![
            Some((MenuAction::Copy, has_selection)),
            Some((MenuAction::Paste, can_paste)),
            Some((MenuAction::SelectAll, true)),
            None,
            Some((MenuAction::Find, true)),
            Some((MenuAction::HistorySearch, at_prompt)),
            Some((MenuAction::Clear, at_prompt)),
            None,
            Some((MenuAction::NewTab, true)),
            Some((MenuAction::CloseTab, true)),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("iface-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn head_names_the_branch() {
        assert_eq!(
            parse_head("ref: refs/heads/main\n").as_deref(),
            Some("main")
        );
        assert_eq!(
            parse_head("ref: refs/heads/feature/login-page").as_deref(),
            Some("feature/login-page")
        );
        assert_eq!(
            parse_head("a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4").as_deref(),
            Some("a1b2c3d")
        );
        assert_eq!(parse_head(""), None);
        assert_eq!(parse_head("ref: "), None);
        assert_eq!(parse_head("not a head"), None);
    }

    #[test]
    fn git_folder_is_found_from_a_subfolder() {
        let root = temp("find");
        std::fs::create_dir_all(root.join(".git")).unwrap();
        std::fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        let deep = root.join("src").join("deep");
        std::fs::create_dir_all(&deep).unwrap();
        assert_eq!(find_git_dir(&deep), Some(root.join(".git")));
        // Outside any repository: nothing.
        let plain = temp("plain");
        assert_eq!(find_git_dir(&plain), None);
        assert_eq!(git_info(&plain), None);
        std::fs::remove_dir_all(&root).unwrap();
        std::fs::remove_dir_all(&plain).unwrap();
    }

    #[test]
    fn a_git_file_points_at_the_real_folder() {
        let root = temp("worktree");
        let real = root.join("real-git");
        std::fs::create_dir_all(&real).unwrap();
        std::fs::write(real.join("HEAD"), "ref: refs/heads/topic\n").unwrap();
        let work = root.join("work");
        std::fs::create_dir_all(&work).unwrap();
        std::fs::write(work.join(".git"), format!("gitdir: {}\n", real.display())).unwrap();
        assert_eq!(find_git_dir(&work), Some(real));
        // A relative pointer works too.
        std::fs::write(work.join(".git"), "gitdir: ../real-git\n").unwrap();
        assert_eq!(find_git_dir(&work), Some(work.join("../real-git")));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn dirty_and_clean_repositories_are_told_apart() {
        // Needs a real Git; where there is none the prompt simply
        // shows no star, which this test cannot judge.
        if std::process::Command::new("git")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let root = temp("dirty");
        let git = |args: &[&str]| {
            std::process::Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(args)
                .output()
                .unwrap()
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["config", "user.email", "test@example.com"]);
        git(&["config", "user.name", "Test"]);
        std::fs::write(root.join("a.txt"), "one").unwrap();
        // Untracked file: dirty.
        let info = git_info(&root).unwrap();
        assert_eq!(info.branch, "main");
        assert!(info.dirty, "{info:?}");
        assert_eq!(info.label(), "git:main*");
        git(&["add", "."]);
        git(&["commit", "-qm", "first"]);
        let info = git_info(&root).unwrap();
        assert!(!info.dirty, "{info:?}");
        assert_eq!(info.label(), "git:main");
        // A changed file is dirty again.
        std::fs::write(root.join("a.txt"), "two").unwrap();
        assert!(git_info(&root).unwrap().dirty);
        std::fs::remove_dir_all(&root).unwrap();
    }

    fn phrases() -> Vec<String> {
        [
            "who uses port",
            "kill port",
            "list",
            "git status",
            "disk space",
            "check windows health",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    }

    fn kinds(line: &str) -> Vec<(String, SpanKind)> {
        let chars: Vec<char> = line.chars().collect();
        classify(line, &phrases())
            .iter()
            .map(|s| (chars[s.start..s.end].iter().collect(), s.kind))
            .collect()
    }

    #[test]
    fn the_command_and_its_values_are_coloured() {
        assert_eq!(
            kinds("who uses port 3000"),
            vec![
                ("who uses port".into(), SpanKind::Command),
                ("3000".into(), SpanKind::Argument),
            ]
        );
        assert_eq!(
            kinds("git log --oneline -3"),
            vec![
                ("git".into(), SpanKind::Command),
                ("log".into(), SpanKind::Plain),
                ("--oneline".into(), SpanKind::Flag),
                ("-3".into(), SpanKind::Flag),
            ]
        );
        assert_eq!(
            kinds("shutdown /s /t 0"),
            vec![
                ("shutdown".into(), SpanKind::Command),
                ("/s".into(), SpanKind::Flag),
                ("/t".into(), SpanKind::Flag),
                ("0".into(), SpanKind::Argument),
            ]
        );
        assert_eq!(
            kinds("copy \"my notes.txt\" to Backup"),
            vec![
                ("copy".into(), SpanKind::Command),
                ("\"my notes.txt\"".into(), SpanKind::Argument),
                ("to".into(), SpanKind::Plain),
                ("Backup".into(), SpanKind::Plain),
            ]
        );
        assert_eq!(
            kinds("open src/app.py"),
            vec![
                ("open".into(), SpanKind::Command),
                ("src/app.py".into(), SpanKind::Argument),
            ]
        );
        // A 0.9.0 command name colours as one command.
        assert_eq!(
            kinds("check windows health"),
            vec![("check windows health".into(), SpanKind::Command)]
        );
        // A phrasing typed only in part is still the command so far.
        assert_eq!(
            kinds("disk sp"),
            vec![
                ("disk".into(), SpanKind::Command),
                ("sp".into(), SpanKind::Plain)
            ]
        );
        assert!(classify("", &phrases()).is_empty());
        assert!(classify("   ", &phrases()).is_empty());
    }

    #[test]
    fn ghost_comes_from_the_newest_match() {
        let history: Vec<String> = ["git status", "git push origin main", "list"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(ghost("git pu", &history).as_deref(), Some("sh origin main"));
        assert_eq!(ghost("git ", &history).as_deref(), Some("push origin main"));
        assert_eq!(ghost("GIT PU", &history).as_deref(), Some("sh origin main"));
        assert_eq!(ghost("list", &history), None);
        // A 0.9.0 command in history ghosts the same way.
        let history: Vec<String> = vec!["check windows health".to_string()];
        assert_eq!(ghost("check windows hea", &history).as_deref(), Some("lth"));
        assert_eq!(ghost("zzz", &history), None);
        assert_eq!(ghost("", &history), None);
        assert_eq!(ghost("git", &[]), None);
    }

    fn entries() -> Vec<HistoryEntry> {
        [
            ("git status", Some(100)),
            ("list", Some(200)),
            ("git commit", None),
            ("git status", Some(300)),
            ("git push origin main", Some(400)),
        ]
        .iter()
        .map(|(command, at)| HistoryEntry {
            command: command.to_string(),
            at: *at,
        })
        .collect()
    }

    #[test]
    fn history_search_filters_newest_first_without_repeats() {
        let mut search = HistorySearch::open(entries(), "");
        let names: Vec<&str> = search
            .matches()
            .iter()
            .map(|e| e.command.as_str())
            .collect();
        assert_eq!(
            names,
            ["git push origin main", "git status", "git commit", "list"]
        );
        for c in "git".chars() {
            search.type_char(c);
        }
        let names: Vec<&str> = search
            .matches()
            .iter()
            .map(|e| e.command.as_str())
            .collect();
        assert_eq!(names, ["git push origin main", "git status", "git commit"]);
        // The newest git status carries its newest time.
        assert_eq!(search.matches()[1].at, Some(300));
        assert_eq!(search.chosen().as_deref(), Some("git push origin main"));
        search.move_down();
        assert_eq!(search.chosen().as_deref(), Some("git status"));
        search.move_down();
        search.move_down();
        // Stops at the oldest match.
        assert_eq!(search.chosen().as_deref(), Some("git commit"));
        search.move_up();
        assert_eq!(search.chosen().as_deref(), Some("git status"));
        // Typing more starts the choice again at the newest.
        search.type_char(' ');
        search.type_char('p');
        assert_eq!(search.chosen().as_deref(), Some("git push origin main"));
        search.backspace();
        search.backspace();
        assert_eq!(search.query, "git");
        // No match: nothing to choose.
        for c in "zzz".chars() {
            search.type_char(c);
        }
        assert!(search.matches().is_empty());
        assert_eq!(search.chosen(), None);
        search.move_down();
        search.move_up();
        assert_eq!(search.chosen(), None);
    }

    #[test]
    fn history_search_starts_from_what_was_typed() {
        let search = HistorySearch::open(entries(), "git pu");
        assert_eq!(search.query, "git pu");
        assert_eq!(search.chosen().as_deref(), Some("git push origin main"));
        assert_eq!(search.cancelled(), "git pu");
    }

    #[test]
    fn history_times_read_naturally() {
        let now = LocalTime {
            year: 2027,
            month: 1,
            day: 1,
            hour: 16,
            minute: 32,
        };
        let today = LocalTime {
            hour: 9,
            minute: 5,
            ..now
        };
        assert_eq!(history_time_label(today, now), "today 09:05");
        let yesterday = LocalTime {
            year: 2026,
            month: 12,
            day: 31,
            hour: 23,
            minute: 59,
        };
        assert_eq!(history_time_label(yesterday, now), "yesterday");
        let older = LocalTime {
            year: 2026,
            month: 12,
            day: 12,
            hour: 10,
            minute: 0,
        };
        assert_eq!(history_time_label(older, now), "12 Dec 2026");
        let same_year = LocalTime {
            month: 1,
            day: 1,
            year: 2027,
            hour: 1,
            minute: 0,
        };
        // Same day is "today", never a date.
        assert_eq!(history_time_label(same_year, now), "today 01:00");
    }

    #[test]
    fn timing_notes_are_short_and_honest() {
        assert_eq!(
            timing_note(Duration::from_millis(400), Outcome::Ok),
            ("0.4 s · ok".into(), false)
        );
        assert_eq!(
            timing_note(Duration::from_millis(12_600), Outcome::Exit(0)),
            ("12.6 s · ok".into(), false)
        );
        assert_eq!(
            timing_note(Duration::from_millis(3_100), Outcome::Exit(1)),
            ("3.1 s · exit 1".into(), true)
        );
        assert_eq!(
            timing_note(Duration::from_millis(200), Outcome::Cancelled),
            ("0.2 s · cancelled".into(), false)
        );
        assert_eq!(format_duration(Duration::from_millis(0)), "0.0 s");
        assert_eq!(format_duration(Duration::from_secs(65)), "1m 05s");
        assert_eq!(format_duration(Duration::from_secs(3_720)), "1h 02m");
        assert_eq!(
            timing_note(Duration::from_secs(90), Outcome::Exit(2)),
            ("1m 30s · exit 2".into(), true)
        );
    }

    #[test]
    fn the_menu_greys_what_cannot_be_done() {
        let menu = MenuAction::menu(false, true, true);
        assert_eq!(menu[0], Some((MenuAction::Copy, false)));
        assert_eq!(menu[1], Some((MenuAction::Paste, true)));
        assert!(menu.contains(&None));
        let menu = MenuAction::menu(true, false, false);
        assert_eq!(menu[0], Some((MenuAction::Copy, true)));
        assert_eq!(menu[1], Some((MenuAction::Paste, false)));
        for item in MenuAction::menu(true, true, true).into_iter().flatten() {
            assert!(!item.0.label().is_empty());
        }
    }
}
