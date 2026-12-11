//! Commands that are written entirely in the command lists.
//!
//! Such a command names the Windows line it runs. The typed values are
//! checked and placed into that line here. A value can never add a second
//! command: text is always placed between quotes, the characters that
//! could end the quotes are refused, and every other kind of blank accepts
//! only a narrow set of characters.

use crate::registry::{line_slots, CommandSpec, Shell, SlotKind};
use crate::runner;
use crate::shell::{CmdResult, Session};
use crate::tools::ToolError;
use crate::understand::Args;
use std::path::PathBuf;

/// True when the line passes through `cmd.exe` on its way: either it is a
/// `cmd` line, or it runs in an administrator window (which `cmd` opens).
fn through_cmd(command: &CommandSpec) -> bool {
    command.via == Shell::Cmd || command.admin
}

fn refused(blank: &str, reason: &str) -> String {
    format!("The value for <{blank}> {reason} Nothing was run.")
}

/// Characters that could end a quoted value or start something new.
fn unsafe_character(value: &str, through_cmd: bool) -> Option<char> {
    value.chars().find(|&ch| {
        ch.is_control()
            || matches!(ch, '"' | '`')
            || ('\u{2018}'..='\u{201F}').contains(&ch)
            || (through_cmd && matches!(ch, '%' | '^' | '!'))
    })
}

fn describe(ch: char) -> String {
    if ch.is_control() {
        "a control character".to_string()
    } else {
        format!("the character {ch}")
    }
}

fn quote(value: &str, shell: Shell) -> String {
    match shell {
        Shell::PowerShell => format!("'{}'", value.replace('\'', "''")),
        Shell::Cmd => {
            // A backslash before the closing quote would hide the quote.
            if value.ends_with('\\') {
                format!("\"{value}\\\"")
            } else {
                format!("\"{value}\"")
            }
        }
    }
}

/// Checks one typed value and returns it as it is written into the line.
pub fn fill_value(
    command: &CommandSpec,
    blank: &str,
    typed: &str,
    resolve: &dyn Fn(&str) -> PathBuf,
) -> Result<String, String> {
    let kind = command.slot_kind(blank);
    let cmd = through_cmd(command);
    let value = typed.trim();
    if value.is_empty() {
        return Err(refused(blank, "is empty."));
    }
    let all = |test: fn(char) -> bool| value.chars().all(test);
    let starts_plain = value
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphanumeric());
    match kind {
        SlotKind::Text => {
            if let Some(ch) = unsafe_character(value, cmd) {
                return Err(refused(
                    blank,
                    &format!(
                        "contains {}, which cannot be passed to Windows safely.",
                        describe(ch)
                    ),
                ));
            }
            if value.starts_with(['-', '/']) {
                return Err(refused(
                    blank,
                    "starts with - or /, which Windows would read as a switch.",
                ));
            }
            if cmd && value.ends_with('\\') {
                return Err(refused(blank, "must not end with a backslash."));
            }
            Ok(quote(value, command.via))
        }
        SlotKind::Word => {
            let ok =
                starts_plain && all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
            if ok {
                Ok(value.to_string())
            } else {
                Err(refused(
                    blank,
                    "must be one word of letters, digits, dots, dashes or underscores.",
                ))
            }
        }
        SlotKind::Number => {
            // "50%" is a natural way to type a level.
            let value = value.strip_suffix('%').unwrap_or(value).trim_end();
            if !value.is_empty() && value.len() <= 9 && value.chars().all(|c| c.is_ascii_digit()) {
                Ok(value.to_string())
            } else {
                Err(refused(blank, "must be a whole number."))
            }
        }
        SlotKind::Port => match value.parse::<u32>() {
            Ok(port) if (1..=65535).contains(&port) && all(|c| c.is_ascii_digit()) => {
                Ok(port.to_string())
            }
            _ => Err(refused(blank, "must be a port number from 1 to 65535.")),
        },
        SlotKind::Host => {
            let ok = starts_plain
                && value.len() <= 253
                && all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | ':' | '_' | '-'));
            if ok {
                Ok(value.to_string())
            } else {
                Err(refused(
                    blank,
                    "must be a computer name or an IP address, for example server01 or 192.168.1.10.",
                ))
            }
        }
        SlotKind::Drive => {
            let mut chars = value.chars();
            match (chars.next(), chars.next(), chars.next()) {
                (Some(letter), None | Some(':'), None) if letter.is_ascii_alphabetic() => {
                    Ok(format!("{}:", letter.to_ascii_uppercase()))
                }
                _ => Err(refused(blank, "must be a drive letter such as D.")),
            }
        }
        SlotKind::Path | SlotKind::Existing => {
            let path = resolve(value);
            let text = path.display().to_string();
            if let Some(ch) = unsafe_character(&text, cmd) {
                return Err(refused(
                    blank,
                    &format!(
                        "contains {}, which cannot be passed to Windows safely.",
                        describe(ch)
                    ),
                ));
            }
            if kind == SlotKind::Existing && !path.exists() {
                return Err(format!("\"{text}\" does not exist. Nothing was run."));
            }
            Ok(quote(&text, command.via))
        }
        SlotKind::Math => {
            let ok = all(|c| c.is_ascii_digit() || " .+-*/()%".contains(c))
                && value.chars().any(|c| c.is_ascii_digit());
            if ok {
                Ok(value.to_string())
            } else {
                Err(refused(
                    blank,
                    "must be arithmetic: numbers and the signs + - * / ( ) % only.",
                ))
            }
        }
    }
}

/// Puts checked values into a text with `{blank}` marks.
fn fill_with(
    text: &str,
    value_of: &dyn Fn(&str) -> Result<String, String>,
) -> Result<String, String> {
    let mut out = String::with_capacity(text.len() + 16);
    let mut last = 0;
    for (start, end, name) in line_slots(text) {
        out.push_str(&text[last..start]);
        out.push_str(&value_of(&name)?);
        last = end;
    }
    out.push_str(&text[last..]);
    Ok(out)
}

/// The Windows line of a list-only command with the typed values in place.
pub fn build_line(
    command: &CommandSpec,
    args: &Args,
    resolve: &dyn Fn(&str) -> PathBuf,
) -> Result<String, String> {
    let run = command.run.as_deref().unwrap_or_default();
    fill_with(run, &|name| match args.get(name) {
        Some(typed) => fill_value(command, name, typed, resolve),
        None => Err(refused(name, "is missing.")),
    })
}

/// The line as it is handed to an administrator window.
pub fn admin_line(command: &CommandSpec, line: &str) -> String {
    match command.via {
        Shell::Cmd => line.to_string(),
        Shell::PowerShell => format!("powershell -NoLogo -NoProfile -Command \"{line}\""),
    }
}

/// A message of the list with the typed values shown as they were typed.
fn message(text: &str, args: &Args) -> String {
    fill_with(text, &|name| {
        Ok(args.get(name).unwrap_or_default().trim().to_string())
    })
    .unwrap_or_else(|_| text.to_string())
}

/// Looks before anything is asked: is the needed program there, and are
/// the typed values acceptable? Returns the line that would be run.
pub fn preview(
    s: &mut Session,
    command: &CommandSpec,
    args: &Args,
) -> Result<Option<String>, String> {
    if let Some(program) = command.needs.as_deref() {
        let folder = s.folder.clone();
        if !s.tools.has(program, &folder) {
            return Err(command.needs_message.clone().unwrap_or_else(|| {
                format!("This command needs {program}, which is not installed.")
            }));
        }
    }
    let line = build_line(command, args, &|typed| s.resolve(typed))?;
    let through = match command.via {
        Shell::Cmd => "Windows command",
        Shell::PowerShell => "PowerShell command",
    };
    Ok(Some(format!("{through}: {line}")))
}

/// Runs a list-only command. The question, if any, was already answered.
pub fn run(s: &mut Session, command: &CommandSpec, args: &Args) -> CmdResult {
    let line = build_line(command, args, &|typed| s.resolve(typed))?;
    let folder = s.folder.clone();
    if command.admin && !crate::platform::is_elevated() {
        return match s.tools.elevated(&admin_line(command, &line), &folder) {
            Ok(()) => {
                s.say("Started in an administrator window. Its result is shown there.");
                Ok(())
            }
            Err(error) => Err(error.to_string()),
        };
    }
    let via = match command.via {
        Shell::Cmd => runner::Via::Cmd,
        Shell::PowerShell => runner::Via::PowerShell,
    };
    match s.tools.line(via, &line, &folder) {
        Ok(0) => {
            s.last_exit_code = 0;
            if let Some(done) = command.done.as_deref() {
                let text = message(done, args);
                s.say(&text);
            }
            Ok(())
        }
        Ok(code) => {
            s.last_exit_code = code;
            match command.fail.as_deref() {
                Some(fail) => Err(message(fail, args)),
                None => Err(format!("Windows reported a problem (code {code}).")),
            }
        }
        Err(ToolError::Missing) => Err(match command.via {
            Shell::Cmd => "The Windows command processor could not be started.".to_string(),
            Shell::PowerShell => "PowerShell was not found on this PC.".to_string(),
        }),
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::Registry;

    const GROUP: &str = "[group]\nid = \"demo\"\ntitle = \"Demo\"\nsummary = \"Demo group.\"\n";

    fn command(body: &str) -> CommandSpec {
        let text = format!(
            "{GROUP}[[command]]\nid = \"demo.one\"\nname = \"one\"\nsummary = \"Does one thing.\"\nusage = \"one\"\nbehind = \"Nothing.\"\n{body}\n"
        );
        Registry::from_sources(&[("demo.toml", text.as_str())], None)
            .unwrap_or_else(|e| panic!("{}", e.join("\n")))
            .commands
            .remove(0)
    }

    fn args(pairs: &[(&str, &str)]) -> Args {
        let mut args = Args::default();
        for (name, value) in pairs {
            args.set(name, value);
        }
        args
    }

    fn resolve(typed: &str) -> PathBuf {
        PathBuf::from("/work").join(typed)
    }

    fn line(body: &str, pairs: &[(&str, &str)]) -> Result<String, String> {
        build_line(&command(body), &args(pairs), &resolve)
    }

    const CMD_TEXT: &str = "patterns = [\"one {x}\"]\nrun = \"tool show name={x}\"";
    const PS_TEXT: &str = "patterns = [\"one {x}\"]\nvia = \"powershell\"\nrun = \"Get-Thing -Name {x} | Format-List\"";

    #[test]
    fn text_is_always_quoted() {
        assert_eq!(
            line(CMD_TEXT, &[("x", "My Rule")]).unwrap(),
            "tool show name=\"My Rule\""
        );
        assert_eq!(
            line(CMD_TEXT, &[("x", "plain")]).unwrap(),
            "tool show name=\"plain\""
        );
        assert_eq!(
            line(PS_TEXT, &[("x", "it's mine")]).unwrap(),
            "Get-Thing -Name 'it''s mine' | Format-List"
        );
    }

    #[test]
    fn a_value_cannot_add_a_second_command() {
        // Inside the quotes these stay ordinary characters of the value.
        assert_eq!(
            line(CMD_TEXT, &[("x", "a & calc | more > out; (b)")]).unwrap(),
            "tool show name=\"a & calc | more > out; (b)\""
        );
        assert_eq!(
            line(PS_TEXT, &[("x", "a; calc $(whoami) | b > c & d")]).unwrap(),
            "Get-Thing -Name 'a; calc $(whoami) | b > c & d' | Format-List"
        );
        // A single quote cannot end a PowerShell value: it is doubled.
        assert_eq!(
            line(PS_TEXT, &[("x", "a'; calc; '")]).unwrap(),
            "Get-Thing -Name 'a''; calc; ''' | Format-List"
        );
        // Whatever could end the quotes, or be expanded, is refused.
        for bad in [
            "a\" & calc & \"",
            "a`b",
            "a\nb",
            "a\rb",
            "a\tb",
            "a\u{2019}; calc",
            "a\u{201C}b",
            "a\0b",
        ] {
            for body in [CMD_TEXT, PS_TEXT] {
                let error = line(body, &[("x", bad)]).unwrap_err();
                assert!(error.contains("Nothing was run"), "{bad:?}: {error}");
            }
        }
        for bad in ["%PATH%", "a^b", "a!b"] {
            assert!(line(CMD_TEXT, &[("x", bad)]).is_err(), "{bad}");
        }
        // PowerShell does not expand these between single quotes.
        assert_eq!(
            line(PS_TEXT, &[("x", "100%")]).unwrap(),
            "Get-Thing -Name '100%' | Format-List"
        );
        // A value cannot pose as a switch.
        for bad in ["/delete", "-Force", "- x"] {
            assert!(line(CMD_TEXT, &[("x", bad)]).is_err(), "{bad}");
            assert!(line(PS_TEXT, &[("x", bad)]).is_err(), "{bad}");
        }
        assert!(line(CMD_TEXT, &[("x", "dir\\")]).is_err());
        assert!(line(CMD_TEXT, &[("x", "   ")]).is_err());
    }

    #[test]
    fn narrow_kinds_accept_only_their_own_characters() {
        let body = |kind: &str| {
            format!(
                "patterns = [\"one {{x}}\"]\nrun = \"tool {{x}}\"\nslots = {{ x = \"{kind}\" }}"
            )
        };
        let ok = |kind: &str, value: &str| line(&body(kind), &[("x", value)]).unwrap();
        let bad = |kind: &str, value: &str| {
            assert!(
                line(&body(kind), &[("x", value)]).is_err(),
                "{kind}: {value:?}"
            );
        };
        assert_eq!(ok("word", "Spooler"), "tool Spooler");
        assert_eq!(ok("word", "kb5031356.msu"), "tool kb5031356.msu");
        for value in [
            "a b", "a&b", "-x", "/x", "a;b", "a|b", "$(x)", "a\"b", "a'b", "",
        ] {
            bad("word", value);
        }
        assert_eq!(ok("number", "0042"), "tool 0042");
        for value in ["4 2", "1e3", "-1", "1;2", "1234567890"] {
            bad("number", value);
        }
        assert_eq!(ok("port", "8080"), "tool 8080");
        assert_eq!(ok("port", "0443"), "tool 443");
        for value in ["0", "65536", "80;calc", "80 81", "http"] {
            bad("port", value);
        }
        assert_eq!(
            ok("host", "server01.example.com"),
            "tool server01.example.com"
        );
        assert_eq!(ok("host", "192.168.1.10"), "tool 192.168.1.10");
        assert_eq!(ok("host", "fe80::1"), "tool fe80::1");
        for value in [
            "-oProxyCommand=calc",
            "a b",
            "a&b",
            "a|b",
            "host;calc",
            "/v",
            "a\\b",
        ] {
            bad("host", value);
        }
        assert_eq!(ok("drive", "d"), "tool D:");
        assert_eq!(ok("drive", "E:"), "tool E:");
        for value in ["dd", "1", "d:\\", "d:x", "&"] {
            bad("drive", value);
        }
    }

    #[test]
    fn arithmetic_cannot_carry_a_command() {
        let body = "patterns = [\"one {x}\"]\nvia = \"powershell\"\nrun = \"{x}\"\nslots = { x = \"math\" }";
        assert_eq!(
            line(body, &[("x", "(12.5 + 7) * 3 % 4")]).unwrap(),
            "(12.5 + 7) * 3 % 4"
        );
        for bad in [
            "1; calc", "$(calc)", "1 | calc", "abc", "1 -and 2", "+", "[int]1", "1`n2",
        ] {
            assert!(line(body, &[("x", bad)]).is_err(), "{bad}");
        }
    }

    #[test]
    fn paths_start_at_the_current_folder_and_are_quoted() {
        let body = "patterns = [\"one {x}\"]\nvia = \"powershell\"\nrun = \"Get-FileHash -LiteralPath {x}\"\nslots = { x = \"path\" }";
        assert_eq!(
            line(body, &[("x", "my report.pdf")]).unwrap(),
            "Get-FileHash -LiteralPath '/work/my report.pdf'"
        );
        let body = "patterns = [\"one {x}\"]\nrun = \"tool {x}\"\nslots = { x = \"path\" }";
        assert_eq!(
            line(body, &[("x", "notes.txt")]).unwrap(),
            "tool \"/work/notes.txt\""
        );
        assert!(line(body, &[("x", "100%.txt")]).is_err());
        let body = "patterns = [\"one {x}\"]\nrun = \"tool {x}\"\nslots = { x = \"existing\" }";
        let error = line(body, &[("x", "no-such-file.txt")]).unwrap_err();
        assert!(error.contains("does not exist"), "{error}");
    }

    #[test]
    fn administrator_lines_keep_powershell_in_one_piece() {
        let c = command(
            "patterns = [\"one {x}\"]\nvia = \"powershell\"\nrisk = \"caution\"\nadmin = true\nwarning = \"This changes the thing for every user of this PC until it is changed back.\"\nrun = \"Set-Thing -Name {x}\"",
        );
        let line = build_line(&c, &args(&[("x", "My Thing")]), &resolve).unwrap();
        assert_eq!(
            admin_line(&c, &line),
            "powershell -NoLogo -NoProfile -Command \"Set-Thing -Name 'My Thing'\""
        );
        // The line passes through cmd on its way, so % is refused here.
        assert!(build_line(&c, &args(&[("x", "100%")]), &resolve).is_err());
    }

    #[test]
    fn powershell_blocks_are_not_blanks() {
        let body = "patterns = [\"one {x}\"]\nvia = \"powershell\"\nrun = \"Get-Thing | Where-Object { $_.Name -eq {x} } | ForEach-Object { '{0}' -f $_ }\"";
        assert_eq!(
            line(body, &[("x", "a")]).unwrap(),
            "Get-Thing | Where-Object { $_.Name -eq 'a' } | ForEach-Object { '{0}' -f $_ }"
        );
    }

    #[test]
    fn broken_list_entries_are_rejected() {
        let load = |body: &str| {
            let text = format!(
                "{GROUP}[[command]]\nid = \"demo.one\"\nname = \"one\"\nsummary = \"Does one thing.\"\nusage = \"one\"\nbehind = \"Nothing.\"\n{body}\n"
            );
            Registry::from_sources(&[("demo.toml", text.as_str())], None)
                .err()
                .unwrap_or_default()
                .join("\n")
        };
        assert!(load("patterns = [\"one {x}\"]\nrun = \"tool '{x}'\"").contains("between quotes"));
        assert!(
            load("patterns = [\"one {x}\"]\nrun = \"tool \\\"{x}\\\"\"").contains("between quotes")
        );
        assert!(load("patterns = [\"one\"]\nrun = \"tool {x}\"").contains("do not fill"));
        assert!(load(
            "patterns = [\"one\"]\nvia = \"powershell\"\nrun = \"Write-Output \\\"x\\\"\""
        )
        .contains("single quotes"));
        assert!(load("patterns = [\"one\"]\nvia = \"powershell\"").contains("belong to a command"));
        assert!(
            load("patterns = [\"one\"]\nrun = \"tool\"\nneeds = \"git\"").contains("go together")
        );
        assert!(
            load("patterns = [\"one {x}\"]\nrun = \"tool {x}\"\nslots = { y = \"word\" }")
                .contains("not a blank")
        );
        assert!(
            load("patterns = [\"one {x}\"]\nrun = \"tool {x}\"\nslots = { x = \"math\" }")
                .contains("arithmetic")
        );
        assert!(!load(
            "patterns = [\"one {x}\"]\nrun = \"tool {x}\"\nslots = { x = \"anything\" }"
        )
        .is_empty());
        assert_eq!(
            load("patterns = [\"one {x}\"]\nrun = \"tool {x}\"\ndone = \"Finished {x}.\""),
            ""
        );
    }
}
