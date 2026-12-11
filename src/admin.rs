//! Administrator permission, asked for one command at a time.
//!
//! The shell itself always runs with normal rights. When a single command
//! needs more, Windows shows its own permission window for that command only.

use crate::platform::{self, PlatformResult};
use std::path::Path;

/// True when the shell itself was started as administrator.
pub fn is_elevated() -> bool {
    platform::is_elevated()
}

/// Starts one program with administrator permission.
pub fn run_program(program: &str, arguments: &str, folder: &Path) -> PlatformResult<()> {
    platform::launch(program, arguments, folder, true)
}

/// Runs one Windows command line in a separate administrator window that
/// stays open, so its result can be read.
pub fn run_in_admin_window(command_line: &str, folder: &Path) -> PlatformResult<()> {
    platform::launch(
        "cmd.exe",
        &admin_window_arguments(command_line),
        folder,
        true,
    )
}

/// The words handed to `cmd.exe` for an administrator window.
pub fn admin_window_arguments(command_line: &str) -> String {
    format!("/d /s /k \"{command_line}\"")
}

/// Splits `notepad "my notes.txt"` into the program and the rest.
pub fn split_program(text: &str) -> (String, String) {
    let text = text.trim();
    if let Some(rest) = text.strip_prefix('"') {
        if let Some(end) = rest.find('"') {
            return (rest[..end].to_string(), rest[end + 1..].trim().to_string());
        }
        return (rest.to_string(), String::new());
    }
    match text.split_once(char::is_whitespace) {
        Some((program, rest)) => (program.to_string(), rest.trim().to_string()),
        None => (text.to_string(), String::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn program_and_arguments_are_separated() {
        assert_eq!(split_program("notepad"), ("notepad".into(), String::new()));
        assert_eq!(
            split_program("notepad  my notes.txt"),
            ("notepad".into(), "my notes.txt".into())
        );
        assert_eq!(
            split_program("\"C:\\Program Files\\App\\app.exe\" --safe \"a b\""),
            (
                "C:\\Program Files\\App\\app.exe".into(),
                "--safe \"a b\"".into()
            )
        );
        assert_eq!(
            split_program("\"open quote"),
            ("open quote".into(), String::new())
        );
        assert_eq!(split_program("  "), (String::new(), String::new()));
    }

    #[test]
    fn admin_window_keeps_the_command_in_one_piece() {
        assert_eq!(
            admin_window_arguments("chkdsk C:"),
            "/d /s /k \"chkdsk C:\""
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn elevation_is_windows_only() {
        assert!(!is_elevated());
        assert_eq!(
            run_program("notepad", "", Path::new(".")),
            Err(platform::PlatformError::Unsupported)
        );
    }
}
