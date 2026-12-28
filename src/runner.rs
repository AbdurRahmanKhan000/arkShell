//! Runs normal Windows commands and programs inside the shell.
//!
//! Anything the shell does not recognise as one of its own commands is
//! handed to Windows unchanged: `cmd` commands and programs go through
//! `cmd.exe`, PowerShell commands go through PowerShell. The child program
//! shares the console, so interactive programs keep working.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Commands that are part of `cmd.exe` itself and have no program file.
pub const CMD_BUILTINS: &[&str] = &[
    "assoc", "break", "call", "cd", "chdir", "cls", "color", "copy", "date", "del", "dir", "echo",
    "endlocal", "erase", "for", "ftype", "goto", "if", "md", "mkdir", "mklink", "move", "path",
    "pause", "popd", "prompt", "pushd", "rd", "rem", "ren", "rename", "rmdir", "set", "setlocal",
    "shift", "start", "time", "title", "type", "ver", "verify", "vol",
];

/// Windows commands that do something useful with nothing after them. For
/// these, the bare word goes to Windows even when it is also the first word
/// of one of the shell's own commands.
pub const WORKS_ALONE: &[&str] = &["set", "start", "path", "time", "date"];

/// PowerShell names that have no `cmd` or program equivalent.
const POWERSHELL_ALIASES: &[&str] = &[
    "ls", "cat", "pwd", "ps", "gci", "gcm", "gps", "gsv", "gal", "gm", "iwr", "irm", "iex", "man",
    "rm", "mv", "cp", "sls", "ni", "sal", "ft", "fl", "select", "measure", "sleep", "clc", "gc",
    "sc", "wget", "history", "kill", "tee", "diff", "echo", "write",
];

/// Approved PowerShell verbs. `Verb-Noun` with one of these is a cmdlet.
const POWERSHELL_VERBS: &[&str] = &[
    "add",
    "approve",
    "assert",
    "backup",
    "block",
    "build",
    "checkpoint",
    "clear",
    "close",
    "compare",
    "complete",
    "compress",
    "confirm",
    "connect",
    "convert",
    "convertfrom",
    "convertto",
    "copy",
    "debug",
    "deny",
    "deploy",
    "disable",
    "disconnect",
    "dismount",
    "edit",
    "enable",
    "enter",
    "exit",
    "expand",
    "export",
    "find",
    "foreach",
    "format",
    "get",
    "grant",
    "group",
    "hide",
    "import",
    "initialize",
    "install",
    "invoke",
    "join",
    "limit",
    "lock",
    "measure",
    "merge",
    "mount",
    "move",
    "new",
    "open",
    "optimize",
    "out",
    "ping",
    "pop",
    "protect",
    "publish",
    "push",
    "read",
    "receive",
    "redo",
    "register",
    "remove",
    "rename",
    "repair",
    "request",
    "reset",
    "resize",
    "resolve",
    "restart",
    "restore",
    "resume",
    "revoke",
    "save",
    "search",
    "select",
    "send",
    "set",
    "show",
    "skip",
    "sort",
    "split",
    "start",
    "step",
    "stop",
    "submit",
    "suspend",
    "switch",
    "sync",
    "tee",
    "test",
    "trace",
    "unblock",
    "undo",
    "uninstall",
    "unlock",
    "unprotect",
    "unpublish",
    "unregister",
    "update",
    "use",
    "wait",
    "watch",
    "where",
    "write",
];

/// Something the shell must do itself, because a child program cannot
/// change the folder or the variables of the shell that started it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Internal {
    ShowFolder,
    ChangeFolder(String),
    ChangeDrive(char),
    SetVariable(String, String),
    PushFolder(String),
    PopFolder,
}

/// Where a typed line goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    Internal(Internal),
    Cmd,
    PowerShell,
    /// Windows has no command or program with this name.
    NotFound,
}

/// Answers "does this program exist?" Split out so tests need no real PC.
pub trait Lookup {
    /// True when the name is a program on PATH or a file that can be run.
    fn exists(&self, program: &str) -> bool;
}

/// The first word of a line and everything after it.
pub fn first_word(line: &str) -> (&str, &str) {
    let line = line.trim();
    if let Some(rest) = line.strip_prefix('"') {
        if let Some(end) = rest.find('"') {
            return (&rest[..end], rest[end + 1..].trim_start());
        }
        return (rest, "");
    }
    match line.find(char::is_whitespace) {
        Some(pos) => (&line[..pos], line[pos..].trim_start()),
        None => (line, ""),
    }
}

/// Finds a `cmd` built-in at the start of a line, including forms such as
/// `cd..`, `cd\` and `dir/w`. Returns the built-in and the rest of the line.
fn builtin_head(line: &str) -> Option<(&'static str, &str)> {
    let line = line.trim_start().trim_start_matches('@');
    let end = line
        .find(|c: char| !c.is_ascii_alphabetic())
        .unwrap_or(line.len());
    let head = line[..end].to_lowercase();
    let builtin = CMD_BUILTINS.iter().copied().find(|b| *b == head)?;
    let rest = &line[end..];
    let glued_ok = rest.is_empty()
        || rest.starts_with(|c: char| c.is_whitespace() || matches!(c, '.' | '\\' | '/' | ':'));
    glued_ok.then_some((builtin, rest))
}

fn looks_like_cmdlet(word: &str) -> bool {
    let Some((verb, noun)) = word.split_once('-') else {
        return false;
    };
    !noun.is_empty()
        && noun.chars().all(|c| c.is_ascii_alphanumeric())
        && POWERSHELL_VERBS.contains(&verb.to_lowercase().as_str())
}

/// True for lines `cmd` would not understand but PowerShell does.
fn looks_like_powershell(word: &str) -> bool {
    word.starts_with('$')
        || word.starts_with('[')
        || word.starts_with("&{")
        || looks_like_cmdlet(word)
        || POWERSHELL_ALIASES.contains(&word.to_lowercase().as_str())
}

fn strip_folder_argument(rest: &str) -> String {
    let mut text = rest.trim();
    if text.len() >= 2 && text[..2].eq_ignore_ascii_case("/d") {
        text = text[2..].trim_start();
    }
    text.trim_matches('"').to_string()
}

/// Decides where a typed line goes.
pub fn classify(line: &str, lookup: &dyn Lookup) -> Route {
    let line = line.trim();
    let (word, rest) = first_word(line);
    if word.is_empty() {
        return Route::NotFound;
    }
    let quoted = line.starts_with('"');

    if !quoted {
        let mut chars = word.chars();
        if let (Some(letter), Some(':'), None) = (chars.next(), chars.next(), chars.next()) {
            if letter.is_ascii_alphabetic() && rest.is_empty() {
                return Route::Internal(Internal::ChangeDrive(letter.to_ascii_uppercase()));
            }
        }
        if let Some((builtin, after)) = builtin_head(line) {
            let plain = !after.contains(['&', '|', '<', '>']);
            match builtin {
                "cd" | "chdir" if plain => {
                    let target = strip_folder_argument(after);
                    return Route::Internal(if target.is_empty() {
                        Internal::ShowFolder
                    } else {
                        Internal::ChangeFolder(target)
                    });
                }
                "pushd" if plain && !after.trim().is_empty() => {
                    return Route::Internal(Internal::PushFolder(strip_folder_argument(after)));
                }
                "popd" if plain => return Route::Internal(Internal::PopFolder),
                "set" if plain => {
                    let text = after.trim();
                    if let Some((name, value)) = text.split_once('=') {
                        let name = name.trim_matches('"').trim();
                        if !name.is_empty()
                            && !name.starts_with('/')
                            && !name.contains(char::is_whitespace)
                        {
                            return Route::Internal(Internal::SetVariable(
                                name.to_string(),
                                value.trim_end_matches('"').to_string(),
                            ));
                        }
                    }
                }
                _ => {}
            }
            // A real program with the same name wins over a PowerShell
            // alias, but a cmd built-in is always available.
            return Route::Cmd;
        }
    }

    if lookup.exists(word) {
        return Route::Cmd;
    }
    if !quoted && (word.starts_with('(') || word.starts_with('@')) {
        return Route::Cmd;
    }
    if !quoted && looks_like_powershell(word) {
        return Route::PowerShell;
    }
    Route::NotFound
}

/// Replaces `%NAME%` with the value of the variable, as `cmd` does.
pub fn expand_variables(text: &str, get: &dyn Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) if end > 0 => match get(&after[..end]) {
                Some(value) => {
                    out.push_str(&value);
                    rest = &after[end + 1..];
                }
                None => {
                    out.push('%');
                    rest = after;
                }
            },
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Removes `.` and resolves `..` without touching the disk.
pub fn tidy_path(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                let can_go_up = matches!(out.components().next_back(), Some(Component::Normal(_)));
                if can_go_up {
                    out.pop();
                } else if !out.has_root() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    if out.as_os_str().is_empty() {
        out.push(".");
    }
    out
}

/// Looks for programs the way `cmd` does: the current folder first, then
/// every folder on PATH, trying the usual program endings.
pub struct SystemLookup {
    pub folder: PathBuf,
}

impl SystemLookup {
    fn endings() -> Vec<String> {
        if cfg!(windows) {
            let list =
                std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());
            let mut out = vec![String::new()];
            out.extend(
                list.split(';')
                    .filter(|e| !e.is_empty())
                    .map(|e| e.to_lowercase()),
            );
            out
        } else {
            vec![String::new()]
        }
    }

    fn runnable(path: &Path) -> bool {
        let Ok(meta) = std::fs::metadata(path) else {
            return false;
        };
        #[cfg(unix)]
        let allowed = {
            use std::os::unix::fs::PermissionsExt;
            meta.permissions().mode() & 0o111 != 0
        };
        #[cfg(not(unix))]
        let allowed = true;
        meta.is_file() && allowed
    }

    fn try_endings(base: &Path) -> bool {
        Self::endings().iter().any(|ending| {
            let mut name = base.as_os_str().to_os_string();
            name.push(ending);
            Self::runnable(Path::new(&name))
        })
    }
}

impl Lookup for SystemLookup {
    fn exists(&self, program: &str) -> bool {
        if program.is_empty() {
            return false;
        }
        let has_folder = program.contains(['\\', '/']) || program.contains(':');
        if has_folder {
            let path = Path::new(program);
            let full = if path.is_absolute() {
                path.to_path_buf()
            } else {
                self.folder.join(path)
            };
            // A document such as notes.txt opens with its usual program.
            return full.is_file() || Self::try_endings(&full);
        }
        if cfg!(windows) {
            let here = self.folder.join(program);
            if here.is_file() || Self::try_endings(&here) {
                return true;
            }
        }
        let Some(paths) = std::env::var_os("PATH") else {
            return false;
        };
        std::env::split_paths(&paths)
            .filter(|dir| !dir.as_os_str().is_empty())
            .any(|dir| Self::try_endings(&dir.join(program)))
    }
}

/// Which Windows shell runs a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Via {
    Cmd,
    PowerShell,
}

fn exit_code(status: std::process::ExitStatus) -> i32 {
    status.code().unwrap_or(1)
}

/// Windows programs whose name is also the first word of a command of the
/// shell. A line that uses their own switches belongs to Windows.
pub const SHARED_NAMES: &[&str] = &["ping", "shutdown"];

/// True for lines such as `ping -t google.com` or `shutdown /s /t 0`: the
/// first word is a Windows program that shares its name with a command of
/// the shell, and a switch follows.
pub fn raw_windows_form(word: &str, rest: &str) -> bool {
    let name = word.to_lowercase();
    let name = name.strip_suffix(".exe").unwrap_or(&name);
    SHARED_NAMES.contains(&name)
        && rest
            .split_whitespace()
            .any(|w| w.len() >= 2 && (w.starts_with('-') || w.starts_with('/')))
}

/// True when the line is nothing but a Windows way to clear the window
/// (`cls`, `clear`, `Clear-Host`). The shell clears the window itself so
/// that its banner can be put back.
pub fn clears_screen(line: &str) -> bool {
    let word = line.trim().trim_start_matches('@').to_lowercase();
    matches!(word.as_str(), "cls" | "clear" | "clear-host")
}

/// Runs a line through `cmd.exe` or PowerShell in the given folder and
/// waits for it. The child shares the console. Returns the exit code.
pub fn run(line: &str, folder: &Path, via: Via) -> std::io::Result<i32> {
    // Inside the custom window the child runs under the window's
    // pseudo-console, so it is seen and answered in the tab.
    if crate::host::has_host() {
        #[cfg(windows)]
        {
            return match via {
                Via::Cmd => {
                    let shell = std::env::var("ComSpec").unwrap_or_else(|_| "cmd.exe".to_string());
                    let command_line =
                        format!("{} /d /s /c \"{line}\"", crate::host::quote_program(&shell));
                    crate::host::run_child(&command_line, folder)
                        .unwrap_or_else(|| Err(std::io::Error::other("the window is not ready")))
                }
                Via::PowerShell => {
                    let mut last = None;
                    for shell in ["powershell.exe", "pwsh.exe"] {
                        let command_line = format!(
                            "{shell} -NoLogo -NoProfile -EncodedCommand {}",
                            crate::host::powershell_encoded(line)
                        );
                        match crate::host::run_child(&command_line, folder) {
                            Some(Ok(code)) => return Ok(code),
                            Some(Err(e)) => last = Some(e),
                            None => break,
                        }
                    }
                    Err(last.unwrap_or_else(|| std::io::Error::other("PowerShell was not found")))
                }
            };
        }
        #[cfg(not(windows))]
        {
            let _ = (line, folder, via);
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        match via {
            Via::Cmd => {
                let shell = std::env::var("ComSpec").unwrap_or_else(|_| "cmd.exe".to_string());
                let mut command = Command::new(shell);
                // /s with one pair of outer quotes keeps the line exactly as typed.
                command.raw_arg(format!("/d /s /c \"{line}\""));
                command.current_dir(folder);
                Ok(exit_code(command.status()?))
            }
            Via::PowerShell => {
                let mut last = None;
                for shell in ["powershell.exe", "pwsh.exe"] {
                    let mut command = Command::new(shell);
                    command.args(["-NoLogo", "-NoProfile", "-Command", line]);
                    command.current_dir(folder);
                    match command.status() {
                        Ok(status) => return Ok(exit_code(status)),
                        Err(e) => last = Some(e),
                    }
                }
                Err(last.unwrap_or_else(|| std::io::Error::other("PowerShell was not found")))
            }
        }
    }
    #[cfg(not(windows))]
    {
        let mut command = match via {
            Via::Cmd => {
                let mut c = Command::new("sh");
                c.args(["-c", line]);
                c
            }
            Via::PowerShell => {
                let mut c = Command::new("pwsh");
                c.args(["-NoLogo", "-NoProfile", "-Command", line]);
                c
            }
        };
        command.current_dir(folder);
        Ok(exit_code(command.status()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Known(&'static [&'static str]);

    impl Lookup for Known {
        fn exists(&self, program: &str) -> bool {
            self.0.contains(&program.to_lowercase().as_str())
        }
    }

    const PC: Known = Known(&[
        "git",
        "python",
        "ipconfig",
        "notepad",
        "docker-compose",
        "curl",
    ]);

    #[test]
    fn first_word_handles_quotes() {
        assert_eq!(first_word("git status"), ("git", "status"));
        assert_eq!(
            first_word("\"C:\\Program Files\\x.exe\" /a"),
            ("C:\\Program Files\\x.exe", "/a")
        );
        assert_eq!(first_word("  dir  "), ("dir", ""));
        assert_eq!(first_word(""), ("", ""));
    }

    #[test]
    fn cmd_builtins_and_programs_go_to_cmd() {
        for line in [
            "dir",
            "dir /w",
            "dir/w",
            "echo hello",
            "echo.",
            "type notes.txt",
            "copy a.txt b.txt",
            "del notes.txt",
            "ver",
            "mkdir demo",
            "git status",
            "python --version",
            "ipconfig /all",
            "IPCONFIG",
            "docker-compose up",
            "curl https://example.com",
            "@echo off",
            "(echo a & echo b)",
            "set",
            "set /a 1+1",
            "cd demo & dir",
        ] {
            assert_eq!(classify(line, &PC), Route::Cmd, "{line}");
        }
    }

    #[test]
    fn powershell_commands_go_to_powershell() {
        for line in [
            "Get-ChildItem",
            "get-process | sort cpu",
            "Get-Date -Format yyyy",
            "Test-Connection example.com",
            "ls",
            "pwd",
            "cat notes.txt",
            "$PSVersionTable",
            "[math]::Sqrt(16)",
            "Stop-Process -Name notepad",
        ] {
            assert_eq!(classify(line, &PC), Route::PowerShell, "{line}");
        }
    }

    #[test]
    fn a_real_program_wins_over_a_powershell_alias() {
        let pc = Known(&["ls", "cat"]);
        assert_eq!(classify("ls -la", &pc), Route::Cmd);
        assert_eq!(classify("cat x", &pc), Route::Cmd);
    }

    #[test]
    fn unknown_words_are_not_run() {
        for line in [
            "flibber",
            "what time is it",
            "made-up thing",
            "half-life",
            "\"no such.exe\"",
        ] {
            assert_eq!(classify(line, &PC), Route::NotFound, "{line}");
        }
    }

    #[test]
    fn folder_changes_are_done_by_the_shell() {
        let cases = [
            ("cd", Internal::ShowFolder),
            ("cd Documents", Internal::ChangeFolder("Documents".into())),
            ("cd..", Internal::ChangeFolder("..".into())),
            ("cd\\", Internal::ChangeFolder("\\".into())),
            ("cd /d D:\\Work", Internal::ChangeFolder("D:\\Work".into())),
            ("CD \"My Files\"", Internal::ChangeFolder("My Files".into())),
            ("chdir ..", Internal::ChangeFolder("..".into())),
            ("d:", Internal::ChangeDrive('D')),
            ("C:", Internal::ChangeDrive('C')),
            ("pushd D:\\Work", Internal::PushFolder("D:\\Work".into())),
            ("popd", Internal::PopFolder),
            (
                "set NAME=value one",
                Internal::SetVariable("NAME".into(), "value one".into()),
            ),
            (
                "set EMPTY=",
                Internal::SetVariable("EMPTY".into(), String::new()),
            ),
        ];
        for (line, expected) in cases {
            assert_eq!(classify(line, &PC), Route::Internal(expected), "{line}");
        }
    }

    #[test]
    fn variables_are_expanded_like_cmd() {
        let get = |name: &str| match name.to_uppercase().as_str() {
            "USERPROFILE" => Some("C:\\Users\\Ali".to_string()),
            "EMPTY" => Some(String::new()),
            _ => None,
        };
        assert_eq!(
            expand_variables("%USERPROFILE%\\Desktop", &get),
            "C:\\Users\\Ali\\Desktop"
        );
        assert_eq!(expand_variables("%userprofile%", &get), "C:\\Users\\Ali");
        assert_eq!(expand_variables("100%", &get), "100%");
        assert_eq!(expand_variables("%NOPE%\\x", &get), "%NOPE%\\x");
        assert_eq!(expand_variables("a%%b", &get), "a%%b");
        assert_eq!(expand_variables("x%EMPTY%y", &get), "xy");
        assert_eq!(expand_variables("plain", &get), "plain");
    }

    #[test]
    fn paths_are_tidied_without_touching_the_disk() {
        assert_eq!(
            tidy_path(Path::new("/a/b/../c/./d")),
            PathBuf::from("/a/c/d")
        );
        assert_eq!(tidy_path(Path::new("/..")), PathBuf::from("/"));
        assert_eq!(tidy_path(Path::new("a/..")), PathBuf::from("."));
        assert_eq!(tidy_path(Path::new("../x")), PathBuf::from("../x"));
        assert_eq!(tidy_path(Path::new("./x")), PathBuf::from("x"));
    }

    #[test]
    fn cmdlet_detection_needs_a_real_verb() {
        assert!(looks_like_cmdlet("Get-Process"));
        assert!(looks_like_cmdlet("convertto-json"));
        assert!(!looks_like_cmdlet("half-life"));
        assert!(!looks_like_cmdlet("get-"));
        assert!(!looks_like_cmdlet("get"));
        assert!(!looks_like_cmdlet("get-a.b"));
    }

    #[cfg(unix)]
    #[test]
    fn system_lookup_finds_real_programs() {
        let lookup = SystemLookup {
            folder: std::env::temp_dir(),
        };
        assert!(lookup.exists("sh"));
        assert!(lookup.exists("/bin/sh"));
        assert!(!lookup.exists("definitely-not-a-program-xyz"));
        assert!(!lookup.exists(""));
    }

    #[cfg(unix)]
    #[test]
    fn run_returns_the_exit_code_and_uses_the_folder() {
        let dir = std::env::temp_dir().join(format!("runner-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(run("exit 0", &dir, Via::Cmd).unwrap(), 0);
        assert_eq!(run("exit 7", &dir, Via::Cmd).unwrap(), 7);
        assert_eq!(run("pwd > here.txt", &dir, Via::Cmd).unwrap(), 0);
        let here = std::fs::read_to_string(dir.join("here.txt")).unwrap();
        assert_eq!(
            std::fs::canonicalize(here.trim()).unwrap(),
            std::fs::canonicalize(&dir).unwrap()
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
