//! Command history, kept in a plain text file on this PC only: one
//! command per line, with the time it ran in front of it
//! (`<seconds since 1970>` then a tab). Files written by older
//! versions hold plain commands with no time; they are read as they
//! are and gain times as new commands are typed. Nothing is sent
//! anywhere.

use crate::interface::HistoryEntry;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const HISTORY_FILE: &str = "history.txt";

#[derive(Debug, Default)]
pub struct History {
    entries: Vec<HistoryEntry>,
    file: Option<PathBuf>,
    limit: usize,
}

fn parse_line(line: &str) -> Option<HistoryEntry> {
    let line = line.trim_end_matches(['\r', '\n']);
    if line.trim().is_empty() {
        return None;
    }
    if let Some((stamp, command)) = line.split_once('\t') {
        if let Ok(at) = stamp.trim().parse::<i64>() {
            let command = command.trim();
            if !command.is_empty() {
                return Some(HistoryEntry {
                    command: command.to_string(),
                    at: Some(at),
                });
            }
        }
    }
    Some(HistoryEntry {
        command: line.trim().to_string(),
        at: None,
    })
}

fn format_entry(entry: &HistoryEntry) -> String {
    match entry.at {
        Some(at) => format!("{at}\t{}", entry.command),
        None => entry.command.clone(),
    }
}

fn now_epoch() -> Option<i64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs() as i64)
}

impl History {
    /// Opens the history kept in `dir`. With `None` nothing is saved.
    pub fn open(dir: Option<&Path>, limit: usize) -> History {
        let file = dir.map(|d| d.join(HISTORY_FILE));
        let raw = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok());
        let mut entries: Vec<HistoryEntry> = raw
            .as_deref()
            .map(|text| text.lines().filter_map(parse_line).collect())
            .unwrap_or_default();
        // Blank lines in an old file are tidied away on open.
        let untidy = raw
            .as_deref()
            .is_some_and(|text| text.lines().count() != entries.len());
        let limit = limit.max(1);
        let mut history = History {
            entries: Vec::new(),
            file,
            limit,
        };
        if entries.len() > limit {
            entries.drain(..entries.len() - limit);
            history.entries = entries;
            history.rewrite();
        } else {
            history.entries = entries;
            if untidy {
                history.rewrite();
            }
        }
        history
    }

    pub fn set_limit(&mut self, limit: usize) {
        self.limit = limit.max(1);
        if self.entries.len() > self.limit {
            self.entries.drain(..self.entries.len() - self.limit);
            self.rewrite();
        }
    }

    /// Remembers a typed line, with the time it ran. The same line
    /// twice in a row is kept once, with the newest time.
    pub fn add(&mut self, line: &str) {
        self.add_at(line, now_epoch());
    }

    pub fn add_at(&mut self, line: &str, at: Option<i64>) {
        let line = line.trim();
        if line.is_empty() {
            return;
        }
        if let Some(last) = self.entries.last_mut() {
            if last.command == line {
                if at.is_some() && last.at != at {
                    last.at = at;
                    self.rewrite();
                }
                return;
            }
        }
        let entry = HistoryEntry {
            command: line.to_string(),
            at,
        };
        self.entries.push(entry.clone());
        if self.entries.len() > self.limit {
            self.entries.drain(..self.entries.len() - self.limit);
            self.rewrite();
        } else if let Some(file) = &self.file {
            if let Some(parent) = file.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(file)
            {
                let _ = writeln!(f, "{}", format_entry(&entry));
            }
        }
    }

    fn rewrite(&self) {
        if let Some(file) = &self.file {
            if let Some(parent) = file.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let mut text = self
                .entries
                .iter()
                .map(format_entry)
                .collect::<Vec<_>>()
                .join("\n");
            if !text.is_empty() {
                text.push('\n');
            }
            let _ = std::fs::write(file, text);
        }
    }

    /// Every remembered line with its time, oldest first.
    pub fn timed_entries(&self) -> &[HistoryEntry] {
        &self.entries
    }

    /// Every remembered command, oldest first.
    pub fn commands(&self) -> Vec<String> {
        self.entries.iter().map(|e| e.command.clone()).collect()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The newest `count` entries with their numbers, oldest first.
    pub fn recent(&self, count: usize) -> Vec<(usize, &str)> {
        let start = self.entries.len().saturating_sub(count);
        self.entries
            .iter()
            .enumerate()
            .skip(start)
            .map(|(i, e)| (i + 1, e.command.as_str()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("hist-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn remembers_lines_in_order_without_repeats() {
        let mut h = History::open(None, 100);
        h.add_at("list", Some(10));
        h.add_at("list", Some(20));
        h.add_at("  ", Some(30));
        h.add_at("drives", Some(40));
        assert_eq!(h.len(), 2);
        assert_eq!(h.recent(10), vec![(1, "list"), (2, "drives")]);
        assert_eq!(h.recent(1), vec![(2, "drives")]);
        // The repeat kept one entry and took the newest time.
        assert_eq!(h.timed_entries()[0].at, Some(20));
        assert_eq!(h.commands(), vec!["list".to_string(), "drives".to_string()]);
    }

    #[test]
    fn keeps_only_the_newest_lines() {
        let mut h = History::open(None, 3);
        for i in 0..10 {
            h.add_at(&format!("cmd {i}"), Some(i));
        }
        assert_eq!(h.len(), 3);
        assert_eq!(h.recent(3)[0].1, "cmd 7");
        h.set_limit(1);
        assert_eq!(h.recent(5), vec![(1, "cmd 9")]);
    }

    #[test]
    fn survives_a_restart_with_times() {
        let dir = temp("restart");
        {
            let mut h = History::open(Some(&dir), 5);
            for i in 0..8 {
                h.add_at(&format!("cmd {i}"), Some(100 + i));
            }
        }
        let h = History::open(Some(&dir), 5);
        assert_eq!(h.len(), 5);
        assert_eq!(h.recent(1)[0].1, "cmd 7");
        assert_eq!(h.timed_entries()[4].at, Some(107));
        let smaller = History::open(Some(&dir), 2);
        assert_eq!(smaller.len(), 2);
        let text = std::fs::read_to_string(dir.join(HISTORY_FILE)).unwrap();
        assert_eq!(text, "106\tcmd 6\n107\tcmd 7\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn plain_files_from_older_versions_still_read() {
        let dir = temp("plain");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(HISTORY_FILE), "list\ngit status\n\n").unwrap();
        let mut h = History::open(Some(&dir), 10);
        assert_eq!(
            h.commands(),
            vec!["list".to_string(), "git status".to_string()]
        );
        assert_eq!(h.timed_entries()[0].at, None);
        // New lines gain a time; the old ones are left as they were.
        h.add_at("disk space", Some(500));
        let text = std::fs::read_to_string(dir.join(HISTORY_FILE)).unwrap();
        assert_eq!(text, "list\ngit status\n500\tdisk space\n");
        let h = History::open(Some(&dir), 10);
        assert_eq!(h.timed_entries()[2].at, Some(500));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn empty_history_is_empty() {
        let h = History::open(None, 10);
        assert!(h.is_empty());
        assert!(h.recent(5).is_empty());
        assert!(h.commands().is_empty());
    }
}
