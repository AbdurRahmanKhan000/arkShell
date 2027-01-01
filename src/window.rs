//! The custom window: the shell's own window, with tabs in the title
//! bar, dark and light colours, a settings panel, find-in-output, and
//! CMD/PowerShell programs running inside each tab under a
//! pseudo-console (ConPTY).
//!
//! How it fits together: every tab is one ordinary `Session` on its own
//! thread, talking to the window through channels. The session writes
//! the same text (with the same colour codes) it would write to a
//! console; the window feeds that text, and the output of child
//! programs, into a terminal grid (`crate::term`) and paints the grid.
//! Nothing about the commands, warnings or completion changes: the
//! window is only a new face. The console face remains for `--console`
//! and for piped input or output.
//!
//! Only Windows calls and GDI painting are used, through the
//! `windows-sys` crate the program already depends on, so the program
//! stays one small file with no new dependency.

use crate::brand;
use crate::config::{self, Config, ConfigPatch};
use crate::editor::{self, CompletionSource, Key, LineEditor};
use crate::host::ChildHost;
use crate::interface::{self, HistorySearch, MenuAction, Outcome, SpanKind};
use crate::platform;
use crate::registry::{Registry, Risk};
use crate::shell::Session;
use crate::term::{self, Cell, Colour, Grid};
use crate::ui::{ConfirmRequest, Io};
use std::collections::VecDeque;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, HANDLE, HINSTANCE, HWND, INVALID_HANDLE_VALUE, LPARAM, LRESULT,
    POINT, RECT, WPARAM,
};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, ClientToScreen, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW,
    CreatePen, CreateSolidBrush, DeleteDC, DeleteObject, Ellipse, EndPaint, FillRect,
    GetStockObject, GetTextExtentPoint32W, GetTextMetricsW, InvalidateRect, LineTo, MoveToEx,
    Rectangle, RoundRect, SelectObject, SetBkMode, SetTextColor, TextOutW, HDC, HFONT, PAINTSTRUCT,
    SRCCOPY, TEXTMETRICW,
};
use windows_sys::Win32::Storage::FileSystem::{ReadFile, WriteFile};
use windows_sys::Win32::System::Console::{
    ClosePseudoConsole, CreatePseudoConsole, ResizePseudoConsole, COORD, HPCON,
};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::Pipes::CreatePipe;
use windows_sys::Win32::System::Threading::{
    CreateProcessW, DeleteProcThreadAttributeList, GetExitCodeProcess,
    InitializeProcThreadAttributeList, TerminateProcess, UpdateProcThreadAttribute,
    WaitForSingleObject, EXTENDED_STARTUPINFO_PRESENT, PROCESS_INFORMATION,
    PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE, STARTUPINFOEXW,
};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_BACK,
    VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_F1, VK_HOME, VK_LEFT, VK_NEXT, VK_PRIOR,
    VK_RETURN, VK_RIGHT, VK_SHIFT, VK_TAB, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, GetClientRect, GetCursorPos, GetMessageW, GetWindowLongPtrW, GetWindowRect,
    IsZoomed, LoadCursorW, LoadIconW, PostMessageW, PostQuitMessage, RegisterClassW,
    SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow, TrackPopupMenu,
    TranslateMessage, CREATESTRUCTW, CW_USEDEFAULT, GWLP_USERDATA, HCURSOR, HTBOTTOM, HTBOTTOMLEFT,
    HTBOTTOMRIGHT, HTCAPTION, HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, IDC_ARROW,
    IDC_IBEAM, IDI_APPLICATION, MF_GRAYED, MF_SEPARATOR, MF_STRING, MINMAXINFO, MSG,
    NCCALCSIZE_PARAMS, SM_CXFRAME, SM_CXPADDEDBORDER, SWP_NOZORDER, SW_MAXIMIZE, SW_MINIMIZE,
    SW_RESTORE, SW_SHOW, TPM_LEFTALIGN, TPM_RETURNCMD, WM_APP, WM_CHAR, WM_CLOSE, WM_DESTROY,
    WM_DPICHANGED, WM_ERASEBKGND, WM_GETMINMAXINFO, WM_KEYDOWN, WM_KILLFOCUS, WM_LBUTTONDBLCLK,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCCALCSIZE, WM_NCHITTEST,
    WM_NCLBUTTONDBLCLK, WM_PAINT, WM_RBUTTONDOWN, WM_SETCURSOR, WM_SETFOCUS, WM_SETTINGCHANGE,
    WM_SIZE, WM_SYSKEYDOWN, WM_TIMER, WNDCLASSW, WS_OVERLAPPEDWINDOW,
};

/// Message a tab worker sends to wake the window.
const WM_TAB_EVENT: u32 = WM_APP + 1;
const WM_MOUSELEAVE: u32 = 0x02a3;
const TIMER_BLINK: usize = 1;

/// Opens the custom window and runs it until it is closed.
/// Returns the process exit code.
pub fn run(folder: PathBuf, data_dir: Option<PathBuf>, banner: bool) -> u8 {
    let config = data_dir.as_deref().map(Config::load).unwrap_or_default();
    let app = Box::new(App::new(folder, data_dir, banner, config));
    // SAFETY: the class and window are created with plain values; the
    // App box is handed to the window and taken back when it closes.
    unsafe {
        let instance = GetModuleHandleW(null());
        let class_name = wide("ShellMainWindow");
        let class = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(window_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance as HINSTANCE,
            hIcon: LoadIconW(instance as HINSTANCE, IDI_APPLICATION),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
        };
        if RegisterClassW(&class) == 0 {
            return 1;
        }
        let title = wide(&format!("{} - {}", brand::NAME, brand::TAGLINE));
        let app_ptr = Box::into_raw(app);
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1180,
            760,
            null_mut(),
            null_mut(),
            instance as HINSTANCE,
            app_ptr as *const c_void,
        );
        if hwnd.is_null() {
            drop(Box::from_raw(app_ptr));
            return 1;
        }
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
        let mut message = MSG::default();
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        0
    }
}

fn wide(text: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(text)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Messages from a tab's session thread to the window.
enum ToUi {
    Output(String),
    ChildOutput(Vec<u8>),
    Prompt {
        prompt: String,
        source: CompletionSource,
    },
    ReadLine,
    Confirm(ConfirmRequest),
    Folder(PathBuf),
    ChildStarted,
    ChildEnded,
    CommandFinished(Duration, Outcome),
    WindowAction(String),
    Error(String),
    Closed,
}

/// Messages from the window to a tab's session thread.
enum ToWorker {
    Line(String),
    Answer(String),
    Confirm(bool),
    ChildInput(Vec<u8>),
    ChildResize(u16, u16),
    Patch(ConfigPatch),
    Close,
}

/// The shared ends of one tab's channels. The session thread waits on
/// `rx` (through the mutex, so the child-program host on the same
/// thread can wait too); messages that arrive while waiting for
/// something else are kept in `stash`, never lost.
struct TabLink {
    rx: Mutex<Receiver<ToWorker>>,
    stash: Mutex<VecDeque<ToWorker>>,
    tx: Sender<ToUi>,
    hwnd: AtomicIsize,
    /// Grid size shared with the session (banner width, child size).
    cols: AtomicUsize,
    rows: AtomicUsize,
}

impl TabLink {
    fn send(&self, message: ToUi) {
        let _ = self.tx.send(message);
        let hwnd = self.hwnd.load(Ordering::SeqCst);
        if hwnd != 0 {
            // SAFETY: posting a plain message to our own window.
            unsafe { PostMessageW(hwnd as HWND, WM_TAB_EVENT, 0, 0) };
        }
    }

    /// Takes a waiting message of the wanted kind, waiting as long as
    /// it takes. Other messages are stashed for later.
    fn wait_for<T>(&self, mut pick: impl FnMut(ToWorker) -> Result<T, ToWorker>) -> Option<T> {
        loop {
            {
                let mut stash = self.stash.lock().unwrap();
                for index in 0..stash.len() {
                    let message = stash.remove(index).unwrap();
                    match pick(message) {
                        Ok(value) => return Some(value),
                        Err(message) => stash.insert(index, message),
                    }
                }
            }
            let message = {
                let rx = self.rx.lock().unwrap();
                rx.recv().ok()?
            };
            match pick(message) {
                Ok(value) => return Some(value),
                Err(message) => self.stash.lock().unwrap().push_back(message),
            }
        }
    }

    /// Like `wait_for`, but gives up after `wait` so a child program's
    /// output can be looked at in between.
    fn poll_for<T>(
        &self,
        wait: Duration,
        mut pick: impl FnMut(ToWorker) -> Result<T, ToWorker>,
    ) -> Option<T> {
        {
            let mut stash = self.stash.lock().unwrap();
            for index in 0..stash.len() {
                let message = stash.remove(index).unwrap();
                match pick(message) {
                    Ok(value) => return Some(value),
                    Err(message) => stash.insert(index, message),
                }
            }
        }
        let message = {
            let rx = self.rx.lock().unwrap();
            rx.recv_timeout(wait).ok()?
        };
        match pick(message) {
            Ok(value) => Some(value),
            Err(message) => {
                self.stash.lock().unwrap().push_back(message);
                None
            }
        }
    }

    fn take_patch(&self) -> Option<ConfigPatch> {
        let mut stash = self.stash.lock().unwrap();
        let at = stash.iter().position(|m| matches!(m, ToWorker::Patch(_)))?;
        match stash.remove(at) {
            Some(ToWorker::Patch(patch)) => Some(patch),
            _ => None,
        }
    }
}

/// The session's face inside the window: writes go to the tab's grid,
/// reads wait for the window.
struct WindowIo {
    link: Arc<TabLink>,
}

impl Io for WindowIo {
    fn write(&mut self, text: &str) {
        if !text.is_empty() {
            // The shell ends lines with \n; a terminal also needs the
            // carriage return to start the next line at the left.
            self.link.send(ToUi::Output(text.replace('\n', "\r\n")));
        }
    }

    fn read_line(&mut self) -> Option<String> {
        self.link.send(ToUi::ReadLine);
        self.link.wait_for(|message| match message {
            ToWorker::Answer(line) => Ok(Some(line)),
            ToWorker::Close => Ok(None),
            other => Err(other),
        })?
    }

    fn read_command(&mut self, prompt: &str, source: &CompletionSource) -> Option<String> {
        self.link.send(ToUi::Prompt {
            prompt: prompt.to_string(),
            source: source.clone(),
        });
        self.link.wait_for(|message| match message {
            ToWorker::Line(line) => Ok(Some(line)),
            // A settings change wakes the prompt so the session takes
            // it in at once; the empty line runs nothing.
            ToWorker::Patch(patch) => {
                self.link
                    .stash
                    .lock()
                    .unwrap()
                    .push_back(ToWorker::Patch(patch));
                Ok(Some(String::new()))
            }
            ToWorker::Close => Ok(None),
            other => Err(other),
        })?
    }

    fn colour(&self) -> bool {
        true
    }

    fn blocks(&self) -> bool {
        true
    }

    fn width(&self) -> Option<usize> {
        Some(self.link.cols.load(Ordering::SeqCst).max(20))
    }

    fn is_window(&self) -> bool {
        true
    }

    fn confirm(&mut self, request: &ConfirmRequest) -> Option<bool> {
        self.link.send(ToUi::Confirm(request.clone()));
        self.link.wait_for(|message| match message {
            ToWorker::Confirm(agreed) => Ok(agreed),
            ToWorker::Close => Ok(false),
            other => Err(other),
        })
    }

    fn note_folder(&mut self, folder: &Path) {
        self.link.send(ToUi::Folder(folder.to_path_buf()));
    }

    fn take_config_patch(&mut self) -> Option<ConfigPatch> {
        self.link.take_patch()
    }

    fn window_action(&mut self, action: &str) -> bool {
        self.link.send(ToUi::WindowAction(action.to_string()));
        true
    }

    fn command_finished(&mut self, duration: Duration, outcome: Outcome) {
        self.link.send(ToUi::CommandFinished(duration, outcome));
    }
}

/// Runs child programs in one tab under a pseudo-console.
struct WindowChildHost {
    link: Arc<TabLink>,
}

impl ChildHost for WindowChildHost {
    fn run(&mut self, command_line: &str, folder: &Path) -> std::io::Result<i32> {
        self.link.send(ToUi::ChildStarted);
        let result = conpty::run(&self.link, command_line, folder);
        self.link.send(ToUi::ChildEnded);
        result
    }
}

/// One tab's session thread: an ordinary session whose face is the
/// window. The shell theme follows the window colours so text stays
/// readable; the saved setting itself is left alone.
fn tab_worker(
    link: Arc<TabLink>,
    folder: PathBuf,
    data_dir: Option<PathBuf>,
    banner: bool,
    light: bool,
) {
    crate::host::set_host(Box::new(WindowChildHost { link: link.clone() }));
    let mut io = WindowIo { link: link.clone() };
    let mut session = match Session::new(&mut io, data_dir, folder) {
        Ok(session) => session,
        Err(problems) => {
            link.send(ToUi::Error(format!(
                "{} cannot start: its command list is damaged.\n{problems}",
                brand::NAME
            )));
            link.send(ToUi::Closed);
            return;
        }
    };
    if light && session.config.theme != "paper" && session.config.theme != "plain" {
        session.config.theme = "paper".to_string();
    }
    if !light && session.config.theme == "paper" {
        session.config.theme = "midnight".to_string();
    }
    if !banner {
        session.config.banner = false;
    }
    session.run();
    link.send(ToUi::Closed);
}

/// Colours of the window itself (not of the text inside it).
#[derive(Clone, Copy)]
struct Palette {
    dark: bool,
    window: u32,
    title_bar: u32,
    tab_active: u32,
    tab_idle: u32,
    hover: u32,
    border: u32,
    text: u32,
    dim: u32,
    accent: u32,
    accent_text: u32,
    status_bar: u32,
    panel: u32,
    card: u32,
    caution: u32,
    danger: u32,
    selection: u32,
    find_hit: u32,
    scrollbar: u32,
    good: u32,
    argument: u32,
    flag: u32,
}

fn rgb(r: u8, g: u8, b: u8) -> u32 {
    u32::from(r) | (u32::from(g) << 8) | (u32::from(b) << 16)
}

impl Palette {
    fn dark() -> Palette {
        Palette {
            dark: true,
            window: rgb(13, 17, 23),
            title_bar: rgb(17, 21, 28),
            tab_active: rgb(13, 17, 23),
            tab_idle: rgb(28, 34, 44),
            hover: rgb(38, 46, 60),
            border: rgb(38, 46, 60),
            text: rgb(226, 232, 240),
            dim: rgb(148, 163, 184),
            accent: rgb(95, 215, 255),
            accent_text: rgb(8, 20, 28),
            status_bar: rgb(17, 21, 28),
            panel: rgb(22, 27, 36),
            card: rgb(34, 30, 18),
            caution: rgb(250, 204, 21),
            danger: rgb(248, 113, 113),
            selection: rgb(30, 64, 95),
            find_hit: rgb(120, 90, 10),
            scrollbar: rgb(71, 85, 105),
            good: rgb(110, 220, 140),
            argument: rgb(250, 204, 21),
            flag: rgb(196, 160, 255),
        }
    }

    fn light() -> Palette {
        Palette {
            dark: false,
            window: rgb(255, 255, 255),
            title_bar: rgb(243, 244, 246),
            tab_active: rgb(255, 255, 255),
            tab_idle: rgb(229, 231, 235),
            hover: rgb(219, 224, 232),
            border: rgb(209, 213, 219),
            text: rgb(17, 24, 39),
            dim: rgb(100, 116, 139),
            accent: rgb(2, 132, 199),
            accent_text: rgb(255, 255, 255),
            status_bar: rgb(243, 244, 246),
            panel: rgb(249, 250, 251),
            card: rgb(255, 251, 235),
            caution: rgb(180, 120, 0),
            danger: rgb(200, 40, 55),
            selection: rgb(191, 219, 254),
            find_hit: rgb(253, 224, 71),
            scrollbar: rgb(156, 163, 175),
            good: rgb(21, 128, 61),
            argument: rgb(180, 110, 0),
            flag: rgb(124, 58, 237),
        }
    }

    /// The colour a cell is painted with.
    fn cell_colour(&self, colour: Colour, foreground: bool) -> u32 {
        match colour {
            Colour::Default => {
                if foreground {
                    self.text
                } else {
                    self.window
                }
            }
            Colour::Indexed(index) => {
                let (r, g, b) = term::palette_rgb(index, self.dark);
                rgb(r, g, b)
            }
            Colour::Rgb(r, g, b) => rgb(r, g, b),
        }
    }
}

/// What one tab is doing right now.
enum Mode {
    /// Waiting for a command at the prompt.
    Prompt,
    /// A command of the shell itself is running.
    Busy,
    /// A child program is running; keys go to it.
    Child,
    /// The shell asked a plain question (a choice of numbers, and so on).
    Answer,
    /// A risky command waits on its card.
    Question {
        request: ConfirmRequest,
        typed: String,
    },
}

/// One completion suggestion in the dropdown.
#[derive(Clone)]
struct DropItem {
    text: String,
    detail: String,
    risk: Option<Risk>,
    /// The whole typed line after choosing this suggestion.
    result: String,
}

struct Tab {
    grid: Grid,
    editor: LineEditor,
    source: CompletionSource,
    prompt: String,
    folder: PathBuf,
    mode: Mode,
    /// First history line shown; `None` follows the newest output.
    scroll_top: Option<usize>,
    selection: Option<(usize, usize, usize, usize)>,
    dropdown: Vec<DropItem>,
    dropdown_open: bool,
    dropdown_at: Option<usize>,
    /// The Ctrl+R history search, while it is open.
    history_search: Option<HistorySearch>,
    /// Time-and-result notes by grid line: (line, text, failed).
    notes: Vec<(usize, String, bool)>,
    /// Grid line of the command now running, for its note.
    pending_note: Option<usize>,
    to_worker: Sender<ToWorker>,
    from_worker: Receiver<ToUi>,
    link: Arc<TabLink>,
    closed: bool,
}

impl Tab {
    fn title(&self) -> String {
        let name = self
            .folder
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| self.folder.display().to_string());
        if name.is_empty() {
            brand::NAME.to_string()
        } else {
            name
        }
    }

    fn send(&self, message: ToWorker) {
        let _ = self.to_worker.send(message);
    }

    /// True while something is running in this tab (the green dot).
    fn is_running(&self) -> bool {
        matches!(self.mode, Mode::Busy | Mode::Child)
    }
}

/// Rectangles of the parts of the window, worked out for the current
/// size and used for both painting and clicking.
#[derive(Default, Clone)]
struct Layout {
    width: i32,
    height: i32,
    title_bar: RECT,
    status_bar: RECT,
    terminal: RECT,
    tabs: Vec<(RECT, RECT)>, // tab, its close button
    new_tab: RECT,
    find_button: RECT,
    settings_button: RECT,
    minimise: RECT,
    maximise: RECT,
    close: RECT,
    settings_panel: RECT,
    find_bar: RECT,
    card: RECT,
    card_no: RECT,
    card_yes: RECT,
    dropdown: RECT,
    history_panel: RECT,
    history_bar: RECT,
}

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

fn inside(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

/// Fonts of the window, recreated when the size or display changes.
#[derive(Default)]
struct Fonts {
    mono: HFONT,
    mono_bold: HFONT,
    mono_italic: HFONT,
    mono_bold_italic: HFONT,
    ui: HFONT,
    ui_bold: HFONT,
    ui_small: HFONT,
    mono_small: HFONT,
    cell_w: i32,
    cell_h: i32,
}

struct App {
    hwnd: HWND,
    tabs: Vec<Tab>,
    active: usize,
    start_folder: PathBuf,
    data_dir: Option<PathBuf>,
    banner: bool,
    config: Config,
    palette: Palette,
    light: bool,
    fonts: Fonts,
    font_face: String,
    dpi: u32,
    layout: Layout,
    settings_open: bool,
    settings_rects: Vec<(RECT, &'static str)>,
    find_open: bool,
    find_editor: LineEditor,
    find_at: usize,
    mouse: (i32, i32),
    selecting: bool,
    scrollbar_drag: Option<i32>,
    blink_on: bool,
    focused: bool,
    registry: Option<Registry>,
    /// Set while closing, so tab-close messages do not reopen anything.
    closing: bool,
}

impl App {
    fn new(folder: PathBuf, data_dir: Option<PathBuf>, banner: bool, config: Config) -> App {
        let light = resolve_light(&config);
        let font_face = if config.keep_font && !config.font.is_empty() {
            config.font.clone()
        } else {
            "Cascadia Mono".to_string()
        };
        App {
            hwnd: null_mut(),
            tabs: Vec::new(),
            active: 0,
            start_folder: folder,
            data_dir,
            banner,
            palette: if light {
                Palette::light()
            } else {
                Palette::dark()
            },
            light,
            config,
            fonts: Fonts::default(),
            font_face,
            dpi: 96,
            layout: Layout::default(),
            settings_open: false,
            settings_rects: Vec::new(),
            find_open: false,
            find_editor: LineEditor::new(),
            find_at: 0,
            mouse: (0, 0),
            selecting: false,
            scrollbar_drag: None,
            blink_on: true,
            focused: true,
            registry: Registry::embedded().ok(),
            closing: false,
        }
    }

    fn scale(&self, value: i32) -> i32 {
        value * self.dpi as i32 / 96
    }

    fn tab(&self) -> Option<&Tab> {
        self.tabs.get(self.active)
    }

    fn tab_mut(&mut self) -> Option<&mut Tab> {
        self.tabs.get_mut(self.active)
    }

    /// Opens a new tab in `folder` and starts its session thread.
    fn new_tab(&mut self, folder: PathBuf) {
        let (to_worker, worker_rx) = channel::<ToWorker>();
        let (ui_tx, from_worker) = channel::<ToUi>();
        let link = Arc::new(TabLink {
            rx: Mutex::new(worker_rx),
            stash: Mutex::new(VecDeque::new()),
            tx: ui_tx,
            hwnd: AtomicIsize::new(self.hwnd as isize),
            cols: AtomicUsize::new(100),
            rows: AtomicUsize::new(30),
        });
        let (cols, rows) = self.grid_size();
        link.cols.store(cols, Ordering::SeqCst);
        link.rows.store(rows, Ordering::SeqCst);
        let tab = Tab {
            grid: Grid::new(cols, rows),
            editor: LineEditor::new(),
            source: CompletionSource::default(),
            prompt: String::new(),
            folder: folder.clone(),
            mode: Mode::Busy,
            scroll_top: None,
            selection: None,
            dropdown: Vec::new(),
            dropdown_open: false,
            dropdown_at: None,
            history_search: None,
            notes: Vec::new(),
            pending_note: None,
            to_worker,
            from_worker,
            link: link.clone(),
            closed: false,
        };
        self.tabs.push(tab);
        self.active = self.tabs.len() - 1;
        let data_dir = self.data_dir.clone();
        let banner = self.banner;
        let light = self.light;
        std::thread::spawn(move || tab_worker(link, folder, data_dir, banner, light));
        self.refresh_title();
        self.invalidate();
    }

    fn close_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        let tab = self.tabs.remove(index);
        tab.send(ToWorker::Close);
        if self.tabs.is_empty() {
            self.closing = true;
            // SAFETY: closing our own window.
            unsafe { DestroyWindow(self.hwnd) };
            return;
        }
        if self.active >= self.tabs.len() {
            self.active = self.tabs.len() - 1;
        }
        self.apply_grid_size();
        self.refresh_title();
        self.invalidate();
    }

    fn refresh_title(&self) {
        let title = match self.tab() {
            Some(tab) => format!("{} - {}", brand::NAME, tab.folder.display()),
            None => brand::NAME.to_string(),
        };
        let wide = wide(&title);
        // SAFETY: the string is zero-terminated and outlives the call.
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::SetWindowTextW(self.hwnd, wide.as_ptr())
        };
    }

    fn invalidate(&self) {
        if !self.hwnd.is_null() {
            // SAFETY: asking Windows to repaint our window.
            unsafe { InvalidateRect(self.hwnd, null(), 0) };
        }
    }

    /// Columns and rows that fit in the terminal area.
    fn grid_size(&self) -> (usize, usize) {
        let term = self.layout.terminal;
        let width = (term.right - term.left - self.scale(20)).max(self.fonts.cell_w.max(1) * 20);
        let height = (term.bottom - term.top - self.scale(12)).max(self.fonts.cell_h.max(1) * 5);
        let cols = (width / self.fonts.cell_w.max(1)).clamp(20, 400) as usize;
        let rows = (height / self.fonts.cell_h.max(1)).clamp(5, 200) as usize;
        (cols, rows)
    }

    /// Fits every tab's grid (and any running child) to the window.
    fn apply_grid_size(&mut self) {
        let (cols, rows) = self.grid_size();
        for tab in &mut self.tabs {
            tab.grid.resize(cols, rows);
            tab.link.cols.store(cols, Ordering::SeqCst);
            tab.link.rows.store(rows, Ordering::SeqCst);
            if matches!(tab.mode, Mode::Child) {
                tab.send(ToWorker::ChildResize(cols as u16, rows as u16));
            }
        }
    }

    fn make_fonts(&mut self) {
        // SAFETY: fonts are created and deleted by this window only.
        unsafe {
            let dc = windows_sys::Win32::Graphics::Gdi::GetDC(self.hwnd);
            let px = |points: i32| -points * self.dpi as i32 / 72;
            let make = |face: &str, points: i32, weight: i32, italic: bool, mono: bool| -> HFONT {
                let face = wide(face);
                CreateFontW(
                    px(points),
                    0,
                    0,
                    0,
                    weight,
                    italic as u32,
                    0,
                    0,
                    1, // DEFAULT_CHARSET
                    0,
                    0,
                    5, // CLEARTYPE_QUALITY
                    // FIXED_PITCH | FF_MODERN for the terminal, so a
                    // missing face still maps to a fixed-width font;
                    // VARIABLE_PITCH | FF_SWISS for the interface.
                    if mono { 49 } else { 34 },
                    face.as_ptr(),
                )
            };
            let size = self.config.window_text_size;
            // The terminal needs a fixed-width font. If the chosen
            // face is missing, Windows quietly substitutes a
            // proportional one, which would break every column; so
            // try the usual faces and keep the first fixed-width one.
            let mono_face = {
                let mut chosen = self.font_face.clone();
                for face in [
                    self.font_face.as_str(),
                    "Cascadia Mono",
                    "Consolas",
                    "Courier New",
                ] {
                    let probe = make(face, size, 400, false, true);
                    SelectObject(dc, probe);
                    let mut narrow = windows_sys::Win32::Foundation::SIZE::default();
                    let mut wide_extent = windows_sys::Win32::Foundation::SIZE::default();
                    let i_text = wide("iiiiiiiiii");
                    let m_text = wide("MMMMMMMMMM");
                    GetTextExtentPoint32W(dc, i_text.as_ptr(), 10, &mut narrow);
                    GetTextExtentPoint32W(dc, m_text.as_ptr(), 10, &mut wide_extent);
                    SelectObject(dc, GetStockObject(13)); // SYSTEM_FONT
                    DeleteObject(probe);
                    if narrow.cx == wide_extent.cx && narrow.cx > 0 {
                        chosen = face.to_string();
                        break;
                    }
                }
                chosen
            };
            let old = std::mem::take(&mut self.fonts);
            for font in [
                old.mono,
                old.mono_bold,
                old.mono_italic,
                old.mono_bold_italic,
                old.ui,
                old.ui_bold,
                old.ui_small,
                old.mono_small,
            ] {
                if !font.is_null() {
                    DeleteObject(font);
                }
            }
            self.fonts.mono = make(&mono_face, size, 400, false, true);
            self.fonts.mono_bold = make(&mono_face, size, 700, false, true);
            self.fonts.mono_italic = make(&mono_face, size, 400, true, true);
            self.fonts.mono_bold_italic = make(&mono_face, size, 700, true, true);
            self.fonts.ui = make("Segoe UI", 10, 400, false, false);
            self.fonts.ui_bold = make("Segoe UI Semibold", 10, 600, false, false);
            self.fonts.ui_small = make("Segoe UI", 9, 400, false, false);
            self.fonts.mono_small = make(&mono_face, (size - 2).max(8), 400, false, true);
            // Measure one character cell. If the chosen font is missing,
            // Windows substitutes another and the measure follows it.
            SelectObject(dc, self.fonts.mono);
            let mut extent = windows_sys::Win32::Foundation::SIZE::default();
            let sample = wide("MMMMMMMMMM");
            GetTextExtentPoint32W(dc, sample.as_ptr(), 10, &mut extent);
            let mut metrics = TEXTMETRICW::default();
            GetTextMetricsW(dc, &mut metrics);
            self.fonts.cell_w = ((extent.cx + 9) / 10).max(4);
            self.fonts.cell_h = (metrics.tmHeight + metrics.tmExternalLeading).max(8);
            windows_sys::Win32::Graphics::Gdi::ReleaseDC(self.hwnd, dc);
        }
    }

    fn set_light(&mut self, light: bool) {
        self.light = light;
        self.palette = if light {
            Palette::light()
        } else {
            Palette::dark()
        };
        self.apply_dwm();
        self.invalidate();
    }

    fn apply_dwm(&self) {
        // Dark title-bar area and rounded corners, where Windows
        // supports them. Older Windows simply ignores the calls.
        // SAFETY: plain attribute calls on our window.
        unsafe {
            let dark: i32 = if self.light { 0 } else { 1 };
            DwmSetWindowAttribute(
                self.hwnd,
                20, // DWMWA_USE_IMMERSIVE_DARK_MODE
                &dark as *const i32 as *const c_void,
                4,
            );
            let round: i32 = 2; // DWMWCP_ROUND
            DwmSetWindowAttribute(
                self.hwnd,
                33, // DWMWA_WINDOW_CORNER_PREFERENCE
                &round as *const i32 as *const c_void,
                4,
            );
        }
    }

    /// Sends a settings change to every tab session and remembers it
    /// here. The sessions save it; a final save on close covers a tab
    /// that was busy.
    fn broadcast_patch(&mut self, patch: ConfigPatch) {
        patch.apply(&mut self.config);
        for tab in &self.tabs {
            tab.send(ToWorker::Patch(patch.clone()));
        }
    }

    fn save_settings_fallback(&self) {
        if let Some(dir) = &self.data_dir {
            let mut config = Config::load(dir);
            config.window_theme = self.config.window_theme.clone();
            config.window_text_size = self.config.window_text_size;
            config.banner = self.config.banner;
            config.keep_font = self.config.keep_font;
            let _ = config.save(dir);
        }
    }
}

/// Whether the window colours are light, from the setting.
fn resolve_light(config: &Config) -> bool {
    match config.window_theme.as_str() {
        "light" => true,
        "system" => platform::windows_light_theme().unwrap_or(false),
        _ => false,
    }
}

impl App {
    /// Works out where everything sits for the current window size.
    fn compute_layout(&mut self) {
        // SAFETY: reading our window's client size.
        let mut client = RECT::default();
        unsafe { GetClientRect(self.hwnd, &mut client) };
        let width = client.right;
        let height = client.bottom;
        let title_h = self.scale(46);
        let status_h = self.scale(30);
        let button_w = self.scale(46);
        let icon_w = self.scale(40);
        let mut layout = Layout {
            width,
            height,
            title_bar: rect(0, 0, width, title_h),
            status_bar: rect(0, height - status_h, width, height),
            terminal: rect(0, title_h, width, height - status_h),
            ..Layout::default()
        };
        layout.close = rect(width - button_w, 0, width, title_h);
        layout.maximise = rect(width - button_w * 2, 0, width - button_w, title_h);
        layout.minimise = rect(width - button_w * 3, 0, width - button_w * 2, title_h);
        layout.settings_button = rect(
            width - button_w * 3 - icon_w,
            0,
            width - button_w * 3,
            title_h,
        );
        layout.find_button = rect(
            width - button_w * 3 - icon_w * 2,
            0,
            width - button_w * 3 - icon_w,
            title_h,
        );
        // Tabs start after the logo and name.
        let tabs_left = self.scale(150);
        let tabs_right = layout.find_button.left - self.scale(44);
        let count = self.tabs.len().max(1) as i32;
        let wanted = self.scale(196);
        let tab_w = wanted.min(((tabs_right - tabs_left) / count).max(self.scale(90)));
        let mut x = tabs_left;
        for _ in 0..self.tabs.len() {
            let tab = rect(x, self.scale(8), x + tab_w, title_h);
            let close = rect(
                tab.right - self.scale(30),
                self.scale(14),
                tab.right - self.scale(6),
                title_h - self.scale(8),
            );
            layout.tabs.push((tab, close));
            x += tab_w + self.scale(6);
        }
        layout.new_tab = rect(
            x,
            self.scale(10),
            x + self.scale(34),
            title_h - self.scale(8),
        );
        // Settings panel on the right, find bar at the top right.
        let panel_w = self.scale(340).min(width);
        layout.settings_panel = rect(width - panel_w, title_h, width, height - status_h);
        let find_w = self.scale(380).min(width - self.scale(24));
        layout.find_bar = rect(
            width - find_w - self.scale(18),
            title_h + self.scale(10),
            width - self.scale(18),
            title_h + self.scale(52),
        );
        // Warning card along the bottom of the terminal.
        let card_w = self.scale(920).min(width - self.scale(32));
        let card_h = self.scale(196);
        layout.card = rect(
            self.scale(16),
            layout.terminal.bottom - card_h - self.scale(14),
            self.scale(16) + card_w,
            layout.terminal.bottom - self.scale(14),
        );
        let btn_w = self.scale(150);
        let btn_h = self.scale(36);
        layout.card_no = rect(
            layout.card.right - btn_w * 2 - self.scale(28),
            layout.card.bottom - btn_h - self.scale(16),
            layout.card.right - btn_w - self.scale(20),
            layout.card.bottom - self.scale(16),
        );
        layout.card_yes = rect(
            layout.card.right - btn_w - self.scale(16),
            layout.card.bottom - btn_h - self.scale(16),
            layout.card.right - self.scale(16),
            layout.card.bottom - self.scale(16),
        );
        self.layout = layout;
    }

    fn paint(&mut self) {
        self.compute_layout();
        // SAFETY: painting our window with a memory buffer so the
        // picture does not flicker. Every GDI object made here is
        // deleted here.
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(self.hwnd, &mut ps);
            let width = self.layout.width.max(1);
            let height = self.layout.height.max(1);
            let mem = CreateCompatibleDC(dc);
            let bitmap = CreateCompatibleBitmap(dc, width, height);
            let old_bitmap = SelectObject(mem, bitmap);
            self.draw(mem);
            BitBlt(dc, 0, 0, width, height, mem, 0, 0, SRCCOPY);
            SelectObject(mem, old_bitmap);
            DeleteObject(bitmap);
            DeleteDC(mem);
            EndPaint(self.hwnd, &ps);
        }
    }

    fn draw(&mut self, dc: HDC) {
        let p = self.palette;
        fill(
            dc,
            &rect(0, 0, self.layout.width, self.layout.height),
            p.window,
        );
        self.draw_title_bar(dc);
        self.draw_terminal(dc);
        self.draw_status_bar(dc);
        if self.find_open {
            self.draw_find_bar(dc);
        }
        if self.tab().is_some_and(|t| t.history_search.is_some()) {
            self.draw_history(dc);
        }
        if let Some(tab) = self.tab() {
            if let Mode::Question { .. } = tab.mode {
                self.draw_card(dc);
            }
        }
        if self.settings_open {
            self.draw_settings(dc);
        }
    }

    fn draw_title_bar(&mut self, dc: HDC) {
        let p = self.palette;
        let layout = self.layout.clone();
        fill(dc, &layout.title_bar, p.title_bar);
        line(
            dc,
            0,
            layout.title_bar.bottom - 1,
            layout.width,
            layout.title_bar.bottom - 1,
            p.border,
        );
        // Mini pixel logo and name.
        draw_mini_logo(dc, self.scale(14), self.scale(17), self.scale(3));
        text(
            dc,
            self.fonts.ui_bold,
            p.text,
            self.scale(72),
            self.scale(13),
            brand::NAME,
        );
        // Tabs.
        for (index, tab) in self.tabs.iter().enumerate() {
            let Some((tab_rect, close_rect)) = layout.tabs.get(index) else {
                continue;
            };
            let active = index == self.active;
            let bg = if active { p.tab_active } else { p.tab_idle };
            rounded(dc, tab_rect, self.scale(8), bg, bg);
            if active {
                fill(
                    dc,
                    &rect(
                        tab_rect.left + self.scale(10),
                        tab_rect.bottom - self.scale(3),
                        tab_rect.right - self.scale(10),
                        tab_rect.bottom,
                    ),
                    p.accent,
                );
            }
            draw_folder_icon(
                dc,
                tab_rect.left + self.scale(12),
                self.scale(19),
                self.scale(16),
                p.accent,
            );
            let title = tab.title();
            let shown = clip_text(&title, 22);
            text(
                dc,
                if active {
                    self.fonts.ui_bold
                } else {
                    self.fonts.ui
                },
                if active { p.text } else { p.dim },
                tab_rect.left + self.scale(36),
                self.scale(16),
                &shown,
            );
            if tab.is_running() {
                // Green dot: something is running in this tab.
                let cx = close_rect.left - self.scale(12);
                let cy = (tab_rect.top + tab_rect.bottom) / 2;
                let r = self.scale(4);
                // SAFETY: drawing a small filled circle on our window.
                unsafe {
                    let brush = CreateSolidBrush(p.good);
                    let pen = CreatePen(0, 1, p.good);
                    let old_brush = SelectObject(dc, brush);
                    let old_pen = SelectObject(dc, pen);
                    Ellipse(dc, cx - r, cy - r, cx + r, cy + r);
                    SelectObject(dc, old_brush);
                    SelectObject(dc, old_pen);
                    DeleteObject(brush);
                    DeleteObject(pen);
                }
            }
            draw_cross(dc, close_rect, p.dim, self.scale(5));
        }
        // New tab, find, settings.
        if inside(&layout.new_tab, self.mouse.0, self.mouse.1) {
            rounded(dc, &layout.new_tab, self.scale(8), p.hover, p.hover);
        }
        text_centred(dc, self.fonts.ui, p.dim, &layout.new_tab, "+");
        if inside(&layout.find_button, self.mouse.0, self.mouse.1) {
            fill(dc, &layout.find_button, p.hover);
        }
        draw_search_icon(dc, &layout.find_button, p.dim, self.scale(7));
        if inside(&layout.settings_button, self.mouse.0, self.mouse.1) || self.settings_open {
            fill(dc, &layout.settings_button, p.hover);
        }
        draw_gear_icon(dc, &layout.settings_button, p.dim, self.scale(8));
        // Minimise, maximise, close.
        for (rect_, kind) in [
            (layout.minimise, "min"),
            (layout.maximise, "max"),
            (layout.close, "close"),
        ] {
            let hovered = inside(&rect_, self.mouse.0, self.mouse.1);
            if hovered {
                fill(
                    dc,
                    &rect_,
                    if kind == "close" {
                        rgb(196, 43, 28)
                    } else {
                        p.hover
                    },
                );
            }
            let colour = if hovered && kind == "close" {
                rgb(255, 255, 255)
            } else {
                p.text
            };
            let cx = (rect_.left + rect_.right) / 2;
            let cy = (rect_.top + rect_.bottom) / 2;
            let s = self.scale(5);
            match kind {
                "min" => line(dc, cx - s, cy, cx + s, cy, colour),
                "max" => {
                    // SAFETY: asking whether our window is maximised.
                    if unsafe { IsZoomed(self.hwnd) } != 0 {
                        outline(
                            dc,
                            &rect(cx - s + 2, cy - s - 2, cx + s + 2, cy + s - 2),
                            colour,
                        );
                        outline(
                            dc,
                            &rect(cx - s - 2, cy - s + 2, cx + s - 2, cy + s + 2),
                            colour,
                        );
                    } else {
                        outline(dc, &rect(cx - s, cy - s, cx + s, cy + s), colour);
                    }
                }
                _ => {
                    line(dc, cx - s, cy - s, cx + s, cy + s, colour);
                    line(dc, cx - s, cy + s, cx + s, cy - s, colour);
                }
            }
        }
    }

    fn draw_status_bar(&mut self, dc: HDC) {
        let p = self.palette;
        let layout = self.layout.clone();
        fill(dc, &layout.status_bar, p.status_bar);
        line(
            dc,
            0,
            layout.status_bar.top,
            layout.width,
            layout.status_bar.top,
            p.border,
        );
        // Current folder on the left. The right side stays empty.
        if let Some(tab) = self.tab() {
            draw_folder_icon(
                dc,
                self.scale(14),
                layout.status_bar.top + self.scale(8),
                self.scale(14),
                p.accent,
            );
            let folder = tab.folder.display().to_string();
            text(
                dc,
                self.fonts.ui_small,
                p.dim,
                self.scale(36),
                layout.status_bar.top + self.scale(7),
                &folder,
            );
        }
    }

    /// Rows of terminal text that fit, and where the first one starts.
    fn terminal_view(&self, tab: &Tab) -> (usize, usize, i32, i32) {
        let term = self.layout.terminal;
        let rows_fit =
            ((term.bottom - term.top - self.scale(12)) / self.fonts.cell_h.max(1)).max(3) as usize;
        let text_rows = rows_fit;
        let total = tab.grid.total_lines();
        let bottom_top = total.saturating_sub(text_rows);
        let mut top = match tab.scroll_top {
            Some(top) => top.min(bottom_top),
            None => bottom_top,
        };
        // The prompt sits where the output ended, and stays visible.
        if matches!(tab.mode, Mode::Prompt) && tab.scroll_top.is_none() {
            // Two prompt lines: folder/branch, then the typed line.
            let prompt_row = tab.grid.scrollback.len() + tab.grid.cursor_y;
            if prompt_row + 1 >= top + text_rows {
                top = prompt_row + 2 - text_rows.min(prompt_row + 2);
            }
        }
        (
            top,
            text_rows,
            term.left + self.scale(14),
            term.top + self.scale(8),
        )
    }

    fn draw_terminal(&mut self, dc: HDC) {
        let p = self.palette;
        let layout = self.layout.clone();
        fill(dc, &layout.terminal, p.window);
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let (top, text_rows, origin_x, origin_y) = self.terminal_view(tab);
        let total_lines = tab.grid.total_lines();
        let mut pending_dropdown: Option<(i32, Vec<DropItem>, Option<usize>)> = None;
        let needle = if self.find_open {
            self.find_editor.text().to_lowercase()
        } else {
            String::new()
        };
        for row in 0..text_rows {
            let index = top + row;
            if index >= tab.grid.total_lines() {
                break;
            }
            let Some(cells) = tab.grid.line(index) else {
                continue;
            };
            let y = origin_y + row as i32 * self.fonts.cell_h;
            let line_text = if needle.is_empty() {
                String::new()
            } else {
                tab.grid.line_text(index).to_lowercase()
            };
            self.draw_cells(dc, cells, origin_x, y, index, &needle, &line_text);
            // The small time-and-result note at the right of the
            // command line it belongs to.
            if let Some((_, note, failed)) = tab.notes.iter().find(|(line, _, _)| *line == index) {
                let note_w = text_width(dc, self.fonts.mono_small, note);
                let note_x = layout.terminal.right - self.scale(30) - note_w;
                let line_w = tab.grid.line_text(index).chars().count() as i32 * self.fonts.cell_w;
                if note_x > origin_x + line_w + self.scale(16) {
                    fill(
                        dc,
                        &rect(
                            note_x - self.scale(6),
                            y,
                            note_x + note_w + self.scale(4),
                            y + self.fonts.cell_h,
                        ),
                        p.window,
                    );
                    text(
                        dc,
                        self.fonts.mono_small,
                        if *failed { p.danger } else { p.good },
                        note_x,
                        y + self.scale(2),
                        note,
                    );
                }
            }
        }
        // Prompt line, or the typed answer after a plain question, or
        // the cursor where a program left it.
        match &tab.mode {
            Mode::Prompt => {
                let prompt_row = tab.grid.scrollback.len() + tab.grid.cursor_y;
                if prompt_row < top || prompt_row + 1 >= top + text_rows {
                    // Scrolled away from the prompt; nothing to draw.
                    return self.draw_scrollbar(dc, total_lines, top, text_rows);
                }
                let y = origin_y + (prompt_row - top) as i32 * self.fonts.cell_h;
                // First line: folder, and the Git branch when there
                // is one. Second line: > and what is typed.
                let stripped = term::strip_escapes(&tab.prompt);
                let mut lines = stripped.lines();
                let first = lines.next().unwrap_or_default().to_string();
                let (folder_text, git_text) = match first.split_once("  git:") {
                    Some((folder, rest)) => (folder.to_string(), Some(format!("git:{rest}"))),
                    None => (first, None),
                };
                let folder_shown = if folder_text.is_empty() {
                    tab.folder.display().to_string()
                } else {
                    folder_text
                };
                text(dc, self.fonts.mono, p.accent, origin_x, y, &folder_shown);
                if let Some(git) = git_text {
                    let git_x =
                        origin_x + (folder_shown.chars().count() as i32 + 2) * self.fonts.cell_w;
                    text(dc, self.fonts.mono, p.good, git_x, y, &git);
                }
                let y = y + self.fonts.cell_h;
                text(dc, self.fonts.mono_bold, p.accent, origin_x, y, ">");
                let prompt_w = self.fonts.cell_w * 2;
                let typed = tab.editor.text();
                // A long line slides left so the cursor stays visible.
                let room = ((layout.terminal.right - origin_x - prompt_w)
                    / self.fonts.cell_w.max(1))
                .max(10) as usize;
                let skip = tab.editor.cursor().saturating_sub(room.saturating_sub(2));
                // Syntax colours: command, values, switches.
                let chars: Vec<char> = typed.chars().collect();
                for span in interface::classify(&typed, &tab.source.phrases) {
                    if span.end <= skip {
                        continue;
                    }
                    let from = span.start.max(skip);
                    let piece: String = chars[from..span.end].iter().collect();
                    let (font, colour) = match span.kind {
                        SpanKind::Command => (self.fonts.mono_bold, p.text),
                        SpanKind::Argument => (self.fonts.mono, p.argument),
                        SpanKind::Flag => (self.fonts.mono, p.flag),
                        SpanKind::Plain => (self.fonts.mono, p.text),
                    };
                    text(
                        dc,
                        font,
                        colour,
                        origin_x + prompt_w + (from - skip) as i32 * self.fonts.cell_w,
                        y,
                        &piece,
                    );
                }
                // Ghost suggestion from history, faint after the
                // typed text; Right arrow accepts it.
                let ghost = if tab.editor.cursor() == chars.len() && !tab.dropdown_open {
                    interface::ghost(&typed, &tab.source.history)
                } else {
                    None
                };
                if let Some(ghost) = ghost {
                    let ghost_x =
                        origin_x + prompt_w + (chars.len() - skip) as i32 * self.fonts.cell_w;
                    let room_px = layout.terminal.right - ghost_x - self.scale(30);
                    if room_px > self.fonts.cell_w * 4 {
                        let shown: String = ghost
                            .chars()
                            .take((room_px / self.fonts.cell_w.max(1)) as usize)
                            .collect();
                        text(dc, self.fonts.mono, p.dim, ghost_x, y, &shown);
                        let hint = "Right arrow accepts";
                        let hint_x = ghost_x
                            + shown.chars().count() as i32 * self.fonts.cell_w
                            + self.scale(18);
                        if hint_x + text_width(dc, self.fonts.ui_small, hint)
                            < layout.terminal.right - self.scale(30)
                        {
                            text(
                                dc,
                                self.fonts.ui_small,
                                p.dim,
                                hint_x,
                                y + self.scale(3),
                                hint,
                            );
                        }
                    }
                }
                if self.blink_on && self.focused && !self.settings_open {
                    let cursor_x = origin_x
                        + prompt_w
                        + (tab.editor.cursor() - skip) as i32 * self.fonts.cell_w;
                    fill(
                        dc,
                        &rect(
                            cursor_x,
                            y + self.scale(1),
                            cursor_x + self.scale(2),
                            y + self.fonts.cell_h - self.scale(2),
                        ),
                        p.accent,
                    );
                }
                if tab.dropdown_open && !tab.dropdown.is_empty() {
                    pending_dropdown = Some((y, tab.dropdown.clone(), tab.dropdown_at));
                }
            }
            Mode::Answer => {
                let typed = tab.editor.text();
                let row = tab.grid.scrollback.len() + tab.grid.cursor_y;
                if row >= top && row < top + text_rows {
                    let y = origin_y + (row - top) as i32 * self.fonts.cell_h;
                    let x = origin_x + tab.grid.cursor_x as i32 * self.fonts.cell_w;
                    text(dc, self.fonts.mono, p.text, x, y, &typed);
                    if self.blink_on && self.focused {
                        let cursor_x = x + tab.editor.cursor() as i32 * self.fonts.cell_w;
                        fill(
                            dc,
                            &rect(
                                cursor_x,
                                y + self.scale(1),
                                cursor_x + self.scale(2),
                                y + self.fonts.cell_h - self.scale(2),
                            ),
                            p.accent,
                        );
                    }
                }
            }
            Mode::Child | Mode::Busy => {
                if tab.grid.cursor_visible && self.blink_on && self.focused {
                    let row = tab.grid.scrollback.len() + tab.grid.cursor_y;
                    if row >= top && row < top + text_rows {
                        let y = origin_y + (row - top) as i32 * self.fonts.cell_h;
                        let x = origin_x + tab.grid.cursor_x as i32 * self.fonts.cell_w;
                        fill(
                            dc,
                            &rect(
                                x,
                                y + self.fonts.cell_h - self.scale(3),
                                x + self.fonts.cell_w,
                                y + self.fonts.cell_h - self.scale(1),
                            ),
                            p.accent,
                        );
                    }
                }
            }
            Mode::Question { .. } => {}
        }
        self.draw_scrollbar(dc, total_lines, top, text_rows);
        if let Some((y, items, at)) = pending_dropdown {
            self.draw_dropdown(dc, origin_x, y, &items, at);
        }
    }

    fn draw_scrollbar(&self, dc: HDC, total: usize, top: usize, text_rows: usize) {
        let p = self.palette;
        let layout = &self.layout;
        if total > text_rows {
            let track = rect(
                layout.terminal.right - self.scale(10),
                layout.terminal.top + self.scale(6),
                layout.terminal.right - self.scale(4),
                layout.terminal.bottom - self.scale(6),
            );
            let track_h = track.bottom - track.top;
            let thumb_h = (track_h * text_rows as i32 / total as i32).max(self.scale(28));
            let thumb_y =
                track.top + (track_h - thumb_h) * top as i32 / (total - text_rows).max(1) as i32;
            rounded(
                dc,
                &rect(track.left, thumb_y, track.right, thumb_y + thumb_h),
                self.scale(3),
                p.scrollbar,
                p.scrollbar,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_cells(
        &self,
        dc: HDC,
        cells: &[Cell],
        origin_x: i32,
        y: i32,
        line_index: usize,
        needle: &str,
        line_text_lower: &str,
    ) {
        let p = self.palette;
        let tab = self.tab();
        let mut x = origin_x;
        let mut col = 0usize;
        while col < cells.len() {
            let cell = cells[col];
            // Group a run of cells with the same look.
            let mut end = col + 1;
            while end < cells.len()
                && cells[end].fg == cell.fg
                && cells[end].bg == cell.bg
                && cells[end].bold == cell.bold
                && cells[end].dim == cell.dim
                && cells[end].italic == cell.italic
                && cells[end].underline == cell.underline
            {
                end += 1;
            }
            let run: String = cells[col..end]
                .iter()
                .filter(|c| !c.wide_tail)
                .map(|c| c.ch)
                .collect();
            let run_w = (end - col) as i32 * self.fonts.cell_w;
            let mut bg = p.cell_colour(cell.bg, false);
            let mut fg = p.cell_colour(cell.fg, true);
            if cell.dim {
                fg = blend(fg, p.window, 45);
            }
            // Selection and find highlights win over the cell colours.
            let selected = tab
                .and_then(|t| t.selection)
                .is_some_and(|(l1, c1, l2, c2)| {
                    let (l1, c1, l2, c2) = order_selection(l1, c1, l2, c2);
                    (line_index > l1 || (line_index == l1 && end > c1))
                        && (line_index < l2 || (line_index == l2 && col < c2))
                });
            if selected {
                bg = p.selection;
            } else if !needle.is_empty() && line_text_lower.contains(needle) {
                // Mark the matched part of the line.
                if let Some(at) = line_text_lower.find(needle) {
                    let start_col = line_text_lower[..at].chars().count();
                    let end_col = start_col + needle.chars().count();
                    if col < end_col && end > start_col {
                        bg = p.find_hit;
                        fg = rgb(17, 24, 39);
                    }
                }
            }
            if bg != p.window {
                fill(dc, &rect(x, y, x + run_w, y + self.fonts.cell_h), bg);
            }
            if !run.trim().is_empty() {
                let font = match (cell.bold, cell.italic) {
                    (true, true) => self.fonts.mono_bold_italic,
                    (true, false) => self.fonts.mono_bold,
                    (false, true) => self.fonts.mono_italic,
                    (false, false) => self.fonts.mono,
                };
                text(dc, font, fg, x, y, &run);
            }
            if cell.underline {
                line(
                    dc,
                    x,
                    y + self.fonts.cell_h - self.scale(2),
                    x + run_w,
                    y + self.fonts.cell_h - self.scale(2),
                    fg,
                );
            }
            x += run_w;
            col = end;
        }
    }

    fn draw_dropdown(
        &mut self,
        dc: HDC,
        origin_x: i32,
        prompt_y: i32,
        items: &[DropItem],
        selected: Option<usize>,
    ) {
        let p = self.palette;
        let item_h = self.scale(34);
        let width = self.scale(560).min(self.layout.width - self.scale(32));
        let height = item_h * items.len() as i32 + self.scale(30);
        let top = (prompt_y - height - self.scale(8)).max(self.layout.terminal.top + self.scale(8));
        let panel = rect(origin_x, top, origin_x + width, top + height);
        self.layout.dropdown = panel;
        rounded(dc, &panel, self.scale(10), p.panel, p.border);
        for (index, item) in items.iter().enumerate() {
            let y = panel.top + self.scale(6) + index as i32 * item_h;
            if selected == Some(index) {
                rounded(
                    dc,
                    &rect(
                        panel.left + self.scale(6),
                        y,
                        panel.right - self.scale(6),
                        y + item_h,
                    ),
                    self.scale(7),
                    p.hover,
                    p.hover,
                );
            }
            text(
                dc,
                self.fonts.mono_bold,
                p.accent,
                panel.left + self.scale(16),
                y + self.scale(7),
                &item.text,
            );
            let detail_x = panel.left
                + self.scale(16)
                + (item.text.chars().count() as i32 + 2) * self.fonts.cell_w;
            if detail_x < panel.right - self.scale(90) {
                text(
                    dc,
                    self.fonts.ui_small,
                    p.dim,
                    detail_x,
                    y + self.scale(9),
                    &clip_text(&item.detail, 52),
                );
            }
            if let Some(risk) = item.risk {
                if risk != Risk::Safe {
                    let label = risk.label();
                    let colour = if risk == Risk::Critical {
                        p.danger
                    } else {
                        p.caution
                    };
                    let label_w = text_width(dc, self.fonts.ui_small, label);
                    text(
                        dc,
                        self.fonts.ui_small,
                        colour,
                        panel.right - label_w - self.scale(16),
                        y + self.scale(9),
                        label,
                    );
                }
            }
        }
        text(
            dc,
            self.fonts.ui_small,
            p.dim,
            panel.left + self.scale(16),
            panel.bottom - self.scale(22),
            "Tab completes  ·  Up and Down choose  ·  Esc closes",
        );
    }

    fn draw_card(&self, dc: HDC) {
        let p = self.palette;
        let layout = self.layout.clone();
        let Some(tab) = self.tab() else { return };
        let Mode::Question { request, typed } = &tab.mode else {
            return;
        };
        let accent = if request.critical {
            p.danger
        } else {
            p.caution
        };
        rounded(dc, &layout.card, self.scale(12), p.card, accent);
        // Left accent bar.
        fill(
            dc,
            &rect(
                layout.card.left,
                layout.card.top + self.scale(10),
                layout.card.left + self.scale(4),
                layout.card.bottom - self.scale(10),
            ),
            accent,
        );
        let x = layout.card.left + self.scale(22);
        let mut y = layout.card.top + self.scale(16);
        let heading = format!(
            "{}: {}",
            if request.critical {
                "Critical"
            } else {
                "Caution"
            },
            request.title
        );
        text(
            dc,
            self.fonts.ui_bold,
            accent,
            x,
            y,
            &clip_text(&heading, 78),
        );
        y += self.scale(26);
        if let Some(detail) = &request.detail {
            for detail_line in detail.lines().take(2) {
                text(dc, self.fonts.ui, p.dim, x, y, &clip_text(detail_line, 86));
                y += self.scale(20);
            }
        }
        for warning_line in wrap_text(&request.warning, 84).iter().take(3) {
            text(dc, self.fonts.ui, p.text, x, y, warning_line);
            y += self.scale(21);
        }
        if request.admin {
            text(
                dc,
                self.fonts.ui_small,
                p.dim,
                x,
                y,
                "Windows will ask for administrator permission for this one command.",
            );
        }
        // Typed answer, shown as it is typed.
        let answer_y = layout.card.bottom - self.scale(44);
        let prompt = match &request.confirm_word {
            Some(word) => format!("Type {word} to continue, or press Enter to cancel: "),
            None => "Continue? (yes/no): ".to_string(),
        };
        text(dc, self.fonts.mono, p.dim, x, answer_y, &prompt);
        let prompt_w = text_width(dc, self.fonts.mono, &prompt);
        text(
            dc,
            self.fonts.mono_bold,
            p.text,
            x + prompt_w,
            answer_y,
            typed,
        );
        if self.blink_on && self.focused {
            let cursor_x = x + prompt_w + typed.chars().count() as i32 * self.fonts.cell_w;
            fill(
                dc,
                &rect(
                    cursor_x,
                    answer_y + 1,
                    cursor_x + self.scale(2),
                    answer_y + self.fonts.cell_h - 2,
                ),
                accent,
            );
        }
        // Buttons. The safe choice is highlighted.
        let (no_label, yes_label) = match &request.confirm_word {
            Some(word) => ("Cancel".to_string(), format!("Type {word}")),
            None => (
                "No, keep things as they are".to_string(),
                "Yes, continue".to_string(),
            ),
        };
        rounded(dc, &layout.card_no, self.scale(8), p.hover, accent);
        text_centred(
            dc,
            self.fonts.ui_bold,
            p.text,
            &layout.card_no,
            &clip_text(&no_label, 26),
        );
        rounded(dc, &layout.card_yes, self.scale(8), p.panel, p.border);
        text_centred(
            dc,
            self.fonts.ui,
            p.text,
            &layout.card_yes,
            &clip_text(&yes_label, 26),
        );
        text(
            dc,
            self.fonts.ui_small,
            p.dim,
            x,
            layout.card.bottom - self.scale(20),
            "Enter alone means No.",
        );
    }

    fn draw_find_bar(&self, dc: HDC) {
        let p = self.palette;
        let bar = self.layout.find_bar;
        rounded(dc, &bar, self.scale(10), p.panel, p.border);
        draw_search_icon(
            dc,
            &rect(bar.left, bar.top, bar.left + self.scale(38), bar.bottom),
            p.dim,
            self.scale(6),
        );
        let typed = self.find_editor.text();
        let shown = if typed.is_empty() {
            "Find in output".to_string()
        } else {
            typed.clone()
        };
        text(
            dc,
            self.fonts.ui,
            if typed.is_empty() { p.dim } else { p.text },
            bar.left + self.scale(40),
            bar.top + self.scale(11),
            &shown,
        );
        let count = match self.tab() {
            Some(tab) if !typed.is_empty() => {
                let hits = tab.grid.find_lines(&typed).len();
                if hits == 0 {
                    "No matches".to_string()
                } else {
                    format!("{} of {hits}", (self.find_at % hits) + 1)
                }
            }
            _ => String::new(),
        };
        let count_w = text_width(dc, self.fonts.ui_small, &count);
        text(
            dc,
            self.fonts.ui_small,
            p.dim,
            bar.right - count_w - self.scale(44),
            bar.top + self.scale(13),
            &count,
        );
        draw_cross(
            dc,
            &rect(
                bar.right - self.scale(34),
                bar.top + self.scale(8),
                bar.right - self.scale(8),
                bar.bottom - self.scale(8),
            ),
            p.dim,
            self.scale(5),
        );
    }

    /// The Ctrl+R history search: a slim bar above the status bar
    /// with the fragment being typed, and the matching commands
    /// above it, newest first, with when they ran.
    fn draw_history(&mut self, dc: HDC) {
        let p = self.palette;
        let layout = self.layout.clone();
        let Some(search) = self.tab().and_then(|t| t.history_search.clone()) else {
            return;
        };
        let search = &search;
        let matches = search.matches();
        let selected = search.selected();
        let shown = matches.len().min(6);
        // Keep the selected match in view.
        let first = selected
            .saturating_sub(shown.saturating_sub(1))
            .min(matches.len().saturating_sub(shown));
        let bar_h = self.scale(38);
        let bar = rect(
            layout.terminal.left + self.scale(14),
            layout.terminal.bottom - bar_h - self.scale(10),
            layout.terminal.right - self.scale(14),
            layout.terminal.bottom - self.scale(10),
        );
        let row_h = self.scale(30);
        let panel_w = self.scale(760).min(layout.width - self.scale(28));
        let panel = rect(
            bar.left,
            bar.top - self.scale(8) - row_h * shown.max(1) as i32 - self.scale(12),
            bar.left + panel_w,
            bar.top - self.scale(8),
        );
        self.layout.history_bar = bar;
        self.layout.history_panel = panel;
        rounded(dc, &panel, self.scale(10), p.panel, p.border);
        let now = platform::local_time(std::time::SystemTime::now());
        if matches.is_empty() {
            text(
                dc,
                self.fonts.ui,
                p.dim,
                panel.left + self.scale(16),
                panel.top + self.scale(10),
                "No earlier command matches.",
            );
        }
        for (row, entry) in matches.iter().skip(first).take(shown).enumerate() {
            let index = first + row;
            let y = panel.top + self.scale(6) + row as i32 * row_h;
            if index == selected {
                rounded(
                    dc,
                    &rect(
                        panel.left + self.scale(6),
                        y,
                        panel.right - self.scale(6),
                        y + row_h,
                    ),
                    self.scale(7),
                    p.hover,
                    p.hover,
                );
            }
            text(
                dc,
                self.fonts.mono,
                if index == selected { p.accent } else { p.text },
                panel.left + self.scale(16),
                y + self.scale(6),
                &clip_text(&entry.command, 72),
            );
            if let Some(at) = entry.at {
                let when = platform::local_time(
                    std::time::UNIX_EPOCH + Duration::from_secs(at.max(0) as u64),
                );
                let label = interface::history_time_label(when, now);
                let label_w = text_width(dc, self.fonts.ui_small, &label);
                text(
                    dc,
                    self.fonts.ui_small,
                    p.dim,
                    panel.right - label_w - self.scale(16),
                    y + self.scale(8),
                    &label,
                );
            }
        }
        rounded(dc, &bar, self.scale(9), p.panel, p.accent);
        let label = "history search (Ctrl+R):";
        text(
            dc,
            self.fonts.mono,
            p.flag,
            bar.left + self.scale(14),
            bar.top + self.scale(10),
            label,
        );
        let query_x =
            bar.left + self.scale(14) + (label.chars().count() as i32 + 1) * self.fonts.cell_w;
        text(
            dc,
            self.fonts.mono_bold,
            p.text,
            query_x,
            bar.top + self.scale(10),
            &search.query,
        );
        if self.blink_on && self.focused {
            let cursor_x = query_x + search.query.chars().count() as i32 * self.fonts.cell_w;
            fill(
                dc,
                &rect(
                    cursor_x,
                    bar.top + self.scale(9),
                    cursor_x + self.scale(2),
                    bar.bottom - self.scale(9),
                ),
                p.accent,
            );
        }
        let footer = "Enter fills the prompt \u{2014} nothing runs yet  \u{b7}  Up / Down choose  \u{b7}  Esc closes";
        let footer_w = text_width(dc, self.fonts.ui_small, footer);
        if bar.right - footer_w - self.scale(16) > query_x + self.scale(120) {
            text(
                dc,
                self.fonts.ui_small,
                p.dim,
                bar.right - footer_w - self.scale(16),
                bar.top + self.scale(12),
                footer,
            );
        }
    }

    fn draw_settings(&mut self, dc: HDC) {
        let p = self.palette;
        let panel = self.layout.settings_panel;
        fill(dc, &panel, p.panel);
        line(
            dc,
            panel.left,
            panel.top,
            panel.left,
            panel.bottom,
            p.border,
        );
        self.settings_rects.clear();
        let x = panel.left + self.scale(22);
        let right = panel.right - self.scale(22);
        let mut y = panel.top + self.scale(18);
        text(dc, self.fonts.ui_bold, p.text, x, y, "Settings");
        let close = rect(
            right - self.scale(28),
            y - self.scale(2),
            right,
            y + self.scale(26),
        );
        draw_cross(dc, &close, p.dim, self.scale(5));
        self.settings_rects.push((close, "close"));
        y += self.scale(42);

        // Theme.
        text(dc, self.fonts.ui, p.dim, x, y, "Theme");
        y += self.scale(24);
        let seg_w = (right - x) / 3;
        for (index, (label, value)) in [
            ("Dark", "theme-dark"),
            ("Light", "theme-light"),
            ("Follow Windows", "theme-system"),
        ]
        .iter()
        .enumerate()
        {
            let seg = rect(
                x + seg_w * index as i32,
                y,
                x + seg_w * (index as i32 + 1) - self.scale(6),
                y + self.scale(34),
            );
            let chosen = self.config.window_theme == value.trim_start_matches("theme-");
            rounded(
                dc,
                &seg,
                self.scale(8),
                if chosen { p.accent } else { p.hover },
                if chosen { p.accent } else { p.border },
            );
            text_centred(
                dc,
                self.fonts.ui_small,
                if chosen { p.accent_text } else { p.text },
                &seg,
                label,
            );
            self.settings_rects.push((seg, value));
        }
        y += self.scale(52);

        // Text size.
        text(dc, self.fonts.ui, p.dim, x, y, "Text size");
        y += self.scale(24);
        let minus = rect(x, y, x + self.scale(40), y + self.scale(34));
        let plus = rect(right - self.scale(40), y, right, y + self.scale(34));
        rounded(dc, &minus, self.scale(8), p.hover, p.border);
        rounded(dc, &plus, self.scale(8), p.hover, p.border);
        text_centred(dc, self.fonts.ui_bold, p.text, &minus, "−");
        text_centred(dc, self.fonts.ui_bold, p.text, &plus, "+");
        self.settings_rects.push((minus, "size-down"));
        self.settings_rects.push((plus, "size-up"));
        text_centred(
            dc,
            self.fonts.ui,
            p.text,
            &rect(minus.right, y, plus.left, y + self.scale(34)),
            &self.config.window_text_size.to_string(),
        );
        y += self.scale(52);

        // Toggles.
        for (label, value, on) in [
            ("Show the banner in new tabs", "banner", self.config.banner),
            (
                "Keep the font for the next start",
                "keep-font",
                self.config.keep_font,
            ),
        ] {
            text(dc, self.fonts.ui, p.text, x, y + self.scale(4), label);
            let toggle = rect(right - self.scale(48), y, right, y + self.scale(26));
            rounded(
                dc,
                &toggle,
                self.scale(13),
                if on { p.accent } else { p.hover },
                if on { p.accent } else { p.border },
            );
            let knob_x = if on {
                toggle.right - self.scale(24)
            } else {
                toggle.left + self.scale(3)
            };
            // SAFETY: drawing a filled circle in the panel.
            unsafe {
                let brush = CreateSolidBrush(if on { p.accent_text } else { p.dim });
                let old = SelectObject(dc, brush);
                Ellipse(
                    dc,
                    knob_x,
                    toggle.top + self.scale(3),
                    knob_x + self.scale(20),
                    toggle.bottom - self.scale(3),
                );
                SelectObject(dc, old);
                DeleteObject(brush);
            }
            self.settings_rects.push((toggle, value));
            y += self.scale(44);
        }

        y += self.scale(8);
        line(dc, x, y, right, y, p.border);
        y += self.scale(18);
        text(dc, self.fonts.ui, p.text, x, y, "Ask before risky commands");
        y += self.scale(22);
        text(
            dc,
            self.fonts.ui_small,
            p.dim,
            x,
            y,
            "Always on. This cannot be switched off.",
        );
        y += self.scale(44);
        line(dc, x, y, right, y, p.border);
        y += self.scale(18);
        draw_mini_logo(dc, x, y + self.scale(2), self.scale(3));
        text(
            dc,
            self.fonts.ui_bold,
            p.text,
            x + self.scale(52),
            y,
            &format!("{} {}", brand::NAME, crate::VERSION),
        );
        y += self.scale(24);
        text(
            dc,
            self.fonts.ui_small,
            p.dim,
            x,
            y,
            &format!("{} — {}", brand::NAME, brand::TAGLINE),
        );
        y += self.scale(20);
        text(
            dc,
            self.fonts.ui_small,
            p.dim,
            x,
            y,
            "Console face: start with --console.",
        );
    }
}

/// The typed line after choosing a completion candidate: after
/// `help` or `explain` the candidate replaces what followed them;
/// otherwise it replaces the last word being typed.
fn completion_result(typed: &str, candidate: &str) -> String {
    let suffix = if candidate.ends_with(['\\', '/']) {
        ""
    } else {
        " "
    };
    let lead = typed.trim_start();
    let lower = lead.to_lowercase();
    for head in ["help ", "explain "] {
        if lower.starts_with(head) {
            return format!("{}{candidate}{suffix}", &lead[..head.len()]);
        }
    }
    match typed.rfind(char::is_whitespace) {
        Some(at) => format!("{}{candidate}{suffix}", &typed[..=at]),
        None => format!("{candidate}{suffix}"),
    }
}

fn order_selection(l1: usize, c1: usize, l2: usize, c2: usize) -> (usize, usize, usize, usize) {
    if (l1, c1) <= (l2, c2) {
        (l1, c1, l2, c2)
    } else {
        (l2, c2, l1, c1)
    }
}

fn blend(colour: u32, other: u32, percent: u32) -> u32 {
    let mix = |shift: u32| {
        let a = (colour >> shift) & 0xff;
        let b = (other >> shift) & 0xff;
        (a * (100 - percent) + b * percent) / 100
    };
    mix(0) | (mix(8) << 8) | (mix(16) << 16)
}

fn clip_text(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_string()
    } else {
        let kept: String = text.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{kept}…")
    }
}

fn wrap_text(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if !current.is_empty() && current.chars().count() + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

// ---- Small GDI drawing helpers -------------------------------------
// Every helper creates its brush or pen, uses it and deletes it, so
// painting never leaks GDI objects.

fn fill(dc: HDC, area: &RECT, colour: u32) {
    // SAFETY: plain GDI painting with objects deleted before return.
    unsafe {
        let brush = CreateSolidBrush(colour);
        FillRect(dc, area, brush);
        DeleteObject(brush);
    }
}

fn rounded(dc: HDC, area: &RECT, radius: i32, fill_colour: u32, border: u32) {
    // SAFETY: as `fill`.
    unsafe {
        let brush = CreateSolidBrush(fill_colour);
        let pen = CreatePen(0, 1, border);
        let old_brush = SelectObject(dc, brush);
        let old_pen = SelectObject(dc, pen);
        RoundRect(
            dc,
            area.left,
            area.top,
            area.right,
            area.bottom,
            radius * 2,
            radius * 2,
        );
        SelectObject(dc, old_brush);
        SelectObject(dc, old_pen);
        DeleteObject(brush);
        DeleteObject(pen);
    }
}

fn outline(dc: HDC, area: &RECT, colour: u32) {
    // SAFETY: as `fill`.
    unsafe {
        let pen = CreatePen(0, 1, colour);
        let old_pen = SelectObject(dc, pen);
        let old_brush = SelectObject(dc, GetStockObject(5)); // NULL_BRUSH
        Rectangle(dc, area.left, area.top, area.right, area.bottom);
        SelectObject(dc, old_pen);
        SelectObject(dc, old_brush);
        DeleteObject(pen);
    }
}

fn line(dc: HDC, x1: i32, y1: i32, x2: i32, y2: i32, colour: u32) {
    // SAFETY: as `fill`.
    unsafe {
        let pen = CreatePen(0, 1, colour);
        let old = SelectObject(dc, pen);
        MoveToEx(dc, x1, y1, null_mut());
        LineTo(dc, x2, y2);
        SelectObject(dc, old);
        DeleteObject(pen);
    }
}

fn text(dc: HDC, font: HFONT, colour: u32, x: i32, y: i32, value: &str) {
    if value.is_empty() {
        return;
    }
    let wide: Vec<u16> = value.encode_utf16().collect();
    // SAFETY: the string outlives the call.
    unsafe {
        SelectObject(dc, font);
        SetBkMode(dc, 1); // TRANSPARENT
        SetTextColor(dc, colour);
        TextOutW(dc, x, y, wide.as_ptr(), wide.len() as i32);
    }
}

fn text_width(dc: HDC, font: HFONT, value: &str) -> i32 {
    let wide: Vec<u16> = value.encode_utf16().collect();
    let mut extent = windows_sys::Win32::Foundation::SIZE::default();
    // SAFETY: the string outlives the call.
    unsafe {
        SelectObject(dc, font);
        GetTextExtentPoint32W(dc, wide.as_ptr(), wide.len() as i32, &mut extent);
    }
    extent.cx
}

fn text_centred(dc: HDC, font: HFONT, colour: u32, area: &RECT, value: &str) {
    let width = text_width(dc, font, value);
    let mut metrics = TEXTMETRICW::default();
    // SAFETY: plain GDI measuring.
    unsafe {
        SelectObject(dc, font);
        GetTextMetricsW(dc, &mut metrics);
    }
    let x = area.left + ((area.right - area.left) - width) / 2;
    let y = area.top + ((area.bottom - area.top) - metrics.tmHeight) / 2;
    text(dc, font, colour, x, y, value);
}

fn draw_cross(dc: HDC, area: &RECT, colour: u32, size: i32) {
    let cx = (area.left + area.right) / 2;
    let cy = (area.top + area.bottom) / 2;
    line(dc, cx - size, cy - size, cx + size, cy + size, colour);
    line(dc, cx - size, cy + size, cx + size, cy - size, colour);
}

fn draw_folder_icon(dc: HDC, x: i32, y: i32, size: i32, colour: u32) {
    // A small folder: a tab on top of a rounded body.
    fill(
        dc,
        &rect(x, y + size / 5, x + size * 2 / 5, y + size / 2),
        colour,
    );
    rounded(
        dc,
        &rect(x, y + size / 3, x + size, y + size),
        2,
        colour,
        colour,
    );
}

fn draw_search_icon(dc: HDC, area: &RECT, colour: u32, radius: i32) {
    let cx = (area.left + area.right) / 2 - radius / 3;
    let cy = (area.top + area.bottom) / 2 - radius / 3;
    // SAFETY: as `fill`.
    unsafe {
        let pen = CreatePen(0, 2, colour);
        let old_pen = SelectObject(dc, pen);
        let old_brush = SelectObject(dc, GetStockObject(5));
        Ellipse(dc, cx - radius, cy - radius, cx + radius, cy + radius);
        SelectObject(dc, old_brush);
        MoveToEx(dc, cx + radius * 2 / 3, cy + radius * 2 / 3, null_mut());
        LineTo(dc, cx + radius + 4, cy + radius + 4);
        SelectObject(dc, old_pen);
        DeleteObject(pen);
    }
}

fn draw_gear_icon(dc: HDC, area: &RECT, colour: u32, radius: i32) {
    let cx = (area.left + area.right) / 2;
    let cy = (area.top + area.bottom) / 2;
    // Eight spokes and a hub read as a gear at small sizes.
    for step in 0..8 {
        let angle = std::f64::consts::PI * step as f64 / 4.0;
        let x1 = cx + (angle.cos() * radius as f64 * 0.55) as i32;
        let y1 = cy + (angle.sin() * radius as f64 * 0.55) as i32;
        let x2 = cx + (angle.cos() * radius as f64) as i32;
        let y2 = cy + (angle.sin() * radius as f64) as i32;
        line(dc, x1, y1, x2, y2, colour);
    }
    // SAFETY: as `fill`.
    unsafe {
        let brush = CreateSolidBrush(colour);
        let old = SelectObject(dc, brush);
        let hub = radius / 2;
        Ellipse(dc, cx - hub, cy - hub, cx + hub, cy + hub);
        SelectObject(dc, old);
        DeleteObject(brush);
    }
}

/// The pixel ARK mark, small, in its cyan-to-violet run of colour.
/// The same drawing as the banner logo in `ui.rs`.
fn draw_mini_logo(dc: HDC, x: i32, y: i32, pixel: i32) {
    const LOGO: [&str; 5] = [
        ".###. ####. #...#",
        "#...# #...# #..#.",
        "##### ####. ###..",
        "#...# #..#. #..#.",
        "#...# #...# #...#",
    ];
    let from = (95u32, 215u32, 255u32);
    let to = (135u32, 95u32, 255u32);
    for (row, line_text) in LOGO.iter().enumerate() {
        for (col, ch) in line_text.chars().enumerate() {
            if ch != '#' {
                continue;
            }
            let mix = |a: u32, b: u32| (a as i32 + (b as i32 - a as i32) * col as i32 / 16) as u8;
            let colour = rgb(mix(from.0, to.0), mix(from.1, to.1), mix(from.2, to.2));
            fill(
                dc,
                &rect(
                    x + col as i32 * pixel,
                    y + row as i32 * pixel,
                    x + (col as i32 + 1) * pixel - 1,
                    y + (row as i32 + 1) * pixel - 1,
                ),
                colour,
            );
        }
    }
}

impl App {
    /// Takes every waiting message from every tab session.
    fn drain_workers(&mut self) {
        let mut closed_tabs = Vec::new();
        for index in 0..self.tabs.len() {
            while let Ok(message) = self.tabs[index].from_worker.try_recv() {
                match message {
                    ToUi::Output(text) => {
                        if text.contains("\x1b[3J") || text.contains("\x1b[2J") {
                            self.tabs[index].notes.clear();
                            self.tabs[index].pending_note = None;
                        }
                        self.tabs[index].grid.feed(&text);
                    }
                    ToUi::ChildOutput(bytes) => {
                        let text = String::from_utf8_lossy(&bytes);
                        if text.contains("\x1b[3J") || text.contains("\x1b[2J") {
                            self.tabs[index].notes.clear();
                            self.tabs[index].pending_note = None;
                        }
                        self.tabs[index].grid.feed_bytes(&bytes);
                    }
                    ToUi::CommandFinished(duration, outcome) => {
                        let tab = &mut self.tabs[index];
                        if let Some(line) = tab.pending_note.take() {
                            let (note, failed) = interface::timing_note(duration, outcome);
                            tab.notes.retain(|(at, _, _)| *at != line);
                            tab.notes.push((line, note, failed));
                            if tab.notes.len() > 300 {
                                tab.notes.drain(..tab.notes.len() - 300);
                            }
                        }
                    }
                    ToUi::Prompt { prompt, source } => {
                        let tab = &mut self.tabs[index];
                        let keep_text = matches!(tab.mode, Mode::Prompt);
                        tab.prompt = prompt;
                        tab.source = source;
                        tab.mode = Mode::Prompt;
                        if !keep_text {
                            tab.editor = LineEditor::new();
                            tab.dropdown_open = false;
                            tab.dropdown_at = None;
                        }
                        if index == self.active {
                            self.refresh_dropdown();
                        }
                    }
                    ToUi::ReadLine => {
                        self.tabs[index].mode = Mode::Answer;
                        self.tabs[index].editor = LineEditor::new();
                    }
                    ToUi::Confirm(request) => {
                        // The warning also goes into the scroll-back, so
                        // it can be read again after the card is gone.
                        let heading = format!(
                            "\r\n  {}: {}\r\n",
                            if request.critical {
                                "Critical"
                            } else {
                                "Caution"
                            },
                            request.title
                        );
                        let tab = &mut self.tabs[index];
                        tab.grid.feed(&heading);
                        if let Some(detail) = &request.detail {
                            for detail_line in detail.lines() {
                                tab.grid.feed(&format!("  {detail_line}\r\n"));
                            }
                        }
                        tab.grid.feed(&format!("  {}\r\n", request.warning));
                        tab.scroll_top = None;
                        tab.mode = Mode::Question {
                            request,
                            typed: String::new(),
                        };
                    }
                    ToUi::Folder(folder) => {
                        self.tabs[index].folder = folder;
                        if index == self.active {
                            self.refresh_title();
                        }
                    }
                    ToUi::ChildStarted => {
                        self.tabs[index].mode = Mode::Child;
                    }
                    ToUi::ChildEnded => {
                        if matches!(self.tabs[index].mode, Mode::Child) {
                            self.tabs[index].mode = Mode::Busy;
                        }
                    }
                    ToUi::WindowAction(action) => self.window_action(index, &action),
                    ToUi::Error(text) => {
                        self.tabs[index].grid.feed(&format!("\r\n  {text}\r\n"));
                    }
                    ToUi::Closed => {
                        self.tabs[index].closed = true;
                        closed_tabs.push(index);
                    }
                }
            }
        }
        // Close finished tabs from the back so indexes stay valid.
        closed_tabs.sort_unstable();
        closed_tabs.dedup();
        for index in closed_tabs.into_iter().rev() {
            if !self.closing && index < self.tabs.len() {
                self.close_tab(index);
            }
        }
        self.invalidate();
    }

    /// A look change asked for by a command in a tab (`bigger text`,
    /// `theme paper`, and so on).
    fn window_action(&mut self, from_tab: usize, action: &str) {
        let (kind, value) = action.split_once(':').unwrap_or((action, ""));
        match kind {
            "text-size" => {
                if let Ok(size) = value.parse::<i32>() {
                    self.config.window_text_size =
                        size.clamp(config::MIN_TEXT_SIZE, config::MAX_TEXT_SIZE);
                    self.make_fonts();
                    self.apply_grid_size();
                    let patch = ConfigPatch {
                        window_text_size: Some(self.config.window_text_size),
                        ..ConfigPatch::default()
                    };
                    for (index, tab) in self.tabs.iter().enumerate() {
                        if index != from_tab {
                            tab.send(ToWorker::Patch(patch.clone()));
                        }
                    }
                }
            }
            "theme" => {
                let light = value == "paper";
                self.config.theme = value.to_string();
                self.config.window_theme = if light { "light" } else { "dark" }.to_string();
                self.set_light(light);
                let patch = ConfigPatch {
                    theme: Some(value.to_string()),
                    window_theme: Some(self.config.window_theme.clone()),
                    ..ConfigPatch::default()
                };
                for tab in &self.tabs {
                    tab.send(ToWorker::Patch(patch.clone()));
                }
            }
            "window-theme" => {
                self.config.window_theme = value.to_string();
                self.set_light(resolve_light(&self.config));
            }
            "banner" => self.config.banner = value == "on",
            "keep-font" => self.config.keep_font = value == "on",
            "font" => {
                self.font_face = value.to_string();
                self.config.font = value.to_string();
                self.make_fonts();
                self.apply_grid_size();
            }
            "reset-font" => {
                self.font_face = "Cascadia Mono".to_string();
                self.config.font.clear();
                self.config.window_text_size = config::DEFAULT_TEXT_SIZE;
                self.make_fonts();
                self.apply_grid_size();
            }
            "settings-reset" => {
                self.config = Config::default();
                self.font_face = "Cascadia Mono".to_string();
                self.set_light(false);
                self.make_fonts();
                self.apply_grid_size();
            }
            _ => {}
        }
        self.invalidate();
    }

    /// Applies one settings-panel choice.
    fn settings_choice(&mut self, choice: &str) {
        match choice {
            "close" => self.settings_open = false,
            "theme-dark" | "theme-light" | "theme-system" => {
                let value = choice.trim_start_matches("theme-").to_string();
                let light = match value.as_str() {
                    "light" => true,
                    "system" => platform::windows_light_theme().unwrap_or(false),
                    _ => false,
                };
                let theme = if light { "paper" } else { "midnight" }.to_string();
                self.broadcast_patch(ConfigPatch {
                    theme: Some(theme),
                    window_theme: Some(value),
                    ..ConfigPatch::default()
                });
                self.set_light(light);
            }
            "size-up" | "size-down" => {
                let step = if choice == "size-up" { 1 } else { -1 };
                let size = (self.config.window_text_size + step)
                    .clamp(config::MIN_TEXT_SIZE, config::MAX_TEXT_SIZE);
                self.broadcast_patch(ConfigPatch {
                    window_text_size: Some(size),
                    ..ConfigPatch::default()
                });
                self.make_fonts();
                self.apply_grid_size();
            }
            "banner" => {
                let on = !self.config.banner;
                self.banner = on;
                self.broadcast_patch(ConfigPatch {
                    banner: Some(on),
                    ..ConfigPatch::default()
                });
            }
            "keep-font" => {
                let on = !self.config.keep_font;
                self.broadcast_patch(ConfigPatch {
                    keep_font: Some(on),
                    ..ConfigPatch::default()
                });
            }
            _ => {}
        }
        self.invalidate();
    }

    /// Rebuilds the completion dropdown for the typed line.
    fn refresh_dropdown(&mut self) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        if !matches!(tab.mode, Mode::Prompt) {
            return;
        }
        let typed = tab.editor.text();
        let lead = typed.trim_start().to_lowercase();
        let mut items: Vec<DropItem> = Vec::new();
        if lead.chars().count() >= 2 && !lead.ends_with(' ') {
            for phrase in &tab.source.phrases {
                if phrase.to_lowercase().starts_with(&lead) && phrase.to_lowercase() != lead {
                    items.push(DropItem {
                        text: phrase.clone(),
                        detail: self.describe_phrase(phrase),
                        risk: self.phrase_risk(phrase),
                        result: format!("{phrase} "),
                    });
                    if items.len() >= 8 {
                        break;
                    }
                }
            }
            if items.is_empty() {
                // After `help`, group names; after `explain`, commands.
                if let Some(done) = editor::complete(&typed, tab.editor.cursor(), &tab.source, true)
                {
                    if let Some(list) = done.list {
                        for name in list.into_iter().take(8) {
                            let result = completion_result(&typed, &name);
                            items.push(DropItem {
                                detail: self.describe_phrase(&name),
                                risk: self.phrase_risk(&name),
                                text: name,
                                result,
                            });
                        }
                    }
                }
            }
        }
        let tab = &mut self.tabs[self.active];
        tab.dropdown = items;
        tab.dropdown_open = !tab.dropdown.is_empty();
        if tab.dropdown_at.is_some_and(|at| at >= tab.dropdown.len()) {
            tab.dropdown_at = None;
        }
    }

    fn describe_phrase(&self, phrase: &str) -> String {
        let Some(registry) = &self.registry else {
            return String::new();
        };
        let wanted = phrase.to_lowercase();
        for command in &registry.commands {
            if command.name.to_lowercase() == wanted
                || command
                    .patterns
                    .iter()
                    .any(|p| editor::phrase_opening(p).to_lowercase() == wanted)
            {
                return command.summary.clone();
            }
        }
        for group in &registry.groups {
            if group.id == wanted {
                return group.summary.clone();
            }
        }
        String::new()
    }

    fn phrase_risk(&self, phrase: &str) -> Option<Risk> {
        let registry = self.registry.as_ref()?;
        let wanted = phrase.to_lowercase();
        registry
            .commands
            .iter()
            .find(|command| {
                command.name.to_lowercase() == wanted
                    || command
                        .patterns
                        .iter()
                        .any(|p| editor::phrase_opening(p).to_lowercase() == wanted)
            })
            .map(|command| command.risk)
    }

    /// The typed line with its syntax colours, as escape codes for
    /// the grid, so the scroll-back keeps the colours it was typed
    /// with.
    fn coloured_line(tab: &Tab, line: &str) -> String {
        let chars: Vec<char> = line.chars().collect();
        let mut out = String::new();
        let mut at = 0usize;
        for span in interface::classify(line, &tab.source.phrases) {
            if span.start > at {
                out.extend(&chars[at..span.start]);
            }
            let code = match span.kind {
                SpanKind::Command => "\x1b[1m",
                SpanKind::Argument => "\x1b[38;5;221m",
                SpanKind::Flag => "\x1b[38;5;141m",
                SpanKind::Plain => "",
            };
            out.push_str(code);
            out.extend(&chars[span.start..span.end]);
            if !code.is_empty() {
                out.push_str("\x1b[0m");
            }
            at = span.end;
        }
        if at < chars.len() {
            out.extend(&chars[at..]);
        }
        out
    }

    /// Sends the typed line to the session and echoes it into the grid,
    /// as a console would: folder/branch line, then the command line,
    /// which is where its time-and-result note will sit.
    fn commit_line(&mut self) {
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let line = tab.editor.text();
        let prompt = tab.prompt.clone();
        let first = prompt.lines().next().unwrap_or_default().to_string();
        let command_row = tab.grid.scrollback.len() + tab.grid.cursor_y + 1;
        let coloured = Self::coloured_line(tab, &line);
        tab.grid
            .feed(&format!("{first}\r\n\x1b[38;5;81m>\x1b[0m {coloured}\r\n"));
        tab.pending_note = if line.trim().is_empty() {
            None
        } else {
            Some(command_row)
        };
        if matches!(line.trim().to_lowercase().as_str(), "clear" | "cls") {
            tab.notes.clear();
            tab.pending_note = None;
        }
        tab.history_search = None;
        tab.scroll_top = None;
        tab.selection = None;
        tab.dropdown_open = false;
        tab.dropdown_at = None;
        tab.mode = Mode::Busy;
        tab.editor = LineEditor::new();
        tab.send(ToWorker::Line(line));
        self.invalidate();
    }

    fn commit_answer(&mut self) {
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let line = tab.editor.text();
        tab.grid.feed(&format!("{line}\r\n"));
        tab.scroll_top = None;
        tab.mode = Mode::Busy;
        tab.editor = LineEditor::new();
        tab.send(ToWorker::Answer(line));
        self.invalidate();
    }

    fn answer_question(&mut self, agreed: bool) {
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        if !matches!(tab.mode, Mode::Question { .. }) {
            return;
        }
        tab.mode = Mode::Busy;
        tab.send(ToWorker::Confirm(agreed));
        self.invalidate();
    }

    /// The typed answer on a warning card, judged by the same rules as
    /// the console: Enter alone is no; a critical word must match
    /// (letter case does not matter).
    fn typed_answer(&mut self) {
        let agreed = match self.tab().map(|t| &t.mode) {
            Some(Mode::Question { request, typed }) => match &request.confirm_word {
                Some(word) => typed.trim().eq_ignore_ascii_case(word),
                None => crate::risk::is_yes(typed),
            },
            _ => return,
        };
        self.answer_question(agreed);
    }

    fn selected_text(&self) -> Option<String> {
        let tab = self.tab()?;
        let (l1, c1, l2, c2) = order_selection_tuple(tab.selection?);
        let mut lines = Vec::new();
        for line in l1..=l2 {
            let text = tab.grid.line_text(line);
            let chars: Vec<char> = text.chars().collect();
            let from = if line == l1 { c1.min(chars.len()) } else { 0 };
            let to = if line == l2 {
                c2.min(chars.len())
            } else {
                chars.len()
            };
            lines.push(chars[from..to.max(from)].iter().collect::<String>());
        }
        Some(lines.join("\r\n"))
    }

    fn copy_selection(&self) {
        if let Some(text) = self.selected_text() {
            if !text.is_empty() {
                set_clipboard(self.hwnd, &text);
            }
        }
    }

    fn paste(&mut self) {
        let Some(text) = get_clipboard(self.hwnd) else {
            return;
        };
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        match &tab.mode {
            Mode::Child => {
                tab.send(ToWorker::ChildInput(text.into_bytes()));
            }
            Mode::Prompt | Mode::Answer => {
                // One line at a time: line breaks become spaces, so a
                // paste can never run several commands by surprise.
                let one_line = text.replace(['\r', '\n'], " ");
                for c in one_line.chars().filter(|c| !c.is_control()) {
                    let source = tab.source.clone();
                    let mut list = None;
                    tab.editor.key(Key::Char(c), &source, &mut list);
                }
                if matches!(tab.mode, Mode::Prompt) {
                    self.refresh_dropdown();
                }
            }
            Mode::Question { .. } => {
                if let Mode::Question { typed, .. } = &mut tab.mode {
                    typed.push_str(text.trim());
                }
            }
            Mode::Busy => {}
        }
        self.invalidate();
    }

    fn find_step(&mut self, forward: bool) {
        let needle = self.find_editor.text();
        if needle.is_empty() {
            return;
        }
        let (hits, text_rows, total) = {
            let Some(tab) = self.tabs.get(self.active) else {
                return;
            };
            (
                tab.grid.find_lines(&needle),
                self.terminal_view(tab).1,
                tab.grid.total_lines(),
            )
        };
        if hits.is_empty() {
            return;
        }
        if forward {
            self.find_at = (self.find_at + 1) % hits.len();
        } else {
            self.find_at = (self.find_at + hits.len() - 1) % hits.len();
        }
        let line = hits[self.find_at % hits.len()];
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let bottom_top = total.saturating_sub(text_rows);
        tab.scroll_top = Some(line.saturating_sub(text_rows / 2).min(bottom_top));
        self.invalidate();
    }

    /// Scrolls to the current find hit without moving to the next one.
    fn find_jump(&mut self) {
        let needle = self.find_editor.text();
        if needle.is_empty() {
            return;
        }
        let (hits, text_rows, total) = {
            let Some(tab) = self.tabs.get(self.active) else {
                return;
            };
            (
                tab.grid.find_lines(&needle),
                self.terminal_view(tab).1,
                tab.grid.total_lines(),
            )
        };
        if hits.is_empty() {
            return;
        }
        let line = hits[self.find_at % hits.len()];
        if let Some(tab) = self.tabs.get_mut(self.active) {
            let bottom_top = total.saturating_sub(text_rows);
            tab.scroll_top = Some(line.saturating_sub(text_rows / 2).min(bottom_top));
        }
        self.invalidate();
    }
}

fn order_selection_tuple(selection: (usize, usize, usize, usize)) -> (usize, usize, usize, usize) {
    order_selection(selection.0, selection.1, selection.2, selection.3)
}

fn set_clipboard(hwnd: HWND, text: &str) {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: the clipboard block is handed to Windows, which owns it
    // after a successful SetClipboardData.
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return;
        }
        EmptyClipboard();
        let block = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2);
        if !block.is_null() {
            let target = GlobalLock(block) as *mut u16;
            if !target.is_null() {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), target, wide.len());
                GlobalUnlock(block);
                // CF_UNICODETEXT
                SetClipboardData(13, block);
            }
        }
        CloseClipboard();
    }
}

fn get_clipboard(hwnd: HWND) -> Option<String> {
    // SAFETY: the clipboard data is read while the clipboard is open.
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return None;
        }
        let handle = GetClipboardData(13); // CF_UNICODETEXT
        let result = if handle.is_null() {
            None
        } else {
            let pointer = GlobalLock(handle) as *const u16;
            if pointer.is_null() {
                None
            } else {
                let mut length = 0usize;
                while *pointer.add(length) != 0 && length < 1_000_000 {
                    length += 1;
                }
                let slice = std::slice::from_raw_parts(pointer, length);
                let text = String::from_utf16_lossy(slice);
                GlobalUnlock(handle);
                Some(text)
            }
        };
        CloseClipboard();
        result
    }
}

fn key_down(key: i32) -> bool {
    // SAFETY: reading the state of one key.
    unsafe { GetKeyState(key) < 0 }
}

impl App {
    /// Opens the Ctrl+R history search on the active tab, or moves
    /// to the next older match when it is already open.
    fn open_history_search(&mut self) {
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        if !matches!(tab.mode, Mode::Prompt) {
            return;
        }
        if let Some(search) = &mut tab.history_search {
            search.move_down();
        } else {
            let typed = tab.editor.text();
            tab.history_search = Some(HistorySearch::open(
                tab.source.history_timed.clone(),
                &typed,
            ));
            tab.dropdown_open = false;
            tab.dropdown_at = None;
        }
        self.invalidate();
    }

    /// Enter in the history search: fill the prompt, run nothing.
    fn history_choose(&mut self) {
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let Some(search) = tab.history_search.take() else {
            return;
        };
        if let Some(command) = search.chosen() {
            tab.editor.set_text(&command);
        }
        self.refresh_dropdown();
        self.invalidate();
    }

    /// Esc in the history search: put back what was typed before.
    fn history_cancel(&mut self) {
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        if let Some(search) = tab.history_search.take() {
            let original = search.cancelled();
            tab.editor.set_text(&original);
        }
        self.refresh_dropdown();
        self.invalidate();
    }

    /// The right-click menu, drawn by Windows itself.
    fn on_right_click(&mut self, x: i32, y: i32) {
        self.mouse = (x, y);
        if y < self.layout.title_bar.bottom || y >= self.layout.status_bar.top {
            return;
        }
        let (has_selection, at_prompt, can_paste) = match self.tab() {
            Some(tab) => (
                tab.selection.is_some(),
                matches!(tab.mode, Mode::Prompt),
                matches!(tab.mode, Mode::Prompt | Mode::Answer | Mode::Child),
            ),
            None => return,
        };
        let items = MenuAction::menu(has_selection, at_prompt, can_paste);
        // SAFETY: a popup menu owned by this call; every label string
        // outlives it, and the menu is destroyed before returning.
        let chosen = unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            let mut labels: Vec<Vec<u16>> = Vec::new();
            for (index, item) in items.iter().enumerate() {
                match item {
                    None => {
                        AppendMenuW(menu, MF_SEPARATOR, 0, null());
                    }
                    Some((action, enabled)) => {
                        let label = wide(action.label());
                        let flags = MF_STRING | if *enabled { 0 } else { MF_GRAYED };
                        AppendMenuW(menu, flags, index + 1, label.as_ptr());
                        labels.push(label);
                    }
                }
            }
            let mut point = POINT { x, y };
            ClientToScreen(self.hwnd, &mut point);
            let picked = TrackPopupMenu(
                menu,
                TPM_LEFTALIGN | TPM_RETURNCMD,
                point.x,
                point.y,
                0,
                self.hwnd,
                null(),
            );
            DestroyMenu(menu);
            picked
        };
        if chosen <= 0 {
            self.invalidate();
            return;
        }
        let Some(Some((action, _))) = items.get(chosen as usize - 1) else {
            return;
        };
        match action {
            MenuAction::Copy => self.copy_selection(),
            MenuAction::Paste => self.paste(),
            MenuAction::SelectAll => {
                if let Some(tab) = self.tab_mut() {
                    let total = tab.grid.total_lines();
                    if total > 0 {
                        tab.selection = Some((0, 0, total - 1, tab.grid.cols));
                    }
                }
            }
            MenuAction::Clear => {
                if let Some(tab) = self.tab_mut() {
                    tab.editor.set_text("clear");
                }
                self.commit_line();
                return;
            }
            MenuAction::Find => self.find_open = true,
            MenuAction::HistorySearch => {
                self.open_history_search();
                return;
            }
            MenuAction::NewTab => {
                let folder = self
                    .tab()
                    .map(|t| t.folder.clone())
                    .unwrap_or_else(|| self.start_folder.clone());
                self.new_tab(folder);
                return;
            }
            MenuAction::CloseTab => {
                self.close_tab(self.active);
                return;
            }
        }
        self.invalidate();
    }

    fn on_char(&mut self, c: char) {
        if self.tab().is_some_and(|t| t.history_search.is_some()) {
            if let Some(tab) = self.tab_mut() {
                if let Some(search) = &mut tab.history_search {
                    search.type_char(c);
                }
            }
            self.invalidate();
            return;
        }
        if self.find_open {
            if !c.is_control() {
                let source = CompletionSource::default();
                let mut list = None;
                self.find_editor.key(Key::Char(c), &source, &mut list);
                self.find_at = 0;
                self.find_jump();
                self.invalidate();
            }
            return;
        }
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        match &mut tab.mode {
            Mode::Child => {
                if !c.is_control() || c == '\t' {
                    let mut bytes = [0u8; 4];
                    tab.send(ToWorker::ChildInput(
                        c.encode_utf8(&mut bytes).as_bytes().to_vec(),
                    ));
                }
            }
            Mode::Prompt | Mode::Answer => {
                if !c.is_control() {
                    let source = tab.source.clone();
                    let mut list = None;
                    tab.editor.key(Key::Char(c), &source, &mut list);
                    tab.scroll_top = None;
                    if matches!(tab.mode, Mode::Prompt) {
                        self.refresh_dropdown();
                    }
                }
            }
            Mode::Question { typed, .. } => {
                if !c.is_control() && typed.chars().count() < 64 {
                    typed.push(c);
                }
            }
            Mode::Busy => {}
        }
        self.invalidate();
    }

    fn on_key(&mut self, vk: u16) {
        let ctrl = key_down(VK_CONTROL as i32);
        let shift = key_down(VK_SHIFT as i32);
        // Window-wide keys first.
        match (ctrl, shift, vk) {
            (true, true, 0x54) => {
                // Ctrl+Shift+T: new tab in the same folder.
                let folder = self
                    .tab()
                    .map(|t| t.folder.clone())
                    .unwrap_or_else(|| self.start_folder.clone());
                self.new_tab(folder);
                return;
            }
            (true, true, 0x57) => {
                // Ctrl+Shift+W: close tab.
                self.close_tab(self.active);
                return;
            }
            (true, _, 0x46) => {
                // Ctrl+F: find.
                self.find_open = true;
                self.invalidate();
                return;
            }
            (true, _, 0xBC) => {
                // Ctrl+,: settings.
                self.settings_open = !self.settings_open;
                self.invalidate();
                return;
            }
            (true, _, 0x09) => {
                // Ctrl+Tab: next tab.
                if !self.tabs.is_empty() {
                    self.active = (self.active + 1) % self.tabs.len();
                    self.apply_grid_size();
                    self.refresh_title();
                    self.invalidate();
                }
                return;
            }
            (true, _, 0x56) => {
                self.paste();
                return;
            }
            (true, true, 0x43) => {
                self.copy_selection();
                return;
            }
            _ => {}
        }
        if ctrl && (0x31..=0x39).contains(&vk) {
            let index = (vk - 0x31) as usize;
            if index < self.tabs.len() {
                self.active = index;
                self.apply_grid_size();
                self.refresh_title();
                self.invalidate();
            }
            return;
        }
        if ctrl && vk == 0x52 && !self.find_open && !self.settings_open {
            // Ctrl+R: search earlier commands.
            self.open_history_search();
            return;
        }
        if self.tab().is_some_and(|t| t.history_search.is_some()) {
            match vk {
                VK_RETURN => self.history_choose(),
                VK_ESCAPE => self.history_cancel(),
                VK_BACK => {
                    if let Some(tab) = self.tab_mut() {
                        if let Some(search) = &mut tab.history_search {
                            search.backspace();
                        }
                    }
                    self.invalidate();
                }
                VK_UP => {
                    if let Some(tab) = self.tab_mut() {
                        if let Some(search) = &mut tab.history_search {
                            search.move_up();
                        }
                    }
                    self.invalidate();
                }
                VK_DOWN => {
                    if let Some(tab) = self.tab_mut() {
                        if let Some(search) = &mut tab.history_search {
                            search.move_down();
                        }
                    }
                    self.invalidate();
                }
                _ => {}
            }
            return;
        }
        if self.find_open {
            match vk {
                VK_ESCAPE => {
                    self.find_open = false;
                    if let Some(tab) = self.tab_mut() {
                        tab.scroll_top = None;
                    }
                }
                VK_RETURN => self.find_step(!shift),
                VK_BACK => {
                    let source = CompletionSource::default();
                    let mut list = None;
                    self.find_editor.key(Key::Backspace, &source, &mut list);
                }
                VK_DELETE => {
                    let source = CompletionSource::default();
                    let mut list = None;
                    self.find_editor.key(Key::Delete, &source, &mut list);
                }
                VK_LEFT => {
                    let source = CompletionSource::default();
                    let mut list = None;
                    self.find_editor.key(Key::Left, &source, &mut list);
                }
                VK_RIGHT => {
                    let source = CompletionSource::default();
                    let mut list = None;
                    self.find_editor.key(Key::Right, &source, &mut list);
                }
                _ => {}
            }
            self.invalidate();
            return;
        }
        if self.settings_open && vk == VK_ESCAPE {
            self.settings_open = false;
            self.invalidate();
            return;
        }
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        match &mut tab.mode {
            Mode::Child => {
                let bytes: Option<Vec<u8>> = if ctrl && (0x41..=0x5a).contains(&vk) {
                    // Ctrl+letter, including Ctrl+C.
                    if vk == 0x43 {
                        platform::note_interrupt();
                    }
                    Some(vec![(vk - 0x40) as u8])
                } else {
                    match vk {
                        VK_RETURN => Some(b"\r".to_vec()),
                        VK_BACK => Some(vec![0x7f]),
                        VK_TAB => Some(b"\t".to_vec()),
                        VK_ESCAPE => Some(vec![0x1b]),
                        VK_UP => Some(b"\x1b[A".to_vec()),
                        VK_DOWN => Some(b"\x1b[B".to_vec()),
                        VK_RIGHT => Some(b"\x1b[C".to_vec()),
                        VK_LEFT => Some(b"\x1b[D".to_vec()),
                        VK_HOME => Some(b"\x1b[H".to_vec()),
                        VK_END => Some(b"\x1b[F".to_vec()),
                        VK_DELETE => Some(b"\x1b[3~".to_vec()),
                        VK_PRIOR => Some(b"\x1b[5~".to_vec()),
                        VK_NEXT => Some(b"\x1b[6~".to_vec()),
                        _ if (VK_F1..VK_F1 + 12).contains(&vk) => {
                            let n = vk - VK_F1 + 1;
                            Some(format!("\x1b[{n}~").into_bytes())
                        }
                        _ => None,
                    }
                };
                if let Some(bytes) = bytes {
                    tab.send(ToWorker::ChildInput(bytes));
                }
            }
            Mode::Question { typed, .. } => match vk {
                VK_RETURN => self.typed_answer(),
                VK_ESCAPE => self.answer_question(false),
                VK_BACK => {
                    typed.pop();
                }
                _ => {}
            },
            Mode::Prompt | Mode::Answer => {
                let is_prompt = matches!(tab.mode, Mode::Prompt);
                if ctrl && vk == 0x43 {
                    // Ctrl+C: copy when something is selected, else
                    // throw the typed line away.
                    if tab.selection.is_some() {
                        self.copy_selection();
                    } else {
                        let line = tab.editor.text();
                        if is_prompt {
                            let first = tab.prompt.lines().next().unwrap_or_default().to_string();
                            tab.grid.feed(&format!("{first}\r\n> {line}^C\r\n"));
                        } else {
                            tab.grid.feed(&format!("{line}^C\r\n"));
                            tab.send(ToWorker::Answer(String::new()));
                            tab.mode = Mode::Busy;
                        }
                        tab.editor = LineEditor::new();
                        tab.dropdown_open = false;
                        tab.dropdown_at = None;
                        platform::note_interrupt();
                    }
                    self.invalidate();
                    return;
                }
                match vk {
                    VK_RETURN => {
                        if is_prompt && tab.dropdown_open && tab.dropdown_at.is_some() {
                            self.complete_selected();
                        } else if is_prompt {
                            self.commit_line();
                        } else {
                            self.commit_answer();
                        }
                    }
                    VK_TAB if is_prompt => {
                        if tab.dropdown_open && tab.dropdown_at.is_some() {
                            self.complete_selected();
                        } else {
                            let source = tab.source.clone();
                            let mut list = None;
                            tab.editor.key(Key::Tab, &source, &mut list);
                            self.refresh_dropdown();
                        }
                    }
                    VK_ESCAPE => {
                        if tab.dropdown_open {
                            tab.dropdown_open = false;
                            tab.dropdown_at = None;
                        } else {
                            let source = tab.source.clone();
                            let mut list = None;
                            tab.editor.key(Key::Clear, &source, &mut list);
                        }
                    }
                    VK_UP if is_prompt && tab.dropdown_open => {
                        let count = tab.dropdown.len();
                        tab.dropdown_at = Some(match tab.dropdown_at {
                            None => count - 1,
                            Some(0) => count - 1,
                            Some(at) => at - 1,
                        });
                    }
                    VK_DOWN if is_prompt && tab.dropdown_open => {
                        let count = tab.dropdown.len();
                        tab.dropdown_at = Some(match tab.dropdown_at {
                            None => 0,
                            Some(at) => (at + 1) % count,
                        });
                    }
                    VK_PRIOR | VK_NEXT => {
                        self.scroll_by(if vk == VK_PRIOR { -10 } else { 10 });
                    }
                    VK_RIGHT
                        if is_prompt
                            && tab.editor.cursor() == tab.editor.text().chars().count()
                            && interface::ghost(&tab.editor.text(), &tab.source.history)
                                .is_some() =>
                    {
                        let typed = tab.editor.text();
                        if let Some(ghost) = interface::ghost(&typed, &tab.source.history) {
                            tab.editor.set_text(&format!("{typed}{ghost}"));
                        }
                        self.refresh_dropdown();
                    }
                    _ => {
                        let key = match vk {
                            VK_BACK => Some(Key::Backspace),
                            VK_DELETE => Some(Key::Delete),
                            VK_LEFT => Some(Key::Left),
                            VK_RIGHT => Some(Key::Right),
                            VK_HOME => Some(Key::Home),
                            VK_END => Some(Key::End),
                            VK_UP => Some(Key::Up),
                            VK_DOWN => Some(Key::Down),
                            0x41 if ctrl => Some(Key::Home),
                            0x45 if ctrl => Some(Key::End),
                            0x55 if ctrl => Some(Key::Clear),
                            _ => None,
                        };
                        if let Some(key) = key {
                            let source = tab.source.clone();
                            let mut list = None;
                            tab.editor.key(key, &source, &mut list);
                            if is_prompt {
                                self.refresh_dropdown();
                            }
                        }
                    }
                }
            }
            Mode::Busy => {
                if ctrl && vk == 0x43 {
                    platform::note_interrupt();
                }
                if vk == VK_PRIOR {
                    self.scroll_by(-10);
                }
                if vk == VK_NEXT {
                    self.scroll_by(10);
                }
            }
        }
        self.invalidate();
    }

    fn complete_selected(&mut self) {
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let Some(at) = tab.dropdown_at else { return };
        let Some(item) = tab.dropdown.get(at) else {
            return;
        };
        let text = item.result.clone();
        let source = tab.source.clone();
        let mut list = None;
        tab.editor.key(Key::Clear, &source, &mut list);
        for c in text.chars() {
            tab.editor.key(Key::Char(c), &source, &mut list);
        }
        tab.dropdown_open = false;
        tab.dropdown_at = None;
        self.refresh_dropdown();
        self.invalidate();
    }

    fn scroll_by(&mut self, lines: i32) {
        let bottom_top = {
            let Some(tab) = self.tabs.get(self.active) else {
                return;
            };
            tab.grid
                .total_lines()
                .saturating_sub(self.terminal_view(tab).1)
        };
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let current = tab.scroll_top.unwrap_or(bottom_top) as i32;
        let next = (current + lines).clamp(0, bottom_top as i32) as usize;
        tab.scroll_top = if next >= bottom_top { None } else { Some(next) };
        self.invalidate();
    }

    /// The history line and column under a point in the terminal.
    fn cell_at(&self, x: i32, y: i32) -> Option<(usize, usize)> {
        let tab = self.tab()?;
        let (top, text_rows, origin_x, origin_y) = self.terminal_view(tab);
        if y < origin_y {
            return None;
        }
        let row = ((y - origin_y) / self.fonts.cell_h.max(1)) as usize;
        if row >= text_rows {
            return None;
        }
        let col = ((x - origin_x).max(0) / self.fonts.cell_w.max(1)) as usize;
        Some((top + row, col.min(tab.grid.cols)))
    }

    fn on_mouse_down(&mut self, x: i32, y: i32) {
        self.mouse = (x, y);
        let layout = self.layout.clone();
        // Window buttons.
        if inside(&layout.close, x, y) {
            // SAFETY: closing our own window.
            unsafe { DestroyWindow(self.hwnd) };
            return;
        }
        if inside(&layout.minimise, x, y) {
            // SAFETY: minimising our own window.
            unsafe { ShowWindow(self.hwnd, SW_MINIMIZE) };
            return;
        }
        if inside(&layout.maximise, x, y) {
            // SAFETY: maximising or restoring our own window.
            unsafe {
                if IsZoomed(self.hwnd) != 0 {
                    ShowWindow(self.hwnd, SW_RESTORE);
                } else {
                    ShowWindow(self.hwnd, SW_MAXIMIZE);
                }
            }
            return;
        }
        if inside(&layout.settings_button, x, y) {
            self.settings_open = !self.settings_open;
            self.invalidate();
            return;
        }
        if inside(&layout.find_button, x, y) {
            self.find_open = !self.find_open;
            self.invalidate();
            return;
        }
        if inside(&layout.new_tab, x, y) {
            let folder = self
                .tab()
                .map(|t| t.folder.clone())
                .unwrap_or_else(|| self.start_folder.clone());
            self.new_tab(folder);
            return;
        }
        for (index, (tab_rect, close_rect)) in layout.tabs.iter().enumerate() {
            if inside(close_rect, x, y) {
                self.close_tab(index);
                return;
            }
            if inside(tab_rect, x, y) {
                self.active = index;
                self.apply_grid_size();
                self.refresh_title();
                self.invalidate();
                return;
            }
        }
        if self.settings_open {
            for (area, choice) in self.settings_rects.clone() {
                if inside(&area, x, y) {
                    self.settings_choice(choice);
                    return;
                }
            }
            if inside(&layout.settings_panel, x, y) {
                return;
            }
            self.settings_open = false;
            self.invalidate();
            return;
        }
        if self.find_open && inside(&layout.find_bar, x, y) {
            if x > layout.find_bar.right - self.scale(40) {
                self.find_open = false;
                if let Some(tab) = self.tab_mut() {
                    tab.scroll_top = None;
                }
            }
            self.invalidate();
            return;
        }
        // Warning card buttons.
        if let Some(tab) = self.tab() {
            if let Mode::Question { request, .. } = &tab.mode {
                if inside(&layout.card_no, x, y) {
                    self.answer_question(false);
                    return;
                }
                if inside(&layout.card_yes, x, y) {
                    if request.confirm_word.is_some() {
                        // A critical command still needs its typed word;
                        // the button only points at the typing line.
                        self.invalidate();
                    } else {
                        self.answer_question(true);
                    }
                    return;
                }
                if inside(&layout.card, x, y) {
                    return;
                }
            }
        }
        // History search matches.
        if self.tab().is_some_and(|t| t.history_search.is_some())
            && inside(&layout.history_panel, x, y)
        {
            let row_h = self.scale(30);
            let row = ((y - layout.history_panel.top - self.scale(6)) / row_h).max(0) as usize;
            if let Some(tab) = self.tab_mut() {
                if let Some(search) = &mut tab.history_search {
                    // Rows are drawn from the first visible match.
                    let matches = search.matches().len();
                    let shown = matches.min(6);
                    let first = search
                        .selected()
                        .saturating_sub(shown.saturating_sub(1))
                        .min(matches.saturating_sub(shown));
                    for _ in 0..(first + row).saturating_sub(search.selected()) {
                        search.move_down();
                    }
                    for _ in 0..search.selected().saturating_sub(first + row) {
                        search.move_up();
                    }
                }
            }
            self.history_choose();
            return;
        }
        // Completion dropdown.
        if let Some(tab) = self.tab() {
            if tab.dropdown_open && inside(&layout.dropdown, x, y) {
                let item_h = self.scale(34);
                let index = ((y - layout.dropdown.top - self.scale(6)) / item_h).max(0) as usize;
                if index < tab.dropdown.len() {
                    if let Some(tab) = self.tab_mut() {
                        tab.dropdown_at = Some(index);
                    }
                    self.complete_selected();
                }
                return;
            }
        }
        // Scrollbar.
        if x >= layout.terminal.right - self.scale(14) && inside(&layout.terminal, x, y) {
            self.scrollbar_drag = Some(y);
            self.scrollbar_to(y);
            // SAFETY: capturing the mouse for the drag.
            unsafe { SetCapture(self.hwnd) };
            return;
        }
        // Start a text selection.
        if inside(&layout.terminal, x, y) {
            if let Some((line, col)) = self.cell_at(x, y) {
                if let Some(tab) = self.tab_mut() {
                    tab.selection = Some((line, col, line, col));
                }
                self.selecting = true;
                // SAFETY: capturing the mouse for the drag.
                unsafe { SetCapture(self.hwnd) };
            }
        }
        self.invalidate();
    }

    fn scrollbar_to(&mut self, y: i32) {
        let term = self.layout.terminal;
        let (text_rows, total) = {
            let Some(tab) = self.tabs.get(self.active) else {
                return;
            };
            (self.terminal_view(tab).1, tab.grid.total_lines())
        };
        if total <= text_rows {
            return;
        }
        let track_top = term.top + self.scale(6);
        let track_h = (term.bottom - term.top - self.scale(12)).max(1);
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let fraction = ((y - track_top) as f64 / track_h as f64).clamp(0.0, 1.0);
        let bottom_top = total - text_rows;
        let top = (fraction * bottom_top as f64).round() as usize;
        tab.scroll_top = if top >= bottom_top { None } else { Some(top) };
        self.invalidate();
    }

    fn on_mouse_move(&mut self, x: i32, y: i32) {
        self.mouse = (x, y);
        if self.scrollbar_drag.is_some() {
            self.scrollbar_to(y);
            return;
        }
        if self.selecting {
            if let Some((line, col)) = self.cell_at(x, y) {
                if let Some(tab) = self.tab_mut() {
                    if let Some((l1, c1, _, _)) = tab.selection {
                        tab.selection = Some((l1, c1, line, col));
                    }
                }
            }
        }
        self.invalidate();
    }

    fn on_mouse_up(&mut self) {
        if self.selecting || self.scrollbar_drag.is_some() {
            // SAFETY: releasing the mouse capture taken on mouse-down.
            unsafe { ReleaseCapture() };
        }
        self.selecting = false;
        self.scrollbar_drag = None;
        // A click without a drag clears the selection.
        if let Some(tab) = self.tab_mut() {
            if let Some((l1, c1, l2, c2)) = tab.selection {
                if l1 == l2 && c1 == c2 {
                    tab.selection = None;
                }
            }
        }
        self.invalidate();
    }

    fn on_wheel(&mut self, delta: i32) {
        let lines = if delta > 0 { -3 } else { 3 };
        self.scroll_by(lines);
    }
}

/// The window procedure. The App lives in the window's user data.
unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: the App pointer is set at creation and removed at
    // destruction; messages before that go to the default procedure.
    unsafe {
        if message == windows_sys::Win32::UI::WindowsAndMessaging::WM_CREATE {
            let create = &*(lparam as *const CREATESTRUCTW);
            let app = create.lpCreateParams as *mut App;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, app as isize);
            let app = &mut *app;
            app.hwnd = hwnd;
            app.dpi = GetDpiForWindow(hwnd).max(96);
            app.compute_layout();
            app.make_fonts();
            app.apply_dwm();
            // Rounded corners need the frame extended a little.
            let margins = windows_sys::Win32::UI::Controls::MARGINS {
                cxLeftWidth: 0,
                cxRightWidth: 0,
                cyTopHeight: 1,
                cyBottomHeight: 0,
            };
            windows_sys::Win32::Graphics::Dwm::DwmExtendFrameIntoClientArea(hwnd, &margins);
            SetTimer(hwnd, TIMER_BLINK, 530, None);
            let folder = app.start_folder.clone();
            app.new_tab(folder);
            return 0;
        }
        let app_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App;
        if app_ptr.is_null() {
            return DefWindowProcW(hwnd, message, wparam, lparam);
        }
        let app = &mut *app_ptr;
        match message {
            WM_NCCALCSIZE => {
                if wparam != 0 {
                    // The client area is the whole window; the title
                    // bar is drawn by the app. When maximised, keep
                    // the usual frame inset so nothing is cut off.
                    if IsZoomed(hwnd) != 0 {
                        let params = &mut *(lparam as *mut NCCALCSIZE_PARAMS);
                        let frame = windows_sys::Win32::UI::WindowsAndMessaging::GetSystemMetrics(
                            SM_CXFRAME,
                        )
                            + windows_sys::Win32::UI::WindowsAndMessaging::GetSystemMetrics(
                                SM_CXPADDEDBORDER,
                            );
                        params.rgrc[0].left += frame;
                        params.rgrc[0].right -= frame;
                        params.rgrc[0].bottom -= frame;
                        params.rgrc[0].top += frame;
                    }
                    return 0;
                }
                DefWindowProcW(hwnd, message, wparam, lparam)
            }
            WM_NCHITTEST => {
                let x = (lparam & 0xffff) as i16 as i32;
                let y = ((lparam >> 16) & 0xffff) as i16 as i32;
                let mut window_rect = RECT::default();
                GetWindowRect(hwnd, &mut window_rect);
                let cx = x - window_rect.left;
                let cy = y - window_rect.top;
                app.compute_layout();
                let layout = &app.layout;
                if IsZoomed(hwnd) == 0 {
                    let edge = app.scale(7);
                    let left = cx < edge;
                    let right = cx >= layout.width - edge;
                    let top = cy < edge;
                    let bottom = cy >= layout.height - edge;
                    return match (left, right, top, bottom) {
                        (true, _, true, _) => HTTOPLEFT as LRESULT,
                        (_, true, true, _) => HTTOPRIGHT as LRESULT,
                        (true, _, _, true) => HTBOTTOMLEFT as LRESULT,
                        (_, true, _, true) => HTBOTTOMRIGHT as LRESULT,
                        (true, ..) => HTLEFT as LRESULT,
                        (_, true, ..) => HTRIGHT as LRESULT,
                        (_, _, true, _) => HTTOP as LRESULT,
                        (_, _, _, true) => HTBOTTOM as LRESULT,
                        _ => {
                            if cy < layout.title_bar.bottom
                                && !inside(&layout.new_tab, cx, cy)
                                && !inside(&layout.find_button, cx, cy)
                                && !inside(&layout.settings_button, cx, cy)
                                && !inside(&layout.minimise, cx, cy)
                                && !inside(&layout.maximise, cx, cy)
                                && !inside(&layout.close, cx, cy)
                                && !layout.tabs.iter().any(|(tab, _)| inside(tab, cx, cy))
                            {
                                HTCAPTION as LRESULT
                            } else {
                                HTCLIENT as LRESULT
                            }
                        }
                    };
                }
                if cy < layout.title_bar.bottom
                    && !inside(&layout.new_tab, cx, cy)
                    && !inside(&layout.find_button, cx, cy)
                    && !inside(&layout.settings_button, cx, cy)
                    && !inside(&layout.minimise, cx, cy)
                    && !inside(&layout.maximise, cx, cy)
                    && !inside(&layout.close, cx, cy)
                    && !layout.tabs.iter().any(|(tab, _)| inside(tab, cx, cy))
                {
                    HTCAPTION as LRESULT
                } else {
                    HTCLIENT as LRESULT
                }
            }
            WM_GETMINMAXINFO => {
                let info = &mut *(lparam as *mut MINMAXINFO);
                info.ptMinTrackSize.x = app.scale(720);
                info.ptMinTrackSize.y = app.scale(440);
                0
            }
            WM_SIZE => {
                app.compute_layout();
                app.apply_grid_size();
                app.invalidate();
                0
            }
            WM_DPICHANGED => {
                app.dpi = (wparam & 0xffff) as u32;
                let suggested = &*(lparam as *const RECT);
                SetWindowPos(
                    hwnd,
                    null_mut(),
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    SWP_NOZORDER,
                );
                app.make_fonts();
                app.compute_layout();
                app.apply_grid_size();
                app.invalidate();
                0
            }
            WM_SETTINGCHANGE => {
                if app.config.window_theme == "system" {
                    app.set_light(resolve_light(&app.config));
                }
                0
            }
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                app.paint();
                0
            }
            WM_TIMER => {
                app.blink_on = !app.blink_on;
                app.invalidate();
                0
            }
            WM_TAB_EVENT => {
                app.drain_workers();
                0
            }
            WM_SETFOCUS => {
                app.focused = true;
                app.invalidate();
                0
            }
            WM_KILLFOCUS => {
                app.focused = false;
                app.invalidate();
                0
            }
            WM_CHAR => {
                if let Some(c) = char::from_u32(wparam as u32) {
                    app.on_char(c);
                }
                0
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                // Alt+F4 and Alt+Space belong to Windows.
                if message == WM_SYSKEYDOWN && (wparam == 0x73 || wparam == 0x20) {
                    return DefWindowProcW(hwnd, message, wparam, lparam);
                }
                app.on_key(wparam as u16);
                0
            }
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                let x = (lparam & 0xffff) as i16 as i32;
                let y = ((lparam >> 16) & 0xffff) as i16 as i32;
                app.compute_layout();
                app.on_mouse_down(x, y);
                0
            }
            WM_RBUTTONDOWN => {
                let x = (lparam & 0xffff) as i16 as i32;
                let y = ((lparam >> 16) & 0xffff) as i16 as i32;
                app.compute_layout();
                app.on_right_click(x, y);
                0
            }
            WM_MOUSEMOVE => {
                let x = (lparam & 0xffff) as i16 as i32;
                let y = ((lparam >> 16) & 0xffff) as i16 as i32;
                let mut track = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut track);
                app.on_mouse_move(x, y);
                0
            }
            WM_MOUSELEAVE => {
                app.mouse = (-1, -1);
                app.invalidate();
                0
            }
            WM_LBUTTONUP => {
                app.on_mouse_up();
                0
            }
            WM_MOUSEWHEEL => {
                let delta = ((wparam >> 16) & 0xffff) as i16 as i32;
                app.on_wheel(delta);
                0
            }
            WM_SETCURSOR => {
                let mut point = POINT::default();
                GetCursorPos(&mut point);
                let mut window_rect = RECT::default();
                GetWindowRect(hwnd, &mut window_rect);
                let cy = point.y - window_rect.top;
                let in_terminal = cy > app.layout.terminal.top
                    && cy < app.layout.terminal.bottom
                    && !app.settings_open;
                let cursor: HCURSOR = windows_sys::Win32::UI::WindowsAndMessaging::LoadCursorW(
                    null_mut(),
                    if in_terminal { IDC_IBEAM } else { IDC_ARROW },
                );
                windows_sys::Win32::UI::WindowsAndMessaging::SetCursor(cursor);
                1
            }
            WM_NCLBUTTONDBLCLK => DefWindowProcW(hwnd, message, wparam, lparam),
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                app.closing = true;
                app.save_settings_fallback();
                for tab in &app.tabs {
                    tab.send(ToWorker::Close);
                }
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(app_ptr));
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, message, wparam, lparam),
        }
    }
}

/// Running one child program under a pseudo-console, so CMD,
/// PowerShell and interactive programs behave inside the tab exactly
/// as they do in a console window, colours included.
mod conpty {
    use super::*;

    struct OwnedHandle(HANDLE);
    impl Drop for OwnedHandle {
        fn drop(&mut self) {
            if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
                // SAFETY: the handle is owned by this value.
                unsafe { CloseHandle(self.0) };
            }
        }
    }

    /// Runs `command_line` in `folder`, streaming its output to the
    /// tab and forwarding typed keys to it. Falls back to plain pipes
    /// on Windows versions without a pseudo-console.
    pub fn run(link: &Arc<TabLink>, command_line: &str, folder: &Path) -> std::io::Result<i32> {
        // Some Windows-like layers claim a pseudo-console but never
        // deliver the child's output. The first child run probes it
        // with a harmless echo; if nothing comes back, plain pipes
        // are used for the rest of the session so output is never
        // silently lost.
        static PSEUDO_OK: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
        match PSEUDO_OK.load(Ordering::SeqCst) {
            2 => return run_pipes(link, command_line, folder),
            0 => {
                let collected = Arc::new(Mutex::new(Vec::new()));
                let shell = std::env::var("ComSpec").unwrap_or_else(|_| "cmd.exe".to_string());
                let marker = format!("{}-ready", brand::NAME);
                let probe = format!(
                    "{} /d /s /c \"echo {marker}\"",
                    crate::host::quote_program(&shell)
                );
                let _ = run_pseudo_console(link, &probe, folder, Some(collected.clone()));
                let seen = collected
                    .lock()
                    .map(|bytes| String::from_utf8_lossy(&bytes).contains(&marker));
                if !seen.unwrap_or(false) {
                    PSEUDO_OK.store(2, Ordering::SeqCst);
                    return run_pipes(link, command_line, folder);
                }
                PSEUDO_OK.store(1, Ordering::SeqCst);
            }
            _ => {}
        }
        match run_pseudo_console(link, command_line, folder, None) {
            Ok(code) => Ok(code),
            Err(error) if error.kind() == std::io::ErrorKind::Unsupported => {
                run_pipes(link, command_line, folder)
            }
            Err(error) => Err(error),
        }
    }

    fn run_pseudo_console(
        link: &Arc<TabLink>,
        command_line: &str,
        folder: &Path,
        collect: Option<Arc<Mutex<Vec<u8>>>>,
    ) -> std::io::Result<i32> {
        let cols = link.cols.load(Ordering::SeqCst).clamp(20, 400) as i16;
        let rows = link.rows.load(Ordering::SeqCst).clamp(5, 200) as i16;
        // SAFETY: every handle created here is closed here or handed
        // to the pseudo-console / child as the API requires.
        unsafe {
            let mut input_read: HANDLE = null_mut();
            let mut input_write: HANDLE = null_mut();
            let mut output_read: HANDLE = null_mut();
            let mut output_write: HANDLE = null_mut();
            if CreatePipe(&mut input_read, &mut input_write, null(), 0) == 0
                || CreatePipe(&mut output_read, &mut output_write, null(), 0) == 0
            {
                return Err(std::io::Error::last_os_error());
            }
            let input_write = OwnedHandle(input_write);
            let output_read = OwnedHandle(output_read);
            let mut pseudo: HPCON = 0;
            let status = CreatePseudoConsole(
                COORD { X: cols, Y: rows },
                input_read,
                output_write,
                0,
                &mut pseudo,
            );
            CloseHandle(input_read);
            CloseHandle(output_write);
            if status < 0 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "no pseudo-console on this Windows",
                ));
            }
            // Attribute list carrying the pseudo-console.
            let mut size: usize = 0;
            InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut size);
            let mut attributes = vec![0u8; size];
            let attribute_list = attributes.as_mut_ptr()
                as windows_sys::Win32::System::Threading::LPPROC_THREAD_ATTRIBUTE_LIST;
            if InitializeProcThreadAttributeList(attribute_list, 1, 0, &mut size) == 0 {
                ClosePseudoConsole(pseudo);
                return Err(std::io::Error::last_os_error());
            }
            let updated = UpdateProcThreadAttribute(
                attribute_list,
                0,
                PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as usize,
                pseudo as *const c_void,
                std::mem::size_of::<HPCON>(),
                null_mut(),
                null(),
            );
            if updated == 0 {
                DeleteProcThreadAttributeList(attribute_list);
                ClosePseudoConsole(pseudo);
                return Err(std::io::Error::last_os_error());
            }
            let mut startup = STARTUPINFOEXW::default();
            startup.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
            // The pseudo-console gives the child its standard handles;
            // without this the child would inherit ours and write
            // outside the window.
            startup.StartupInfo.dwFlags =
                windows_sys::Win32::System::Threading::STARTF_USESTDHANDLES;
            startup.StartupInfo.hStdInput = INVALID_HANDLE_VALUE;
            startup.StartupInfo.hStdOutput = INVALID_HANDLE_VALUE;
            startup.StartupInfo.hStdError = INVALID_HANDLE_VALUE;
            startup.lpAttributeList = attribute_list;
            let mut process = PROCESS_INFORMATION::default();
            let mut command = wide(command_line);
            let folder_wide = wide(&folder.display().to_string());
            let created = CreateProcessW(
                null(),
                command.as_mut_ptr(),
                null(),
                null(),
                0,
                EXTENDED_STARTUPINFO_PRESENT,
                null(),
                folder_wide.as_ptr(),
                &startup.StartupInfo,
                &mut process,
            );
            let create_error = GetLastError();
            DeleteProcThreadAttributeList(attribute_list);
            if created == 0 {
                ClosePseudoConsole(pseudo);
                return Err(std::io::Error::from_raw_os_error(create_error as i32));
            }
            let process_handle = OwnedHandle(process.hProcess);
            let _thread_handle = OwnedHandle(process.hThread);
            // pump closes the pseudo-console once the child ends,
            // which flushes its last output into the pipe.
            pump(
                link,
                input_write.0,
                output_read.0,
                process_handle.0,
                Some(pseudo),
                collect,
            )
        }
    }

    /// Plain-pipe fallback: output is shown and typed keys are sent,
    /// but a program that insists on a real console may behave
    /// differently. Used only where ConPTY does not exist.
    fn run_pipes(link: &Arc<TabLink>, command_line: &str, folder: &Path) -> std::io::Result<i32> {
        use windows_sys::Win32::Foundation::SetHandleInformation;
        use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
        use windows_sys::Win32::System::Threading::{
            CREATE_NO_WINDOW, STARTF_USESTDHANDLES, STARTUPINFOW,
        };
        // SAFETY: as above; inheritable pipe ends go to the child and
        // are closed in the parent right after it starts.
        unsafe {
            let security = SECURITY_ATTRIBUTES {
                nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: null_mut(),
                bInheritHandle: 1,
            };
            let mut input_read: HANDLE = null_mut();
            let mut input_write: HANDLE = null_mut();
            let mut output_read: HANDLE = null_mut();
            let mut output_write: HANDLE = null_mut();
            if CreatePipe(&mut input_read, &mut input_write, &security, 0) == 0
                || CreatePipe(&mut output_read, &mut output_write, &security, 0) == 0
            {
                return Err(std::io::Error::last_os_error());
            }
            SetHandleInformation(input_write, 1, 0);
            SetHandleInformation(output_read, 1, 0);
            let input_write = OwnedHandle(input_write);
            let output_read = OwnedHandle(output_read);
            let startup = STARTUPINFOW {
                cb: std::mem::size_of::<STARTUPINFOW>() as u32,
                dwFlags: STARTF_USESTDHANDLES,
                hStdInput: input_read,
                hStdOutput: output_write,
                hStdError: output_write,
                ..Default::default()
            };
            let mut process = PROCESS_INFORMATION::default();
            let mut command = wide(command_line);
            let folder_wide = wide(&folder.display().to_string());
            let created = CreateProcessW(
                null(),
                command.as_mut_ptr(),
                null(),
                null(),
                1,
                CREATE_NO_WINDOW,
                null(),
                folder_wide.as_ptr(),
                &startup,
                &mut process,
            );
            let create_error = GetLastError();
            CloseHandle(input_read);
            CloseHandle(output_write);
            if created == 0 {
                return Err(std::io::Error::from_raw_os_error(create_error as i32));
            }
            let process_handle = OwnedHandle(process.hProcess);
            let _thread_handle = OwnedHandle(process.hThread);
            pump(
                link,
                input_write.0,
                output_read.0,
                process_handle.0,
                None,
                None,
            )
        }
    }

    /// Moves bytes between the child and the window until the child
    /// ends. Output is read on its own thread so a chatty program can
    /// never block on a full pipe while keys are being forwarded.
    fn pump(
        link: &Arc<TabLink>,
        input_write: HANDLE,
        output_read: HANDLE,
        process: HANDLE,
        pseudo: Option<HPCON>,
        collect: Option<Arc<Mutex<Vec<u8>>>>,
    ) -> std::io::Result<i32> {
        let send_output = |bytes: Vec<u8>| match &collect {
            Some(collected) => {
                if let Ok(mut held) = collected.lock() {
                    held.extend_from_slice(&bytes);
                }
            }
            None => link.send(ToUi::ChildOutput(bytes)),
        };
        let (output_tx, output_rx) = channel::<Vec<u8>>();
        // The read end is moved to the reader thread as a plain number
        // because HANDLE is not Send; it stays open until the child
        // ends and the pipe closes.
        let output_handle = output_read as isize;
        let reader = std::thread::spawn(move || {
            let handle = output_handle as HANDLE;
            let mut buffer = [0u8; 8192];
            loop {
                let mut read: u32 = 0;
                // SAFETY: the buffer and count are valid; the handle
                // is the pipe read end owned by the caller.
                let ok = unsafe {
                    ReadFile(
                        handle,
                        buffer.as_mut_ptr(),
                        buffer.len() as u32,
                        &mut read,
                        null_mut(),
                    )
                };
                if ok == 0 || read == 0 {
                    break;
                }
                if output_tx.send(buffer[..read as usize].to_vec()).is_err() {
                    break;
                }
            }
        });
        let exit_code: i32;
        loop {
            while let Ok(bytes) = output_rx.try_recv() {
                send_output(bytes);
            }
            // Typed keys and resizes from the window.
            let message = link.poll_for(Duration::from_millis(10), |message| match message {
                ToWorker::ChildInput(bytes) => Ok(Some(bytes)),
                ToWorker::ChildResize(cols, rows) => {
                    if let Some(pseudo) = pseudo {
                        // SAFETY: resizing our pseudo-console.
                        unsafe {
                            ResizePseudoConsole(
                                pseudo,
                                COORD {
                                    X: cols as i16,
                                    Y: rows as i16,
                                },
                            )
                        };
                    }
                    Ok(None)
                }
                ToWorker::Close => Ok(Some(Vec::new())),
                other => Err(other),
            });
            match message {
                Some(Some(bytes)) if bytes.is_empty() => {
                    // The tab is closing: stop the child.
                    // SAFETY: terminating our own child process.
                    unsafe { TerminateProcess(process, 1) };
                }
                Some(Some(bytes)) => {
                    let mut written: u32 = 0;
                    // SAFETY: writing typed keys to the child's pipe.
                    unsafe {
                        WriteFile(
                            input_write,
                            bytes.as_ptr(),
                            bytes.len() as u32,
                            &mut written,
                            null_mut(),
                        )
                    };
                }
                _ => {}
            }
            // SAFETY: asking whether our child has ended.
            let waited = unsafe { WaitForSingleObject(process, 0) };
            if waited == 0 {
                let mut code: u32 = 0;
                // SAFETY: reading our child's exit code.
                unsafe { GetExitCodeProcess(process, &mut code) };
                exit_code = code as i32;
                break;
            }
        }
        // Closing the pseudo-console flushes the child's last output
        // and closes the pipe, so the reader ends. Drain until then
        // (with a cap, so a stuck pipe can never hang the tab).
        if let Some(pseudo) = pseudo {
            // SAFETY: our pseudo-console, closed once, here.
            unsafe { ClosePseudoConsole(pseudo) };
        }
        let mut reader_done = false;
        for _ in 0..40 {
            match output_rx.recv_timeout(Duration::from_millis(50)) {
                Ok(bytes) => send_output(bytes),
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    reader_done = true;
                    break;
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    if pseudo.is_none() {
                        break;
                    }
                }
            }
        }
        drop(output_rx);
        if reader_done {
            let _ = reader.join();
        }
        Ok(exit_code)
    }
}
