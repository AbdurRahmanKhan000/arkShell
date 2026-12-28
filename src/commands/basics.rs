//! Shell basics: help, explain, clear, history, settings, theme, about, exit.

use super::{parse_count, Handler};
use crate::brand;
use crate::config::{self, Config};
use crate::help;
use crate::runner::SystemLookup;
use crate::shell::{CmdResult, Session};
use crate::ui::{self, Style};
use crate::understand::Args;

pub const HANDLERS: &[Handler] = &[
    Handler {
        id: "basics.help",
        run: help_command,
        preview: None,
    },
    Handler {
        id: "basics.explain",
        run: explain,
        preview: None,
    },
    Handler {
        id: "basics.clear",
        run: clear,
        preview: None,
    },
    Handler {
        id: "basics.history",
        run: history,
        preview: None,
    },
    Handler {
        id: "basics.settings",
        run: settings,
        preview: None,
    },
    Handler {
        id: "basics.theme",
        run: theme,
        preview: None,
    },
    Handler {
        id: "basics.about",
        run: about,
        preview: None,
    },
    Handler {
        id: "basics.exit",
        run: exit,
        preview: None,
    },
];

fn help_command(s: &mut Session, args: &Args) -> CmdResult {
    let theme = s.theme();
    let colour = s.io.colour();
    let text = match args.get("topic") {
        Some(topic) => help::topic(&s.reg, topic, &theme, colour),
        None => help::overview(&s.reg, &theme, colour),
    };
    s.io.write(&text);
    Ok(())
}

fn explain(s: &mut Session, args: &Args) -> CmdResult {
    let text = args.get("command").unwrap_or_default();
    let lookup = SystemLookup {
        folder: s.folder.clone(),
    };
    let answer = help::explain(&s.reg, text, &lookup, &s.theme(), s.io.colour());
    s.io.write(&answer);
    Ok(())
}

fn clear(s: &mut Session, _args: &Args) -> CmdResult {
    s.clear_screen();
    Ok(())
}

fn history(s: &mut Session, args: &Args) -> CmdResult {
    let count = parse_count(args.get("count"), 25, config::MAX_HISTORY)?;
    if s.history.is_empty() {
        s.say("No commands have been typed yet.");
        return Ok(());
    }
    let lines: Vec<String> = s
        .history
        .recent(count)
        .into_iter()
        .map(|(number, line)| format!("{}  {line}", ui::fit_right(&number.to_string(), 5)))
        .collect();
    for line in lines {
        s.say(&line);
    }
    Ok(())
}

fn show_settings(s: &mut Session) {
    s.blank();
    for (key, about) in config::KEYS {
        let value = s.config.get(key).unwrap_or_default();
        let line = format!(
            "{}  {}  {}",
            s.paint(Style::Accent, &ui::fit(key, 17)),
            ui::fit(&value, 10),
            s.paint(Style::Dim, about)
        );
        s.say(&line);
    }
    let place = match &s.data_dir {
        Some(dir) => format!("Saved in: {}", dir.join(config::SETTINGS_FILE).display()),
        None => "Settings are not saved in this session.".to_string(),
    };
    s.blank();
    s.say_styled(Style::Dim, &place);
    s.say_styled(Style::Dim, "Change one with: set <setting> to <value>");
    s.blank();
}

fn settings(s: &mut Session, args: &Args) -> CmdResult {
    if args.phrase_has("reset") {
        s.config = Config::default();
        s.history.set_limit(s.config.history_limit);
        s.save_config();
        s.io.window_action("settings-reset");
        s.say_styled(Style::Good, "All settings are back to their defaults.");
        return Ok(());
    }
    let (Some(key), Some(value)) = (args.get("key"), args.get("value")) else {
        show_settings(s);
        return Ok(());
    };
    s.config.set(key, value)?;
    s.history.set_limit(s.config.history_limit);
    s.save_config();
    let key = key.trim().to_lowercase().replace([' ', '-'], "_");
    let key = if key == "history" {
        "history_limit".to_string()
    } else {
        key
    };
    let now = s.config.get(&key).unwrap_or_default();
    // The custom window follows settings that change how it looks.
    match key.as_str() {
        "window_theme" => {
            s.io.window_action(&format!("window-theme:{now}"));
        }
        "window_text_size" => {
            s.io.window_action(&format!("text-size:{now}"));
        }
        "theme" => {
            s.io.window_action(&format!("theme:{now}"));
        }
        "banner" | "keep_font" => {
            s.io.window_action(&format!("{key}:{now}"));
        }
        _ => {}
    }
    s.say_styled(Style::Good, &format!("{key} is now {now}."));
    Ok(())
}

fn theme(s: &mut Session, args: &Args) -> CmdResult {
    match args.get("name") {
        Some(name) => {
            s.config.set("theme", name)?;
            s.save_config();
            let action = format!("theme:{}", s.config.theme);
            s.io.window_action(&action);
            let text = format!("The theme is now {}.", s.config.theme);
            s.say_styled(Style::Good, &text);
        }
        None => {
            s.blank();
            for t in ui::THEMES {
                let current = if t.name == s.config.theme {
                    "(in use)"
                } else {
                    ""
                };
                let line = format!(
                    "{}  {} {}",
                    t.paint(Style::Accent, &ui::fit(t.name, 10), s.io.colour()),
                    t.description,
                    s.paint(Style::Dim, current)
                );
                s.say(&line);
            }
            s.blank();
            s.say_styled(Style::Dim, "Switch with: theme <name>");
            s.blank();
        }
    }
    Ok(())
}

fn about(s: &mut Session, _args: &Args) -> CmdResult {
    s.blank();
    let title = format!(
        "{} {}  -  {}",
        s.paint(Style::Accent, brand::NAME),
        crate::VERSION,
        brand::TAGLINE
    );
    s.say(&title);
    s.say(&format!("Author: {}", brand::AUTHOR));
    let count = s.reg.commands.len();
    let groups = s.reg.groups.len();
    s.say(&format!(
        "Commands in this version: {count}, in {groups} groups."
    ));
    let place = match &s.data_dir {
        Some(dir) => dir.display().to_string(),
        None => "not saved in this session".to_string(),
    };
    s.say(&format!("Settings and history: {place}"));
    s.say("Nothing you type is sent anywhere. There is no tracking of any kind.");
    s.blank();
    Ok(())
}

fn exit(s: &mut Session, _args: &Args) -> CmdResult {
    s.exit_requested = true;
    Ok(())
}
