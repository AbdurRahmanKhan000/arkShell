//! The Windows tools the commands lean on (`ipconfig`, `netsh`, `sc`,
//! `reg`, `winget`, `shutdown` and others).
//!
//! Commands never start a tool themselves. They ask through the `Tools`
//! trait, so the tests can put prepared answers in place of the real tools
//! and can check exactly which lines would have been run.

use crate::runner::{self, Lookup, Via};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

/// What a tool printed and the code it ended with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolOutput {
    pub code: i32,
    pub text: String,
}

/// Why a tool did not run at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolError {
    /// Windows has no program with that name on this PC.
    Missing,
    /// The tools exist on Windows only.
    Unsupported,
    /// The user declined the Windows permission window.
    Cancelled,
    /// Anything else, already written for the user.
    Other(String),
}

impl std::fmt::Display for ToolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ToolError::Missing => write!(f, "A Windows tool this command needs was not found."),
            ToolError::Unsupported => write!(f, "This command works on Windows only."),
            ToolError::Cancelled => write!(
                f,
                "Permission was not given in the Windows window. Nothing was changed."
            ),
            ToolError::Other(text) => write!(f, "{text}"),
        }
    }
}

pub type ToolResult<T> = Result<T, ToolError>;

/// The way commands reach Windows tools.
pub trait Tools {
    /// Runs a tool quietly and returns what it printed. `tail` is the text
    /// after the program name, exactly as it would be typed.
    fn capture(&mut self, program: &str, tail: &str) -> ToolResult<ToolOutput>;
    /// Runs a tool in the console so its output and questions are seen
    /// live. Returns the code it ended with.
    fn stream(&mut self, program: &str, tail: &str, folder: &Path) -> ToolResult<i32>;
    /// Runs one command line in a separate administrator window. Windows
    /// asks for permission first; the call returns as soon as it starts.
    fn elevated(&mut self, command_line: &str, folder: &Path) -> ToolResult<()>;
    /// Waits, for example between two looks at a service.
    fn pause(&mut self, milliseconds: u64);
    /// True when a program with this name can be started from the folder.
    fn has(&mut self, program: &str, folder: &Path) -> bool;
    /// Runs one whole line through `cmd` or PowerShell in the console and
    /// returns the code it ended with.
    fn line(&mut self, via: Via, line: &str, folder: &Path) -> ToolResult<i32>;
    /// Passes a line the user typed for Windows on, unchanged.
    fn raw(&mut self, via: Via, line: &str, folder: &Path) -> std::io::Result<i32>;
}

/// The real tools of this PC.
#[derive(Default)]
pub struct SystemTools;

#[cfg(windows)]
fn command(program: &str, tail: &str) -> std::process::Command {
    use std::os::windows::process::CommandExt;
    let mut command = std::process::Command::new(program);
    if !tail.is_empty() {
        command.raw_arg(tail);
    }
    command
}

#[cfg(windows)]
fn start_error(error: std::io::Error) -> ToolError {
    if error.kind() == std::io::ErrorKind::NotFound {
        ToolError::Missing
    } else {
        ToolError::Other(format!("Windows could not start the tool: {error}."))
    }
}

impl Tools for SystemTools {
    #[cfg(windows)]
    fn capture(&mut self, program: &str, tail: &str) -> ToolResult<ToolOutput> {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: a quietly captured tool must not flash a
        // console window of its own, above all inside the custom window
        // where the program itself has no console.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let output = command(program, tail)
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(std::process::Stdio::null())
            .output()
            .map_err(start_error)?;
        let mut text = crate::platform::decode_tool_output(&output.stdout);
        let errors = crate::platform::decode_tool_output(&output.stderr);
        if !errors.trim().is_empty() {
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str(&errors);
        }
        Ok(ToolOutput {
            code: output.status.code().unwrap_or(1),
            text,
        })
    }

    #[cfg(not(windows))]
    fn capture(&mut self, _program: &str, _tail: &str) -> ToolResult<ToolOutput> {
        Err(ToolError::Unsupported)
    }

    #[cfg(windows)]
    fn stream(&mut self, program: &str, tail: &str, folder: &Path) -> ToolResult<i32> {
        // Inside the custom window the tool runs in the tab, where its
        // output and questions are seen live.
        if crate::host::has_host() {
            let line = crate::host::tool_line(program, tail);
            return match crate::host::run_child(&line, folder) {
                Some(Ok(code)) => Ok(code),
                Some(Err(e)) => Err(start_error(e)),
                None => Err(ToolError::Other("The window is not ready.".to_string())),
            };
        }
        let status = command(program, tail)
            .current_dir(folder)
            .status()
            .map_err(start_error)?;
        Ok(status.code().unwrap_or(1))
    }

    #[cfg(not(windows))]
    fn stream(&mut self, _program: &str, _tail: &str, _folder: &Path) -> ToolResult<i32> {
        Err(ToolError::Unsupported)
    }

    fn elevated(&mut self, command_line: &str, folder: &Path) -> ToolResult<()> {
        use crate::platform::PlatformError;
        crate::admin::run_in_admin_window(command_line, folder).map_err(|e| match e {
            PlatformError::Unsupported => ToolError::Unsupported,
            PlatformError::Cancelled => ToolError::Cancelled,
            other => ToolError::Other(other.to_string()),
        })
    }

    fn pause(&mut self, milliseconds: u64) {
        std::thread::sleep(std::time::Duration::from_millis(milliseconds));
    }

    fn has(&mut self, program: &str, folder: &Path) -> bool {
        runner::SystemLookup {
            folder: folder.to_path_buf(),
        }
        .exists(program)
    }

    #[cfg(windows)]
    fn line(&mut self, via: Via, line: &str, folder: &Path) -> ToolResult<i32> {
        runner::run(line, folder, via).map_err(start_error)
    }

    #[cfg(not(windows))]
    fn line(&mut self, _via: Via, _line: &str, _folder: &Path) -> ToolResult<i32> {
        Err(ToolError::Unsupported)
    }

    fn raw(&mut self, via: Via, line: &str, folder: &Path) -> std::io::Result<i32> {
        runner::run(line, folder, via)
    }
}

/// Prepared answers in place of the real tools, for tests. Every line a
/// command wanted to run is written to `log`.
#[derive(Default)]
pub struct FakeTools {
    /// `(start of the line, code, text)`. The first entry whose start
    /// matches the line answers; an entry is used again and again unless
    /// it was added with `once`.
    answers: Vec<(String, i32, String, bool)>,
    /// Programs that are not installed on this pretend PC.
    missing: Vec<String>,
    pub log: Rc<RefCell<Vec<String>>>,
}

impl FakeTools {
    pub fn new() -> Self {
        FakeTools::default()
    }

    /// Answers every line that begins with `start`.
    pub fn answer(mut self, start: &str, code: i32, text: &str) -> Self {
        self.answers
            .push((start.to_string(), code, text.to_string(), false));
        self
    }

    /// Answers the next line that begins with `start`, one time only.
    pub fn once(mut self, start: &str, code: i32, text: &str) -> Self {
        self.answers
            .push((start.to_string(), code, text.to_string(), true));
        self
    }

    /// Pretends that a program is not installed.
    pub fn without(mut self, program: &str) -> Self {
        self.missing.push(program.to_string());
        self
    }

    fn find(&mut self, kind: &str, program: &str, tail: &str) -> ToolResult<ToolOutput> {
        let line = format!("{program} {tail}").trim().to_string();
        self.log.borrow_mut().push(format!("{kind}: {line}"));
        if self.missing.iter().any(|m| m == program) {
            return Err(ToolError::Missing);
        }
        let position = self
            .answers
            .iter()
            .position(|(start, ..)| line.starts_with(start.as_str()));
        match position {
            Some(index) => {
                let (_, code, text, once) = self.answers[index].clone();
                if once {
                    self.answers.remove(index);
                }
                Ok(ToolOutput { code, text })
            }
            None => Ok(ToolOutput {
                code: 1,
                text: String::new(),
            }),
        }
    }
}

impl Tools for FakeTools {
    fn capture(&mut self, program: &str, tail: &str) -> ToolResult<ToolOutput> {
        self.find("capture", program, tail)
    }

    fn stream(&mut self, program: &str, tail: &str, _folder: &Path) -> ToolResult<i32> {
        self.find("stream", program, tail).map(|o| o.code)
    }

    fn elevated(&mut self, command_line: &str, _folder: &Path) -> ToolResult<()> {
        self.log.borrow_mut().push(format!("admin: {command_line}"));
        Ok(())
    }

    fn pause(&mut self, _milliseconds: u64) {}

    fn has(&mut self, program: &str, _folder: &Path) -> bool {
        !self.missing.iter().any(|m| m == program)
    }

    /// A whole line is logged as `cmd: ...` or `ps: ...`. It ends with
    /// code 0 unless a prepared answer for the line says otherwise.
    fn line(&mut self, via: Via, line: &str, _folder: &Path) -> ToolResult<i32> {
        let kind = match via {
            Via::Cmd => "cmd",
            Via::PowerShell => "ps",
        };
        self.log.borrow_mut().push(format!("{kind}: {line}"));
        let position = self
            .answers
            .iter()
            .position(|(start, ..)| line.starts_with(start.as_str()));
        Ok(position.map(|index| self.answers[index].1).unwrap_or(0))
    }

    /// A raw line is logged as `raw: ...` and never started.
    fn raw(&mut self, _via: Via, line: &str, _folder: &Path) -> std::io::Result<i32> {
        self.log.borrow_mut().push(format!("raw: {line}"));
        Ok(0)
    }
}

/// Cleans a line a tool printed: progress spinners that tools draw with
/// carriage returns are dropped, and so is the line ending.
pub fn clean_line(line: &str) -> &str {
    let line = line.trim_end_matches(['\r', '\n']);
    match line.rfind('\r') {
        Some(position) => &line[position + 1..],
        None => line,
    }
}

/// One key of the Registry as `reg query` prints it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RegKey {
    pub path: String,
    /// `(name, type, data)`, for example `("UBR", "REG_DWORD", "0x1a2b")`.
    pub values: Vec<(String, String, String)>,
}

impl RegKey {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|(n, _, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, _, data)| data.as_str())
    }

    /// The last part of the key path.
    pub fn leaf(&self) -> &str {
        self.path.rsplit('\\').next().unwrap_or(&self.path)
    }
}

/// Reads the output of `reg query`. Keys start at the left edge; values
/// are indented and have the form `name    TYPE    data`.
pub fn parse_reg(text: &str) -> Vec<RegKey> {
    let mut keys: Vec<RegKey> = Vec::new();
    for line in text.lines() {
        let line = clean_line(line);
        if line.starts_with("HKEY_") {
            keys.push(RegKey {
                path: line.trim().to_string(),
                values: Vec::new(),
            });
        } else if let Some(body) = line.strip_prefix("    ") {
            let Some(key) = keys.last_mut() else {
                continue;
            };
            let Some(kind_at) = body.find("    REG_") else {
                continue;
            };
            let name = body[..kind_at].to_string();
            let rest = &body[kind_at + 4..];
            let (kind, data) = match rest.find("    ") {
                Some(gap) => (&rest[..gap], &rest[gap + 4..]),
                None => (rest.trim_end(), ""),
            };
            key.values
                .push((name, kind.trim().to_string(), data.to_string()));
        }
    }
    keys
}

/// Reads a `REG_DWORD` such as `0x1a2b`.
pub fn reg_number(data: &str) -> Option<u64> {
    let data = data.trim();
    match data.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(hex, 16).ok(),
        None => data.parse().ok(),
    }
}

/// True when text can be placed between double quotes on a command line
/// without changing its meaning.
pub fn safe_in_quotes(text: &str) -> bool {
    !text.is_empty() && !text.contains(['"', '\r', '\n', '\0']) && !text.ends_with('\\')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepared_answers_are_given_and_every_line_is_logged() {
        let mut tools = FakeTools::new()
            .once("sc query Spooler", 0, "first")
            .answer("sc query", 0, "later")
            .without("winget");
        let log = tools.log.clone();
        assert_eq!(tools.capture("sc", "query Spooler").unwrap().text, "first");
        assert_eq!(tools.capture("sc", "query Spooler").unwrap().text, "later");
        assert_eq!(
            tools.capture("winget", "--version"),
            Err(ToolError::Missing)
        );
        assert_eq!(tools.capture("ipconfig", "").unwrap().code, 1);
        assert_eq!(tools.stream("ping", "-n 4 x", Path::new(".")), Ok(1));
        tools.elevated("netcfg -d", Path::new(".")).unwrap();
        assert_eq!(
            *log.borrow(),
            [
                "capture: sc query Spooler",
                "capture: sc query Spooler",
                "capture: winget --version",
                "capture: ipconfig",
                "stream: ping -n 4 x",
                "admin: netcfg -d"
            ]
        );
    }

    #[test]
    fn registry_output_is_read_into_keys_and_values() {
        let text = "\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\r\n    ProductName    REG_SZ    Windows 10 Pro\r\n    UBR    REG_DWORD    0xe7c\r\n    Empty    REG_SZ    \r\n    (Default)    REG_SZ\r\n\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Other Key\r\n    My Value    REG_BINARY    0300000000\r\n";
        let keys = parse_reg(text);
        assert_eq!(keys.len(), 2);
        assert_eq!(keys[0].leaf(), "CurrentVersion");
        assert_eq!(keys[0].get("productname"), Some("Windows 10 Pro"));
        assert_eq!(keys[0].get("UBR").and_then(reg_number), Some(3708));
        assert_eq!(keys[0].get("Empty"), Some(""));
        assert_eq!(keys[0].get("(Default)"), Some(""));
        assert_eq!(keys[1].leaf(), "Other Key");
        assert_eq!(
            keys[1].values[0],
            (
                "My Value".to_string(),
                "REG_BINARY".to_string(),
                "0300000000".to_string()
            )
        );
        assert!(parse_reg("ERROR: The system was unable to find the key.").is_empty());
    }

    #[test]
    fn spinners_and_unsafe_quotes_are_handled() {
        assert_eq!(clean_line("  - \r  \\ \rName   Id\r\n"), "Name   Id");
        assert_eq!(clean_line("plain"), "plain");
        assert!(safe_in_quotes("Cafe 2G"));
        assert!(!safe_in_quotes("a\"b"));
        assert!(!safe_in_quotes(""));
        assert!(!safe_in_quotes("C:\\dir\\"));
        assert_eq!(reg_number("12"), Some(12));
        assert_eq!(reg_number("0xzz"), None);
    }
}
