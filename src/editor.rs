//! The line editor used at the prompt of an interactive console, and the
//! Tab completion behind it.
//!
//! Everything that decides is plain code that can be tested anywhere:
//! the editor works on keys and writes through a closure, and completion
//! works on the typed line plus lists of names. Reading real keys from
//! the Windows console is in `platform`. When the input is not a console
//! (piped, redirected, tests) the shell keeps reading whole lines
//! exactly as before and none of this runs.
//!
//! Completion only ever fills in text. It never runs anything, so it can
//! never guess on a dangerous command.

use crate::interface::HistoryEntry;
use std::path::{Path, PathBuf};

/// One key press, as the editor understands it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Enter,
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    Up,
    Down,
    Tab,
    /// Ctrl+C: throw the line away.
    Cancel,
    /// Ctrl+U or Escape: clear the line but stay at the prompt.
    Clear,
    /// Ctrl+Z or Ctrl+D: the input has ended.
    EndOfInput,
    Other,
}

/// What Tab can complete with.
#[derive(Debug, Clone, Default)]
pub struct CompletionSource {
    /// Command names and the opening words of every phrasing, for
    /// example `disk cleanup`. Sorted, without repeats.
    pub phrases: Vec<String>,
    /// Group names for after `help`, including `all`.
    pub groups: Vec<String>,
    /// The current folder, for completing file and folder names.
    pub folder: PathBuf,
    /// Earlier lines, oldest first, for the Up and Down keys.
    pub history: Vec<String>,
    /// The same lines with the times they ran, for Ctrl+R search.
    pub history_timed: Vec<HistoryEntry>,
}

/// The result of one Tab press.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Completion {
    /// The whole line after completion.
    pub line: String,
    /// Where the cursor sits in it, counted in characters.
    pub cursor: usize,
    /// The matches, when they should be listed for the user.
    pub list: Option<Vec<String>>,
}

/// The opening words of a phrasing, up to its first blank: `copy` for
/// `copy {source} to {destination}`, `disk cleanup` for
/// `disk cleanup`. Empty when the phrasing starts with a blank.
pub fn phrase_opening(pattern: &str) -> String {
    let mut words = Vec::new();
    for word in pattern.split_whitespace() {
        if word.starts_with('{') {
            break;
        }
        words.push(word);
    }
    words.join(" ")
}

fn lower(text: &str) -> String {
    text.to_lowercase()
}

/// The longest text every candidate starts with, ignoring letter case.
/// The result keeps the letter case of the first candidate.
fn common_prefix(candidates: &[String]) -> String {
    let Some(first) = candidates.first() else {
        return String::new();
    };
    let mut prefix: Vec<char> = first.chars().collect();
    for other in &candidates[1..] {
        let other: Vec<char> = other.chars().collect();
        let mut kept = 0;
        while kept < prefix.len()
            && kept < other.len()
            && lower(&prefix[kept].to_string()) == lower(&other[kept].to_string())
        {
            kept += 1;
        }
        prefix.truncate(kept);
        if prefix.is_empty() {
            break;
        }
    }
    prefix.into_iter().collect()
}

/// Where the word being typed starts, and whether it is inside quotes.
/// Returns a character index into `before` (the line up to the cursor).
fn word_start(before: &[char]) -> (usize, bool) {
    let mut quoted = false;
    let mut start = 0;
    for (i, c) in before.iter().enumerate() {
        match c {
            '"' => {
                quoted = !quoted;
                if quoted {
                    start = i + 1;
                }
            }
            ' ' | '\t' if !quoted => start = i + 1,
            _ => {}
        }
    }
    (start, quoted)
}

/// The words of `text`, keeping quoted parts together. Used only to tell
/// which word is being completed.
fn words_of(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            ' ' | '\t' if !quoted => {
                if !current.is_empty() {
                    words.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(c),
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

/// Candidates from a list of names that start with `typed`.
fn matching<'a>(names: &'a [String], typed: &str) -> Vec<&'a String> {
    let wanted = lower(typed);
    names
        .iter()
        .filter(|name| lower(name).starts_with(&wanted))
        .collect()
}

/// Finishes a completion: fills in the common part of the candidates, or
/// the only candidate, and asks for a listing when Tab can make no
/// progress. `replace_from` is the character index where the completed
/// text starts; `typed` is what is there now.
fn finish(
    line: &[char],
    cursor: usize,
    replace_from: usize,
    typed: &str,
    candidates: Vec<String>,
    suffix: &str,
    list_anyway: bool,
) -> Option<Completion> {
    if candidates.is_empty() {
        return None;
    }
    let filled = if candidates.len() == 1 {
        format!("{}{suffix}", candidates[0])
    } else {
        common_prefix(&candidates)
    };
    let progress = filled.chars().count() > typed.chars().count();
    let list = if candidates.len() > 1 && (list_anyway || !progress) {
        Some(candidates)
    } else {
        None
    };
    if !progress && list.is_none() {
        return None;
    }
    let replacement: Vec<char> = if progress {
        filled.chars().collect()
    } else {
        typed.chars().collect()
    };
    let mut new_line: Vec<char> = line[..replace_from].to_vec();
    new_line.extend_from_slice(&replacement);
    let new_cursor = new_line.len();
    new_line.extend_from_slice(&line[cursor..]);
    Some(Completion {
        line: new_line.into_iter().collect(),
        cursor: new_cursor,
        list,
    })
}

/// File and folder names inside `folder` that start with the name part of
/// `typed`. Each candidate keeps the folder part the user typed, and a
/// folder name ends with the path separator so Tab can go deeper.
fn file_candidates(folder: &Path, typed: &str) -> Vec<String> {
    let separator = std::path::MAIN_SEPARATOR;
    let (dir_part, name_part) = match typed.rfind(['\\', '/']) {
        Some(at) => (&typed[..=at], &typed[at + 1..]),
        None => ("", typed),
    };
    let dir = if dir_part.is_empty() {
        folder.to_path_buf()
    } else {
        let typed_dir = Path::new(dir_part);
        if typed_dir.is_absolute() {
            typed_dir.to_path_buf()
        } else {
            folder.join(typed_dir)
        }
    };
    let wanted = lower(name_part);
    let mut out: Vec<String> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !lower(&name).starts_with(&wanted) {
                continue;
            }
            let is_folder = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
            let mut candidate = format!("{dir_part}{name}");
            if is_folder {
                candidate.push(separator);
            }
            out.push(candidate);
        }
    }
    out.sort_by_key(|c| lower(c));
    out.dedup();
    out
}

/// Completes the line at the cursor. `list_anyway` is true when Tab was
/// pressed again on an unchanged line, so the matches are shown even
/// though the common part was already filled in.
pub fn complete(
    line: &str,
    cursor: usize,
    source: &CompletionSource,
    list_anyway: bool,
) -> Option<Completion> {
    let chars: Vec<char> = line.chars().collect();
    let cursor = cursor.min(chars.len());
    let before: String = chars[..cursor].iter().collect();
    let (start, quoted) = word_start(&chars[..cursor]);
    let typed: String = chars[start..cursor].iter().collect();
    let lead = before.trim_start();
    let lead_offset = before.chars().count() - lead.chars().count();

    // After `help`, complete group names (and `all`).
    let words = words_of(lead);
    if (words.len() == 2 || (words.len() == 1 && lead.ends_with(' ')))
        && lower(&words[0]) == "help"
        && start > lead_offset
    {
        let candidates: Vec<String> = matching(&source.groups, &typed)
            .into_iter()
            .cloned()
            .collect();
        return finish(&chars, cursor, start, &typed, candidates, " ", list_anyway);
    }
    // After `explain`, complete command names and phrasings.
    if (words.len() >= 2 || (words.len() == 1 && lead.ends_with(' ')))
        && lower(&words[0]) == "explain"
    {
        let rest: String = lead[words[0].len()..].trim_start().to_string();
        let rest_start = cursor - rest.chars().count();
        let candidates: Vec<String> = matching(&source.phrases, &rest)
            .into_iter()
            .cloned()
            .collect();
        if !candidates.is_empty() {
            return finish(
                &chars,
                cursor,
                rest_start,
                &rest,
                candidates,
                " ",
                list_anyway,
            );
        }
    }
    // The opening words of a command phrasing, while what is typed is
    // still the start of one: `disk cl` completes to `disk cleanup`.
    if !quoted && !lead.is_empty() {
        let candidates: Vec<String> = matching(&source.phrases, lead)
            .into_iter()
            .cloned()
            .collect();
        // A phrase that is already typed in full, with a space after it,
        // means the user has moved on to its details: complete files.
        let moved_on = lead.ends_with(' ')
            && source
                .phrases
                .iter()
                .any(|c| lower(c) == lower(lead.trim_end()));
        if !candidates.is_empty() && !moved_on {
            return finish(
                &chars,
                cursor,
                lead_offset,
                lead,
                candidates,
                " ",
                list_anyway,
            );
        }
    }
    if lead.is_empty() {
        // Tab on an empty line lists the command openings only when
        // pressed again; the first press does nothing.
        if !list_anyway {
            return None;
        }
        let candidates = source.phrases.clone();
        return finish(&chars, cursor, start, &typed, candidates, " ", true);
    }
    // Anything else is a file or folder name in the current folder.
    let candidates = file_candidates(&source.folder, &typed);
    if candidates.is_empty() {
        return None;
    }
    // A completed name with a space in it is quoted, so the shell reads
    // it as one name. A folder keeps the quote open for the next Tab.
    let quoted_candidates: Vec<String> = candidates
        .iter()
        .map(|c| {
            if quoted || c.contains(' ') {
                if c.ends_with(['\\', '/']) {
                    format!("\"{c}")
                } else {
                    format!("\"{c}\"")
                }
            } else {
                c.clone()
            }
        })
        .collect();
    let typed_shown = if quoted {
        format!("\"{typed}")
    } else {
        typed.clone()
    };
    let replace_from = if quoted { start - 1 } else { start };
    let only_folder = candidates.len() == 1 && candidates[0].ends_with(['\\', '/']);
    let suffix = if only_folder { "" } else { " " };
    finish(
        &chars,
        cursor,
        replace_from,
        &typed_shown,
        quoted_candidates,
        suffix,
        list_anyway,
    )
}

/// The state of one line being typed.
#[derive(Debug, Default)]
pub struct LineEditor {
    text: Vec<char>,
    cursor: usize,
    history_at: Option<usize>,
    saved: String,
    /// The line as it was after the last Tab press. Tab again on the
    /// same line lists the matches.
    last_tab: Option<String>,
}

impl LineEditor {
    pub fn new() -> LineEditor {
        LineEditor::default()
    }

    pub fn text(&self) -> String {
        self.text.iter().collect()
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    fn set(&mut self, text: &str) {
        self.text = text.chars().collect();
        self.cursor = self.text.len();
    }

    /// Replaces the whole line, cursor at the end. Used when the
    /// history search or a menu puts a command on the prompt.
    pub fn set_text(&mut self, text: &str) {
        self.set(text);
        self.history_at = None;
        self.last_tab = None;
    }

    /// Handles one key. Returns the finished line on Enter, and `None`
    /// while typing continues. `list` receives matches to show after a
    /// Tab press that could not fill in more.
    pub fn key(
        &mut self,
        key: Key,
        source: &CompletionSource,
        list: &mut Option<Vec<String>>,
    ) -> Option<String> {
        if key != Key::Tab {
            self.last_tab = None;
        }
        match key {
            Key::Char(c) if !c.is_control() => {
                self.text.insert(self.cursor, c);
                self.cursor += 1;
                self.history_at = None;
            }
            Key::Backspace => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                    self.text.remove(self.cursor);
                }
            }
            Key::Delete => {
                if self.cursor < self.text.len() {
                    self.text.remove(self.cursor);
                }
            }
            Key::Left => self.cursor = self.cursor.saturating_sub(1),
            Key::Right => self.cursor = (self.cursor + 1).min(self.text.len()),
            Key::Home => self.cursor = 0,
            Key::End => self.cursor = self.text.len(),
            Key::Up => {
                if !source.history.is_empty() {
                    let at = match self.history_at {
                        None => {
                            self.saved = self.text();
                            source.history.len() - 1
                        }
                        Some(0) => 0,
                        Some(at) => at - 1,
                    };
                    self.history_at = Some(at);
                    let line = source.history[at].clone();
                    self.set(&line);
                }
            }
            Key::Down => {
                if let Some(at) = self.history_at {
                    if at + 1 < source.history.len() {
                        self.history_at = Some(at + 1);
                        let line = source.history[at + 1].clone();
                        self.set(&line);
                    } else {
                        self.history_at = None;
                        let saved = std::mem::take(&mut self.saved);
                        self.set(&saved);
                    }
                }
            }
            Key::Clear => {
                self.text.clear();
                self.cursor = 0;
                self.history_at = None;
            }
            Key::Tab => {
                let line = self.text();
                let again = self.last_tab.as_deref() == Some(line.as_str());
                if let Some(done) = complete(&line, self.cursor, source, again) {
                    *list = done.list;
                    self.set(&done.line);
                    self.cursor = done.cursor;
                }
                self.last_tab = Some(self.text());
            }
            Key::Enter => return Some(self.text()),
            _ => {}
        }
        None
    }
}

/// The visible width of a prompt that may carry colour codes.
fn visible_width(text: &str) -> usize {
    let mut width = 0;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for d in chars.by_ref() {
                if d == 'm' {
                    break;
                }
            }
        } else {
            width += 1;
        }
    }
    width
}

/// Shows the matches in neat columns, at most `width` characters wide.
pub fn format_matches(matches: &[String], width: usize) -> String {
    if matches.is_empty() {
        return String::new();
    }
    let shown: Vec<String> = matches
        .iter()
        .map(|m| m.trim_matches('"').to_string())
        .collect();
    let cell = shown.iter().map(|m| m.chars().count()).max().unwrap_or(0) + 3;
    let columns = (width / cell.max(1)).max(1);
    let mut out = String::new();
    for (i, name) in shown.iter().enumerate() {
        if i % columns == 0 {
            out.push_str("  ");
        }
        out.push_str(name);
        if i % columns == columns - 1 || i + 1 == shown.len() {
            out.push('\n');
        } else {
            let pad = cell - name.chars().count();
            out.push_str(&" ".repeat(pad));
        }
    }
    out
}

/// Reads one line with the editor: shows the prompt, echoes keys, and
/// redraws the line when it changes. `read_key` returns `None` when the
/// input has ended. The result is the typed line, an empty line after
/// Ctrl+C, or `None` at the end of the input.
pub fn read_line_with_editor(
    prompt: &str,
    source: &CompletionSource,
    width: usize,
    read_key: &mut dyn FnMut() -> Option<Key>,
    write: &mut dyn FnMut(&str),
) -> Option<String> {
    let mut editor = LineEditor::new();
    write(prompt);
    loop {
        let Some(key) = read_key() else {
            write("\n");
            return None;
        };
        match key {
            Key::Enter => {
                write("\n");
                return Some(editor.text());
            }
            Key::Cancel => {
                write("^C\n");
                return Some(String::new());
            }
            Key::EndOfInput => {
                write("\n");
                return None;
            }
            _ => {}
        }
        let before = editor.text();
        let cursor_before = editor.cursor();
        let mut list = None;
        editor.key(key, source, &mut list);
        if let Some(matches) = list {
            write("\n");
            write(&format_matches(&matches, width));
            write(prompt);
            write(&editor.text());
            let back = editor.text().chars().count() - editor.cursor();
            if back > 0 {
                write(&format!("\x1b[{back}D"));
            }
            continue;
        }
        // Fast path: a character typed at the end only needs echoing, and
        // cursor keys only need the cursor moved.
        match key {
            Key::Char(c) if cursor_before == before.chars().count() && !c.is_control() => {
                write(&c.to_string());
            }
            Key::Left if editor.cursor() < cursor_before => write("\x1b[D"),
            Key::Right if editor.cursor() > cursor_before => write("\x1b[C"),
            Key::Home if editor.cursor() < cursor_before => {
                write(&format!("\x1b[{}D", cursor_before));
            }
            Key::End if editor.cursor() > cursor_before => {
                write(&format!("\x1b[{}C", editor.cursor() - cursor_before));
            }
            _ => {
                if editor.text() != before || editor.cursor() != cursor_before {
                    // Redraw the whole line. The prompt is redrawn too,
                    // with its colours, so nothing of the old line stays.
                    write("\r");
                    write(prompt);
                    write(&editor.text());
                    write("\x1b[K");
                    let back = editor.text().chars().count() - editor.cursor();
                    if back > 0 {
                        write(&format!("\x1b[{back}D"));
                    }
                }
            }
        }
        let _ = visible_width(prompt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source() -> CompletionSource {
        CompletionSource {
            phrases: [
                "clear",
                "copy",
                "delete",
                "delete forever",
                "disk cleanup",
                "disk space",
                "explain",
                "help",
                "kill port",
                "list",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
            groups: ["all", "basics", "disk", "files"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            folder: PathBuf::from("."),
            history: vec!["list".into(), "disk space".into()],
            history_timed: Vec::new(),
        }
    }

    fn temp_folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("editor-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("Projects")).unwrap();
        std::fs::create_dir_all(dir.join("My Documents")).unwrap();
        std::fs::write(dir.join("report.txt"), "x").unwrap();
        std::fs::write(dir.join("readme.md"), "x").unwrap();
        std::fs::write(dir.join("notes.txt"), "x").unwrap();
        dir
    }

    #[test]
    fn phrase_openings_stop_at_the_first_blank() {
        assert_eq!(phrase_opening("copy {source} to {destination}"), "copy");
        assert_eq!(phrase_opening("disk cleanup"), "disk cleanup");
        assert_eq!(phrase_opening("{x}"), "");
    }

    #[test]
    fn tab_completes_a_command_name() {
        let done = complete("lis", 3, &source(), false).unwrap();
        assert_eq!(done.line, "list ");
        assert_eq!(done.cursor, 5);
        assert_eq!(done.list, None);
    }

    #[test]
    fn tab_completes_the_opening_words_of_a_phrasing() {
        let done = complete("disk cl", 7, &source(), false).unwrap();
        assert_eq!(done.line, "disk cleanup ");
        // Two matches: fill the common part first.
        let done = complete("disk ", 5, &source(), false).unwrap();
        assert_eq!(done.line, "disk ");
        assert_eq!(
            done.list,
            Some(vec!["disk cleanup".to_string(), "disk space".to_string()])
        );
        // `delete` alone is also the start of `delete forever`.
        let done = complete("dele", 4, &source(), false).unwrap();
        assert_eq!(done.line, "delete");
        assert_eq!(done.list, None);
        let done = complete("delete", 6, &source(), true).unwrap();
        assert_eq!(
            done.list,
            Some(vec!["delete".to_string(), "delete forever".to_string()])
        );
    }

    #[test]
    fn tab_after_help_completes_group_names() {
        let done = complete("help fi", 7, &source(), false).unwrap();
        assert_eq!(done.line, "help files ");
        let done = complete("help ", 5, &source(), false).unwrap();
        assert_eq!(done.line, "help ");
        assert_eq!(done.list.unwrap().len(), 4);
    }

    #[test]
    fn tab_after_explain_completes_command_names() {
        let done = complete("explain kill p", 14, &source(), false).unwrap();
        assert_eq!(done.line, "explain kill port ");
    }

    #[test]
    fn tab_completes_files_and_folders() {
        let dir = temp_folder("files");
        let mut src = source();
        src.folder = dir.clone();
        // One match: filled in, with a space after it.
        let done = complete("copy not", 8, &src, false).unwrap();
        assert_eq!(done.line, "copy notes.txt ");
        // Several matches: the common part is filled in.
        let done = complete("copy re", 7, &src, false).unwrap();
        assert_eq!(done.line, "copy re");
        assert_eq!(done.list.unwrap().len(), 2);
        // A folder ends with the separator, ready to go deeper.
        let done = complete("open Proj", 9, &src, false).unwrap();
        let sep = std::path::MAIN_SEPARATOR;
        assert_eq!(done.line, format!("open Projects{sep}"));
        // Inside a typed subfolder.
        let done = complete(&format!("copy Projects{sep}"), 14, &src, false);
        assert!(done.is_none(), "the folder is empty: {done:?}");
        // No match at all.
        assert!(complete("copy zzz", 8, &src, false).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn tab_quotes_a_name_with_a_space() {
        let dir = temp_folder("spaces");
        let mut src = source();
        src.folder = dir.clone();
        let done = complete("open My", 7, &src, false).unwrap();
        let sep = std::path::MAIN_SEPARATOR;
        assert_eq!(done.line, format!("open \"My Documents{sep}"));
        // Already quoted: the quote is kept and not doubled.
        let done = complete("open \"My Doc", 12, &src, false).unwrap();
        assert_eq!(done.line, format!("open \"My Documents{sep}"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn tab_on_an_empty_line_needs_a_second_press() {
        assert!(complete("", 0, &source(), false).is_none());
        let done = complete("", 0, &source(), true).unwrap();
        assert_eq!(done.line, "");
        assert_eq!(done.list.unwrap().len(), 10);
    }

    #[test]
    fn the_editor_types_edits_and_uses_history() {
        let src = source();
        let mut editor = LineEditor::new();
        let mut list = None;
        for c in "list".chars() {
            assert_eq!(editor.key(Key::Char(c), &src, &mut list), None);
        }
        editor.key(Key::Left, &src, &mut list);
        editor.key(Key::Backspace, &src, &mut list);
        assert_eq!(editor.text(), "lit");
        editor.key(Key::Char('s'), &src, &mut list);
        assert_eq!(editor.text(), "list");
        editor.key(Key::Home, &src, &mut list);
        editor.key(Key::Delete, &src, &mut list);
        assert_eq!(editor.text(), "ist");
        editor.key(Key::Clear, &src, &mut list);
        assert_eq!(editor.text(), "");
        // Up walks back through history, Down returns to the saved line.
        editor.key(Key::Char('x'), &src, &mut list);
        editor.key(Key::Up, &src, &mut list);
        assert_eq!(editor.text(), "disk space");
        editor.key(Key::Up, &src, &mut list);
        assert_eq!(editor.text(), "list");
        editor.key(Key::Up, &src, &mut list);
        assert_eq!(editor.text(), "list");
        editor.key(Key::Down, &src, &mut list);
        assert_eq!(editor.text(), "disk space");
        editor.key(Key::Down, &src, &mut list);
        assert_eq!(editor.text(), "x");
        assert_eq!(
            editor.key(Key::Enter, &src, &mut list),
            Some("x".to_string())
        );
    }

    #[test]
    fn tab_twice_lists_the_matches() {
        let src = source();
        let mut editor = LineEditor::new();
        let mut list = None;
        for c in "disk ".chars() {
            editor.key(Key::Char(c), &src, &mut list);
        }
        editor.key(Key::Tab, &src, &mut list);
        assert_eq!(list.as_ref().map(|l| l.len()), Some(2));
        // Typing again resets the double press.
        editor.key(Key::Char('c'), &src, &mut list);
        editor.key(Key::Tab, &src, &mut list);
        assert_eq!(editor.text(), "disk cleanup ");
    }

    #[test]
    fn a_whole_session_reads_keys_and_echoes() {
        let src = source();
        let mut keys = vec![Key::Char('l'), Key::Char('i'), Key::Tab, Key::Enter].into_iter();
        let mut out = String::new();
        let line = read_line_with_editor("> ", &src, 80, &mut || keys.next(), &mut |text| {
            out.push_str(text)
        });
        assert_eq!(line.as_deref(), Some("list "));
        assert!(out.starts_with("> li"), "{out:?}");
        assert!(out.ends_with('\n'));
        // Ctrl+C gives an empty line, the end of input gives none.
        let mut keys = vec![Key::Char('x'), Key::Cancel].into_iter();
        let line = read_line_with_editor("> ", &src, 80, &mut || keys.next(), &mut |_| {});
        assert_eq!(line.as_deref(), Some(""));
        let mut keys = vec![].into_iter();
        let line = read_line_with_editor("> ", &src, 80, &mut || keys.next(), &mut |_| {});
        assert_eq!(line, None);
    }

    #[test]
    fn matches_are_shown_in_columns() {
        let matches: Vec<String> = ["one", "two", "three"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let text = format_matches(&matches, 80);
        assert!(text.starts_with("  one"), "{text:?}");
        assert!(text.ends_with('\n'));
        let narrow = format_matches(&matches, 10);
        assert_eq!(narrow.lines().count(), 3);
    }
}
