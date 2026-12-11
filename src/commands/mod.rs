//! The code behind the commands. Each group has its own file; a new group
//! adds one file here and one list in `commands/`.

use crate::shell::{CmdResult, Session};
use crate::understand::Args;

pub mod appearance;
pub mod apps;
pub mod basics;
pub mod disk;
pub mod files;
pub mod network;
pub mod power;
pub mod processes;
pub mod system;

/// Looks at the situation before the user is asked. It returns facts to
/// show above the warning, or a message that ends the command early (for
/// example when the file does not exist).
pub type Preview = fn(&mut Session, &Args) -> Result<Option<String>, String>;

/// The code behind one command.
pub struct Handler {
    /// The id used in the command lists, for example `files.copy`.
    pub id: &'static str,
    pub run: fn(&mut Session, &Args) -> CmdResult,
    pub preview: Option<Preview>,
}

const GROUPS: &[&[Handler]] = &[
    basics::HANDLERS,
    appearance::HANDLERS,
    files::HANDLERS,
    processes::HANDLERS,
    disk::HANDLERS,
    network::HANDLERS,
    system::HANDLERS,
    apps::HANDLERS,
    power::HANDLERS,
];

/// Finds the code for a command id.
pub fn handler(id: &str) -> Option<&'static Handler> {
    GROUPS.iter().flat_map(|g| g.iter()).find(|h| h.id == id)
}

/// Every command id that has code behind it.
pub fn handler_ids() -> Vec<&'static str> {
    GROUPS.iter().flat_map(|g| g.iter()).map(|h| h.id).collect()
}

/// Reads a small whole number such as a count, with a friendly message.
pub fn parse_count(text: Option<&str>, default: usize, max: usize) -> Result<usize, String> {
    match text {
        None => Ok(default),
        Some(t) => match t.trim().parse::<usize>() {
            Ok(n) if (1..=max).contains(&n) => Ok(n),
            _ => Err(format!("Please give a number from 1 to {max}.")),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::Registry;

    #[test]
    fn every_listed_command_has_code_and_the_other_way_round() {
        let reg = Registry::embedded().unwrap();
        // A command is either written in code or entirely in the list.
        for command in &reg.commands {
            assert!(
                handler(&command.id).is_some() != command.run.is_some(),
                "{} needs code or a `run` line, and not both",
                command.id
            );
        }
        let ids = handler_ids();
        for id in &ids {
            assert!(reg.find_by_id(id).is_some(), "no list entry for {id}");
            assert_eq!(ids.iter().filter(|other| *other == id).count(), 1, "{id}");
        }
    }

    #[test]
    fn risky_commands_look_before_they_ask() {
        let reg = Registry::embedded().unwrap();
        for command in &reg.commands {
            // A list-only command always checks its values and shows the
            // Windows line before it asks.
            if command.risk != crate::registry::Risk::Safe && command.run.is_none() {
                assert!(
                    handler(&command.id).unwrap().preview.is_some(),
                    "{} should check the situation before asking",
                    command.id
                );
            }
        }
    }

    #[test]
    fn counts_are_checked() {
        assert_eq!(parse_count(None, 15, 100), Ok(15));
        assert_eq!(parse_count(Some(" 5 "), 15, 100), Ok(5));
        assert!(parse_count(Some("0"), 15, 100).is_err());
        assert!(parse_count(Some("101"), 15, 100).is_err());
        assert!(parse_count(Some("many"), 15, 100).is_err());
    }
}
