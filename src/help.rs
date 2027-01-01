//! The texts shown by `help` and `explain`.

use crate::brand;
use crate::registry::{CommandSpec, Registry, Risk};
use crate::risk;
use crate::runner::{self, Lookup, Route};
use crate::ui::{self, Style, Theme};
use crate::understand::{self, Outcome};

fn risk_note(command: &CommandSpec) -> &'static str {
    match command.risk {
        Risk::Safe => "",
        Risk::Caution => "asks first",
        Risk::Critical => "asks for a typed word",
    }
}

/// The list of every group and command.
pub fn overview(reg: &Registry, theme: &Theme, colour: bool) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "\n  {} understands plain words. Type a command, or a normal Windows command.\n  It knows {} commands in {} groups:\n\n",
        theme.paint(Style::Accent, brand::NAME, colour),
        reg.commands.len(),
        reg.groups.len()
    ));
    let width = reg
        .groups
        .iter()
        .map(|g| g.id.chars().count())
        .max()
        .unwrap_or(0)
        + 5;
    for group in &reg.groups {
        let count = reg.commands.iter().filter(|c| c.group == group.id).count();
        out.push_str(&format!(
            "    {}  {}  {}\n",
            theme.paint(
                Style::Accent,
                &ui::fit(&format!("help {}", group.id), width),
                colour
            ),
            theme.paint(Style::Dim, &format!("{count:>3}"), colour),
            group.summary
        ));
    }
    out.push_str(&format!(
        "\n  More: {} lists every command, {} looks for a word,\n  {} shows the details of one command, {} what it does in Windows.\n",
        theme.paint(Style::Accent, "help all", colour),
        theme.paint(Style::Accent, "help <word>", colour),
        theme.paint(Style::Accent, "help <command>", colour),
        theme.paint(Style::Accent, "explain <command>", colour)
    ));
    out.push_str(
        "  Windows commands such as dir, ipconfig, git or Get-Process run here as usual.\n  To send a line straight to Windows, start it with cmd: or ps:\n  Press Tab while typing to complete a command, a group after help, or a file name.\n  In the window, Ctrl+R searches earlier commands and the Right arrow accepts the faint suggestion.\n\n",
    );
    out
}

/// Every command of every group, for `help all`.
pub fn full_list(reg: &Registry, theme: &Theme, colour: bool) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "\n  {} understands plain words. Type a command, or a normal Windows command.\n",
        theme.paint(Style::Accent, brand::NAME, colour)
    ));
    let width = reg
        .commands
        .iter()
        .map(|c| c.name.chars().count())
        .max()
        .unwrap_or(0);
    for group in &reg.groups {
        out.push_str(&format!(
            "\n  {}  {}\n",
            theme.paint(Style::Bold, &group.title, colour),
            theme.paint(Style::Dim, &format!("(help {})", group.id), colour)
        ));
        for command in reg.commands.iter().filter(|c| c.group == group.id) {
            let note = risk_note(command);
            let note = if note.is_empty() {
                String::new()
            } else {
                let style = if command.risk == Risk::Critical {
                    Style::Danger
                } else {
                    Style::Caution
                };
                format!("  {}", theme.paint(style, &format!("[{note}]"), colour))
            };
            out.push_str(&format!(
                "    {}  {}{note}\n",
                theme.paint(Style::Accent, &ui::fit(&command.name, width), colour),
                command.summary
            ));
        }
    }
    out.push_str(&format!(
        "\n  More: {} for details of one command, {} for what it does in Windows.\n",
        theme.paint(Style::Accent, "help <command>", colour),
        theme.paint(Style::Accent, "explain <command>", colour)
    ));
    out.push_str(
        "  Windows commands such as dir, ipconfig, git or Get-Process run here as usual.\n  To send a line straight to Windows, start it with cmd: or ps:\n\n",
    );
    out
}

/// Details of one command.
pub fn command_detail(command: &CommandSpec, theme: &Theme, colour: bool) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "\n  {}  -  {}\n",
        theme.paint(Style::Accent, &command.name, colour),
        command.summary
    ));
    out.push_str(&format!("  How to type it:  {}\n", command.usage));
    if !command.examples.is_empty() {
        out.push_str("  Examples:\n");
        for example in &command.examples {
            out.push_str(&format!("    {example}\n"));
        }
    }
    let others: Vec<&str> = command
        .patterns
        .iter()
        .map(String::as_str)
        .filter(|p| !p.starts_with(&command.name))
        .collect();
    if !others.is_empty() {
        out.push_str("  Also understood:\n");
        for pattern in others {
            out.push_str(&format!("    {}\n", readable_pattern(pattern)));
        }
    }
    out.push_str(&safety_lines(command, theme, colour));
    out.push('\n');
    out
}

/// Shows `{source}` as `<source>` so it reads like the usage line.
fn readable_pattern(pattern: &str) -> String {
    pattern.replace('{', "<").replace('}', ">")
}

fn safety_lines(command: &CommandSpec, theme: &Theme, colour: bool) -> String {
    let mut out = String::new();
    match command.risk {
        Risk::Safe => out.push_str("  Safety: runs straight away.\n"),
        Risk::Caution => out.push_str(&format!(
            "  Safety: {} It explains the risk and asks yes or no first.\n",
            theme.paint(Style::Caution, "Caution.", colour)
        )),
        Risk::Critical => out.push_str(&format!(
            "  Safety: {} It explains the risk and continues only after you type {}.\n",
            theme.paint(Style::Danger, "Critical.", colour),
            command.confirm_word.as_deref().unwrap_or_default()
        )),
    }
    if let Some(warning) = &command.warning {
        out.push_str(&format!("  Why: {}\n", readable_pattern(warning)));
    }
    if command.admin {
        out.push_str(
            "  Needs administrator permission. Windows asks for it for this one command.\n",
        );
    }
    out
}

/// Details of one group.
pub fn group_detail(reg: &Registry, group_id: &str, theme: &Theme, colour: bool) -> String {
    let Some(group) = reg.group(group_id) else {
        return String::new();
    };
    let mut out = format!(
        "\n  {}  -  {}\n\n",
        theme.paint(Style::Bold, &group.title, colour),
        group.summary
    );
    let commands: Vec<&CommandSpec> = reg
        .commands
        .iter()
        .filter(|c| c.group == group.id)
        .collect();
    let width = commands
        .iter()
        .map(|c| c.usage.chars().count().min(44))
        .max()
        .unwrap_or(0);
    for command in commands {
        out.push_str(&format!(
            "    {}  {}\n",
            theme.paint(Style::Accent, &ui::fit(&command.usage, width), colour),
            command.summary
        ));
    }
    out.push('\n');
    out
}

/// Finds the command a help or explain topic refers to.
pub fn find_command<'a>(reg: &'a Registry, topic: &str) -> Option<&'a CommandSpec> {
    if let Some(command) = reg.find_by_name(topic) {
        return Some(command);
    }
    let index = match understand::exact(reg, topic).or_else(|| understand::partial(reg, topic)) {
        Some(Outcome::Run(m)) | Some(Outcome::Corrected(m)) => Some(m.index),
        Some(Outcome::Incomplete(index)) => Some(index),
        Some(Outcome::Choices(list)) if list.len() == 1 => Some(list[0].index),
        _ => None,
    };
    index.map(|i| &reg.commands[i])
}

/// The answer to `help <topic>`.
pub fn topic(reg: &Registry, topic: &str, theme: &Theme, colour: bool) -> String {
    let wanted = topic.trim().to_lowercase();
    if let Some(group) = reg
        .groups
        .iter()
        .find(|g| g.id == wanted || g.title.to_lowercase() == wanted)
    {
        // A group and a command can share a word (for example "files").
        if reg.find_by_name(&wanted).is_none() {
            return group_detail(reg, &group.id, theme, colour);
        }
    }
    if matches!(wanted.as_str(), "all" | "all commands" | "everything") {
        return full_list(reg, theme, colour);
    }
    if let Some(command) = find_command(reg, &wanted) {
        return command_detail(command, theme, colour);
    }
    let found = search(reg, &wanted);
    if found.is_empty() {
        return format!(
            "  There is no help topic named \"{}\". Type {} to see the groups, or {} for every command.\n",
            topic.trim(),
            theme.paint(Style::Accent, "help", colour),
            theme.paint(Style::Accent, "help all", colour)
        );
    }
    let width = found
        .iter()
        .map(|c| c.usage.chars().count().min(44))
        .max()
        .unwrap_or(0);
    let mut out = format!("\n  Commands that mention \"{}\":\n\n", topic.trim());
    for command in found.iter().take(SEARCH_LIMIT) {
        out.push_str(&format!(
            "    {}  {}\n",
            theme.paint(Style::Accent, &ui::fit(&command.usage, width), colour),
            command.summary
        ));
    }
    if found.len() > SEARCH_LIMIT {
        out.push_str(&format!(
            "    ... and {} more. Use a more exact word.\n",
            found.len() - SEARCH_LIMIT
        ));
    }
    out.push('\n');
    out
}

const SEARCH_LIMIT: usize = 25;

/// Commands whose name, summary or phrases contain every word of the text.
pub fn search<'a>(reg: &'a Registry, text: &str) -> Vec<&'a CommandSpec> {
    let words: Vec<String> = text
        .split_whitespace()
        .map(str::to_lowercase)
        .filter(|w| w.len() >= 2)
        .collect();
    if words.is_empty() {
        return Vec::new();
    }
    reg.commands
        .iter()
        .filter(|c| {
            let hay = format!(
                "{} {} {} {}",
                c.name,
                c.summary,
                c.usage,
                c.patterns.join(" ")
            )
            .to_lowercase();
            words.iter().all(|w| hay.contains(w.as_str()))
        })
        .collect()
}

/// The answer to `explain <command>`.
pub fn explain(
    reg: &Registry,
    text: &str,
    lookup: &dyn Lookup,
    theme: &Theme,
    colour: bool,
) -> String {
    if let Some(command) = find_command(reg, text) {
        let mut out = format!(
            "\n  {}  -  {}\n",
            theme.paint(Style::Accent, &command.name, colour),
            command.summary
        );
        out.push_str(&format!("  In Windows: {}\n", command.behind));
        if let Some(run) = command.run.as_deref() {
            let through = match command.via {
                crate::registry::Shell::Cmd => "cmd",
                crate::registry::Shell::PowerShell => "PowerShell",
            };
            let mut line = String::new();
            let mut last = 0;
            for (start, end, name) in crate::registry::line_slots(run) {
                line.push_str(&run[last..start]);
                line.push_str(&format!("<{}>", name.replace('_', " ")));
                last = end;
            }
            line.push_str(&run[last..]);
            out.push_str(&format!("  The line it runs ({through}): {line}\n"));
            if let Some(program) = command.needs.as_deref() {
                out.push_str(&format!("  Needs: {program} must be installed.\n"));
            }
        }
        out.push_str(&safety_lines(command, theme, colour));
        out.push('\n');
        return out;
    }
    let route = runner::classify(text, lookup);
    if route == Route::NotFound {
        return format!(
            "  \"{}\" is not a command of {} and not a Windows command on this PC.\n",
            text.trim(),
            brand::NAME
        );
    }
    let (word, _) = runner::first_word(text);
    let through = match route {
        Route::PowerShell => "PowerShell",
        Route::Internal(_) => "the shell itself, the same way cmd does",
        _ => "the Windows command processor (cmd)",
    };
    let mut out = format!(
        "\n  \"{word}\" is a Windows command, not a command of {}.\n  {} passes it on unchanged and runs it through {through}.\n",
        brand::NAME,
        brand::NAME
    );
    match route {
        Route::PowerShell => out.push_str(&format!("  For its own help, type: Get-Help {word}\n")),
        _ => out.push_str(&format!("  For its own help, type: {word} /?\n")),
    }
    if let Some(entry) = risk::watch_hit(reg, text) {
        out.push_str(&format!(
            "  Safety: {} {}\n",
            theme.paint(Style::Caution, &format!("{}.", entry.risk.label()), colour),
            entry.warning
        ));
    }
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme_by_name;

    struct NoPrograms;
    impl Lookup for NoPrograms {
        fn exists(&self, _program: &str) -> bool {
            false
        }
    }

    fn reg() -> Registry {
        Registry::embedded().unwrap()
    }

    fn plain() -> Theme {
        theme_by_name("plain").unwrap()
    }

    #[test]
    fn overview_lists_every_group_with_its_count() {
        let reg = reg();
        let text = overview(&reg, &plain(), false);
        for group in &reg.groups {
            let count = reg.commands.iter().filter(|c| c.group == group.id).count();
            let line = text
                .lines()
                .find(|l| l.trim_start().starts_with(&format!("help {} ", group.id)))
                .unwrap_or_else(|| panic!("{} is not listed", group.id));
            assert!(
                line.contains(&format!("{count:>3}  {}", group.summary)),
                "{line}"
            );
        }
        assert!(text.contains(&format!("{} commands", reg.commands.len())));
        // The overview must fit a window: one line per group and a few more.
        assert!(text.lines().count() <= reg.groups.len() + 12);
        assert!(text.lines().all(|l| l.chars().count() <= 118), "{text}");
        assert!(!text.contains('\x1b'));
    }

    #[test]
    fn help_all_lists_every_command_once() {
        let reg = reg();
        let text = topic(&reg, "all", &plain(), false);
        for group in &reg.groups {
            assert!(text.contains(&group.title), "{}", group.title);
        }
        let width = reg
            .commands
            .iter()
            .map(|c| c.name.chars().count())
            .max()
            .unwrap();
        for command in &reg.commands {
            let line = format!("    {}  {}", ui::fit(&command.name, width), command.summary);
            assert_eq!(text.matches(&line).count(), 1, "{}", command.name);
        }
        assert!(!text.contains('\x1b'));
    }

    #[test]
    fn risky_commands_are_marked_in_the_overview() {
        let text = full_list(&reg(), &plain(), false);
        assert!(text.contains("[asks first]"));
        assert!(text.contains("[asks for a typed word]"));
    }

    #[test]
    fn detail_shows_usage_examples_and_safety() {
        let reg = reg();
        let text = topic(&reg, "delete forever", &plain(), false);
        assert!(text.contains("How to type it:  delete forever <file or folder>"));
        assert!(text.contains("Critical."));
        assert!(text.contains("type DELETE"));
        assert!(text.contains("Why: This removes <target> permanently."));
        let text = topic(&reg, "list", &plain(), false);
        assert!(text.contains("Safety: runs straight away."));
        assert!(text.contains("files in <path>"));
    }

    #[test]
    fn help_accepts_groups_phrases_and_reports_unknown_topics() {
        let reg = reg();
        assert!(topic(&reg, "disk", &plain(), false).contains("format drive <drive letter>"));
        assert!(topic(&reg, "Files and folders", &plain(), false).contains("make folder <name>"));
        assert!(topic(&reg, "end task", &plain(), false).contains("kill app"));
        assert!(topic(&reg, "teleport", &plain(), false).contains("no help topic"));
        // A word that is not a command name is looked for in the lists.
        let text = topic(&reg, "permission", &plain(), false);
        assert!(
            text.contains("Commands that mention \"permission\""),
            "{text}"
        );
    }

    #[test]
    fn explain_tells_what_happens_in_windows() {
        let reg = reg();
        let text = explain(&reg, "kill port", &NoPrograms, &plain(), false);
        assert!(text.contains("In Windows:"));
        assert!(text.contains("netstat -ano"));
        assert!(text.contains("Caution."));
        let text = explain(&reg, "check disk", &NoPrograms, &plain(), false);
        assert!(text.contains("Needs administrator permission."));
    }

    #[test]
    fn explain_recognises_windows_commands_and_their_danger() {
        let reg = reg();
        let text = explain(&reg, "dir", &NoPrograms, &plain(), false);
        assert!(text.contains("is a Windows command"));
        assert!(text.contains("dir /?"));
        let text = explain(&reg, "rd /s build", &NoPrograms, &plain(), false);
        assert!(text.contains("Safety: Caution."));
        let text = explain(&reg, "Get-Process", &NoPrograms, &plain(), false);
        assert!(text.contains("PowerShell"));
        assert!(text.contains("Get-Help Get-Process"));
        let text = explain(&reg, "flibber", &NoPrograms, &plain(), false);
        assert!(text.contains("not a Windows command"));
    }
}
