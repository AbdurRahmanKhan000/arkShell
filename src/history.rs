//! Command history, kept in a plain text file with one command per line.

use std::io::Write;
use std::path::{Path, PathBuf};

pub const HISTORY_FILE: &str = "history.txt";

#[derive(Debug, Default)]
pub struct History {
    entries: Vec<String>,
    file: Option<PathBuf>,
    limit: usize,
}

impl History {
    /// Opens the history kept in `dir`. With `None` nothing is saved.
    pub fn open(dir: Option<&Path>, limit: usize) -> History {
        let file = dir.map(|d| d.join(HISTORY_FILE));
        let mut entries: Vec<String> = file
            .as_ref()
            .and_then(|f| std::fs::read_to_string(f).ok())
            .map(|text| {
                text.lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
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

    /// Remembers a typed line. The same line twice in a row is kept once.
    pub fn add(&mut self, line: &str) {
        let line = line.trim();
        if line.is_empty() || self.entries.last().map(String::as_str) == Some(line) {
            return;
        }
        self.entries.push(line.to_string());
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
                let _ = writeln!(f, "{line}");
            }
        }
    }

    fn rewrite(&self) {
        if let Some(file) = &self.file {
            if let Some(parent) = file.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let mut text = self.entries.join("\n");
            if !text.is_empty() {
                text.push('\n');
            }
            let _ = std::fs::write(file, text);
        }
    }

    /// Every remembered line, oldest first.
    pub fn entries(&self) -> &[String] {
        &self.entries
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
            .map(|(i, e)| (i + 1, e.as_str()))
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
        h.add("list");
        h.add("list");
        h.add("  ");
        h.add("drives");
        assert_eq!(h.len(), 2);
        assert_eq!(h.recent(10), vec![(1, "list"), (2, "drives")]);
        assert_eq!(h.recent(1), vec![(2, "drives")]);
    }

    #[test]
    fn keeps_only_the_newest_lines() {
        let mut h = History::open(None, 3);
        for i in 0..10 {
            h.add(&format!("cmd {i}"));
        }
        assert_eq!(h.len(), 3);
        assert_eq!(h.recent(3)[0].1, "cmd 7");
        h.set_limit(1);
        assert_eq!(h.recent(5), vec![(1, "cmd 9")]);
    }

    #[test]
    fn survives_a_restart() {
        let dir = temp("restart");
        {
            let mut h = History::open(Some(&dir), 5);
            for i in 0..8 {
                h.add(&format!("cmd {i}"));
            }
        }
        let h = History::open(Some(&dir), 5);
        assert_eq!(h.len(), 5);
        assert_eq!(h.recent(1)[0].1, "cmd 7");
        let smaller = History::open(Some(&dir), 2);
        assert_eq!(smaller.len(), 2);
        let text = std::fs::read_to_string(dir.join(HISTORY_FILE)).unwrap();
        assert_eq!(text, "cmd 6\ncmd 7\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn empty_history_is_empty() {
        let h = History::open(None, 10);
        assert!(h.is_empty());
        assert!(h.recent(5).is_empty());
    }
}
