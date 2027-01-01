//! Window title, banner, colours and prompt, and the input/output layer.

use crate::brand;
use crate::config::ConfigPatch;
use crate::editor::{self, CompletionSource};
use crate::interface::{GitInfo, Outcome};
use std::collections::VecDeque;
use std::io::{BufRead, IsTerminal, Write};
use std::path::Path;

/// A risky command the window shows as a card with buttons. The text is
/// the command's own warning, exactly as the console prints it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmRequest {
    /// True for a critical command (red card, typed word).
    pub critical: bool,
    /// What is about to run, for example `delete report.txt`.
    pub title: String,
    /// Facts found before asking, when there are any.
    pub detail: Option<String>,
    /// The command's own reason.
    pub warning: String,
    /// The word to type for a critical action.
    pub confirm_word: Option<String>,
    /// True when Windows will ask for administrator permission afterwards.
    pub admin: bool,
}

/// Where the shell reads from and writes to. The real console, the
/// custom window and the scripted console used by the tests all
/// implement this.
pub trait Io {
    fn write(&mut self, text: &str);
    /// Reads one line. `None` means the input has ended.
    fn read_line(&mut self) -> Option<String>;
    /// Reads one command line at the prompt, showing the prompt first.
    /// The plain version writes the prompt and reads a whole line; the
    /// real console overrides it with the line editor (Tab completion,
    /// history keys) when it is an interactive console.
    fn read_command(&mut self, prompt: &str, _source: &CompletionSource) -> Option<String> {
        self.write(prompt);
        self.read_line()
    }
    /// True when colours may be used.
    fn colour(&self) -> bool {
        false
    }
    /// True when block characters are drawn correctly.
    fn blocks(&self) -> bool {
        false
    }
    /// Width of the window in characters, when it is known.
    fn width(&self) -> Option<usize> {
        None
    }
    /// True when this is the custom window, not a console.
    fn is_window(&self) -> bool {
        false
    }
    /// Shows a risky command as a card with buttons and waits for the
    /// answer. `None` means this output cannot do that; the caller then
    /// asks with plain text, exactly as the console does.
    fn confirm(&mut self, _request: &ConfirmRequest) -> Option<bool> {
        None
    }
    /// Tells the window the current folder (tab title and status bar).
    fn note_folder(&mut self, _folder: &Path) {}
    /// Settings changed in the window's settings panel, waiting to be
    /// taken into this session.
    fn take_config_patch(&mut self) -> Option<ConfigPatch> {
        None
    }
    /// Asks the window to change how it looks, for example
    /// `text-size:17`, `theme:paper` or `font:Cascadia Mono`. Returns
    /// false when there is no window to ask.
    fn window_action(&mut self, _action: &str) -> bool {
        false
    }
    /// Tells the window one command has finished, how long it took
    /// (not counting time spent waiting for an answer) and how it
    /// ended, for the small note beside the command.
    fn command_finished(&mut self, _duration: std::time::Duration, _outcome: Outcome) {}
}

/// The real console.
pub struct ConsoleIo {
    terminal: bool,
    colour: bool,
}

impl ConsoleIo {
    pub fn new() -> Self {
        let terminal = std::io::stdout().is_terminal();
        let colour = terminal && std::env::var_os("NO_COLOR").is_none();
        ConsoleIo { terminal, colour }
    }
}

impl Default for ConsoleIo {
    fn default() -> Self {
        Self::new()
    }
}

impl Io for ConsoleIo {
    fn write(&mut self, text: &str) {
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(text.as_bytes());
        let _ = out.flush();
    }

    fn read_line(&mut self) -> Option<String> {
        loop {
            let mut line = String::new();
            match std::io::stdin().lock().read_line(&mut line) {
                Ok(0) => {
                    // Ctrl+C at the prompt ends the read on Windows. That is
                    // not the end of the input: show a fresh prompt instead.
                    if crate::platform::interrupted_read() {
                        return Some(String::new());
                    }
                    return None;
                }
                Ok(_) => {
                    crate::platform::take_interrupt();
                    return Some(line.trim_end_matches(['\r', '\n']).to_string());
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => {
                    if crate::platform::interrupted_read() {
                        return Some(String::new());
                    }
                    return None;
                }
            }
        }
    }

    fn read_command(&mut self, prompt: &str, source: &CompletionSource) -> Option<String> {
        // The editor needs a real console on both sides. Piped or
        // redirected input keeps the plain line reading, exactly as
        // before, so scripts behave identically.
        if self.terminal && std::io::stdin().is_terminal() {
            if let Some(mut keys) = crate::platform::KeyReader::new() {
                let width = self.width().unwrap_or(100);
                let mut write = |text: &str| {
                    let mut out = std::io::stdout().lock();
                    let _ = out.write_all(text.as_bytes());
                    let _ = out.flush();
                };
                return editor::read_line_with_editor(
                    prompt,
                    source,
                    width,
                    &mut || keys.read_key(),
                    &mut write,
                );
            }
        }
        self.write(prompt);
        self.read_line()
    }

    fn colour(&self) -> bool {
        self.colour
    }

    // The window can be resized and its font changed while the shell runs,
    // so both are asked for each time.
    fn blocks(&self) -> bool {
        self.terminal && crate::platform::console_facts().blocks
    }

    fn width(&self) -> Option<usize> {
        if self.terminal {
            crate::platform::console_facts().width
        } else {
            None
        }
    }
}

/// A console driven by a list of prepared lines. Everything written is kept
/// in `output` so tests can read it.
#[derive(Default)]
pub struct ScriptIo {
    pub input: VecDeque<String>,
    pub output: String,
    /// What the pretend window can show. All off unless a test sets them.
    pub colour: bool,
    pub blocks: bool,
    pub width: Option<usize>,
}

impl ScriptIo {
    pub fn new(lines: &[&str]) -> Self {
        ScriptIo {
            input: lines.iter().map(|l| l.to_string()).collect(),
            ..ScriptIo::default()
        }
    }
}

impl Io for ScriptIo {
    fn write(&mut self, text: &str) {
        self.output.push_str(text);
    }

    fn read_line(&mut self) -> Option<String> {
        let line = self.input.pop_front()?;
        self.output.push_str(&line);
        self.output.push('\n');
        Some(line)
    }

    fn colour(&self) -> bool {
        self.colour
    }

    fn blocks(&self) -> bool {
        self.blocks
    }

    fn width(&self) -> Option<usize> {
        self.width
    }
}

/// The kinds of text the shell prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Names, headings and the prompt.
    Accent,
    /// Less important details.
    Dim,
    /// Something worked.
    Good,
    /// A caution warning.
    Caution,
    /// A critical warning or an error.
    Danger,
    Bold,
}

/// A set of colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub name: &'static str,
    pub description: &'static str,
    accent: &'static str,
    dim: &'static str,
    good: &'static str,
    caution: &'static str,
    danger: &'static str,
    /// The two ends of the colour run across the logo, as red, green, blue.
    /// It starts at the accent colour of the theme.
    logo: Option<([u8; 3], [u8; 3])>,
}

pub const THEMES: &[Theme] = &[
    Theme {
        name: "midnight",
        description: "Cool blue accents on a dark window (default).",
        accent: "38;5;81",
        dim: "38;5;245",
        good: "38;5;114",
        caution: "38;5;221",
        danger: "38;5;203",
        logo: Some(([95, 215, 255], [135, 95, 255])),
    },
    Theme {
        name: "forest",
        description: "Green accents on a dark window.",
        accent: "38;5;78",
        dim: "38;5;244",
        good: "38;5;150",
        caution: "38;5;222",
        danger: "38;5;209",
        logo: Some(([95, 215, 135], [0, 135, 175])),
    },
    Theme {
        name: "ember",
        description: "Warm amber accents on a dark window.",
        accent: "38;5;215",
        dim: "38;5;245",
        good: "38;5;149",
        caution: "38;5;227",
        danger: "38;5;196",
        logo: Some(([255, 175, 95], [255, 60, 80])),
    },
    Theme {
        name: "paper",
        description: "Darker colours for a light window.",
        accent: "38;5;25",
        dim: "38;5;242",
        good: "38;5;28",
        caution: "38;5;130",
        danger: "38;5;124",
        logo: Some(([0, 95, 175], [95, 0, 135])),
    },
    Theme {
        name: "plain",
        description: "No colours at all.",
        accent: "",
        dim: "",
        good: "",
        caution: "",
        danger: "",
        logo: None,
    },
];

pub const DEFAULT_THEME: &str = "midnight";

pub fn theme_by_name(name: &str) -> Option<Theme> {
    let wanted = name.trim().to_lowercase();
    THEMES.iter().copied().find(|t| t.name == wanted)
}

impl Theme {
    /// Wraps text in the colour of a style. Returns the text unchanged when
    /// colours are off.
    pub fn paint(&self, style: Style, text: &str, colour: bool) -> String {
        let code = match style {
            Style::Accent => self.accent,
            Style::Dim => self.dim,
            Style::Good => self.good,
            Style::Caution => self.caution,
            Style::Danger => self.danger,
            Style::Bold => "1",
        };
        if !colour || code.is_empty() || text.is_empty() {
            return text.to_string();
        }
        format!("\x1b[{code}m{text}\x1b[0m")
    }
}

/// The text of the window title.
pub fn window_title() -> String {
    format!("{} - {}", brand::NAME, brand::TAGLINE)
}

/// The logo: three letters drawn as pixels, five rows high. `#` is a
/// filled pixel. Every pixel is two characters wide on screen.
const LOGO: [&str; 5] = [
    ".###. ####. #...#",
    "#...# #...# #..#.",
    "##### ####. ###..",
    "#...# #..#. #..#.",
    "#...# #...# #...#",
];

/// Width of the logo on screen, in characters.
pub const LOGO_WIDTH: usize = 34;
/// Space left of the logo and between the logo and the text.
const LOGO_MARGIN: usize = 2;
const LOGO_GAP: usize = 3;
/// Below this window width the banner is shown as plain lines.
pub const BANNER_MIN_WIDTH: usize = 66;

/// What the window can show, for the banner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BannerLook {
    /// Colours may be used.
    pub colour: bool,
    /// Block characters are drawn correctly.
    pub blocks: bool,
    /// Width of the window in characters; `None` when it is not known
    /// (for example when the output goes to a file).
    pub width: Option<usize>,
}

/// One row of the logo. With colour, every column gets its own step of the
/// colour run of the theme; without, the pixels are `#` characters.
fn logo_row(theme: &Theme, row: &str, block: bool) -> String {
    let mut out = String::new();
    let mut column = 0usize;
    let mut coloured = false;
    for pixel in row.chars() {
        for _ in 0..2 {
            if pixel == '#' {
                match (block, theme.logo) {
                    (true, Some((from, to))) => {
                        let mix = |i: usize| {
                            let (a, b) = (f64::from(from[i]), f64::from(to[i]));
                            (a + (b - a) * column as f64 / (LOGO_WIDTH - 1) as f64).round() as u8
                        };
                        out.push_str(&format!(
                            "\x1b[38;2;{};{};{}m\u{2588}",
                            mix(0),
                            mix(1),
                            mix(2)
                        ));
                        coloured = true;
                    }
                    (true, None) => out.push('\u{2588}'),
                    (false, _) => out.push('#'),
                }
            } else {
                out.push(' ');
            }
            column += 1;
        }
    }
    if coloured {
        out.push_str("\x1b[0m");
    }
    out
}

/// The lines shown when the shell starts: the logo on the left, and the
/// name, version, tagline, current folder and a hint on the right.
///
/// The logo is drawn with coloured block characters when the window can
/// show them, with `#` characters when it cannot (colour off, output sent
/// to a file, an old console font), and not at all in a narrow window.
pub fn banner(theme: &Theme, look: BannerLook, folder: &Path) -> String {
    let colour = look.colour;
    let name = theme.paint(Style::Accent, brand::NAME, colour);
    let version = theme.paint(Style::Dim, crate::VERSION, colour);
    let tagline = theme.paint(Style::Dim, brand::TAGLINE, colour);
    let hint = format!(
        "Type {} to see what you can do, or {} to close.",
        theme.paint(Style::Accent, "help", colour),
        theme.paint(Style::Accent, "exit", colour)
    );
    const HINT_LENGTH: usize = 51;
    let text_column = LOGO_MARGIN + LOGO_WIDTH + LOGO_GAP;

    if look.width.is_some_and(|w| w < BANNER_MIN_WIDTH) {
        return format!("\n  {name} {version}  -  {tagline}\n  {hint}\n\n");
    }

    let block = colour && look.blocks;
    // The folder is shortened from the left so its end stays readable.
    let room = look.width.unwrap_or(120).saturating_sub(text_column + 1);
    let folder_text = folder.display().to_string();
    let length = folder_text.chars().count();
    let folder_text = if length > room && room > 3 {
        let tail: String = folder_text.chars().skip(length - (room - 3)).collect();
        format!("...{tail}")
    } else {
        folder_text
    };
    let hint_fits = look.width.is_none_or(|w| w > text_column + HINT_LENGTH);
    let right = [
        format!("{name} {version}"),
        tagline,
        String::new(),
        theme.paint(Style::Dim, &folder_text, colour),
        if hint_fits {
            hint.clone()
        } else {
            String::new()
        },
    ];
    let mut out = String::from("\n");
    for (row, text) in LOGO.iter().zip(right) {
        let art = logo_row(theme, row, block);
        let line = format!(
            "{}{art}{}{text}",
            " ".repeat(LOGO_MARGIN),
            " ".repeat(LOGO_GAP)
        );
        out.push_str(line.trim_end());
        out.push('\n');
    }
    if !hint_fits {
        out.push_str(&format!("\n  {hint}\n"));
    }
    out.push('\n');
    out
}

/// The one-line banner of the custom window: mini logo text, name,
/// version, tagline and the help hint, all on one line.
pub fn one_line_banner(theme: &Theme, colour: bool) -> String {
    format!(
        "\n  {} {} {}  {}  \u{b7}  type {} to begin\n\n",
        theme.paint(Style::Accent, "ARK", colour),
        theme.paint(Style::Accent, brand::NAME, colour),
        theme.paint(Style::Dim, crate::VERSION, colour),
        theme.paint(Style::Dim, brand::TAGLINE, colour),
        theme.paint(Style::Accent, "help", colour),
    )
}

/// The custom window's two-line prompt: the folder and, inside a Git
/// repository, the branch (`git:main`, `git:main*` when changed) on
/// the first line, then `>` where the command is typed.
pub fn window_prompt(theme: &Theme, colour: bool, folder: &Path, git: Option<&GitInfo>) -> String {
    let mut first = theme.paint(Style::Accent, &folder.display().to_string(), colour);
    if let Some(git) = git {
        first.push_str("  ");
        first.push_str(&theme.paint(Style::Good, &git.label(), colour));
    }
    format!("{first}\n{} ", theme.paint(Style::Accent, ">", colour))
}

/// The prompt: the product name, the current folder and `>`.
pub fn prompt(theme: &Theme, colour: bool, folder: &Path) -> String {
    format!(
        "{} {}{} ",
        theme.paint(Style::Accent, brand::NAME, colour),
        folder.display(),
        theme.paint(Style::Accent, ">", colour)
    )
}

/// Formats a number of bytes for people, for example `1.4 GB`.
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["bytes", "KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return if bytes == 1 {
            "1 byte".to_string()
        } else {
            format!("{bytes} bytes")
        };
    }
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if value >= 100.0 {
        format!("{value:.0} {}", UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// Pads or shortens text to a fixed width, counting characters.
pub fn fit(text: &str, width: usize) -> String {
    let count = text.chars().count();
    if count <= width {
        format!("{text}{}", " ".repeat(width - count))
    } else if width <= 3 {
        text.chars().take(width).collect()
    } else {
        let short: String = text.chars().take(width - 3).collect();
        format!("{short}...")
    }
}

/// Right-aligns text in a fixed width.
pub fn fit_right(text: &str, width: usize) -> String {
    let count = text.chars().count();
    if count >= width {
        text.to_string()
    } else {
        format!("{}{text}", " ".repeat(width - count))
    }
}

/// "1 file" or "3 files".
pub fn plural(count: u64, singular: &str, plural: &str) -> String {
    if count == 1 {
        format!("1 {singular}")
    } else {
        format!("{count} {plural}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_naturally() {
        assert_eq!(human_size(0), "0 bytes");
        assert_eq!(human_size(1), "1 byte");
        assert_eq!(human_size(1023), "1023 bytes");
        assert_eq!(human_size(1024), "1.0 KB");
        assert_eq!(human_size(1536), "1.5 KB");
        assert_eq!(human_size(5 * 1024 * 1024), "5.0 MB");
        assert_eq!(human_size(250 * 1024 * 1024 * 1024), "250 GB");
        assert_eq!(human_size(u64::MAX), "16777216 TB");
    }

    #[test]
    fn fit_pads_and_shortens() {
        assert_eq!(fit("abc", 5), "abc  ");
        assert_eq!(fit("abcdefgh", 6), "abc...");
        assert_eq!(fit("abcdefgh", 2), "ab");
        assert_eq!(fit_right("7", 3), "  7");
        assert_eq!(fit_right("1234", 3), "1234");
    }

    #[test]
    fn plural_picks_the_right_word() {
        assert_eq!(plural(1, "file", "files"), "1 file");
        assert_eq!(plural(0, "file", "files"), "0 files");
    }

    #[test]
    fn paint_respects_colour_switch() {
        let theme = theme_by_name("midnight").unwrap();
        assert_eq!(theme.paint(Style::Accent, "x", false), "x");
        assert!(theme.paint(Style::Accent, "x", true).starts_with("\x1b["));
        let plain = theme_by_name("plain").unwrap();
        assert_eq!(plain.paint(Style::Accent, "x", true), "x");
    }

    #[test]
    fn every_theme_is_found_by_name_and_names_are_unique() {
        for t in THEMES {
            assert_eq!(theme_by_name(t.name).unwrap().name, t.name);
            assert_eq!(THEMES.iter().filter(|o| o.name == t.name).count(), 1);
        }
        assert!(theme_by_name(DEFAULT_THEME).is_some());
        assert!(theme_by_name("nope").is_none());
    }

    #[test]
    fn banner_and_title_use_the_brand_name() {
        let theme = theme_by_name("plain").unwrap();
        let look = BannerLook {
            colour: false,
            blocks: false,
            width: None,
        };
        assert!(banner(&theme, look, Path::new("/tmp")).contains(brand::NAME));
        assert!(window_title().starts_with(brand::NAME));
        let p = prompt(&theme, false, Path::new("/tmp"));
        assert_eq!(p, format!("{} /tmp> ", brand::NAME));
    }

    /// The text of a banner without its colour codes.
    fn strip(text: &str) -> String {
        let mut out = String::new();
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                for d in chars.by_ref() {
                    if d == 'm' {
                        break;
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    const PLAIN_LOGO: [&str; 5] = [
        "    ######    ########    ##      ##",
        "  ##      ##  ##      ##  ##    ##",
        "  ##########  ########    ######",
        "  ##      ##  ##    ##    ##    ##",
        "  ##      ##  ##      ##  ##      ##",
    ];

    #[test]
    fn the_plain_banner_draws_the_logo_with_ordinary_characters() {
        let theme = theme_by_name("midnight").unwrap();
        // Colour off, or output sent to a file: no colour codes, no blocks.
        for look in [
            BannerLook {
                colour: false,
                blocks: true,
                width: Some(120),
            },
            BannerLook {
                colour: false,
                blocks: false,
                width: None,
            },
            // Colour on, but the console font cannot draw blocks.
            BannerLook {
                colour: true,
                blocks: false,
                width: Some(120),
            },
        ] {
            let text = strip(&banner(&theme, look, Path::new("C:\\Users\\Ali")));
            assert!(text.is_ascii(), "{text}");
            let lines: Vec<&str> = text.lines().collect();
            assert_eq!(lines.len(), 7, "{text}");
            assert_eq!(lines[0], "");
            for (line, art) in lines[1..6].iter().zip(PLAIN_LOGO) {
                assert!(line.starts_with(art), "{line:?} / {art:?}");
            }
            assert_eq!(
                lines[1],
                format!(
                    "{}   {} {}",
                    fit(PLAIN_LOGO[0], 36),
                    brand::NAME,
                    crate::VERSION
                )
            );
            assert!(lines[2].ends_with(brand::TAGLINE));
            assert_eq!(lines[3], PLAIN_LOGO[2]);
            assert!(lines[4].ends_with("C:\\Users\\Ali"));
            assert!(lines[5].ends_with("Type help to see what you can do, or exit to close."));
        }
        let off = BannerLook {
            colour: false,
            blocks: true,
            width: Some(120),
        };
        assert!(!banner(&theme, off, Path::new("/tmp")).contains('\x1b'));
        // The plain theme has no colours, so its logo stays ordinary too
        // unless blocks can be shown, and then they carry no colour codes.
        let plain = theme_by_name("plain").unwrap();
        let on = BannerLook {
            colour: true,
            blocks: true,
            width: Some(120),
        };
        let text = banner(&plain, on, Path::new("/tmp"));
        assert!(!text.contains('\x1b'));
        assert!(text.contains('\u{2588}'));
    }

    #[test]
    fn the_colour_banner_runs_the_theme_colours_across_block_characters() {
        let look = BannerLook {
            colour: true,
            blocks: true,
            width: Some(120),
        };
        for theme in THEMES.iter().filter(|t| t.logo.is_some()) {
            let text = banner(theme, look, Path::new("/tmp"));
            let (from, to) = theme.logo.unwrap();
            // The run starts exactly at the first colour and ends at the last.
            let first = format!("\x1b[38;2;{};{};{}m\u{2588}", from[0], from[1], from[2]);
            let last = format!("\x1b[38;2;{};{};{}m\u{2588}", to[0], to[1], to[2]);
            assert!(text.contains(&first), "{}", theme.name);
            assert!(text.contains(&last), "{}", theme.name);
            assert!(!text.contains('#'), "{}", theme.name);
            // Same shape as the plain logo, pixel for pixel.
            let stripped = strip(&text).replace('\u{2588}', "#");
            let lines: Vec<&str> = stripped.lines().collect();
            assert_eq!(lines.len(), 7);
            for (line, art) in lines[1..6].iter().zip(PLAIN_LOGO) {
                assert!(line.starts_with(art), "{line:?}");
            }
            // 39 filled pixels (A 14, R 14, K 11), two characters each.
            assert_eq!(text.matches('\u{2588}').count(), 2 * 39);
            // Every line that has colour ends with colours switched off.
            for line in text.lines().filter(|l| l.contains('\x1b')) {
                assert!(line.contains("\x1b[0m"));
            }
            assert!(stripped.contains(brand::NAME) && stripped.contains(brand::TAGLINE));
        }
        // Different themes give different colours.
        let a = banner(&THEMES[0], look, Path::new("/tmp"));
        let b = banner(&THEMES[1], look, Path::new("/tmp"));
        assert_ne!(a, b);
    }

    #[test]
    fn a_narrow_window_gets_a_banner_that_fits() {
        let theme = theme_by_name("midnight").unwrap();
        // Narrower than the logo and its text: the short two-line banner.
        for width in [20, 40, BANNER_MIN_WIDTH - 1] {
            let look = BannerLook {
                colour: true,
                blocks: true,
                width: Some(width),
            };
            let text = strip(&banner(&theme, look, Path::new("/tmp")));
            assert!(!text.contains('\u{2588}') && !text.contains('#'));
            assert_eq!(
                text,
                format!(
                    "\n  {} {}  -  {}\n  Type help to see what you can do, or exit to close.\n\n",
                    brand::NAME,
                    crate::VERSION,
                    brand::TAGLINE
                )
            );
        }
        // A window of 80 columns: the logo stays, the hint moves below it
        // and a long folder is shortened, so no line is wider than the window.
        let look = BannerLook {
            colour: true,
            blocks: true,
            width: Some(80),
        };
        let long =
            Path::new("C:\\Users\\Ali\\Documents\\Projects\\2026\\Semester 3\\Reports\\Final");
        let text = strip(&banner(&theme, look, long));
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 9, "{text}");
        assert!(lines.iter().all(|l| l.chars().count() < 80), "{text}");
        assert!(lines[4].contains("...") && lines[4].ends_with("Reports\\Final"));
        assert_eq!(
            lines[7],
            "  Type help to see what you can do, or exit to close."
        );
        // A wide window keeps everything beside the logo, in seven lines.
        let wide = BannerLook {
            colour: true,
            blocks: true,
            width: Some(100),
        };
        assert_eq!(strip(&banner(&theme, wide, long)).lines().count(), 7);
    }

    #[test]
    fn script_io_replays_lines_and_records_output() {
        let mut io = ScriptIo::new(&["one", "two"]);
        io.write("> ");
        assert_eq!(io.read_line().as_deref(), Some("one"));
        assert_eq!(io.read_line().as_deref(), Some("two"));
        assert_eq!(io.read_line(), None);
        assert_eq!(io.output, "> one\ntwo\n");
    }
}
