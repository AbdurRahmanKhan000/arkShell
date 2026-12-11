//! Power: lock, sleep, sign out, restart and shut down.

use super::Handler;
use crate::platform;
use crate::shell::{CmdResult, Session};
use crate::tools::{ToolError, ToolOutput};
use crate::ui::{self, Style};
use crate::understand::Args;
use std::time::{Duration, SystemTime};

pub const HANDLERS: &[Handler] = &[
    Handler {
        id: "power.lock",
        run: lock,
        preview: None,
    },
    Handler {
        id: "power.sleep",
        run: sleep,
        preview: None,
    },
    Handler {
        id: "power.hibernate",
        run: hibernate,
        preview: None,
    },
    Handler {
        id: "power.sign-out",
        run: sign_out,
        preview: Some(open_apps_preview),
    },
    Handler {
        id: "power.restart",
        run: restart,
        preview: Some(open_apps_preview),
    },
    Handler {
        id: "power.shutdown",
        run: shutdown,
        preview: Some(open_apps_preview),
    },
    Handler {
        id: "power.shutdown-timer",
        run: shutdown_timer,
        preview: Some(shutdown_timer_preview),
    },
    Handler {
        id: "power.cancel-shutdown",
        run: cancel_shutdown,
        preview: None,
    },
];

/// Windows error: a shutdown has already been scheduled.
const ALREADY_SCHEDULED: i32 = 1190;
/// Windows error: no shutdown was in progress.
const NOTHING_SCHEDULED: i32 = 1116;
/// Windows error: other people are signed in to this PC.
const OTHERS_SIGNED_IN: i32 = 1115;

pub const HIBERNATE_OFF: &str =
    "Hibernate is not switched on for this PC. Use sleep or shutdown instead.";
pub const SLEEP_UNAVAILABLE: &str = "Sleep is not available on this PC.";

fn tool_text(error: ToolError) -> String {
    error.to_string()
}

fn shutdown_tool(s: &mut Session, tail: &str) -> Result<ToolOutput, String> {
    s.tools.capture("shutdown", tail).map_err(tool_text)
}

fn lock(s: &mut Session, _args: &Args) -> CmdResult {
    let output = s
        .tools
        .capture("rundll32.exe", "user32.dll,LockWorkStation")
        .map_err(tool_text)?;
    if output.code != 0 {
        return Err(
            "Windows did not allow the PC to be locked. This PC may be managed by an organisation."
                .to_string(),
        );
    }
    s.say("The PC is locked.");
    Ok(())
}

fn suspend(s: &mut Session, hibernate: bool) -> CmdResult {
    if cfg!(not(windows)) {
        return Err(platform::PlatformError::Unsupported.to_string());
    }
    let (available, missing, going) = if hibernate {
        (platform::can_hibernate(), HIBERNATE_OFF, "Hibernating...")
    } else {
        (
            platform::can_sleep(),
            SLEEP_UNAVAILABLE,
            "Going to sleep...",
        )
    };
    if !available {
        return Err(missing.to_string());
    }
    s.say(going);
    platform::suspend(hibernate).map_err(|_| missing.to_string())
}

fn sleep(s: &mut Session, _args: &Args) -> CmdResult {
    suspend(s, false)
}

fn hibernate(s: &mut Session, _args: &Args) -> CmdResult {
    suspend(s, true)
}

/// "3 apps are open: Word, Chrome, Notepad." for the facts above a warning.
pub fn open_apps_words(titles: &[String]) -> String {
    if titles.is_empty() {
        return "No apps with open windows.".to_string();
    }
    let shown: Vec<&str> = titles.iter().take(6).map(String::as_str).collect();
    let more = if titles.len() > shown.len() {
        format!(" and {} more", titles.len() - shown.len())
    } else {
        String::new()
    };
    format!(
        "{}: {}{more}.",
        ui::plural(titles.len() as u64, "app is open", "apps are open"),
        shown.join(", ")
    )
}

fn remote_note() -> Option<&'static str> {
    std::env::var("SESSIONNAME")
        .is_ok_and(|n| n.to_uppercase().starts_with("RDP"))
        .then_some(
            " You are connected remotely. After this, the PC cannot be reached until someone turns it on.",
        )
}

fn open_apps_preview(_s: &mut Session, _args: &Args) -> Result<Option<String>, String> {
    // Without the list of windows the question is still asked.
    let Ok(windows) = platform::app_windows() else {
        return Ok(None);
    };
    let own = platform::current_pid();
    let titles: Vec<String> = windows
        .into_iter()
        .filter(|w| w.pid != own && !w.title.trim().is_empty())
        .map(|w| ui::fit(w.title.trim(), 32).trim_end().to_string())
        .collect();
    let mut detail = open_apps_words(&titles);
    if let Some(note) = remote_note() {
        detail.push_str(note);
    }
    Ok(Some(detail))
}

/// Tells Windows to sign out, restart or shut down, and stops the shell
/// from reading further input when Windows accepted.
fn leave(s: &mut Session, tail: &str, doing: &str, refused: &str) -> CmdResult {
    let output = shutdown_tool(s, tail)?;
    match output.code {
        0 => {
            s.say(doing);
            s.exit_requested = true;
            Ok(())
        }
        OTHERS_SIGNED_IN => Err(format!("{refused}: other people are signed in to this PC.")),
        ALREADY_SCHEDULED => Err(
            "A shutdown is already scheduled. Type cancel shutdown first, then try again."
                .to_string(),
        ),
        _ => Err(format!("{refused}. Windows did not allow this.")),
    }
}

fn sign_out(s: &mut Session, _args: &Args) -> CmdResult {
    leave(s, "/l", "Signing out...", "Windows did not sign out")
}

fn restart(s: &mut Session, _args: &Args) -> CmdResult {
    leave(s, "/r /t 0", "Restarting...", "Windows did not restart")
}

fn shutdown(s: &mut Session, _args: &Args) -> CmdResult {
    leave(
        s,
        "/s /t 0",
        "Shutting down...",
        "Windows did not shut down",
    )
}

/// Reads the minutes of a shutdown timer: a whole number from 1 to 1440.
pub fn parse_minutes(typed: &str) -> Result<u32, String> {
    match typed.trim().parse::<u32>() {
        Ok(minutes) if (1..=1440).contains(&minutes) => Ok(minutes),
        _ => Err("Please give the minutes as a number from 1 to 1440.".to_string()),
    }
}

fn clock_after(minutes: u32) -> String {
    let at = platform::local_time(SystemTime::now() + Duration::from_secs(u64::from(minutes) * 60));
    format!("{:02}:{:02}", at.hour, at.minute)
}

fn shutdown_timer_preview(_s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let minutes = parse_minutes(args.get("minutes").unwrap_or_default())?;
    Ok(Some(format!(
        "The PC will turn off at {}.",
        clock_after(minutes)
    )))
}

fn shutdown_timer(s: &mut Session, args: &Args) -> CmdResult {
    let minutes = parse_minutes(args.get("minutes").unwrap_or_default())?;
    let output = shutdown_tool(s, &format!("/s /t {}", minutes * 60))?;
    match output.code {
        0 => {
            s.say_styled(
                Style::Good,
                &format!(
                    "Shutdown scheduled for {}. Type cancel shutdown to stop it.",
                    clock_after(minutes)
                ),
            );
            Ok(())
        }
        ALREADY_SCHEDULED => Err(
            "A shutdown is already scheduled. Type cancel shutdown first, then set the new time."
                .to_string(),
        ),
        _ => Err("Windows did not accept the timer. Nothing was scheduled.".to_string()),
    }
}

fn cancel_shutdown(s: &mut Session, _args: &Args) -> CmdResult {
    let output = shutdown_tool(s, "/a")?;
    match output.code {
        0 => {
            s.say_styled(Style::Good, "The scheduled shutdown was cancelled.");
            Ok(())
        }
        NOTHING_SCHEDULED => {
            s.say("No shutdown is scheduled.");
            Ok(())
        }
        _ => Err("Windows did not cancel the shutdown.".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_minutes_are_checked() {
        assert_eq!(parse_minutes("30"), Ok(30));
        assert_eq!(parse_minutes(" 1440 "), Ok(1440));
        for bad in ["0", "-5", "abc", "99999", "1441", "2 hours", ""] {
            assert_eq!(
                parse_minutes(bad),
                Err("Please give the minutes as a number from 1 to 1440.".to_string()),
                "{bad}"
            );
        }
    }

    #[test]
    fn open_apps_are_named_above_the_warning() {
        assert_eq!(open_apps_words(&[]), "No apps with open windows.");
        assert_eq!(
            open_apps_words(&["Word".to_string()]),
            "1 app is open: Word."
        );
        let many: Vec<String> = (1..=8).map(|n| format!("App {n}")).collect();
        assert_eq!(
            open_apps_words(&many),
            "8 apps are open: App 1, App 2, App 3, App 4, App 5, App 6 and 2 more."
        );
    }
}
