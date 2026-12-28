//! Appearance: the font and the text size of the console window.
//!
//! The shell leaves the font alone unless one of these commands is used.

use super::Handler;
use crate::config;
use crate::console::{self, FontInfo, Host};
use crate::shell::{CmdResult, Session};
use crate::ui::Style;
use crate::understand::Args;

pub const HANDLERS: &[Handler] = &[
    Handler {
        id: "appearance.font",
        run: show,
        preview: None,
    },
    Handler {
        id: "appearance.font-size",
        run: size,
        preview: None,
    },
    Handler {
        id: "appearance.font-name",
        run: name,
        preview: None,
    },
    Handler {
        id: "appearance.bigger-text",
        run: bigger,
        preview: None,
    },
    Handler {
        id: "appearance.smaller-text",
        run: smaller,
        preview: None,
    },
    Handler {
        id: "appearance.reset-font",
        run: reset,
        preview: None,
    },
];

/// The font in use now, or the reason it cannot be read or changed.
fn current(s: &mut Session) -> Result<FontInfo, String> {
    match s.console.host() {
        Host::None => Err(console::FontProblem::NoConsole.message()),
        Host::WindowsTerminal => Err(console::FontProblem::WindowsTerminal.message()),
        Host::Classic => s
            .console
            .state()
            .and_then(|state| state.font)
            .ok_or_else(|| console::FontProblem::NotReported.message()),
    }
}

/// In the custom window the text size is the window's own setting; it
/// is remembered for the next start.
fn window_size(s: &mut Session, size: i32) -> CmdResult {
    if !(config::MIN_TEXT_SIZE..=config::MAX_TEXT_SIZE).contains(&size) {
        return Err(format!(
            "The text size in this window must be a whole number from {} to {}.",
            config::MIN_TEXT_SIZE,
            config::MAX_TEXT_SIZE
        ));
    }
    s.config.window_text_size = size;
    s.save_config();
    s.io.window_action(&format!("text-size:{size}"));
    s.say_styled(Style::Good, &format!("The text size is now {size}."));
    Ok(())
}

fn show(s: &mut Session, _args: &Args) -> CmdResult {
    if s.in_window() {
        s.blank();
        let face = if s.config.font.is_empty() {
            "Cascadia Mono".to_string()
        } else {
            s.config.font.clone()
        };
        s.say(&format!(
            "Font in this window: {face}, text size {}.",
            s.config.window_text_size
        ));
        s.blank();
        s.say_styled(
            Style::Dim,
            &format!(
                "Change the size:  font size <{} to {}>, bigger text, smaller text",
                config::MIN_TEXT_SIZE,
                config::MAX_TEXT_SIZE
            ),
        );
        s.say_styled(
            Style::Dim,
            "Change the font:  font name <font>   for example Cascadia Mono, Consolas",
        );
        s.say_styled(Style::Dim, "Go back:          reset font");
        s.blank();
        return Ok(());
    }
    let font = current(s)?;
    s.blank();
    s.say(&format!("Font in this window: {}", font.describe()));
    if let Some(start) = s.guard.start_font().cloned() {
        if !start.same_look(&font) {
            s.say(&format!("At the start it was: {}", start.describe()));
        }
    }
    s.blank();
    s.say_styled(
        Style::Dim,
        &format!(
            "Change the size:  font size <{} to {}>, bigger text, smaller text",
            console::MIN_FONT_SIZE,
            console::MAX_FONT_SIZE
        ),
    );
    s.say_styled(
        Style::Dim,
        &format!(
            "Change the font:  font name <font>   for example {}",
            console::SUGGESTED_FONTS.join(", ")
        ),
    );
    s.say_styled(Style::Dim, "Go back:          reset font");
    let kept = if s.config.keep_font {
        "The font you choose is used again at the next start (keep_font is on)."
    } else {
        "The choice lasts until this window is closed. To keep it: set keep_font to on"
    };
    s.say_styled(Style::Dim, kept);
    s.blank();
    Ok(())
}

/// Applies a font the user asked for and reports the result.
fn apply(s: &mut Session, wish: &FontInfo) -> CmdResult {
    let font = s
        .guard
        .choose_font(s.console.as_mut(), wish)
        .map_err(|problem| problem.message())?;
    if s.config.keep_font {
        s.config.font = font.face.clone();
        s.config.font_size = font.height;
        s.save_config();
    }
    s.say_styled(
        Style::Good,
        &format!("The font is now {}.", font.describe()),
    );
    Ok(())
}

fn size(s: &mut Session, args: &Args) -> CmdResult {
    if s.in_window() {
        let wanted = args.get("size").unwrap_or_default().trim();
        let size: i32 = wanted.parse().map_err(|_| {
            format!(
                "The text size in this window must be a whole number from {} to {}.",
                config::MIN_TEXT_SIZE,
                config::MAX_TEXT_SIZE
            )
        })?;
        return window_size(s, size);
    }
    let height = console::parse_font_size(args.get("size").unwrap_or_default())?;
    let font = current(s)?;
    let wish = console::resized(&font, height)?;
    apply(s, &wish)
}

fn name(s: &mut Session, args: &Args) -> CmdResult {
    let face = console::parse_font_name(args.get("name").unwrap_or_default())?;
    if s.in_window() {
        s.config.font = face.clone();
        if s.config.keep_font {
            s.save_config();
        }
        s.io.window_action(&format!("font:{face}"));
        s.say_styled(Style::Good, &format!("The font is now {face}."));
        return Ok(());
    }
    let font = current(s)?;
    let wish = console::renamed(&font, &face);
    apply(s, &wish)
}

fn step(s: &mut Session, change: i16) -> CmdResult {
    if s.in_window() {
        let size = (s.config.window_text_size + i32::from(change))
            .clamp(config::MIN_TEXT_SIZE, config::MAX_TEXT_SIZE);
        if size == s.config.window_text_size {
            return Err(format!("The text is already at size {size}."));
        }
        return window_size(s, size);
    }
    let font = current(s)?;
    let height = font.height + change;
    if height > console::MAX_FONT_SIZE {
        return Err(format!(
            "The text is already at size {}; the largest size is {}.",
            font.height,
            console::MAX_FONT_SIZE
        ));
    }
    if height < console::MIN_FONT_SIZE {
        return Err(format!(
            "The text is already at size {}; the smallest size is {}.",
            font.height,
            console::MIN_FONT_SIZE
        ));
    }
    let wish = console::resized(&font, height)?;
    apply(s, &wish)
}

fn bigger(s: &mut Session, _args: &Args) -> CmdResult {
    step(s, console::FONT_STEP)
}

fn smaller(s: &mut Session, _args: &Args) -> CmdResult {
    step(s, -console::FONT_STEP)
}

fn reset(s: &mut Session, _args: &Args) -> CmdResult {
    if s.in_window() {
        s.config.font.clear();
        s.config.window_text_size = config::DEFAULT_TEXT_SIZE;
        s.save_config();
        s.io.window_action("reset-font");
        s.say_styled(
            Style::Good,
            &format!(
                "The font is back to Cascadia Mono, text size {}.",
                config::DEFAULT_TEXT_SIZE
            ),
        );
        return Ok(());
    }
    let font = current(s)?;
    let Some(start) = s.guard.start_font().cloned() else {
        return Err(console::FontProblem::NotReported.message());
    };
    let forgotten = !s.config.font.is_empty() || s.config.font_size != 0;
    if forgotten {
        s.config.font.clear();
        s.config.font_size = 0;
        s.save_config();
    }
    if start.same_look(&font) && s.guard.wanted_font().is_some_and(|w| w.same_look(&start)) {
        s.say(&format!(
            "The font is already the one from the start: {}.",
            start.describe()
        ));
        return Ok(());
    }
    s.guard.restore_start(s.console.as_mut());
    let now = current(s)?;
    s.say_styled(
        Style::Good,
        &format!("The font is back to {}.", now.describe()),
    );
    Ok(())
}
