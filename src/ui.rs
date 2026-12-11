//! Window title, banner, colours and prompt, and the input/output layer.

use crate::brand;
use std::collections::VecDeque;
use std::io::{BufRead, IsTerminal, Write};
use std::path::Path;

/// Where the shell reads from and writes to. The real console and the
/// scripted console used by the tests both implement this.
pub trait Io {
    fn write(&mut self, text: &str);
    /// Reads one line. `None` means the input has ended.
    fn read_line(&mut self) -> Option<String>;
    /// True when colours may be used.
    fn colour(&self) -> bool {
        false
    }
}

/// The real console.
pub struct ConsoleIo {
    colour: bool,
}

impl ConsoleIo {
    pub fn new() -> Self {
        let colour = std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
        ConsoleIo { colour }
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

    fn colour(&self) -> bool {
        self.colour
    }
}

/// A console driven by a list of prepared lines. Everything written is kept
/// in `output` so tests can read it.
#[derive(Default)]
pub struct ScriptIo {
    pub input: VecDeque<String>,
    pub output: String,
}

impl ScriptIo {
    pub fn new(lines: &[&str]) -> Self {
        ScriptIo {
            input: lines.iter().map(|l| l.to_string()).collect(),
            output: String::new(),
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
    },
    Theme {
        name: "forest",
        description: "Green accents on a dark window.",
        accent: "38;5;78",
        dim: "38;5;244",
        good: "38;5;150",
        caution: "38;5;222",
        danger: "38;5;209",
    },
    Theme {
        name: "ember",
        description: "Warm amber accents on a dark window.",
        accent: "38;5;215",
        dim: "38;5;245",
        good: "38;5;149",
        caution: "38;5;227",
        danger: "38;5;196",
    },
    Theme {
        name: "paper",
        description: "Darker colours for a light window.",
        accent: "38;5;25",
        dim: "38;5;242",
        good: "38;5;28",
        caution: "38;5;130",
        danger: "38;5;124",
    },
    Theme {
        name: "plain",
        description: "No colours at all.",
        accent: "",
        dim: "",
        good: "",
        caution: "",
        danger: "",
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

/// The lines shown when the shell starts.
pub fn banner(theme: &Theme, colour: bool) -> String {
    let name = theme.paint(Style::Accent, brand::NAME, colour);
    let version = theme.paint(Style::Dim, crate::VERSION, colour);
    let tagline = theme.paint(Style::Dim, brand::TAGLINE, colour);
    let hint = format!(
        "Type {} to see what you can do, or {} to close.",
        theme.paint(Style::Accent, "help", colour),
        theme.paint(Style::Accent, "exit", colour)
    );
    format!("\n  {name} {version}  -  {tagline}\n  {hint}\n\n")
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
        assert!(banner(&theme, false).contains(brand::NAME));
        assert!(window_title().starts_with(brand::NAME));
        let p = prompt(&theme, false, Path::new("/tmp"));
        assert_eq!(p, format!("{} /tmp> ", brand::NAME));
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
