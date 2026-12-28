//! Stand-ins used when the program is built for a system other than Windows.

use super::{
    civil_from_unix, AppWindow, Battery, ConsoleFacts, DriveInfo, LocalTime, Memory, PlatformError,
    PlatformResult, ProcessInfo, RecycleInfo,
};
use crate::editor::Key;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Prepares the console. Returns true when colours can be used.
pub fn setup_console(_title: &str) -> bool {
    true
}

/// Without Windows there is no console to look after.
pub use crate::console::NoConsole as SystemConsole;

/// Turns the output of a tool into text.
pub fn decode_tool_output(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// No console to attach to without Windows.
pub fn attach_console() -> bool {
    true
}

/// Standard input and output exist on this system.
pub fn std_handles_present() -> bool {
    true
}

/// Shows a plain message; without a window it goes to the error output.
pub fn show_message(_title: &str, text: &str) {
    eprintln!("{text}");
}

/// Whether Windows is set to light colours. Unknown without Windows.
pub fn windows_light_theme() -> Option<bool> {
    None
}

pub fn clear_screen() -> &'static str {
    "\x1b[2J\x1b[3J\x1b[H"
}

/// The time shown for files. Without Windows this is UTC.
pub fn local_time(time: SystemTime) -> LocalTime {
    let seconds = match time.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_secs() as i64,
        Err(e) => -(e.duration().as_secs() as i64),
    };
    civil_from_unix(seconds)
}

pub fn is_elevated() -> bool {
    false
}

pub fn current_pid() -> u32 {
    std::process::id()
}

pub fn recycle(_path: &Path) -> PlatformResult<()> {
    Err(PlatformError::Unsupported)
}

pub fn recycle_bin_info() -> PlatformResult<RecycleInfo> {
    Err(PlatformError::Unsupported)
}

pub fn empty_recycle_bin() -> PlatformResult<()> {
    Err(PlatformError::Unsupported)
}

pub fn open_item(_target: &str, _folder: &Path) -> PlatformResult<()> {
    Err(PlatformError::Unsupported)
}

pub fn launch(
    _program: &str,
    _arguments: &str,
    _folder: &Path,
    _elevated: bool,
) -> PlatformResult<()> {
    Err(PlatformError::Unsupported)
}

pub fn processes() -> PlatformResult<Vec<ProcessInfo>> {
    Err(PlatformError::Unsupported)
}

pub fn app_windows() -> PlatformResult<Vec<AppWindow>> {
    Err(PlatformError::Unsupported)
}

pub fn terminate(_pid: u32) -> PlatformResult<()> {
    Err(PlatformError::Unsupported)
}

pub fn processor_count() -> u32 {
    std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(1)
}

pub fn tcp_listeners() -> PlatformResult<Vec<(u16, u32)>> {
    Err(PlatformError::Unsupported)
}

pub fn drives() -> PlatformResult<Vec<DriveInfo>> {
    Err(PlatformError::Unsupported)
}

pub fn eject(_letter: char) -> PlatformResult<()> {
    Err(PlatformError::Unsupported)
}

pub fn console_facts() -> ConsoleFacts {
    ConsoleFacts {
        width: std::env::var("COLUMNS").ok().and_then(|c| c.parse().ok()),
        blocks: true,
    }
}

pub fn memory() -> PlatformResult<Memory> {
    Err(PlatformError::Unsupported)
}

pub fn uptime_seconds() -> PlatformResult<u64> {
    Err(PlatformError::Unsupported)
}

/// Idle time and total time of all processors, in the same unit.
pub fn cpu_times() -> PlatformResult<(u64, u64)> {
    Err(PlatformError::Unsupported)
}

pub fn battery() -> PlatformResult<Battery> {
    Err(PlatformError::Unsupported)
}

pub fn can_sleep() -> bool {
    false
}

pub fn can_hibernate() -> bool {
    false
}

pub fn suspend(_hibernate: bool) -> PlatformResult<()> {
    Err(PlatformError::Unsupported)
}

/// Without Windows there is no key-by-key console reader, so the shell
/// keeps reading whole lines.
pub struct KeyReader;

impl KeyReader {
    pub fn new() -> Option<KeyReader> {
        None
    }

    pub fn read_key(&mut self) -> Option<Key> {
        None
    }
}
