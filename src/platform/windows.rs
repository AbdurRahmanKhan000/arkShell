//! The Windows side: every direct call into Windows is in this file.

use super::{
    battery_from_status, civil_from_unix, note_interrupt, parse_listener_table, AppWindow, Battery,
    ConsoleFacts, DriveInfo, DriveKind, LocalTime, Memory, PlatformError, PlatformResult,
    ProcessInfo, RecycleInfo, TCP4_ROW, TCP6_ROW,
};
use crate::console::{ConsoleControl, ConsoleState, FontInfo, Host};
use crate::editor::Key;
use std::collections::VecDeque;
use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{null, null_mut};
use std::time::{SystemTime, UNIX_EPOCH};

use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, FILETIME, HANDLE, HWND, INVALID_HANDLE_VALUE, LPARAM, SYSTEMTIME,
};
use windows_sys::Win32::Globalization::{GetOEMCP, MultiByteToWideChar};
use windows_sys::Win32::NetworkManagement::IpHelper::GetExtendedTcpTable;
use windows_sys::Win32::Security::{
    GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
};
use windows_sys::Win32::System::Console::{
    AllocConsole, AttachConsole, GetConsoleCP, GetConsoleMode, GetConsoleOutputCP,
    GetConsoleScreenBufferInfo, GetConsoleWindow, GetCurrentConsoleFontEx, GetStdHandle,
    ReadConsoleInputW, SetConsoleCP, SetConsoleCtrlHandler, SetConsoleMode, SetConsoleOutputCP,
    SetConsoleTitleW, SetCurrentConsoleFontEx, SetStdHandle, CONSOLE_FONT_INFOEX,
    CONSOLE_SCREEN_BUFFER_INFO, INPUT_RECORD, STD_ERROR_HANDLE, STD_INPUT_HANDLE,
    STD_OUTPUT_HANDLE,
};
use windows_sys::Win32::System::Diagnostics::Debug::SetErrorMode;
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetProcessTimes, GetSystemTimes, OpenProcess, OpenProcessToken,
    TerminateProcess,
};
use windows_sys::Win32::System::Time::SystemTimeToTzSpecificLocalTime;
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::UI::Shell::{
    SHEmptyRecycleBinW, SHFileOperationW, SHQueryRecycleBinW, ShellExecuteExW, SHELLEXECUTEINFOW,
    SHFILEOPSTRUCTW, SHQUERYRBINFO,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindow, GetWindowLongW, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, IsHungAppWindow, IsWindowVisible, IsZoomed, MessageBoxW, ShowWindow,
    MB_ICONINFORMATION, MB_OK,
};

// Values from the Windows headers, named here so the code below reads clearly.
const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;
const ENABLE_PROCESSED_INPUT: u32 = 0x0001;
const ENABLE_LINE_INPUT: u32 = 0x0002;
const ENABLE_ECHO_INPUT: u32 = 0x0004;
const ENABLE_QUICK_EDIT_MODE: u32 = 0x0040;
const ENABLE_EXTENDED_FLAGS: u32 = 0x0080;
const KEY_EVENT: u16 = 0x0001;
const LEFT_CTRL_PRESSED: u32 = 0x0008;
const RIGHT_CTRL_PRESSED: u32 = 0x0004;
const SW_MAXIMIZE: i32 = 3;
const SW_RESTORE: i32 = 9;
const CTRL_C_EVENT: u32 = 0;
const CTRL_BREAK_EVENT: u32 = 1;
const SEM_FAILCRITICALERRORS: u32 = 0x0001;
const PROCESS_TERMINATE: u32 = 0x0001;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
const ERROR_FILE_NOT_FOUND: u32 = 2;
const ERROR_PATH_NOT_FOUND: u32 = 3;
const ERROR_ACCESS_DENIED: u32 = 5;
const ERROR_INVALID_PARAMETER: u32 = 87;
const ERROR_INSUFFICIENT_BUFFER: u32 = 122;
const ERROR_CANCELLED: u32 = 1223;
const ERROR_NO_ASSOCIATION: u32 = 1155;
const FO_DELETE: u32 = 0x0003;
const FOF_SILENT: u16 = 0x0004;
const FOF_NOCONFIRMATION: u16 = 0x0010;
const FOF_ALLOWUNDO: u16 = 0x0040;
const FOF_NOERRORUI: u16 = 0x0400;
const FOF_WANTNUKEWARNING: u16 = 0x4000;
const SHERB_NOCONFIRMATION: u32 = 0x1;
const SHERB_NOPROGRESSUI: u32 = 0x2;
const SHERB_NOSOUND: u32 = 0x4;
const SEE_MASK_NOASYNC: u32 = 0x0000_0100;
const SEE_MASK_FLAG_NO_UI: u32 = 0x0000_0400;
const SW_SHOWNORMAL: i32 = 1;
const GW_OWNER: u32 = 4;
const GWL_EXSTYLE: i32 = -20;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const AF_INET: u32 = 2;
const AF_INET6: u32 = 23;
const TCP_TABLE_OWNER_PID_LISTENER: i32 = 3;
const DRIVE_REMOVABLE: u32 = 2;
const DRIVE_FIXED: u32 = 3;
const DRIVE_REMOTE: u32 = 4;
const DRIVE_CDROM: u32 = 5;
const DRIVE_RAMDISK: u32 = 6;
const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;
const FILE_SHARE_READ: u32 = 0x1;
const FILE_SHARE_WRITE: u32 = 0x2;
const OPEN_EXISTING: u32 = 3;
const FSCTL_LOCK_VOLUME: u32 = 0x0009_0018;
const FSCTL_DISMOUNT_VOLUME: u32 = 0x0009_0020;
const IOCTL_STORAGE_MEDIA_REMOVAL: u32 = 0x002D_4804;
const IOCTL_STORAGE_EJECT_MEDIA: u32 = 0x002D_4808;

/// Text in the form Windows expects: UTF-16 with a closing zero.
fn wide(text: &str) -> Vec<u16> {
    std::ffi::OsStr::new(text)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn from_wide(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

fn last_error() -> PlatformError {
    // SAFETY: GetLastError only reads a value kept for this thread.
    error_from_code(unsafe { GetLastError() })
}

fn error_from_code(code: u32) -> PlatformError {
    match code {
        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND | ERROR_INVALID_PARAMETER => {
            PlatformError::NotFound
        }
        ERROR_ACCESS_DENIED => PlatformError::AccessDenied,
        ERROR_CANCELLED => PlatformError::Cancelled,
        ERROR_NO_ASSOCIATION => PlatformError::Other(
            "Windows has no program set up to open this kind of file.".to_string(),
        ),
        other => PlatformError::Other(format!("Windows reported error {other}.")),
    }
}

/// Closes a Windows handle when it goes out of use.
struct Handle(HANDLE);

impl Handle {
    fn valid(&self) -> bool {
        !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        if self.valid() {
            // SAFETY: the handle is valid and owned by this value.
            unsafe { CloseHandle(self.0) };
        }
    }
}

unsafe extern "system" fn on_console_event(event: u32) -> i32 {
    if event == CTRL_C_EVENT || event == CTRL_BREAK_EVENT {
        // The running child program receives the same key press and stops
        // by itself. The shell only notes it and stays open.
        note_interrupt();
        1
    } else {
        0
    }
}

/// Prepares the console: title, colours and Ctrl+C handling.
/// Returns true when colours can be used.
///
/// The code page, the font and the font size of the console are left
/// exactly as the user has them. The shell writes its own text through
/// the Unicode console calls of Windows (the standard library does this
/// when the output is a console), so it needs no UTF-8 code page. Setting
/// one here made Windows PowerShell switch a classic console to a raster
/// font as soon as a command started it.
pub fn setup_console(title: &str) -> bool {
    let title = wide(title);
    // SAFETY: plain console calls; `title` is zero-terminated and outlives
    // the call, and `mode` is a valid place for the result.
    unsafe {
        SetConsoleTitleW(title.as_ptr());
        SetConsoleCtrlHandler(Some(on_console_event), 1);
        // A drive without a disk must give an error, not a pop-up window.
        SetErrorMode(SEM_FAILCRITICALERRORS);
    }
    enable_colour_codes()
}

/// Switches on colour codes for the output. False when the output is not
/// a console or the console is too old for them.
fn enable_colour_codes() -> bool {
    // SAFETY: `mode` is a valid place for the result.
    unsafe {
        let output = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode = 0u32;
        if GetConsoleMode(output, &mut mode) == 0 {
            return false;
        }
        mode & ENABLE_VIRTUAL_TERMINAL_PROCESSING != 0
            || SetConsoleMode(output, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) != 0
    }
}

/// The program is a window program, so Windows gives it no console of
/// its own. For `--console`, `--version` and friends it joins the
/// console it was started from, or makes one when there is none (a
/// double-clicked shortcut). Standard handles that were missing are
/// pointed at the console before anything is printed.
pub fn attach_console() -> bool {
    const ATTACH_PARENT_PROCESS: u32 = 0xffff_ffff;
    // SAFETY: plain console calls. Handles opened here are given to
    // Windows as the standard handles and stay open for the process.
    unsafe {
        let which = [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE];
        let saved: Vec<HANDLE> = which.iter().map(|&w| GetStdHandle(w)).collect();
        let present = |handle: HANDLE| !handle.is_null() && handle != INVALID_HANDLE_VALUE;
        // Started from a console, a pipe or a file: the handles given
        // to the program are the right ones. Joining or making a
        // console here would steal output from scripts.
        if saved.iter().all(|&h| present(h)) {
            return true;
        }
        if GetConsoleWindow().is_null() && AttachConsole(ATTACH_PARENT_PROCESS) == 0 {
            AllocConsole();
        }
        // Making a console can replace the standard handles; put back
        // any the program was given, and fill the missing ones from
        // the console.
        for (index, &handle) in saved.iter().enumerate() {
            if present(handle) {
                SetStdHandle(which[index], handle);
            }
        }
        for (which, name, access) in [
            (STD_INPUT_HANDLE, "CONIN$", GENERIC_READ),
            (STD_OUTPUT_HANDLE, "CONOUT$", GENERIC_WRITE),
            (STD_ERROR_HANDLE, "CONOUT$", GENERIC_WRITE),
        ] {
            let current = GetStdHandle(which);
            if !present(current) {
                let wide_name = wide(name);
                let handle = CreateFileW(
                    wide_name.as_ptr(),
                    access,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    null(),
                    OPEN_EXISTING,
                    0,
                    null_mut(),
                );
                if present(handle) {
                    SetStdHandle(which, handle);
                }
            }
        }
        !GetConsoleWindow().is_null()
    }
}

/// True when standard input and output were given to the program (a
/// console, a pipe or a file). A double-clicked window program has
/// neither, which is how the start-up tells the two apart.
pub fn std_handles_present() -> bool {
    // SAFETY: reading the standard handles only.
    unsafe {
        [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE].iter().all(|&which| {
            let handle = GetStdHandle(which);
            !handle.is_null() && handle != INVALID_HANDLE_VALUE
        })
    }
}

/// Shows one plain message in a small window. Used when the custom
/// window cannot start and there is no console to print to.
pub fn show_message(title: &str, text: &str) {
    let title = wide(title);
    let text = wide(text);
    // SAFETY: both strings are zero-terminated and outlive the call.
    unsafe {
        MessageBoxW(
            null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

/// Whether Windows itself is set to light colours for apps, when the
/// setting can be read.
pub fn windows_light_theme() -> Option<bool> {
    let key = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    let name = wide("AppsUseLightTheme");
    let mut value: u32 = 0;
    let mut size: u32 = 4;
    // SAFETY: the strings are zero-terminated; `value` and `size` are
    // valid places for the result.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            &mut value as *mut u32 as *mut c_void,
            &mut size,
        )
    };
    if status == 0 {
        Some(value != 0)
    } else {
        None
    }
}

/// The console window of this PC, for the code that keeps its look.
#[derive(Default)]
pub struct SystemConsole;

impl ConsoleControl for SystemConsole {
    fn host(&self) -> Host {
        let mut mode = 0u32;
        // SAFETY: `mode` is a valid place for the result.
        let is_console = unsafe { GetConsoleMode(GetStdHandle(STD_OUTPUT_HANDLE), &mut mode) != 0 };
        crate::console::host_from(is_console, std::env::var_os("WT_SESSION").is_some())
    }

    fn state(&mut self) -> Option<ConsoleState> {
        // SAFETY: every structure is zeroed, has its size set where Windows
        // wants one, and is only read after a successful call.
        unsafe {
            let output = GetStdHandle(STD_OUTPUT_HANDLE);
            let mut mode = 0u32;
            if GetConsoleMode(output, &mut mode) == 0 {
                return None;
            }
            let mut info: CONSOLE_FONT_INFOEX = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<CONSOLE_FONT_INFOEX>() as u32;
            let font = (GetCurrentConsoleFontEx(output, 0, &mut info) != 0
                && info.FaceName[0] != 0
                && info.dwFontSize.Y > 0)
                .then(|| FontInfo {
                    face: from_wide(&info.FaceName),
                    width: info.dwFontSize.X,
                    height: info.dwFontSize.Y,
                    weight: info.FontWeight,
                    family: info.FontFamily,
                });
            Some(ConsoleState {
                font,
                output_code_page: GetConsoleOutputCP(),
                input_code_page: GetConsoleCP(),
                colours: mode & ENABLE_VIRTUAL_TERMINAL_PROCESSING != 0,
            })
        }
    }

    fn set_font(&mut self, font: &FontInfo) {
        // SAFETY: the structure is zeroed, has its size set, and the name
        // is copied with room left for the closing zero.
        unsafe {
            let mut info: CONSOLE_FONT_INFOEX = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<CONSOLE_FONT_INFOEX>() as u32;
            info.dwFontSize.X = font.width;
            info.dwFontSize.Y = font.height;
            info.FontWeight = font.weight;
            info.FontFamily = font.family;
            for (place, unit) in info
                .FaceName
                .iter_mut()
                .zip(font.face.encode_utf16().take(31))
            {
                *place = unit;
            }
            SetCurrentConsoleFontEx(GetStdHandle(STD_OUTPUT_HANDLE), 0, &info);
        }
    }

    fn set_code_pages(&mut self, output: u32, input: u32) {
        // SAFETY: plain console calls with numbers.
        unsafe {
            SetConsoleOutputCP(output);
            SetConsoleCP(input);
        }
    }

    fn enable_colours(&mut self) {
        enable_colour_codes();
    }

    fn refit_window(&mut self) {
        // A maximised classic console keeps its old number of rows when
        // the characters change size. Restoring and maximising it again
        // makes Windows lay the rows out for the whole window.
        // SAFETY: the window handle comes from Windows and is checked.
        unsafe {
            let window = GetConsoleWindow();
            if !window.is_null() && IsZoomed(window) != 0 {
                ShowWindow(window, SW_RESTORE);
                ShowWindow(window, SW_MAXIMIZE);
            }
        }
    }
}

/// Reads single keys from the console for the line editor.
///
/// While it exists, the console input is in key-by-key mode: no echo, no
/// line editing by Windows, and Ctrl+C arrives as a key instead of
/// stopping the program, so the editor can throw the line away. The
/// font, the code pages and the output mode are not touched. The old
/// input mode is put back when the reader goes out of use, before any
/// command runs, so child programs and the yes/no questions see the
/// console exactly as they did before.
pub struct KeyReader {
    handle: HANDLE,
    old_mode: u32,
    pending: VecDeque<Key>,
    high_surrogate: Option<u16>,
}

impl KeyReader {
    /// `None` when the input is not a console.
    pub fn new() -> Option<KeyReader> {
        // SAFETY: `mode` is a valid place for the result, and the handle
        // comes from Windows.
        unsafe {
            let handle = GetStdHandle(STD_INPUT_HANDLE);
            if handle.is_null() || handle == INVALID_HANDLE_VALUE {
                return None;
            }
            let mut mode = 0u32;
            if GetConsoleMode(handle, &mut mode) == 0 {
                return None;
            }
            let editor_mode = (mode
                & !(ENABLE_PROCESSED_INPUT
                    | ENABLE_LINE_INPUT
                    | ENABLE_ECHO_INPUT
                    | ENABLE_QUICK_EDIT_MODE))
                | ENABLE_EXTENDED_FLAGS;
            if SetConsoleMode(handle, editor_mode) == 0 {
                return None;
            }
            Some(KeyReader {
                handle,
                old_mode: mode,
                pending: VecDeque::new(),
                high_surrogate: None,
            })
        }
    }

    /// The next key press, or `None` when the input has ended.
    pub fn read_key(&mut self) -> Option<Key> {
        if let Some(key) = self.pending.pop_front() {
            return Some(key);
        }
        loop {
            let mut record = INPUT_RECORD::default();
            let mut read = 0u32;
            // SAFETY: the record and the count are valid places for the
            // result, and one record is asked for.
            let ok = unsafe { ReadConsoleInputW(self.handle, &mut record, 1, &mut read) };
            if ok == 0 || read == 0 {
                return None;
            }
            if record.EventType != KEY_EVENT {
                continue;
            }
            // SAFETY: the event type says this is a key event.
            let event = unsafe { record.Event.KeyEvent };
            if event.bKeyDown == 0 {
                continue;
            }
            let Some(key) = self.translate(
                event.wVirtualKeyCode,
                // SAFETY: the character is part of the key event.
                unsafe { event.uChar.UnicodeChar },
                event.dwControlKeyState,
            ) else {
                continue;
            };
            for _ in 1..event.wRepeatCount.max(1) {
                self.pending.push_back(key);
            }
            return Some(key);
        }
    }

    fn translate(&mut self, code: u16, unit: u16, state: u32) -> Option<Key> {
        let ctrl = state & (LEFT_CTRL_PRESSED | RIGHT_CTRL_PRESSED) != 0;
        if ctrl {
            return Some(match code {
                0x43 => Key::Cancel,            // Ctrl+C
                0x55 => Key::Clear,             // Ctrl+U
                0x5A | 0x44 => Key::EndOfInput, // Ctrl+Z, Ctrl+D
                _ => Key::Other,
            });
        }
        let key = match code {
            0x08 => Key::Backspace,
            0x09 => Key::Tab,
            0x0D => Key::Enter,
            0x1B => Key::Clear,
            0x23 => Key::End,
            0x24 => Key::Home,
            0x25 => Key::Left,
            0x26 => Key::Up,
            0x27 => Key::Right,
            0x28 => Key::Down,
            0x2E => Key::Delete,
            _ => {
                if (0xD800..0xDC00).contains(&unit) {
                    self.high_surrogate = Some(unit);
                    return None;
                }
                if (0xDC00..0xE000).contains(&unit) {
                    let high = self.high_surrogate.take()?;
                    let value =
                        0x10000 + ((u32::from(high) - 0xD800) << 10) + (u32::from(unit) - 0xDC00);
                    return char::from_u32(value).map(Key::Char);
                }
                self.high_surrogate = None;
                match char::from_u32(u32::from(unit)) {
                    Some(c) if !c.is_control() => Key::Char(c),
                    _ => Key::Other,
                }
            }
        };
        Some(key)
    }
}

impl Drop for KeyReader {
    fn drop(&mut self) {
        // SAFETY: the handle and mode are the ones read at the start.
        unsafe { SetConsoleMode(self.handle, self.old_mode) };
    }
}

/// Turns the output of a Windows tool into text. Tools answer in UTF-8 or
/// in the code page of the console; both are understood.
pub fn decode_tool_output(bytes: &[u8]) -> String {
    if let Ok(text) = std::str::from_utf8(bytes) {
        return text.to_string();
    }
    // SAFETY: the lengths passed match the buffers, and the second call
    // writes at most `needed` units into a buffer of that size.
    unsafe {
        let mut page = GetConsoleOutputCP();
        if page == 0 {
            page = GetOEMCP();
        }
        let length = bytes.len().min(i32::MAX as usize) as i32;
        let needed = MultiByteToWideChar(page, 0, bytes.as_ptr(), length, null_mut(), 0);
        if needed <= 0 {
            return String::from_utf8_lossy(bytes).into_owned();
        }
        let mut wide_text = vec![0u16; needed as usize];
        let written = MultiByteToWideChar(
            page,
            0,
            bytes.as_ptr(),
            length,
            wide_text.as_mut_ptr(),
            needed,
        );
        String::from_utf16_lossy(&wide_text[..written.max(0) as usize])
    }
}

pub fn clear_screen() -> &'static str {
    "\x1b[2J\x1b[3J\x1b[H"
}

/// A file time shown in the PC's own time zone.
pub fn local_time(time: SystemTime) -> LocalTime {
    let seconds = match time.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_secs() as i64,
        Err(e) => -(e.duration().as_secs() as i64),
    };
    let utc = civil_from_unix(seconds);
    let universal = SYSTEMTIME {
        wYear: utc.year.clamp(1601, 30827) as u16,
        wMonth: utc.month as u16,
        wDayOfWeek: 0,
        wDay: utc.day as u16,
        wHour: utc.hour as u16,
        wMinute: utc.minute as u16,
        wSecond: 0,
        wMilliseconds: 0,
    };
    // SAFETY: SYSTEMTIME is plain numbers, so an all-zero value is valid.
    let mut local: SYSTEMTIME = unsafe { std::mem::zeroed() };
    // SAFETY: both pointers refer to valid SYSTEMTIME values; a null time
    // zone means "the time zone of this PC".
    let ok = unsafe { SystemTimeToTzSpecificLocalTime(null(), &universal, &mut local) };
    if ok == 0 {
        return utc;
    }
    LocalTime {
        year: i32::from(local.wYear),
        month: u32::from(local.wMonth),
        day: u32::from(local.wDay),
        hour: u32::from(local.wHour),
        minute: u32::from(local.wMinute),
    }
}

pub fn is_elevated() -> bool {
    let mut token: HANDLE = null_mut();
    // SAFETY: the current-process handle is always valid; `token` receives
    // a handle that is closed by `Handle` below.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return false;
    }
    let token = Handle(token);
    let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
    let mut returned = 0u32;
    // SAFETY: the buffer is a TOKEN_ELEVATION of exactly the size given.
    let ok = unsafe {
        GetTokenInformation(
            token.0,
            TokenElevation,
            (&mut elevation as *mut TOKEN_ELEVATION).cast::<c_void>(),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned,
        )
    };
    ok != 0 && elevation.TokenIsElevated != 0
}

pub fn current_pid() -> u32 {
    std::process::id()
}

/// Moves a file or folder to the Recycle Bin.
pub fn recycle(path: &Path) -> PlatformResult<()> {
    // The list of paths ends with two zeros.
    let mut from: Vec<u16> = path.as_os_str().encode_wide().collect();
    from.extend([0, 0]);
    // SAFETY: an all-zero SHFILEOPSTRUCTW is valid (null pointers, no flags).
    let mut operation: SHFILEOPSTRUCTW = unsafe { std::mem::zeroed() };
    operation.wFunc = FO_DELETE;
    operation.pFrom = from.as_ptr();
    // FOF_ALLOWUNDO sends the item to the Recycle Bin. If Windows could only
    // delete it permanently (for example on a drive without a Recycle Bin),
    // FOF_WANTNUKEWARNING makes Windows ask instead of doing so silently.
    operation.fFlags =
        FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOF_WANTNUKEWARNING;
    // SAFETY: `operation` is fully set up and `from` outlives the call.
    let result = unsafe { SHFileOperationW(&mut operation) };
    if result != 0 {
        return Err(match result as u32 {
            ERROR_ACCESS_DENIED | 0x78 | 0x20 => PlatformError::AccessDenied,
            ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND | 0x7C => PlatformError::NotFound,
            ERROR_CANCELLED => PlatformError::Cancelled,
            code => PlatformError::Other(format!("Windows reported error {code}.")),
        });
    }
    if operation.fAnyOperationsAborted != 0 {
        return Err(PlatformError::Cancelled);
    }
    Ok(())
}

pub fn recycle_bin_info() -> PlatformResult<RecycleInfo> {
    // SAFETY: an all-zero SHQUERYRBINFO is valid; the size is set below.
    let mut info: SHQUERYRBINFO = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<SHQUERYRBINFO>() as u32;
    // SAFETY: a null root means "all drives"; `info` is valid for writing.
    let result = unsafe { SHQueryRecycleBinW(null(), &mut info) };
    if result != 0 {
        return Err(PlatformError::Other(
            "Windows did not report what the Recycle Bin holds.".to_string(),
        ));
    }
    let items = info.i64NumItems;
    let bytes = info.i64Size;
    Ok(RecycleInfo {
        items: items.max(0) as u64,
        bytes: bytes.max(0) as u64,
    })
}

pub fn empty_recycle_bin() -> PlatformResult<()> {
    // SAFETY: null window and null root mean "no owner window, all drives".
    let result = unsafe {
        SHEmptyRecycleBinW(
            null_mut(),
            null(),
            SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
        )
    };
    if result == 0 {
        Ok(())
    } else {
        Err(PlatformError::Other(format!(
            "Windows reported error 0x{:08X}.",
            result as u32
        )))
    }
}

fn shell_execute(
    verb: Option<&str>,
    file: &str,
    arguments: &str,
    folder: &Path,
) -> PlatformResult<()> {
    let verb = verb.map(wide);
    let file = wide(file);
    let arguments = wide(arguments);
    let mut directory: Vec<u16> = folder.as_os_str().encode_wide().collect();
    directory.push(0);
    // SAFETY: an all-zero SHELLEXECUTEINFOW is valid; fields are set below.
    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
    info.fMask = SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI;
    info.lpVerb = verb.as_ref().map_or(null(), |v| v.as_ptr());
    info.lpFile = file.as_ptr();
    info.lpParameters = if arguments.len() > 1 {
        arguments.as_ptr()
    } else {
        null()
    };
    info.lpDirectory = directory.as_ptr();
    info.nShow = SW_SHOWNORMAL;
    // SAFETY: every pointer in `info` refers to a zero-terminated buffer
    // that outlives the call.
    if unsafe { ShellExecuteExW(&mut info) } == 0 {
        return Err(last_error());
    }
    Ok(())
}

/// Opens a file, folder or web address with its usual program.
pub fn open_item(target: &str, folder: &Path) -> PlatformResult<()> {
    shell_execute(None, target, "", folder)
}

/// Starts a program. With `elevated`, Windows asks for administrator
/// permission for this one program.
pub fn launch(program: &str, arguments: &str, folder: &Path, elevated: bool) -> PlatformResult<()> {
    let verb = if elevated { "runas" } else { "open" };
    shell_execute(Some(verb), program, arguments, folder)
}

fn filetime_units(time: &FILETIME) -> u64 {
    (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
}

/// Memory and processor time of one process. Zero when Windows does not
/// allow reading them (protected system processes).
fn process_numbers(pid: u32) -> (u64, u64) {
    // SAFETY: OpenProcess returns null on failure, which is checked.
    let handle = Handle(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) });
    if !handle.valid() {
        return (0, 0);
    }
    // SAFETY: all-zero values are valid for these plain-number structures.
    let mut counters: PROCESS_MEMORY_COUNTERS = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    // SAFETY: `counters` is valid for writing `size` bytes.
    let memory = if unsafe { K32GetProcessMemoryInfo(handle.0, &mut counters, size) } != 0 {
        counters.WorkingSetSize as u64
    } else {
        0
    };
    let zero = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
    // SAFETY: the four pointers refer to valid FILETIME values.
    let cpu =
        if unsafe { GetProcessTimes(handle.0, &mut created, &mut exited, &mut kernel, &mut user) }
            != 0
        {
            filetime_units(&kernel) + filetime_units(&user)
        } else {
            0
        };
    (memory, cpu)
}

pub fn processes() -> PlatformResult<Vec<ProcessInfo>> {
    // SAFETY: the result is checked before use and closed by `Handle`.
    let snapshot = Handle(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) });
    if !snapshot.valid() {
        return Err(last_error());
    }
    // SAFETY: an all-zero PROCESSENTRY32W is valid; the size is set below.
    let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
    entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
    let mut out = Vec::new();
    // SAFETY: `entry` is valid for writing and has its size set.
    let mut more = unsafe { Process32FirstW(snapshot.0, &mut entry) } != 0;
    while more {
        let pid = entry.th32ProcessID;
        let name = if pid == 0 {
            "System Idle Process".to_string()
        } else {
            from_wide(&entry.szExeFile)
        };
        let (memory, cpu_time) = if pid == 0 {
            (0, 0)
        } else {
            process_numbers(pid)
        };
        out.push(ProcessInfo {
            pid,
            name,
            memory,
            cpu_time,
        });
        // SAFETY: as above.
        more = unsafe { Process32NextW(snapshot.0, &mut entry) } != 0;
    }
    Ok(out)
}

unsafe extern "system" fn on_window(window: HWND, data: LPARAM) -> i32 {
    // SAFETY: `data` is the address of the Vec passed to EnumWindows below,
    // which stays alive for the whole enumeration.
    let list = unsafe { &mut *(data as *mut Vec<AppWindow>) };
    // SAFETY: `window` is a window handle supplied by Windows.
    unsafe {
        if IsWindowVisible(window) == 0 || !GetWindow(window, GW_OWNER).is_null() {
            return 1;
        }
        if GetWindowLongW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0 {
            return 1;
        }
        let length = GetWindowTextLengthW(window);
        if length <= 0 {
            return 1;
        }
        let mut buffer = vec![0u16; length as usize + 1];
        let copied = GetWindowTextW(window, buffer.as_mut_ptr(), buffer.len() as i32);
        if copied <= 0 {
            return 1;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(window, &mut pid);
        list.push(AppWindow {
            pid,
            title: from_wide(&buffer),
            hung: IsHungAppWindow(window) != 0,
        });
    }
    1
}

/// The open windows of apps, as shown on the taskbar.
pub fn app_windows() -> PlatformResult<Vec<AppWindow>> {
    let mut list: Vec<AppWindow> = Vec::new();
    // SAFETY: the callback only uses the pointer during this call.
    let ok = unsafe { EnumWindows(Some(on_window), &mut list as *mut Vec<AppWindow> as LPARAM) };
    if ok == 0 {
        return Err(last_error());
    }
    Ok(list)
}

pub fn terminate(pid: u32) -> PlatformResult<()> {
    // SAFETY: OpenProcess returns null on failure, which is checked.
    let handle = Handle(unsafe { OpenProcess(PROCESS_TERMINATE, 0, pid) });
    if !handle.valid() {
        return Err(last_error());
    }
    // SAFETY: the handle is valid and was opened with the right to terminate.
    if unsafe { TerminateProcess(handle.0, 1) } == 0 {
        return Err(last_error());
    }
    Ok(())
}

pub fn processor_count() -> u32 {
    std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(1)
}

fn listener_table(family: u32) -> PlatformResult<Vec<u8>> {
    let mut size = 0u32;
    // SAFETY: a null buffer with size 0 asks Windows for the size needed.
    unsafe {
        GetExtendedTcpTable(
            null_mut(),
            &mut size,
            0,
            family,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        )
    };
    for _ in 0..4 {
        // u32 elements keep the buffer aligned for the table.
        let mut buffer = vec![0u32; (size as usize).div_ceil(4) + 16];
        size = (buffer.len() * 4) as u32;
        // SAFETY: the buffer is valid for writing `size` bytes.
        let result = unsafe {
            GetExtendedTcpTable(
                buffer.as_mut_ptr().cast::<c_void>(),
                &mut size,
                0,
                family,
                TCP_TABLE_OWNER_PID_LISTENER,
                0,
            )
        };
        match result {
            0 => return Ok(buffer.iter().flat_map(|v| v.to_le_bytes()).collect()),
            ERROR_INSUFFICIENT_BUFFER => continue,
            code => return Err(error_from_code(code)),
        }
    }
    Err(PlatformError::Other(
        "Windows did not report the open ports.".to_string(),
    ))
}

/// Every listening TCP port with the id of the process that holds it.
pub fn tcp_listeners() -> PlatformResult<Vec<(u16, u32)>> {
    let (size, port, pid) = TCP4_ROW;
    let mut out = parse_listener_table(&listener_table(AF_INET)?, size, port, pid);
    // IPv6 may be switched off; that is not an error.
    if let Ok(table) = listener_table(AF_INET6) {
        let (size, port, pid) = TCP6_ROW;
        out.extend(parse_listener_table(&table, size, port, pid));
    }
    Ok(out)
}

pub fn drives() -> PlatformResult<Vec<DriveInfo>> {
    // SAFETY: no arguments; returns a bit for every drive letter in use.
    let mask = unsafe { GetLogicalDrives() };
    if mask == 0 {
        return Err(last_error());
    }
    let mut out = Vec::new();
    for index in 0..26u8 {
        if mask & (1 << index) == 0 {
            continue;
        }
        let letter = (b'A' + index) as char;
        let root = wide(&format!("{letter}:\\"));
        // SAFETY: `root` is zero-terminated.
        let kind = match unsafe { GetDriveTypeW(root.as_ptr()) } {
            DRIVE_REMOVABLE => DriveKind::Removable,
            DRIVE_FIXED => DriveKind::Fixed,
            DRIVE_REMOTE => DriveKind::Network,
            DRIVE_CDROM => DriveKind::Optical,
            DRIVE_RAMDISK => DriveKind::RamDisk,
            _ => DriveKind::Unknown,
        };
        let mut label = [0u16; 261];
        let mut file_system = [0u16; 261];
        // SAFETY: both buffers are valid for the lengths given; the other
        // results are not wanted, which null pointers express.
        let ready = unsafe {
            GetVolumeInformationW(
                root.as_ptr(),
                label.as_mut_ptr(),
                label.len() as u32,
                null_mut(),
                null_mut(),
                null_mut(),
                file_system.as_mut_ptr(),
                file_system.len() as u32,
            )
        } != 0;
        let (mut total, mut free) = (0u64, 0u64);
        if ready {
            // SAFETY: the pointers refer to valid u64 values.
            unsafe { GetDiskFreeSpaceExW(root.as_ptr(), null_mut(), &mut total, &mut free) };
        }
        out.push(DriveInfo {
            letter,
            kind,
            label: from_wide(&label),
            file_system: from_wide(&file_system),
            total,
            free,
            ready,
        });
    }
    Ok(out)
}

fn volume_control(volume: &Handle, code: u32, input: Option<&[u8]>) -> bool {
    let mut returned = 0u32;
    let (pointer, length) = match input {
        Some(bytes) => (bytes.as_ptr().cast::<c_void>(), bytes.len() as u32),
        None => (null(), 0),
    };
    // SAFETY: the handle is valid; the input buffer, when given, is valid
    // for `length` bytes; no output buffer is used.
    unsafe {
        DeviceIoControl(
            volume.0,
            code,
            pointer,
            length,
            null_mut(),
            0,
            &mut returned,
            null_mut(),
        ) != 0
    }
}

/// Prepares a removable drive for safe removal: makes sure nothing is
/// using it, flushes it and tells the device it may be removed.
pub fn eject(letter: char) -> PlatformResult<()> {
    let name = wide(&format!("\\\\.\\{letter}:"));
    // SAFETY: `name` is zero-terminated; the result is checked below.
    let volume = Handle(unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            null(),
            OPEN_EXISTING,
            0,
            null_mut(),
        )
    });
    if !volume.valid() {
        return Err(last_error());
    }
    // Locking fails while any program still has a file open on the drive.
    if !volume_control(&volume, FSCTL_LOCK_VOLUME, None) {
        return Err(PlatformError::AccessDenied);
    }
    if !volume_control(&volume, FSCTL_DISMOUNT_VOLUME, None) {
        return Err(last_error());
    }
    // One byte: 0 = removal is allowed.
    volume_control(&volume, IOCTL_STORAGE_MEDIA_REMOVAL, Some(&[0]));
    if !volume_control(&volume, IOCTL_STORAGE_EJECT_MEDIA, None) {
        return Err(last_error());
    }
    Ok(())
}

// ---------- console facts, memory, uptime, processor load, power ----------

/// The font family bit Windows sets for fonts that can draw every character.
const TMPF_TRUETYPE: u32 = 0x04;

/// What the console window can show: its width, and whether block
/// characters are drawn correctly (UTF-8 output, colour codes understood
/// and not one of the old raster fonts).
pub fn console_facts() -> ConsoleFacts {
    // SAFETY: plain console calls; every structure is a valid, correctly
    // sized place for the result and is only read after a success.
    unsafe {
        let output = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode = 0u32;
        if GetConsoleMode(output, &mut mode) == 0 {
            return ConsoleFacts {
                width: None,
                blocks: false,
            };
        }
        let mut info: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        let width = if GetConsoleScreenBufferInfo(output, &mut info) != 0 {
            let columns = i32::from(info.srWindow.Right) - i32::from(info.srWindow.Left) + 1;
            (columns > 0).then_some(columns as usize)
        } else {
            None
        };
        let mut font: CONSOLE_FONT_INFOEX = std::mem::zeroed();
        font.cbSize = std::mem::size_of::<CONSOLE_FONT_INFOEX>() as u32;
        let raster_font = GetCurrentConsoleFontEx(output, 0, &mut font) != 0
            && font.FontFamily & TMPF_TRUETYPE == 0
            && font.FaceName[0] != 0;
        // Text goes out through the Unicode console calls, so block
        // characters need colour codes and an outline font, nothing more.
        let blocks = mode & ENABLE_VIRTUAL_TERMINAL_PROCESSING != 0 && !raster_font;
        ConsoleFacts { width, blocks }
    }
}

/// The memory numbers of Windows (`MEMORYSTATUSEX`).
#[repr(C)]
struct MemoryStatus {
    length: u32,
    load: u32,
    total_physical: u64,
    available_physical: u64,
    total_page_file: u64,
    available_page_file: u64,
    total_virtual: u64,
    available_virtual: u64,
    available_extended_virtual: u64,
}

/// The power numbers of Windows (`SYSTEM_POWER_STATUS`).
#[repr(C)]
struct PowerStatus {
    line: u8,
    flag: u8,
    percent: u8,
    system_flag: u8,
    seconds_left: u32,
    seconds_full: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GlobalMemoryStatusEx(status: *mut MemoryStatus) -> i32;
    fn GetTickCount64() -> u64;
    fn GetSystemPowerStatus(status: *mut PowerStatus) -> i32;
}

#[link(name = "powrprof")]
extern "system" {
    fn IsPwrSuspendAllowed() -> u8;
    fn IsPwrHibernateAllowed() -> u8;
    fn SetSuspendState(hibernate: u8, force: u8, wake_events_disabled: u8) -> u8;
}

pub fn memory() -> PlatformResult<Memory> {
    // SAFETY: `status` is a valid structure of the size written in `length`.
    unsafe {
        let mut status: MemoryStatus = std::mem::zeroed();
        status.length = std::mem::size_of::<MemoryStatus>() as u32;
        if GlobalMemoryStatusEx(&mut status) == 0 {
            return Err(last_error());
        }
        Ok(Memory {
            total: status.total_physical,
            available: status.available_physical,
        })
    }
}

/// Seconds since Windows started.
pub fn uptime_seconds() -> PlatformResult<u64> {
    // SAFETY: the call takes no arguments and cannot fail.
    Ok(unsafe { GetTickCount64() } / 1000)
}

/// Idle time and total time of all processors, in the same unit.
pub fn cpu_times() -> PlatformResult<(u64, u64)> {
    let zero = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let (mut idle, mut kernel, mut user) = (zero, zero, zero);
    // SAFETY: the three pointers are valid places for the results.
    if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
        return Err(last_error());
    }
    // Windows counts idle time as part of kernel time.
    Ok((
        filetime_units(&idle),
        filetime_units(&kernel) + filetime_units(&user),
    ))
}

pub fn battery() -> PlatformResult<Battery> {
    // SAFETY: `status` is a valid place for the result.
    unsafe {
        let mut status: PowerStatus = std::mem::zeroed();
        if GetSystemPowerStatus(&mut status) == 0 {
            return Err(last_error());
        }
        Ok(battery_from_status(
            status.line,
            status.flag,
            status.percent,
            status.seconds_left,
        ))
    }
}

pub fn can_sleep() -> bool {
    // SAFETY: the call takes no arguments.
    unsafe { IsPwrSuspendAllowed() != 0 }
}

pub fn can_hibernate() -> bool {
    // SAFETY: the call takes no arguments.
    unsafe { IsPwrHibernateAllowed() != 0 }
}

/// Puts the PC to sleep, or into hibernation. Returns after it wakes.
pub fn suspend(hibernate: bool) -> PlatformResult<()> {
    // SAFETY: three plain flags; apps are asked, not forced, and wake
    // events stay enabled.
    if unsafe { SetSuspendState(u8::from(hibernate), 0, 0) } == 0 {
        return Err(last_error());
    }
    Ok(())
}
