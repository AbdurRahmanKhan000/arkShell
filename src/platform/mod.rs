//! Everything that talks to Windows directly.
//!
//! The Windows code is in `windows.rs`. On other systems `other.rs` answers
//! "Windows only", which keeps the rest of the program buildable and
//! testable everywhere.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::*;

#[cfg(not(windows))]
mod other;
#[cfg(not(windows))]
pub use self::other::*;

/// Why a Windows action did not work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlatformError {
    /// The feature exists on Windows only.
    Unsupported,
    /// Windows refused because administrator permission is needed.
    AccessDenied,
    /// The file, program, drive or process does not exist.
    NotFound,
    /// The user closed or declined a Windows permission window.
    Cancelled,
    /// Anything else, already written for the user.
    Other(String),
}

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlatformError::Unsupported => write!(f, "This command works on Windows only."),
            PlatformError::AccessDenied => {
                write!(f, "Windows refused: administrator permission is needed.")
            }
            PlatformError::NotFound => write!(f, "Windows could not find it."),
            PlatformError::Cancelled => write!(
                f,
                "Permission was not given in the Windows window. Nothing was changed."
            ),
            PlatformError::Other(text) => write!(f, "{text}"),
        }
    }
}

pub type PlatformResult<T> = Result<T, PlatformError>;

/// A running program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    /// Memory in use, in bytes. Zero when Windows does not allow reading it.
    pub memory: u64,
    /// Processor time used so far, in units of 100 nanoseconds.
    pub cpu_time: u64,
}

/// An open window of an app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppWindow {
    pub pid: u32,
    pub title: String,
    /// True when the window has stopped answering.
    pub hung: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriveKind {
    Fixed,
    Removable,
    Network,
    Optical,
    RamDisk,
    Unknown,
}

impl DriveKind {
    pub fn label(self) -> &'static str {
        match self {
            DriveKind::Fixed => "Local disk",
            DriveKind::Removable => "Removable",
            DriveKind::Network => "Network",
            DriveKind::Optical => "CD/DVD",
            DriveKind::RamDisk => "RAM disk",
            DriveKind::Unknown => "Unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveInfo {
    pub letter: char,
    pub kind: DriveKind,
    /// The drive's name, empty when it has none.
    pub label: String,
    pub file_system: String,
    pub total: u64,
    pub free: u64,
    /// False when the drive has no disk in it.
    pub ready: bool,
}

/// What the Recycle Bin holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecycleInfo {
    pub items: u64,
    pub bytes: u64,
}

/// A date and time in the PC's own time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalTime {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
}

impl fmt::Display for LocalTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02} {:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute
        )
    }
}

/// Memory of the PC, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Memory {
    /// The memory Windows can use.
    pub total: u64,
    /// The part that is free for programs right now.
    pub available: u64,
}

/// The state of the battery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Battery {
    pub present: bool,
    /// Charge from 0 to 100, when Windows knows it.
    pub percent: Option<u8>,
    /// True on mains power, false on battery, `None` when not known.
    pub plugged_in: Option<bool>,
    pub charging: bool,
    /// Estimated seconds left on battery, when Windows knows it.
    pub seconds_left: Option<u32>,
}

/// Turns the four numbers Windows reports about power into a `Battery`.
/// 255 and `u32::MAX` are how Windows says "not known".
pub fn battery_from_status(line: u8, flag: u8, percent: u8, seconds: u32) -> Battery {
    let present = flag == 255 || flag & 128 == 0;
    Battery {
        present,
        percent: (present && percent <= 100).then_some(percent),
        plugged_in: match line {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        },
        charging: present && flag != 255 && flag & 8 != 0,
        seconds_left: (present && seconds != u32::MAX).then_some(seconds),
    }
}

/// What the console window can show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConsoleFacts {
    /// Width of the window in characters, when it is known.
    pub width: Option<usize>,
    /// True when block characters are drawn correctly.
    pub blocks: bool,
}

static INTERRUPTED: AtomicBool = AtomicBool::new(false);

/// Called when Ctrl+C is pressed.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn note_interrupt() {
    INTERRUPTED.store(true, Ordering::SeqCst);
}

/// True when Ctrl+C was pressed since the last call.
pub fn take_interrupt() -> bool {
    INTERRUPTED.swap(false, Ordering::SeqCst)
}

/// Used after a console read ended early. Windows reports Ctrl+C on another
/// thread, so this waits a moment before looking at the flag.
pub fn interrupted_read() -> bool {
    if cfg!(windows) {
        std::thread::sleep(std::time::Duration::from_millis(60));
    }
    take_interrupt()
}

fn u32_at(bytes: &[u8], offset: usize) -> Option<u32> {
    let part = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([part[0], part[1], part[2], part[3]]))
}

/// Reads the table of listening TCP ports that Windows returns. Each row
/// is `row_size` bytes; the port and the process id are at fixed places.
/// Returns (port, process id) pairs.
pub fn parse_listener_table(
    bytes: &[u8],
    row_size: usize,
    port_offset: usize,
    pid_offset: usize,
) -> Vec<(u16, u32)> {
    let Some(count) = u32_at(bytes, 0) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for row in 0..count as usize {
        let start = 4 + row * row_size;
        let (Some(port), Some(pid)) = (
            u32_at(bytes, start + port_offset),
            u32_at(bytes, start + pid_offset),
        ) else {
            break;
        };
        // Windows stores the port in network byte order.
        let port = (((port & 0xFF) << 8) | ((port >> 8) & 0xFF)) as u16;
        out.push((port, pid));
    }
    out
}

/// Layout of an IPv4 listener row: (row size, port offset, pid offset).
pub const TCP4_ROW: (usize, usize, usize) = (24, 8, 20);
/// Layout of an IPv6 listener row.
pub const TCP6_ROW: (usize, usize, usize) = (56, 20, 52);

/// Converts seconds since 1970 (UTC) to a calendar date and time.
pub fn civil_from_unix(seconds: i64) -> LocalTime {
    let days = seconds.div_euclid(86_400);
    let rem = seconds.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
    LocalTime {
        year,
        month,
        day,
        hour: (rem / 3600) as u32,
        minute: ((rem % 3600) / 60) as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_dates_are_right() {
        assert_eq!(civil_from_unix(0).to_string(), "1970-01-01 00:00");
        assert_eq!(civil_from_unix(951_782_400).to_string(), "2000-02-29 00:00");
        assert_eq!(
            civil_from_unix(1_796_968_260).to_string(),
            "2026-12-11 05:51"
        );
        assert_eq!(civil_from_unix(-1).to_string(), "1969-12-31 23:59");
    }

    #[test]
    fn listener_tables_are_read_row_by_row() {
        // Two IPv4 rows: port 3000 -> pid 4000, port 80 -> pid 4.
        let mut table = 2u32.to_le_bytes().to_vec();
        for (port, pid) in [(3000u16, 4000u32), (80, 4)] {
            let mut row = [0u8; 24];
            row[8..10].copy_from_slice(&port.to_be_bytes());
            row[20..24].copy_from_slice(&pid.to_le_bytes());
            table.extend_from_slice(&row);
        }
        let (size, port, pid) = TCP4_ROW;
        assert_eq!(
            parse_listener_table(&table, size, port, pid),
            vec![(3000, 4000), (80, 4)]
        );
        // One IPv6 row: port 8080 -> pid 1234.
        let mut table = 1u32.to_le_bytes().to_vec();
        let mut row = [0u8; 56];
        row[20..22].copy_from_slice(&8080u16.to_be_bytes());
        row[52..56].copy_from_slice(&1234u32.to_le_bytes());
        table.extend_from_slice(&row);
        let (size, port, pid) = TCP6_ROW;
        assert_eq!(
            parse_listener_table(&table, size, port, pid),
            vec![(8080, 1234)]
        );
        // A table that is cut short gives what is complete, without failing.
        assert_eq!(parse_listener_table(&table[..30], size, port, pid), vec![]);
        assert_eq!(parse_listener_table(&[], size, port, pid), vec![]);
    }

    #[test]
    fn battery_numbers_are_read_as_windows_means_them() {
        // A desktop PC: flag 128 means there is no battery.
        let b = battery_from_status(1, 128, 255, u32::MAX);
        assert!(!b.present);
        assert_eq!((b.percent, b.seconds_left), (None, None));
        // A laptop on battery with a known time.
        let b = battery_from_status(0, 0, 76, 5400);
        assert!(b.present && !b.charging);
        assert_eq!(b.percent, Some(76));
        assert_eq!(b.plugged_in, Some(false));
        assert_eq!(b.seconds_left, Some(5400));
        // Charging: the time is not known.
        let b = battery_from_status(1, 8, 40, u32::MAX);
        assert!(b.charging);
        assert_eq!(b.plugged_in, Some(true));
        assert_eq!(b.seconds_left, None);
        // Everything unknown still counts as a battery that may exist.
        let b = battery_from_status(255, 255, 255, u32::MAX);
        assert!(b.present && !b.charging);
        assert_eq!((b.percent, b.plugged_in), (None, None));
    }

    #[test]
    fn interrupt_flag_is_read_once() {
        note_interrupt();
        assert!(take_interrupt());
        assert!(!take_interrupt());
    }

    #[test]
    fn errors_read_as_sentences() {
        for e in [
            PlatformError::Unsupported,
            PlatformError::AccessDenied,
            PlatformError::NotFound,
            PlatformError::Cancelled,
            PlatformError::Other("Something specific.".into()),
        ] {
            assert!(e.to_string().ends_with('.'));
        }
    }
}
