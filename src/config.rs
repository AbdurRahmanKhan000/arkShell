//! User settings, kept in a small text file.

use crate::brand;
use crate::ui;
use std::path::{Path, PathBuf};

pub const SETTINGS_FILE: &str = "settings.toml";
pub const MIN_HISTORY: usize = 10;
pub const MAX_HISTORY: usize = 10_000;
/// Text size of the custom window when nothing was chosen.
pub const DEFAULT_TEXT_SIZE: i32 = 13;
pub const MIN_TEXT_SIZE: i32 = 11;
pub const MAX_TEXT_SIZE: i32 = 24;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Name of the colour theme.
    pub theme: String,
    /// Show the banner when the shell starts.
    pub banner: bool,
    /// How many typed commands are remembered.
    pub history_limit: usize,
    /// Use the font chosen with the font commands again at the next start.
    pub keep_font: bool,
    /// The font chosen with the font commands. Empty leaves the console's
    /// own font alone.
    pub font: String,
    /// The text size chosen with the font commands. Zero leaves it alone.
    pub font_size: i16,
    /// Window colours: "dark" (default), "light" or "system" (follow
    /// the Windows setting).
    pub window_theme: String,
    /// Text size in the custom window, in points.
    pub window_text_size: i32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            theme: ui::DEFAULT_THEME.to_string(),
            banner: true,
            history_limit: 1000,
            keep_font: false,
            font: String::new(),
            font_size: 0,
            window_theme: "dark".to_string(),
            window_text_size: DEFAULT_TEXT_SIZE,
        }
    }
}

/// Shown for a font setting that leaves the console as it is.
pub const UNCHANGED: &str = "unchanged";

/// The settings a user can change, with a short explanation of each.
pub const KEYS: &[(&str, &str)] = &[
    ("theme", "Colour theme. Type `theme` to see the choices."),
    ("banner", "Show the welcome lines at start: on or off."),
    (
        "history_limit",
        "How many typed commands are remembered: 10 to 10000.",
    ),
    (
        "keep_font",
        "Use the font chosen with the font commands at the next start: on or off.",
    ),
    (
        "font",
        "Font kept for the next start. Change it with `font name <font>`.",
    ),
    (
        "font_size",
        "Text size kept for the next start. Change it with `font size <number>`.",
    ),
    (
        "window_theme",
        "Window colours: dark, light or system (follow Windows).",
    ),
    (
        "window_text_size",
        "Text size in the window: 11 to 24. Change it with `bigger text` or `smaller text`.",
    ),
];

fn parse_switch(value: &str) -> Option<bool> {
    match value.trim().to_lowercase().as_str() {
        "on" | "yes" | "true" => Some(true),
        "off" | "no" | "false" => Some(false),
        _ => None,
    }
}

impl Config {
    /// Changes one setting. The error text is ready to show to the user.
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        let key = key.trim().to_lowercase().replace([' ', '-'], "_");
        let value = value.trim();
        match key.as_str() {
            "theme" => match ui::theme_by_name(value) {
                Some(t) => {
                    self.theme = t.name.to_string();
                    Ok(())
                }
                None => Err(format!(
                    "There is no theme named \"{value}\". Type `theme` to see the choices."
                )),
            },
            "banner" => match parse_switch(value) {
                Some(on) => {
                    self.banner = on;
                    Ok(())
                }
                None => Err("The banner setting accepts on or off.".to_string()),
            },
            "history_limit" | "history" => match value.parse::<usize>() {
                Ok(n) if (MIN_HISTORY..=MAX_HISTORY).contains(&n) => {
                    self.history_limit = n;
                    Ok(())
                }
                _ => Err(format!(
                    "The history limit must be a number from {MIN_HISTORY} to {MAX_HISTORY}."
                )),
            },
            "keep_font" => match parse_switch(value) {
                Some(on) => {
                    self.keep_font = on;
                    if !on {
                        self.font.clear();
                        self.font_size = 0;
                    }
                    Ok(())
                }
                None => Err("The keep_font setting accepts on or off.".to_string()),
            },
            "font" => {
                if value.is_empty() || value.eq_ignore_ascii_case(UNCHANGED) {
                    self.font.clear();
                } else {
                    self.font = crate::console::parse_font_name(value)?;
                }
                Ok(())
            }
            "font_size" => {
                if value.is_empty() || value == "0" || value.eq_ignore_ascii_case(UNCHANGED) {
                    self.font_size = 0;
                } else {
                    self.font_size = crate::console::parse_font_size(value)?;
                }
                Ok(())
            }
            "window_theme" => {
                let wanted = value.trim().to_lowercase();
                match wanted.as_str() {
                    "dark" | "light" | "system" => {
                        self.window_theme = wanted;
                        Ok(())
                    }
                    _ => Err("The window theme accepts dark, light or system.".to_string()),
                }
            }
            "window_text_size" | "text_size" => match value.parse::<i32>() {
                Ok(n) if (MIN_TEXT_SIZE..=MAX_TEXT_SIZE).contains(&n) => {
                    self.window_text_size = n;
                    Ok(())
                }
                _ => Err(format!(
                    "The window text size must be a number from {MIN_TEXT_SIZE} to {MAX_TEXT_SIZE}."
                )),
            },
            _ => Err(format!(
                "There is no setting named \"{key}\". Type `settings` to see them."
            )),
        }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        match key {
            "theme" => Some(self.theme.clone()),
            "banner" => Some(if self.banner { "on" } else { "off" }.to_string()),
            "history_limit" => Some(self.history_limit.to_string()),
            "keep_font" => Some(if self.keep_font { "on" } else { "off" }.to_string()),
            "font" => Some(if self.font.is_empty() {
                UNCHANGED.to_string()
            } else {
                self.font.clone()
            }),
            "font_size" => Some(if self.font_size == 0 {
                UNCHANGED.to_string()
            } else {
                self.font_size.to_string()
            }),
            "window_theme" => Some(self.window_theme.clone()),
            "window_text_size" => Some(self.window_text_size.to_string()),
            _ => None,
        }
    }

    pub fn to_text(&self) -> String {
        format!(
            "# Settings of {}. Change them here or with the `settings` command.\ntheme = \"{}\"\nbanner = {}\nhistory_limit = {}\nkeep_font = {}\nfont = \"{}\"\nfont_size = {}\nwindow_theme = \"{}\"\nwindow_text_size = {}\n",
            brand::NAME,
            self.theme,
            self.banner,
            self.history_limit,
            self.keep_font,
            self.font,
            self.font_size,
            self.window_theme,
            self.window_text_size
        )
    }

    /// Reads settings from text. Unknown or broken lines are ignored so a
    /// damaged file never stops the shell from starting.
    pub fn from_text(text: &str) -> Config {
        let mut config = Config::default();
        let Ok(table) = text.parse::<toml::Table>() else {
            return config;
        };
        // `keep_font` first: switching it off also forgets the kept font.
        let mut entries: Vec<(String, toml::Value)> = table.into_iter().collect();
        entries.sort_by_key(|(key, _)| key != "keep_font");
        for (key, value) in entries {
            let value = match value {
                toml::Value::String(s) => s,
                toml::Value::Boolean(b) => if b { "on" } else { "off" }.to_string(),
                toml::Value::Integer(i) => i.to_string(),
                _ => continue,
            };
            let _ = config.set(&key, &value);
        }
        if !config.keep_font {
            config.font.clear();
            config.font_size = 0;
        }
        config
    }

    pub fn load(dir: &Path) -> Config {
        match std::fs::read_to_string(dir.join(SETTINGS_FILE)) {
            Ok(text) => Config::from_text(&text),
            Err(_) => Config::default(),
        }
    }

    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        std::fs::write(dir.join(SETTINGS_FILE), self.to_text())
    }
}

/// A few settings changed in the window's settings panel, handed to a
/// running session so its next save does not undo them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConfigPatch {
    pub theme: Option<String>,
    pub banner: Option<bool>,
    pub keep_font: Option<bool>,
    pub window_theme: Option<String>,
    pub window_text_size: Option<i32>,
}

impl ConfigPatch {
    pub fn apply(&self, config: &mut Config) {
        if let Some(v) = &self.theme {
            config.theme = v.clone();
        }
        if let Some(v) = self.banner {
            config.banner = v;
        }
        if let Some(v) = self.keep_font {
            config.keep_font = v;
        }
        if let Some(v) = &self.window_theme {
            config.window_theme = v.clone();
        }
        if let Some(v) = self.window_text_size {
            config.window_text_size = v.clamp(MIN_TEXT_SIZE, MAX_TEXT_SIZE);
        }
    }
}

/// The folder where settings and history are kept on this PC.
pub fn default_data_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os(brand::DATA_DIR_ENV).filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    };
    base.map(|b| b.join(brand::DATA_DIR))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_sensible() {
        let c = Config::default();
        assert_eq!(c.theme, ui::DEFAULT_THEME);
        assert!(c.banner);
        assert_eq!(c.history_limit, 1000);
    }

    #[test]
    fn text_round_trip_keeps_every_setting() {
        let mut c = Config::default();
        c.set("theme", "Forest").unwrap();
        c.set("banner", "off").unwrap();
        c.set("history limit", "250").unwrap();
        assert_eq!(Config::from_text(&c.to_text()), c);
        c.set("keep font", "on").unwrap();
        c.set("font", "cascadia mono").unwrap();
        c.set("font_size", "18").unwrap();
        assert_eq!(c.font, "Cascadia Mono");
        assert_eq!(Config::from_text(&c.to_text()), c);
    }

    #[test]
    fn the_font_is_left_alone_unless_the_user_asks() {
        let c = Config::default();
        assert!(!c.keep_font);
        assert_eq!(c.get("font").unwrap(), UNCHANGED);
        assert_eq!(c.get("font_size").unwrap(), UNCHANGED);
        let mut c = Config::default();
        assert!(c.set("font_size", "99").is_err());
        assert!(c.set("font", "a|b").is_err());
        c.set("keep_font", "on").unwrap();
        c.set("font", "Consolas").unwrap();
        c.set("font_size", "22").unwrap();
        // Switching the setting off forgets the kept font.
        c.set("keep_font", "off").unwrap();
        assert_eq!(c, Config::default());
        // A kept font without the switch is not used.
        let c = Config::from_text("font = \"Consolas\"\nfont_size = 22\nkeep_font = false\n");
        assert_eq!(c, Config::default());
    }

    #[test]
    fn wrong_values_are_refused_with_a_clear_message() {
        let mut c = Config::default();
        assert!(c.set("theme", "neon").unwrap_err().contains("no theme"));
        assert!(c.set("banner", "maybe").unwrap_err().contains("on or off"));
        assert!(c.set("history_limit", "5").is_err());
        assert!(c.set("history_limit", "abc").is_err());
        assert!(c.set("volume", "3").unwrap_err().contains("no setting"));
        assert_eq!(c, Config::default());
    }

    #[test]
    fn damaged_file_falls_back_to_defaults() {
        assert_eq!(Config::from_text("this is not = = toml"), Config::default());
        let c = Config::from_text("theme = \"ember\"\nbanner = \"sometimes\"\nextra = 1\n");
        assert_eq!(c.theme, "ember");
        assert!(c.banner);
    }

    #[test]
    fn window_settings_round_trip() {
        let mut c = Config::default();
        assert_eq!(c.window_theme, "dark");
        assert_eq!(c.window_text_size, DEFAULT_TEXT_SIZE);
        c.set("window theme", "light").unwrap();
        c.set("window_text_size", "18").unwrap();
        assert_eq!(Config::from_text(&c.to_text()), c);
        assert!(c.set("window_theme", "neon").is_err());
        assert!(c.set("window_text_size", "99").is_err());
        let patch = ConfigPatch {
            window_theme: Some("system".to_string()),
            window_text_size: Some(99),
            ..ConfigPatch::default()
        };
        patch.apply(&mut c);
        assert_eq!(c.window_theme, "system");
        assert_eq!(c.window_text_size, MAX_TEXT_SIZE);
    }

    #[test]
    fn every_listed_key_can_be_read() {
        let c = Config::default();
        for (key, _) in KEYS {
            assert!(c.get(key).is_some(), "{key}");
        }
    }

    #[test]
    fn save_and_load_use_the_given_folder() {
        let dir = std::env::temp_dir().join(format!("cfg-test-{}", std::process::id()));
        let mut c = Config::default();
        c.set("theme", "paper").unwrap();
        c.save(&dir).unwrap();
        assert_eq!(Config::load(&dir), c);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(Config::load(&dir), Config::default());
    }
}
