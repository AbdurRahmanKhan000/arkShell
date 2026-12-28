//! The bridge between a running session and the custom window, for the
//! programs a command starts.
//!
//! In the console, a child program simply shares the console. In the
//! custom window there is no console to share: the child runs under a
//! pseudo-console (ConPTY) owned by the window, so its output, colours
//! and questions appear inside the tab and typed keys reach it. The
//! window installs a host on the session's thread; `runner` and `tools`
//! ask here first and fall back to the console when no host is present.

use std::cell::RefCell;
use std::path::Path;

/// Runs child programs inside one tab of the custom window.
pub trait ChildHost {
    /// Runs one command line in `folder`, showing it in the tab and
    /// forwarding typed keys to it, and waits for it to end. Returns
    /// the code it ended with.
    fn run(&mut self, command_line: &str, folder: &Path) -> std::io::Result<i32>;
}

thread_local! {
    static HOST: RefCell<Option<Box<dyn ChildHost>>> = const { RefCell::new(None) };
}

/// Installs the host for this thread (one tab of the window).
pub fn set_host(host: Box<dyn ChildHost>) {
    HOST.with(|slot| *slot.borrow_mut() = Some(host));
}

/// True when this thread runs inside the custom window.
pub fn has_host() -> bool {
    HOST.with(|slot| slot.borrow().is_some())
}

/// Runs a command line through the window when there is one. `None`
/// means there is no window on this thread and the caller should use
/// the console as before.
pub fn run_child(command_line: &str, folder: &Path) -> Option<std::io::Result<i32>> {
    HOST.with(|slot| {
        let mut slot = slot.borrow_mut();
        slot.as_mut().map(|host| host.run(command_line, folder))
    })
}

/// Quotes a program name for a Windows command line when it needs it.
pub fn quote_program(program: &str) -> String {
    if program.contains([' ', '\t']) && !program.starts_with('"') {
        format!("\"{program}\"")
    } else {
        program.to_string()
    }
}

/// The command line for one tool: program plus the tail exactly as typed.
pub fn tool_line(program: &str, tail: &str) -> String {
    if tail.is_empty() {
        quote_program(program)
    } else {
        format!("{} {tail}", quote_program(program))
    }
}

/// Encodes a PowerShell line the way `-EncodedCommand` expects it
/// (base64 of UTF-16LE), so quotes in the typed line survive exactly.
pub fn powershell_encoded(line: &str) -> String {
    let mut bytes = Vec::with_capacity(line.len() * 2);
    for unit in line.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    base64(&bytes)
}

fn base64(data: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        out.push(TABLE[(b[0] >> 2) as usize] as char);
        out.push(TABLE[(((b[0] & 3) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(((b[1] & 15) << 2) | (b[2] >> 6)) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(b[2] & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_lines_are_built_safely() {
        assert_eq!(tool_line("ping", "-n 4 x"), "ping -n 4 x");
        assert_eq!(
            tool_line("C:\\Program Files\\tool.exe", "/q"),
            "\"C:\\Program Files\\tool.exe\" /q"
        );
        assert_eq!(tool_line("ver", ""), "ver");
    }

    #[test]
    fn powershell_lines_encode_exactly() {
        // "Get-Date" in UTF-16LE base64, as PowerShell itself prints it.
        assert_eq!(powershell_encoded("Get-Date"), "RwBlAHQALQBEAGEAdABlAA==");
        assert_eq!(powershell_encoded(""), "");
    }

    #[test]
    fn no_host_means_console() {
        assert!(!has_host());
        assert!(run_child("ver", Path::new(".")).is_none());
    }
}
