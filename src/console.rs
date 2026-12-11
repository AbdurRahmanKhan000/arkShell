//! Keeps the console window the way the user had it.
//!
//! The shell never changes the font, the font size or the code page of the
//! console by itself. Some Windows programs do: Windows PowerShell, for
//! example, switches a classic console to a raster font when it starts
//! while the code page is UTF-8. This module records how the console
//! looked at the start, and after every command puts back anything a
//! program changed. Only the font commands change the look on purpose.
//!
//! Everything that decides is plain code that can be tested anywhere; the
//! calls into Windows are behind the `ConsoleControl` trait.

/// The smallest and largest font size the font commands accept, in pixels
/// of character height. The console's own Properties window offers the
/// same range.
pub const MIN_FONT_SIZE: i16 = 10;
pub const MAX_FONT_SIZE: i16 = 36;
/// How much `bigger text` and `smaller text` change the size.
pub const FONT_STEP: i16 = 2;
/// Fixed-width fonts that come with Windows 10 and 11 and work in the
/// console. Other installed fixed-width fonts can be named as well.
pub const SUGGESTED_FONTS: &[&str] = &[
    "Consolas",
    "Cascadia Mono",
    "Cascadia Code",
    "Lucida Console",
    "Courier New",
];

const TRUETYPE_FLAG: u32 = 0x04;

/// The font of a console window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontInfo {
    /// Name of the font, for example `Consolas`. A raster font is called
    /// `Terminal`.
    pub face: String,
    /// Width of one character in pixels. Zero lets Windows choose.
    pub width: i16,
    /// Height of one character in pixels.
    pub height: i16,
    /// 400 is normal, 700 is bold.
    pub weight: u32,
    /// The family value Windows reports. It tells raster fonts apart.
    pub family: u32,
}

impl FontInfo {
    /// True for an outline font such as Consolas, false for the old
    /// raster fonts.
    pub fn is_truetype(&self) -> bool {
        self.family & TRUETYPE_FLAG != 0
    }

    /// True when both describe the same look. The width is left out: for
    /// outline fonts Windows works it out from the height.
    pub fn same_look(&self, other: &FontInfo) -> bool {
        self.face.eq_ignore_ascii_case(&other.face)
            && self.height == other.height
            && self.is_truetype() == other.is_truetype()
            && (self.is_truetype() || self.width == other.width)
    }

    /// The font written for the user.
    pub fn describe(&self) -> String {
        let kind = if self.is_truetype() {
            ""
        } else {
            " (raster font)"
        };
        if self.width > 0 {
            format!(
                "{}{kind}, size {} ({} x {} pixels per character)",
                self.face, self.height, self.width, self.height
            )
        } else {
            format!("{}{kind}, size {}", self.face, self.height)
        }
    }
}

/// What the console looks like at one moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsoleState {
    /// `None` when Windows does not report a font.
    pub font: Option<FontInfo>,
    pub output_code_page: u32,
    pub input_code_page: u32,
    /// True when colour codes are understood.
    pub colours: bool,
}

/// The kind of window the shell runs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Host {
    /// The classic console window of Windows.
    Classic,
    /// Windows Terminal, which keeps its own font.
    WindowsTerminal,
    /// No console window: the output goes to a file or another program.
    None,
}

/// Works out the kind of window from what Windows says.
pub fn host_from(is_console: bool, windows_terminal_session: bool) -> Host {
    if !is_console {
        Host::None
    } else if windows_terminal_session {
        Host::WindowsTerminal
    } else {
        Host::Classic
    }
}

/// The calls that read and change the console.
pub trait ConsoleControl {
    fn host(&self) -> Host;
    /// `None` when there is no console window.
    fn state(&mut self) -> Option<ConsoleState>;
    /// Asks Windows to use this font. The result is read back with `state`.
    fn set_font(&mut self, font: &FontInfo);
    fn set_code_pages(&mut self, output: u32, input: u32);
    fn enable_colours(&mut self);
    /// Lets a maximised window use its full height again after the size
    /// of the characters changed.
    fn refit_window(&mut self);
}

/// A console that cannot be read or changed. Used when the shell does not
/// run in a console window, and by tests.
#[derive(Default)]
pub struct NoConsole;

impl ConsoleControl for NoConsole {
    fn host(&self) -> Host {
        Host::None
    }
    fn state(&mut self) -> Option<ConsoleState> {
        None
    }
    fn set_font(&mut self, _font: &FontInfo) {}
    fn set_code_pages(&mut self, _output: u32, _input: u32) {}
    fn enable_colours(&mut self) {}
    fn refit_window(&mut self) {}
}

/// What has to be put back. Empty when nothing changed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Repair {
    pub font: Option<FontInfo>,
    pub code_pages: Option<(u32, u32)>,
    pub colours: bool,
}

impl Repair {
    pub fn is_empty(&self) -> bool {
        self.font.is_none() && self.code_pages.is_none() && !self.colours
    }
}

/// Compares the console now with how it should be.
///
/// `start` is the console as the shell found it. `wanted_font` is the font
/// that should be in use: the font from the start, or the one the user
/// chose with a font command.
pub fn plan(start: &ConsoleState, wanted_font: Option<&FontInfo>, now: &ConsoleState) -> Repair {
    let font = match (wanted_font, &now.font) {
        (Some(wanted), Some(current)) if !current.same_look(wanted) => Some(wanted.clone()),
        _ => None,
    };
    let pages_changed = now.output_code_page != start.output_code_page
        || now.input_code_page != start.input_code_page;
    Repair {
        font,
        code_pages: pages_changed.then_some((start.output_code_page, start.input_code_page)),
        colours: start.colours && !now.colours,
    }
}

/// Remembers the console from the start of the shell and puts it back.
#[derive(Debug, Clone, Default)]
pub struct Guard {
    start: Option<ConsoleState>,
    wanted_font: Option<FontInfo>,
}

impl Guard {
    /// Records the console as it is now.
    pub fn begin(console: &mut dyn ConsoleControl) -> Guard {
        let start = console.state();
        let wanted_font = start.as_ref().and_then(|s| s.font.clone());
        Guard { start, wanted_font }
    }

    /// The font the console had when the shell started.
    pub fn start_font(&self) -> Option<&FontInfo> {
        self.start.as_ref().and_then(|s| s.font.as_ref())
    }

    /// The font that should be in use now.
    pub fn wanted_font(&self) -> Option<&FontInfo> {
        self.wanted_font.as_ref()
    }

    /// Puts back whatever a program changed. Returns what was repaired.
    pub fn check(&self, console: &mut dyn ConsoleControl) -> Repair {
        let Some(start) = &self.start else {
            return Repair::default();
        };
        let Some(now) = console.state() else {
            return Repair::default();
        };
        let repair = plan(start, self.wanted_font.as_ref(), &now);
        if repair.is_empty() {
            return repair;
        }
        // The code page first: Windows chooses fonts by code page.
        if let Some((output, input)) = repair.code_pages {
            console.set_code_pages(output, input);
        }
        if repair.colours {
            console.enable_colours();
        }
        if let Some(font) = &repair.font {
            apply_font(console, font);
            console.refit_window();
        }
        repair
    }

    /// Goes back to the font from the start, whatever kind it was.
    pub fn restore_start(&mut self, console: &mut dyn ConsoleControl) {
        if let Some(font) = self.start_font().cloned() {
            apply_font(console, &font);
            console.refit_window();
            self.wanted_font = Some(font);
        }
    }

    /// Changes the font on purpose. On success the new font is the one
    /// the guard keeps from now on.
    pub fn choose_font(
        &mut self,
        console: &mut dyn ConsoleControl,
        wish: &FontInfo,
    ) -> Result<FontInfo, FontProblem> {
        match console.host() {
            Host::None => return Err(FontProblem::NoConsole),
            Host::WindowsTerminal => return Err(FontProblem::WindowsTerminal),
            Host::Classic => {}
        }
        let before = console
            .state()
            .and_then(|s| s.font)
            .ok_or(FontProblem::NotReported)?;
        let got = apply_font(console, wish);
        match got {
            Some(font) if font.face.eq_ignore_ascii_case(&wish.face) && font.is_truetype() => {
                console.refit_window();
                self.wanted_font = Some(font.clone());
                Ok(font)
            }
            _ => {
                // Windows took another font instead: go back.
                apply_font(console, &before);
                console.refit_window();
                Err(FontProblem::NotAvailable(wish.face.clone()))
            }
        }
    }
}

/// Sets a font and reads back what Windows made of it. When Windows keeps
/// the old look, the font is set once more by way of another one, which
/// makes the console draw it again.
fn apply_font(console: &mut dyn ConsoleControl, font: &FontInfo) -> Option<FontInfo> {
    console.set_font(font);
    let mut got = console.state().and_then(|s| s.font);
    if !got.as_ref().is_some_and(|g| g.same_look(font)) {
        let other = FontInfo {
            face: if font.face.eq_ignore_ascii_case("Lucida Console") {
                "Consolas".to_string()
            } else {
                "Lucida Console".to_string()
            },
            width: 0,
            family: 0x36,
            ..font.clone()
        };
        console.set_font(&other);
        console.set_font(font);
        got = console.state().and_then(|s| s.font);
    }
    got
}

/// Why a font could not be changed. `message` gives the text for the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontProblem {
    NoConsole,
    WindowsTerminal,
    NotReported,
    NotAvailable(String),
}

impl FontProblem {
    pub fn message(&self) -> String {
        match self {
            FontProblem::NoConsole => {
                "The font belongs to a console window, and this session has none.".to_string()
            }
            FontProblem::WindowsTerminal => "This window is Windows Terminal, which keeps its own font. Change it there: open Settings (Ctrl+,), choose your profile, then Appearance.".to_string(),
            FontProblem::NotReported => {
                "Windows does not report the font of this window, so it was left as it is."
                    .to_string()
            }
            FontProblem::NotAvailable(name) => format!(
                "The console cannot use a font named \"{name}\". It accepts fixed-width fonts that are installed on this PC, for example {}. Nothing was changed.",
                SUGGESTED_FONTS.join(", ")
            ),
        }
    }
}

/// Checks a typed font size. The message is ready for the user.
pub fn parse_font_size(text: &str) -> Result<i16, String> {
    match text.trim().parse::<i16>() {
        Ok(n) if (MIN_FONT_SIZE..=MAX_FONT_SIZE).contains(&n) => Ok(n),
        _ => Err(format!(
            "The font size must be a whole number from {MIN_FONT_SIZE} to {MAX_FONT_SIZE}."
        )),
    }
}

/// Checks a typed font name and writes a known name the way Windows does.
pub fn parse_font_name(text: &str) -> Result<String, String> {
    let name = text.trim().trim_matches('"').trim();
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let fits = !name.is_empty()
        && name.chars().count() <= 31
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'));
    if !fits {
        return Err(format!(
            "Please give the name of a fixed-width font, for example {}.",
            SUGGESTED_FONTS.join(", ")
        ));
    }
    Ok(SUGGESTED_FONTS
        .iter()
        .find(|known| known.eq_ignore_ascii_case(&name))
        .map(|known| known.to_string())
        .unwrap_or(name))
}

/// The font a size command asks for: the current font at another height.
pub fn resized(current: &FontInfo, height: i16) -> Result<FontInfo, String> {
    if !current.is_truetype() {
        return Err(format!(
            "This window uses a raster font, which has only a few fixed sizes. Choose a font first, for example `font name Consolas`, then set the size (it is {} now).",
            current.height
        ));
    }
    Ok(FontInfo {
        width: 0,
        height,
        ..current.clone()
    })
}

/// The font a name command asks for: another font at the current height.
pub fn renamed(current: &FontInfo, face: &str) -> FontInfo {
    FontInfo {
        face: face.to_string(),
        width: 0,
        height: current.height.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE),
        weight: if current.weight == 0 {
            400
        } else {
            current.weight
        },
        // Fixed-width outline font of the "modern" family.
        family: 0x36,
    }
}

/// A pretend console window, for tests of this file and of the shell.
pub mod testing {
    use super::*;

    /// It records every call.
    pub struct FakeConsole {
        pub host: Host,
        pub now: ConsoleState,
        /// Font names this console accepts.
        pub installed: Vec<&'static str>,
        /// When set, the first attempt to set a font is ignored, the way a
        /// classic console sometimes behaves.
        pub stubborn: bool,
        pub log: Vec<String>,
    }

    pub fn consolas(height: i16) -> FontInfo {
        FontInfo {
            face: "Consolas".to_string(),
            width: height / 2,
            height,
            weight: 400,
            family: 0x36,
        }
    }

    pub fn raster() -> FontInfo {
        FontInfo {
            face: "Terminal".to_string(),
            width: 10,
            height: 18,
            weight: 400,
            family: 0x30,
        }
    }

    impl FakeConsole {
        pub fn classic() -> FakeConsole {
            FakeConsole {
                host: Host::Classic,
                now: ConsoleState {
                    font: Some(consolas(20)),
                    output_code_page: 437,
                    input_code_page: 437,
                    colours: true,
                },
                installed: vec!["Consolas", "Lucida Console", "Cascadia Mono"],
                stubborn: false,
                log: Vec::new(),
            }
        }
    }

    impl ConsoleControl for FakeConsole {
        fn host(&self) -> Host {
            self.host
        }
        fn state(&mut self) -> Option<ConsoleState> {
            (self.host != Host::None).then(|| self.now.clone())
        }
        fn set_font(&mut self, font: &FontInfo) {
            self.log.push(format!("font {} {}", font.face, font.height));
            if self.host != Host::Classic {
                return;
            }
            if self.stubborn {
                self.stubborn = false;
                return;
            }
            let known = self
                .installed
                .iter()
                .any(|name| name.eq_ignore_ascii_case(&font.face));
            self.now.font = Some(if known || !font.is_truetype() {
                FontInfo {
                    width: if font.width > 0 {
                        font.width
                    } else {
                        font.height / 2
                    },
                    ..font.clone()
                }
            } else {
                // Windows falls back to a font of its own choice.
                FontInfo {
                    face: "Courier New".to_string(),
                    width: font.height / 2,
                    ..font.clone()
                }
            });
        }
        fn set_code_pages(&mut self, output: u32, input: u32) {
            self.log.push(format!("pages {output} {input}"));
            self.now.output_code_page = output;
            self.now.input_code_page = input;
        }
        fn enable_colours(&mut self) {
            self.log.push("colours".to_string());
            self.now.colours = true;
        }
        fn refit_window(&mut self) {
            self.log.push("refit".to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::*;
    use super::*;

    #[test]
    fn nothing_is_touched_while_the_console_stays_the_same() {
        let mut console = FakeConsole::classic();
        let guard = Guard::begin(&mut console);
        for _ in 0..5 {
            assert!(guard.check(&mut console).is_empty());
        }
        assert!(console.log.is_empty(), "{:?}", console.log);
    }

    #[test]
    fn a_font_changed_by_a_program_is_put_back() {
        let mut console = FakeConsole::classic();
        let guard = Guard::begin(&mut console);
        // What Windows PowerShell does to a classic console.
        console.now.font = Some(raster());
        let repair = guard.check(&mut console);
        assert_eq!(repair.font, Some(consolas(20)));
        assert_eq!(console.now.font, Some(consolas(20)));
        assert!(console.log.contains(&"refit".to_string()));
        // The next look finds nothing to do.
        console.log.clear();
        assert!(guard.check(&mut console).is_empty());
        assert!(console.log.is_empty());
    }

    #[test]
    fn a_changed_size_alone_is_put_back_too() {
        let mut console = FakeConsole::classic();
        let guard = Guard::begin(&mut console);
        console.now.font = Some(consolas(14));
        guard.check(&mut console);
        assert_eq!(console.now.font.as_ref().unwrap().height, 20);
    }

    #[test]
    fn code_pages_and_colours_are_put_back_before_the_font() {
        let mut console = FakeConsole::classic();
        let guard = Guard::begin(&mut console);
        console.now.output_code_page = 65001;
        console.now.colours = false;
        console.now.font = Some(raster());
        let repair = guard.check(&mut console);
        assert_eq!(repair.code_pages, Some((437, 437)));
        assert!(repair.colours);
        assert_eq!(console.log[0], "pages 437 437");
        assert_eq!(console.log[1], "colours");
        assert!(console.log[2].starts_with("font Consolas"));
        assert_eq!(console.now.output_code_page, 437);
        assert!(console.now.colours);
    }

    #[test]
    fn a_console_that_ignores_the_first_attempt_is_asked_again() {
        let mut console = FakeConsole::classic();
        let guard = Guard::begin(&mut console);
        console.now.font = Some(raster());
        console.stubborn = true;
        guard.check(&mut console);
        assert_eq!(console.now.font, Some(consolas(20)));
    }

    #[test]
    fn a_font_chosen_by_the_user_is_kept_not_undone() {
        let mut console = FakeConsole::classic();
        let mut guard = Guard::begin(&mut console);
        let wish = resized(&consolas(20), 24).unwrap();
        let got = guard.choose_font(&mut console, &wish).unwrap();
        assert_eq!(got.height, 24);
        assert!(guard.check(&mut console).is_empty());
        // A program changes it: the user's choice comes back, not the start.
        console.now.font = Some(raster());
        guard.check(&mut console);
        assert_eq!(console.now.font.as_ref().unwrap().height, 24);
        assert_eq!(guard.start_font().unwrap().height, 20);
    }

    #[test]
    fn a_font_the_console_cannot_use_changes_nothing() {
        let mut console = FakeConsole::classic();
        let mut guard = Guard::begin(&mut console);
        let wish = renamed(&consolas(20), "Comic Sans MS");
        let problem = guard.choose_font(&mut console, &wish).unwrap_err();
        assert_eq!(
            problem,
            FontProblem::NotAvailable("Comic Sans MS".to_string())
        );
        assert!(problem.message().contains("Nothing was changed"));
        assert_eq!(console.now.font, Some(consolas(20)));
        assert_eq!(guard.wanted_font(), Some(&consolas(20)));
    }

    #[test]
    fn windows_terminal_and_piped_output_are_left_alone() {
        let mut terminal = FakeConsole::classic();
        terminal.host = Host::WindowsTerminal;
        let mut guard = Guard::begin(&mut terminal);
        let wish = resized(&consolas(20), 24).unwrap();
        let problem = guard.choose_font(&mut terminal, &wish).unwrap_err();
        assert_eq!(problem, FontProblem::WindowsTerminal);
        assert!(problem.message().contains("Windows Terminal"));
        assert!(terminal.log.is_empty());

        let mut none = NoConsole;
        let mut guard = Guard::begin(&mut none);
        assert!(guard.check(&mut none).is_empty());
        assert_eq!(
            guard.choose_font(&mut none, &wish).unwrap_err(),
            FontProblem::NoConsole
        );
    }

    #[test]
    fn the_plan_names_only_what_differs() {
        let start = ConsoleState {
            font: Some(consolas(20)),
            output_code_page: 850,
            input_code_page: 850,
            colours: true,
        };
        assert!(plan(&start, start.font.as_ref(), &start).is_empty());
        let mut now = start.clone();
        now.input_code_page = 65001;
        let repair = plan(&start, start.font.as_ref(), &now);
        assert_eq!(repair.code_pages, Some((850, 850)));
        assert!(repair.font.is_none() && !repair.colours);
        // Colours that were never on are not switched on.
        let mut plain = start.clone();
        plain.colours = false;
        assert!(plan(&plain, plain.font.as_ref(), &plain).is_empty());
        // A console that reports no font is not given one.
        let mut silent = start.clone();
        silent.font = None;
        assert!(plan(&start, start.font.as_ref(), &silent).font.is_none());
    }

    #[test]
    fn the_width_of_an_outline_font_does_not_count_as_a_change() {
        let mut other = consolas(20);
        other.width = 9;
        assert!(consolas(20).same_look(&other));
        let mut wide = raster();
        wide.width = 12;
        assert!(!raster().same_look(&wide));
        assert!(!consolas(20).same_look(&raster()));
    }

    #[test]
    fn sizes_and_names_are_checked() {
        assert_eq!(parse_font_size(" 18 "), Ok(18));
        assert_eq!(parse_font_size("10"), Ok(MIN_FONT_SIZE));
        assert_eq!(parse_font_size("36"), Ok(MAX_FONT_SIZE));
        for wrong in ["9", "37", "0", "-4", "big", "", "18.5", "999999"] {
            let message = parse_font_size(wrong).unwrap_err();
            assert!(message.contains("10 to 36"), "{wrong}: {message}");
        }
        assert_eq!(parse_font_name("consolas"), Ok("Consolas".to_string()));
        assert_eq!(
            parse_font_name("  cascadia   mono "),
            Ok("Cascadia Mono".to_string())
        );
        assert_eq!(
            parse_font_name("\"JetBrains Mono\""),
            Ok("JetBrains Mono".to_string())
        );
        for wrong in ["", "a & b", "x;y", "name|more", &"x".repeat(40)] {
            assert!(parse_font_name(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_raster_font_explains_itself_instead_of_resizing() {
        let message = resized(&raster(), 20).unwrap_err();
        assert!(message.contains("raster font"));
        assert!(message.contains("font name Consolas"));
        let font = renamed(&raster(), "Consolas");
        assert!(font.is_truetype());
        assert_eq!(font.height, 18);
    }

    #[test]
    fn the_host_is_told_apart() {
        assert_eq!(host_from(false, false), Host::None);
        assert_eq!(host_from(false, true), Host::None);
        assert_eq!(host_from(true, true), Host::WindowsTerminal);
        assert_eq!(host_from(true, false), Host::Classic);
    }

    #[test]
    fn a_font_reads_naturally() {
        assert_eq!(
            consolas(20).describe(),
            "Consolas, size 20 (10 x 20 pixels per character)"
        );
        assert!(raster().describe().contains("raster font"));
    }
}
