//! Turns what the user typed into a command from the command lists.
//!
//! Everything here works offline and is the same on every platform.

use crate::registry::{CommandSpec, PatTok, Registry, Risk};
use std::collections::BTreeMap;

/// One word of the typed line. Text inside double quotes is one word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub text: String,
    pub quoted: bool,
}

impl Token {
    fn lower(&self) -> String {
        self.text.to_lowercase()
    }
}

/// Splits a line into words. Double quotes keep several words together.
pub fn tokenize(input: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut quoted = false;
    let mut started = false;
    for ch in input.chars() {
        if ch == '"' {
            if !in_quotes && !started {
                quoted = true;
            }
            in_quotes = !in_quotes;
            started = true;
        } else if ch.is_whitespace() && !in_quotes {
            if started {
                out.push(Token {
                    text: std::mem::take(&mut current),
                    quoted,
                });
                started = false;
                quoted = false;
            }
        } else {
            current.push(ch);
            started = true;
        }
    }
    if started {
        out.push(Token {
            text: current,
            quoted,
        });
    }
    out
}

/// The values typed into the blanks of a command.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Args {
    values: BTreeMap<String, String>,
    /// The phrasing that matched, for example `go to {path}`.
    pub phrase: String,
}

impl Args {
    /// Arguments with no values, for a phrasing that has no blanks.
    pub fn for_phrase(phrase: &str) -> Args {
        Args {
            phrase: phrase.to_string(),
            ..Args::default()
        }
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.values.get(name).map(String::as_str)
    }

    pub fn values(&self) -> &BTreeMap<String, String> {
        &self.values
    }

    pub fn set(&mut self, name: &str, value: &str) {
        self.values.insert(name.to_string(), value.to_string());
    }

    /// True when the matched phrasing contains the given word.
    pub fn phrase_has(&self, word: &str) -> bool {
        self.phrase.split_whitespace().any(|w| w == word)
    }
}

/// A command chosen for the typed line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    /// Position of the command in `Registry::commands`.
    pub index: usize,
    pub args: Args,
    /// Number of typing mistakes that were corrected.
    pub edits: u32,
    /// False when the command name was recognised but its blanks are empty.
    pub complete: bool,
}

/// What the shell should do with a recognised line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Run this command.
    Run(Match),
    /// A typing mistake was corrected and the command is harmless: run it.
    Corrected(Match),
    /// Several commands fit, or the guess must be confirmed: ask the user.
    Choices(Vec<Match>),
    /// The command is clear but something is missing: show how to type it.
    Incomplete(usize),
}

/// Polite or generic openings that carry no meaning for matching.
const LEAD_INS: &[&[&str]] = &[
    &["please"],
    &["kindly"],
    &["can", "you"],
    &["could", "you"],
    &["would", "you"],
    &["will", "you"],
    &["i", "want", "to"],
    &["i", "would", "like", "to"],
    &["i", "need", "to"],
    &["show", "me"],
    &["show"],
    &["display"],
    &["tell", "me"],
    &["give", "me"],
    &["what", "is"],
    &["what", "are"],
    &["what's"],
    &["view"],
];

const FILLERS: &[&str] = &["the", "a", "an", "please", "my"];
const ARTICLES: &[&str] = &["the", "a", "an"];
const TRAILERS: &[&str] = &["please", "now"];

fn clean_tokens(input: &str) -> Vec<Token> {
    let mut tokens = tokenize(input);
    if let Some(last) = tokens.last_mut() {
        if !last.quoted {
            let trimmed = last.text.trim_end_matches(['?', '!']).to_string();
            if trimmed.is_empty() {
                tokens.pop();
            } else {
                last.text = trimmed;
            }
        }
    }
    tokens
}

/// Removes openings such as "please" or "show me". Returns `None` when
/// nothing was removed or nothing would be left.
fn strip_lead_ins(tokens: &[Token]) -> Option<Vec<Token>> {
    let mut rest = tokens;
    loop {
        let before = rest.len();
        for lead in LEAD_INS {
            if rest.len() > lead.len()
                && lead
                    .iter()
                    .zip(rest)
                    .all(|(w, t)| !t.quoted && t.lower() == *w)
            {
                rest = &rest[lead.len()..];
                break;
            }
        }
        if rest.len() == before {
            break;
        }
    }
    (rest.len() != tokens.len()).then(|| rest.to_vec())
}

fn variants(input: &str) -> Vec<Vec<Token>> {
    let tokens = clean_tokens(input);
    let mut out = Vec::new();
    if tokens.is_empty() {
        return out;
    }
    if let Some(stripped) = strip_lead_ins(&tokens) {
        out.push(tokens);
        out.push(stripped);
    } else {
        out.push(tokens);
    }
    out
}

/// Number of single-letter mistakes between two words. Swapping two
/// neighbouring letters counts as one mistake.
pub fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut rows = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in rows.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in rows[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut best = (rows[i - 1][j] + 1)
                .min(rows[i][j - 1] + 1)
                .min(rows[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(rows[i - 2][j - 2] + 1);
            }
            rows[i][j] = best;
        }
    }
    rows[a.len()][b.len()]
}

/// Compares a typed word with a pattern word. Returns the number of
/// mistakes, or `None` when the words are too different.
fn word_matches(pattern_word: &str, typed: &str, fuzzy: bool) -> Option<u32> {
    if pattern_word == typed {
        return Some(0);
    }
    if !fuzzy {
        return None;
    }
    let length = pattern_word.chars().count();
    let allowed = match length {
        0..=3 => 0,
        4..=7 => 1,
        _ => 2,
    };
    let distance = edit_distance(pattern_word, typed);
    (distance > 0 && distance <= allowed).then_some(distance as u32)
}

fn join(tokens: &[Token]) -> String {
    tokens
        .iter()
        .map(|t| t.text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

fn is_word(token: &Token, list: &[&str]) -> bool {
    !token.quoted && list.contains(&token.lower().as_str())
}

fn match_from(
    pattern: &[PatTok],
    tokens: &[Token],
    fuzzy: bool,
    captures: &mut Vec<(String, String)>,
) -> Option<u32> {
    let Some(first) = pattern.first() else {
        return tokens.iter().all(|t| is_word(t, TRAILERS)).then_some(0);
    };
    match first {
        PatTok::Lit(word) => {
            let token = tokens.first()?;
            if token.quoted {
                return None;
            }
            if let Some(edits) = word_matches(word, &token.lower(), fuzzy) {
                let mark = captures.len();
                if let Some(rest) = match_from(&pattern[1..], &tokens[1..], fuzzy, captures) {
                    return Some(edits + rest);
                }
                captures.truncate(mark);
            }
            if is_word(token, FILLERS) {
                return match_from(pattern, &tokens[1..], fuzzy, captures);
            }
            None
        }
        PatTok::Slot(name) => {
            let mut skip = 0;
            while skip + 1 < tokens.len() && is_word(&tokens[skip], ARTICLES) {
                skip += 1;
            }
            let starts: &[usize] = if skip > 0 { &[skip, 0] } else { &[0] };
            for &start in starts {
                let available = &tokens[start..];
                if pattern.len() == 1 {
                    let mut end = available.len();
                    while end > 1 && is_word(&available[end - 1], TRAILERS) {
                        end -= 1;
                    }
                    if end == 0 {
                        continue;
                    }
                    captures.push((name.clone(), join(&available[..end])));
                    return Some(0);
                }
                for take in 1..=available.len() {
                    let mark = captures.len();
                    captures.push((name.clone(), join(&available[..take])));
                    if let Some(rest) =
                        match_from(&pattern[1..], &available[take..], fuzzy, captures)
                    {
                        return Some(rest);
                    }
                    captures.truncate(mark);
                }
            }
            None
        }
    }
}

fn literal_count(pattern: &[PatTok]) -> usize {
    pattern
        .iter()
        .filter(|t| matches!(t, PatTok::Lit(_)))
        .count()
}

struct Candidate {
    index: usize,
    args: Args,
    edits: u32,
    literals: usize,
}

/// Best phrasing of every command that fits the words.
fn candidates(reg: &Registry, tokens: &[Token], fuzzy: bool) -> Vec<Candidate> {
    let mut out = Vec::new();
    for (index, command) in reg.commands.iter().enumerate() {
        let mut best: Option<Candidate> = None;
        for (text, pattern) in command.patterns.iter().zip(&command.parsed) {
            let mut captures = Vec::new();
            let Some(edits) = match_from(pattern, tokens, fuzzy, &mut captures) else {
                continue;
            };
            if fuzzy && edits == 0 {
                continue;
            }
            let literals = literal_count(pattern);
            let better = match &best {
                None => true,
                Some(b) => edits < b.edits || (edits == b.edits && literals > b.literals),
            };
            if better {
                let mut args = Args {
                    phrase: text.clone(),
                    ..Args::default()
                };
                for (name, value) in captures {
                    args.set(&name, &value);
                }
                best = Some(Candidate {
                    index,
                    args,
                    edits,
                    literals,
                });
            }
        }
        out.extend(best);
    }
    out
}

fn to_match(c: Candidate) -> Match {
    Match {
        index: c.index,
        args: c.args,
        edits: c.edits,
        complete: true,
    }
}

/// Step 1: the line matches a phrasing exactly.
pub fn exact(reg: &Registry, input: &str) -> Option<Outcome> {
    for tokens in variants(input) {
        let found = candidates(reg, &tokens, false);
        let Some(top) = found.iter().map(|c| c.literals).max() else {
            continue;
        };
        let mut best: Vec<Candidate> = found.into_iter().filter(|c| c.literals == top).collect();
        if best.len() == 1 {
            return Some(Outcome::Run(to_match(best.remove(0))));
        }
        return Some(Outcome::Choices(best.into_iter().map(to_match).collect()));
    }
    None
}

/// Step 2: the line is the beginning of one or more commands, for example
/// `top` (top memory, top cpu) or `copy` without anything after it.
pub fn partial(reg: &Registry, input: &str) -> Option<Outcome> {
    for tokens in variants(input) {
        if tokens.iter().any(|t| t.quoted) {
            continue;
        }
        let typed: Vec<String> = tokens.iter().map(Token::lower).collect();
        // (command index, true when only blanks are missing)
        let mut found: Vec<(usize, bool)> = Vec::new();
        for (index, command) in reg.commands.iter().enumerate() {
            let mut hit: Option<bool> = None;
            for pattern in &command.parsed {
                let lead: Vec<&str> = pattern
                    .iter()
                    .map_while(|t| match t {
                        PatTok::Lit(l) => Some(l.as_str()),
                        PatTok::Slot(_) => None,
                    })
                    .collect();
                if typed.len() > lead.len() || typed.len() == pattern.len() {
                    continue;
                }
                if lead.iter().zip(&typed).all(|(a, b)| a == b) {
                    let only_blanks_missing = typed.len() == lead.len();
                    hit = Some(hit.unwrap_or(false) || only_blanks_missing);
                }
            }
            if let Some(only_blanks_missing) = hit {
                found.push((index, only_blanks_missing));
            }
        }
        match found.as_slice() {
            [] => continue,
            [(index, true)] => return Some(Outcome::Incomplete(*index)),
            _ => {
                return Some(Outcome::Choices(
                    found
                        .into_iter()
                        .map(|(index, _)| Match {
                            index,
                            args: Args::default(),
                            edits: 0,
                            complete: false,
                        })
                        .collect(),
                ))
            }
        }
    }
    None
}

/// True when a corrected guess may run without asking first.
fn may_run_unasked(command: &CommandSpec) -> bool {
    command.risk == Risk::Safe && !command.changes
}

/// Step 4: the line fits a phrasing after correcting small typing mistakes.
pub fn fuzzy(reg: &Registry, input: &str) -> Option<Outcome> {
    for tokens in variants(input) {
        let found = candidates(reg, &tokens, true);
        let Some(least) = found.iter().map(|c| c.edits).min() else {
            continue;
        };
        if least > 2 {
            continue;
        }
        let close: Vec<Candidate> = found.into_iter().filter(|c| c.edits == least).collect();
        let top = close.iter().map(|c| c.literals).max().unwrap_or(0);
        let mut best: Vec<Candidate> = close.into_iter().filter(|c| c.literals == top).collect();
        if best.len() == 1 && may_run_unasked(&reg.commands[best[0].index]) {
            return Some(Outcome::Corrected(to_match(best.remove(0))));
        }
        return Some(Outcome::Choices(best.into_iter().map(to_match).collect()));
    }
    None
}

/// Commands whose names or phrasings share words with the line. Used when
/// nothing else fits, to offer the closest commands.
pub fn suggestions(reg: &Registry, input: &str, limit: usize) -> Vec<usize> {
    let typed: Vec<String> = clean_tokens(input)
        .iter()
        .filter(|t| !is_word(t, FILLERS))
        .map(Token::lower)
        .collect();
    let mut scored: Vec<(u32, usize)> = Vec::new();
    for (index, command) in reg.commands.iter().enumerate() {
        let mut words: Vec<&str> = command.name.split_whitespace().collect();
        for pattern in &command.parsed {
            for token in pattern {
                if let PatTok::Lit(l) = token {
                    if !words.contains(&l.as_str()) {
                        words.push(l);
                    }
                }
            }
        }
        let mut score = 0;
        for word in &typed {
            if word.chars().count() < 3 {
                continue;
            }
            let in_name = command.name.split_whitespace().any(|w| w == word);
            if in_name {
                score += 4;
            } else if words.contains(&word.as_str()) {
                score += 2;
            } else if words
                .iter()
                .any(|w| w.chars().count() >= 4 && word_matches(w, word, true).is_some())
            {
                score += 1;
            }
        }
        if score > 0 {
            scored.push((score, index));
        }
    }
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    scored.into_iter().take(limit).map(|(_, i)| i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenize_keeps_quoted_text_together() {
        let t = tokenize("copy \"My File.txt\" to  D:\\Backup");
        let texts: Vec<&str> = t.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(texts, ["copy", "My File.txt", "to", "D:\\Backup"]);
        assert!(t[1].quoted);
        assert!(!t[0].quoted);
    }

    #[test]
    fn tokenize_handles_empty_and_open_quotes() {
        assert!(tokenize("   ").is_empty());
        let t = tokenize("open \"half done");
        assert_eq!(t[1].text, "half done");
        let t = tokenize("make file \"\"");
        assert_eq!(t.len(), 3);
        assert_eq!(t[2].text, "");
    }

    #[test]
    fn edit_distance_counts_mistakes() {
        assert_eq!(edit_distance("list", "list"), 0);
        assert_eq!(edit_distance("list", "lsit"), 1);
        assert_eq!(edit_distance("delete", "delte"), 1);
        assert_eq!(edit_distance("history", "histroy"), 1);
        assert_eq!(edit_distance("copy", "move"), 3);
        assert_eq!(edit_distance("", "abc"), 3);
    }

    #[test]
    fn short_words_are_never_corrected() {
        assert_eq!(word_matches("to", "ti", true), None);
        assert_eq!(word_matches("cpu", "cpi", true), None);
        assert_eq!(word_matches("list", "lisr", true), Some(1));
        assert_eq!(word_matches("list", "lisr", false), None);
        assert_eq!(word_matches("settings", "setings", true), Some(1));
        assert_eq!(word_matches("settings", "setigns", true), Some(2));
    }

    #[test]
    fn lead_ins_are_removed() {
        let t = clean_tokens("please show me the history");
        let s = strip_lead_ins(&t).unwrap();
        assert_eq!(join(&s), "the history");
        assert!(strip_lead_ins(&clean_tokens("history")).is_none());
        assert!(strip_lead_ins(&clean_tokens("please")).is_none());
    }

    #[test]
    fn question_marks_are_dropped() {
        assert_eq!(join(&clean_tokens("where am i?")), "where am i");
        assert_eq!(join(&clean_tokens("help ?")), "help");
    }
}
