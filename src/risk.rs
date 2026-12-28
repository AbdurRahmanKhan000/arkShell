//! Risk levels, warnings, and the questions asked before a dangerous command.

pub use crate::registry::Risk;
use crate::registry::{Registry, WatchSpec};
use crate::ui::{ConfirmRequest, Io, Style, Theme};
use crate::understand::Args;

/// Puts the typed values into a warning, for example `{drive}` becomes `E`.
pub fn fill(template: &str, args: &Args) -> String {
    let mut text = template.to_string();
    for (name, value) in args.values() {
        let shown = if value.contains(char::is_whitespace) {
            format!("\"{value}\"")
        } else {
            value.clone()
        };
        text = text.replace(&format!("{{{name}}}"), &shown);
    }
    text
}

/// Everything shown to the user before a dangerous action.
pub struct Question<'a> {
    pub risk: Risk,
    /// What is about to run, for example `delete report.txt`.
    pub title: &'a str,
    /// Facts found before asking, for example which program uses a port.
    pub detail: Option<&'a str>,
    /// The command's own reason.
    pub warning: &'a str,
    /// The word to type for a critical action.
    pub confirm_word: Option<&'a str>,
    /// True when Windows will ask for administrator permission afterwards.
    pub admin: bool,
}

/// True when the reply means yes.
pub fn is_yes(reply: &str) -> bool {
    matches!(reply.trim().to_lowercase().as_str(), "y" | "yes")
}

/// Shows the warning and asks. Returns true only when the user agreed.
/// A safe action is never asked about.
pub fn confirm(io: &mut dyn Io, theme: &Theme, question: &Question) -> bool {
    if question.risk == Risk::Safe {
        return true;
    }
    // The custom window shows the same warning as a card with buttons;
    // the answer rules (Enter means no, typed word for critical) are
    // the same there. Every other output asks with plain text below.
    let request = ConfirmRequest {
        critical: question.risk == Risk::Critical,
        title: question.title.to_string(),
        detail: question.detail.map(|d| d.to_string()),
        warning: question.warning.to_string(),
        confirm_word: question.confirm_word.map(|w| w.to_string()),
        admin: question.admin,
    };
    if let Some(agreed) = io.confirm(&request) {
        if !agreed {
            io.write(&format!(
                "  {}\n\n",
                theme.paint(Style::Dim, "Cancelled. Nothing was changed.", io.colour())
            ));
        } else {
            io.write("\n");
        }
        return agreed;
    }
    let colour = io.colour();
    let style = match question.risk {
        Risk::Safe => return true,
        Risk::Caution => Style::Caution,
        Risk::Critical => Style::Danger,
    };
    let heading = format!("{}: {}", question.risk.label(), question.title);
    io.write(&format!("\n  {}\n", theme.paint(style, &heading, colour)));
    if let Some(detail) = question.detail {
        for line in detail.lines() {
            io.write(&format!("  {line}\n"));
        }
    }
    io.write(&format!("  {}\n", question.warning));
    if question.admin {
        io.write(&format!(
            "  {}\n",
            theme.paint(
                Style::Dim,
                "Windows will ask for administrator permission for this one command.",
                colour
            )
        ));
    }
    let agreed = match (question.risk, question.confirm_word) {
        (Risk::Critical, Some(word)) => {
            io.write(&format!(
                "  Type {} to continue, or press Enter to cancel: ",
                theme.paint(Style::Bold, word, colour)
            ));
            io.read_line()
                .map(|reply| reply.trim().eq_ignore_ascii_case(word))
                .unwrap_or(false)
        }
        _ => {
            io.write("  Continue? (yes/no): ");
            io.read_line().map(|reply| is_yes(&reply)).unwrap_or(false)
        }
    };
    if !agreed {
        io.write(&format!(
            "  {}\n\n",
            theme.paint(Style::Dim, "Cancelled. Nothing was changed.", colour)
        ));
    } else {
        io.write("\n");
    }
    agreed
}

/// Wrappers that only pass a command on to another program.
const WRAPPERS: &[&str] = &["cmd", "powershell", "pwsh", "start", "call"];

fn program_name(word: &str) -> String {
    let word = word.trim_matches('"').trim_start_matches('@');
    let base = word.rsplit(['\\', '/']).next().unwrap_or(word);
    let lower = base.to_lowercase();
    for ext in [".exe", ".com"] {
        if let Some(stem) = lower.strip_suffix(ext) {
            return stem.to_string();
        }
    }
    lower
}

/// Splits `/s/q` into `/s` and `/q`; other words are kept whole.
fn split_switches(word: &str) -> Vec<String> {
    let lower = word.trim_matches('"').to_lowercase();
    if lower.starts_with('/') && lower.matches('/').count() > 1 && !lower.contains('\\') {
        lower
            .split('/')
            .filter(|s| !s.is_empty())
            .map(|s| format!("/{s}"))
            .collect()
    } else {
        vec![lower]
    }
}

fn flag_matches(flag: &str, word: &str) -> bool {
    if flag == word {
        return true;
    }
    // A switch can carry a value, as in `cipher /w:C:\`.
    if word
        .strip_prefix(flag)
        .is_some_and(|rest| rest.starts_with(':'))
    {
        return true;
    }
    // PowerShell accepts shortened parameter names such as -rec for -Recurse.
    flag.starts_with('-') && word.starts_with('-') && word.len() >= 2 && flag.starts_with(word)
}

/// Looks for a dangerous raw Windows command in a typed line. Every part of
/// a combined line (`a & b`, `a | b`) is checked. This is a best-effort
/// safety net: it reads the line as text and cannot see inside scripts.
pub fn watch_hit<'a>(reg: &'a Registry, line: &str) -> Option<&'a WatchSpec> {
    let mut found: Option<&WatchSpec> = None;
    for segment in line.split(['&', '|', ';', '(', ')', '{', '}']) {
        let mut words: Vec<&str> = segment.split_whitespace().collect();
        // Step over wrappers such as `cmd /c` or `powershell -Command`.
        while let Some(first) = words.first() {
            if WRAPPERS.contains(&program_name(first).as_str()) {
                words.remove(0);
                while words
                    .first()
                    .is_some_and(|w| w.starts_with('/') || w.starts_with('-'))
                {
                    words.remove(0);
                }
            } else {
                break;
            }
        }
        let Some(first) = words.first() else {
            continue;
        };
        // `del/s` is valid in cmd: separate the program from its switches.
        let (head, glued) = match first.find('/') {
            Some(pos) if pos > 0 && !first.contains('\\') => (&first[..pos], &first[pos..]),
            _ => (*first, ""),
        };
        let program = program_name(head);
        let mut arguments: Vec<String> = split_switches(glued);
        for word in &words[1..] {
            arguments.extend(split_switches(word));
        }
        for entry in &reg.watch {
            if !entry.programs.contains(&program) {
                continue;
            }
            let present = |flag: &String| arguments.iter().any(|a| flag_matches(flag, a));
            let hit = (entry.flags_any.is_empty() || entry.flags_any.iter().any(present))
                && entry.flags_all.iter().all(present);
            if hit {
                // The stronger level wins; at the same level, the entry
                // that names more of the line does.
                let exact =
                    |e: &WatchSpec| e.flags_all.len() * 2 + usize::from(!e.flags_any.is_empty());
                let rank = |e: &WatchSpec| (e.risk == Risk::Critical, exact(e));
                if found.is_none_or(|f| rank(entry) > rank(f)) {
                    found = Some(entry);
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{theme_by_name, ScriptIo};

    fn ask(risk: Risk, word: Option<&str>, replies: &[&str]) -> (bool, String) {
        let mut io = ScriptIo::new(replies);
        let theme = theme_by_name("plain").unwrap();
        let q = Question {
            risk,
            title: "demo action",
            detail: Some("A fact."),
            warning: "This is the reason.",
            confirm_word: word,
            admin: false,
        };
        let agreed = confirm(&mut io, &theme, &q);
        (agreed, io.output)
    }

    #[test]
    fn safe_actions_are_not_asked_about() {
        let (agreed, output) = ask(Risk::Safe, None, &[]);
        assert!(agreed);
        assert!(output.is_empty());
    }

    #[test]
    fn caution_needs_a_clear_yes() {
        for (reply, expected) in [
            ("yes", true),
            ("Y", true),
            (" YES ", true),
            ("no", false),
            ("", false),
            ("ok", false),
            ("yeah", false),
            ("sure", false),
        ] {
            let (agreed, output) = ask(Risk::Caution, None, &[reply]);
            assert_eq!(agreed, expected, "reply `{reply}`");
            assert!(output.contains("Caution: demo action"));
            assert!(output.contains("This is the reason."));
            assert!(output.contains("A fact."));
            assert_eq!(
                output.contains("Cancelled. Nothing was changed."),
                !expected
            );
        }
    }

    #[test]
    fn critical_needs_the_exact_word() {
        for (reply, expected) in [
            ("DELETE", true),
            ("delete", true),
            ("yes", false),
            ("y", false),
            ("", false),
            ("DELET", false),
            ("DELETE now", false),
        ] {
            let (agreed, output) = ask(Risk::Critical, Some("DELETE"), &[reply]);
            assert_eq!(agreed, expected, "reply `{reply}`");
            assert!(output.contains("Critical: demo action"));
            assert!(output.contains("Type DELETE to continue"));
        }
    }

    #[test]
    fn end_of_input_cancels() {
        assert!(!ask(Risk::Caution, None, &[]).0);
        assert!(!ask(Risk::Critical, Some("FORMAT"), &[]).0);
    }

    #[test]
    fn admin_note_is_shown_when_needed() {
        let mut io = ScriptIo::new(&["no"]);
        let theme = theme_by_name("plain").unwrap();
        let q = Question {
            risk: Risk::Caution,
            title: "t",
            detail: None,
            warning: "w.",
            confirm_word: None,
            admin: true,
        };
        confirm(&mut io, &theme, &q);
        assert!(io
            .output
            .contains("administrator permission for this one command"));
    }

    #[test]
    fn fill_puts_values_into_the_warning() {
        let mut args = Args::default();
        args.set("drive", "E");
        args.set("target", "my file.txt");
        assert_eq!(fill("Drive {drive} now.", &args), "Drive E now.");
        assert_eq!(fill("Moves {target}.", &args), "Moves \"my file.txt\".");
        assert_eq!(fill("No blanks.", &args), "No blanks.");
    }

    fn hit(line: &str) -> Option<String> {
        let reg = Registry::embedded().unwrap();
        watch_hit(&reg, line).map(|w| w.id.clone())
    }

    #[test]
    fn dangerous_raw_commands_are_noticed() {
        let cases = [
            ("format D:", "raw.format"),
            ("FORMAT d: /q", "raw.format"),
            ("format.com e: /fs:ntfs", "raw.format"),
            ("C:\\Windows\\System32\\format.com e:", "raw.format"),
            ("diskpart", "raw.diskpart"),
            ("diskpart /s script.txt", "raw.diskpart"),
            ("del /s *.tmp", "raw.del-subfolders"),
            ("del /S /Q *.tmp", "raw.del-subfolders"),
            ("del/s/q *.tmp", "raw.del-subfolders"),
            ("erase /q/s *.log", "raw.del-subfolders"),
            ("rd /s build", "raw.rd-tree"),
            ("rmdir /S /Q build", "raw.rd-tree"),
            ("reg delete HKCU\\Software\\Demo /f", "raw.reg-delete"),
            ("bcdedit /set {current} safeboot minimal", "raw.bcdedit"),
            ("cipher /w:C:\\", "raw.cipher-wipe"),
            ("vssadmin delete shadows /all", "raw.vssadmin-delete"),
            (
                "Remove-Item -Recurse -Force .\\build",
                "raw.remove-item-recurse",
            ),
            ("remove-item build -rec", "raw.remove-item-recurse"),
            ("rm -r build", "raw.remove-item-recurse"),
            ("rm -rf build", "raw.remove-item-recurse"),
            ("Format-Volume -DriveLetter E", "raw.format-volume"),
            ("Clear-Disk -Number 1", "raw.clear-disk"),
            ("Remove-Partition -DriveLetter E", "raw.remove-partition"),
            ("cmd /c del /s *.tmp", "raw.del-subfolders"),
            (
                "powershell -Command Remove-Item -Recurse x",
                "raw.remove-item-recurse",
            ),
            ("echo done & rd /s /q out", "raw.rd-tree"),
            ("dir | format e:", "raw.format"),
            ("del /s x & format e:", "raw.format"),
        ];
        for (line, id) in cases {
            assert_eq!(hit(line).as_deref(), Some(id), "{line}");
        }
    }

    #[test]
    fn ordinary_commands_pass_without_a_warning() {
        for line in [
            "dir",
            "dir /s",
            "del notes.txt",
            "del /q notes.txt",
            "rd empty-folder",
            "reg query HKCU\\Software",
            "bcdedit",
            "bcdedit /enum",
            "cipher /c file.txt",
            "vssadmin list shadows",
            "Remove-Item notes.txt",
            "Get-ChildItem -Recurse",
            "echo format",
            "git rm -r --cached .",
            "ipconfig /all",
            "type C:\\path/with/slashes.txt",
        ] {
            assert_eq!(hit(line), None, "{line}");
        }
    }
}
