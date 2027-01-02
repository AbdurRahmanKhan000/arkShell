//! Loads and checks the command lists stored in `commands/*.toml`.
//!
//! This file is self-contained on purpose: `build.rs` includes it directly so
//! that a broken command list (for example a dangerous command without its
//! own warning) stops the build, not only the tests.

use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

/// The command lists, built into the program at compile time.
pub const SOURCES: &[(&str, &str)] = &[
    ("basics.toml", include_str!("../commands/basics.toml")),
    (
        "appearance.toml",
        include_str!("../commands/appearance.toml"),
    ),
    ("files.toml", include_str!("../commands/files.toml")),
    ("processes.toml", include_str!("../commands/processes.toml")),
    ("disk.toml", include_str!("../commands/disk.toml")),
    ("network.toml", include_str!("../commands/network.toml")),
    ("system.toml", include_str!("../commands/system.toml")),
    ("apps.toml", include_str!("../commands/apps.toml")),
    ("power.toml", include_str!("../commands/power.toml")),
    ("settings.toml", include_str!("../commands/settings.toml")),
    ("tools.toml", include_str!("../commands/tools.toml")),
    ("hardware.toml", include_str!("../commands/hardware.toml")),
    ("text.toml", include_str!("../commands/text.toml")),
    ("clipboard.toml", include_str!("../commands/clipboard.toml")),
    (
        "screenshots.toml",
        include_str!("../commands/screenshots.toml"),
    ),
    ("datetime.toml", include_str!("../commands/datetime.toml")),
    ("developer.toml", include_str!("../commands/developer.toml")),
    ("git.toml", include_str!("../commands/git.toml")),
    ("packages.toml", include_str!("../commands/packages.toml")),
    (
        "environment.toml",
        include_str!("../commands/environment.toml"),
    ),
    ("archives.toml", include_str!("../commands/archives.toml")),
    ("registry.toml", include_str!("../commands/registry.toml")),
    ("firewall.toml", include_str!("../commands/firewall.toml")),
    ("users.toml", include_str!("../commands/users.toml")),
    ("security.toml", include_str!("../commands/security.toml")),
    ("updates.toml", include_str!("../commands/updates.toml")),
    ("tasks.toml", include_str!("../commands/tasks.toml")),
    ("events.toml", include_str!("../commands/events.toml")),
    ("devices.toml", include_str!("../commands/devices.toml")),
    ("printers.toml", include_str!("../commands/printers.toml")),
    ("backup.toml", include_str!("../commands/backup.toml")),
    ("remote.toml", include_str!("../commands/remote.toml")),
    ("shares.toml", include_str!("../commands/shares.toml")),
    ("audio.toml", include_str!("../commands/audio.toml")),
    ("display.toml", include_str!("../commands/display.toml")),
    ("bluetooth.toml", include_str!("../commands/bluetooth.toml")),
    ("energy.toml", include_str!("../commands/energy.toml")),
    ("storage.toml", include_str!("../commands/storage.toml")),
    (
        "performance.toml",
        include_str!("../commands/performance.toml"),
    ),
    ("boot.toml", include_str!("../commands/boot.toml")),
    (
        "connections.toml",
        include_str!("../commands/connections.toml"),
    ),
    (
        "certificates.toml",
        include_str!("../commands/certificates.toml"),
    ),
    ("features.toml", include_str!("../commands/features.toml")),
    ("services.toml", include_str!("../commands/services.toml")),
    ("filetools.toml", include_str!("../commands/filetools.toml")),
    ("data.toml", include_str!("../commands/data.toml")),
    ("convert.toml", include_str!("../commands/convert.toml")),
    ("reports.toml", include_str!("../commands/reports.toml")),
    ("docker.toml", include_str!("../commands/docker.toml")),
    ("wsl.toml", include_str!("../commands/wsl.toml")),
    ("runtimes.toml", include_str!("../commands/runtimes.toml")),
    ("gitflow.toml", include_str!("../commands/gitflow.toml")),
    ("cloud.toml", include_str!("../commands/cloud.toml")),
    ("cluster.toml", include_str!("../commands/cluster.toml")),
    ("cmdtools.toml", include_str!("../commands/cmdtools.toml")),
    ("objects.toml", include_str!("../commands/objects.toml")),
    ("fileops.toml", include_str!("../commands/fileops.toml")),
    ("filetypes.toml", include_str!("../commands/filetypes.toml")),
    ("folders.toml", include_str!("../commands/folders.toml")),
    ("web.toml", include_str!("../commands/web.toml")),
    ("battery.toml", include_str!("../commands/battery.toml")),
    (
        "machineinfo.toml",
        include_str!("../commands/machineinfo.toml"),
    ),
    (
        "maintenance.toml",
        include_str!("../commands/maintenance.toml"),
    ),
    ("virtual.toml", include_str!("../commands/virtual.toml")),
    ("nettools.toml", include_str!("../commands/nettools.toml")),
    (
        "peripherals.toml",
        include_str!("../commands/peripherals.toml"),
    ),
    ("documents.toml", include_str!("../commands/documents.toml")),
    ("pictures.toml", include_str!("../commands/pictures.toml")),
    ("logons.toml", include_str!("../commands/logons.toml")),
    (
        "protection.toml",
        include_str!("../commands/protection.toml"),
    ),
    ("appstore.toml", include_str!("../commands/appstore.toml")),
    (
        "toolchains.toml",
        include_str!("../commands/toolchains.toml"),
    ),
    ("dates.toml", include_str!("../commands/dates.toml")),
    ("writing.toml", include_str!("../commands/writing.toml")),
    ("devflow.toml", include_str!("../commands/devflow.toml")),
    ("sysdeep.toml", include_str!("../commands/sysdeep.toml")),
    ("netsec.toml", include_str!("../commands/netsec.toml")),
    ("filedeep.toml", include_str!("../commands/filedeep.toml")),
    ("everyday.toml", include_str!("../commands/everyday.toml")),
    ("setdeep.toml", include_str!("../commands/setdeep.toml")),
    ("deskdeep.toml", include_str!("../commands/deskdeep.toml")),
    ("lifedeep.toml", include_str!("../commands/lifedeep.toml")),
    ("devdeep.toml", include_str!("../commands/devdeep.toml")),
];

/// The watch-list of dangerous raw Windows commands.
pub const WATCH_SOURCE: (&str, &str) =
    ("watchlist.toml", include_str!("../commands/watchlist.toml"));

/// How careful the shell is before running a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Risk {
    /// Runs straight away.
    #[default]
    Safe,
    /// Shows its own reason, then asks yes or no.
    Caution,
    /// Shows its own reason, then a word must be typed to continue.
    Critical,
}

impl Risk {
    pub fn label(self) -> &'static str {
        match self {
            Risk::Safe => "Safe",
            Risk::Caution => "Caution",
            Risk::Critical => "Critical",
        }
    }
}

/// The Windows shell that runs the line of a list-only command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Shell {
    #[default]
    Cmd,
    PowerShell,
}

/// What may be typed into a blank of a list-only command, and how the
/// value is placed into the Windows line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SlotKind {
    /// Free text. Always placed between quotes.
    #[default]
    Text,
    /// One word of letters, digits, `.`, `_` and `-`.
    Word,
    /// A whole number.
    Number,
    /// A port number from 1 to 65535.
    Port,
    /// A host name or an IP address.
    Host,
    /// A drive letter.
    Drive,
    /// A file or folder path, made absolute from the current folder.
    Path,
    /// A path that must exist.
    Existing,
    /// Arithmetic: digits, spaces and `. + - * / ( ) %`.
    Math,
}

/// The blanks written as `{name}` in a Windows line, with their positions.
/// Only a lower-case name that starts with a letter is a blank, so
/// PowerShell blocks such as `{ $_.Name }` and `{0}` are left alone.
pub fn line_slots(text: &str) -> Vec<(usize, usize, String)> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            let mut j = i + 1;
            while j < bytes.len()
                && (bytes[j].is_ascii_lowercase() || bytes[j].is_ascii_digit() || bytes[j] == b'_')
            {
                j += 1;
            }
            if j > i + 1 && j < bytes.len() && bytes[j] == b'}' && bytes[i + 1].is_ascii_lowercase()
            {
                out.push((i, j + 1, text[i + 1..j].to_string()));
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// One piece of a phrase pattern: a fixed word or a blank to fill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatTok {
    Lit(String),
    Slot(String),
}

/// Splits a pattern such as `copy {source} to {destination}` into its pieces.
pub fn parse_pattern(pattern: &str) -> Result<Vec<PatTok>, String> {
    let mut out = Vec::new();
    for word in pattern.split_whitespace() {
        if let Some(inner) = word.strip_prefix('{').and_then(|w| w.strip_suffix('}')) {
            let ok = !inner.is_empty()
                && inner
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
            if !ok {
                return Err(format!("blank `{word}` must use lower-case letters only"));
            }
            out.push(PatTok::Slot(inner.to_string()));
        } else if word.contains('{') || word.contains('}') {
            return Err(format!("`{word}` mixes a word and a blank"));
        } else if word != word.to_lowercase() {
            return Err(format!("word `{word}` must be lower-case"));
        } else {
            out.push(PatTok::Lit(word.to_string()));
        }
    }
    if out.is_empty() {
        return Err("pattern is empty".to_string());
    }
    Ok(out)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupMeta {
    pub id: String,
    pub title: String,
    pub summary: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommandSpec {
    /// Stable identifier, for example `files.copy`.
    pub id: String,
    /// The name shown to the user, for example `copy`.
    pub name: String,
    /// One line that says what the command does.
    pub summary: String,
    /// How to type it.
    pub usage: String,
    /// Accepted phrasings. Words in braces are blanks.
    pub patterns: Vec<String>,
    #[serde(default)]
    pub examples: Vec<String>,
    #[serde(default)]
    pub risk: Risk,
    /// The command's own reason, required for caution and critical commands.
    #[serde(default)]
    pub warning: Option<String>,
    /// The word to type for a critical command.
    #[serde(default)]
    pub confirm_word: Option<String>,
    /// True when Windows asks for administrator permission for this command.
    #[serde(default)]
    pub admin: bool,
    /// True when the command changes something (creates, moves, starts).
    #[serde(default)]
    pub changes: bool,
    /// What happens in Windows behind this command (shown by `explain`).
    pub behind: String,
    /// For a command that is written entirely in the list: the Windows line
    /// it runs. Blanks are written as `{name}` and filled in by the shell.
    #[serde(default)]
    pub run: Option<String>,
    /// Which Windows shell runs the line.
    #[serde(default)]
    pub via: Shell,
    /// The kind of each blank. A blank that is not named here is text.
    #[serde(default)]
    pub slots: BTreeMap<String, SlotKind>,
    /// A program that must be installed for this command.
    #[serde(default)]
    pub needs: Option<String>,
    /// What to say when that program is missing.
    #[serde(default)]
    pub needs_message: Option<String>,
    /// What to say after the line ran without an error.
    #[serde(default)]
    pub done: Option<String>,
    /// What to say when Windows reported an error.
    #[serde(default)]
    pub fail: Option<String>,
    #[serde(skip)]
    pub group: String,
    #[serde(skip)]
    pub parsed: Vec<Vec<PatTok>>,
}

impl CommandSpec {
    /// The kind of one blank.
    pub fn slot_kind(&self, name: &str) -> SlotKind {
        self.slots.get(name).copied().unwrap_or_default()
    }

    /// Blanks that any phrasing of this command has.
    pub fn all_slots(&self) -> BTreeSet<String> {
        self.parsed
            .iter()
            .flatten()
            .filter_map(|t| match t {
                PatTok::Slot(s) => Some(s.clone()),
                PatTok::Lit(_) => None,
            })
            .collect()
    }

    /// Blanks that every phrasing of this command fills.
    pub fn required_slots(&self) -> BTreeSet<String> {
        let mut sets = self.parsed.iter().map(|p| {
            p.iter()
                .filter_map(|t| match t {
                    PatTok::Slot(s) => Some(s.clone()),
                    PatTok::Lit(_) => None,
                })
                .collect::<BTreeSet<_>>()
        });
        let first = sets.next().unwrap_or_default();
        sets.fold(first, |acc, s| acc.intersection(&s).cloned().collect())
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WatchSpec {
    pub id: String,
    /// Short description of the raw command, shown as the warning title.
    pub title: String,
    /// Program or cmdlet names that trigger this entry (lower-case).
    pub programs: Vec<String>,
    /// If not empty, at least one of these switches or words must be present.
    #[serde(default)]
    pub flags_any: Vec<String>,
    /// Words that must all be present, for example `advfirewall` and `off`.
    #[serde(default)]
    pub flags_all: Vec<String>,
    pub risk: Risk,
    pub warning: String,
    #[serde(default)]
    pub confirm_word: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupFile {
    group: GroupMeta,
    #[serde(default)]
    command: Vec<CommandSpec>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WatchFile {
    #[serde(default)]
    watch: Vec<WatchSpec>,
}

#[derive(Debug, Clone, Default)]
pub struct Registry {
    pub groups: Vec<GroupMeta>,
    pub commands: Vec<CommandSpec>,
    pub watch: Vec<WatchSpec>,
}

impl Registry {
    /// Loads the command lists built into the program.
    pub fn embedded() -> Result<Registry, Vec<String>> {
        Registry::from_sources(SOURCES, Some(WATCH_SOURCE))
    }

    /// Parses and checks command lists. Every problem found is returned.
    pub fn from_sources(
        sources: &[(&str, &str)],
        watch: Option<(&str, &str)>,
    ) -> Result<Registry, Vec<String>> {
        let mut errors = Vec::new();
        let mut reg = Registry::default();
        for (file, text) in sources {
            match toml::from_str::<GroupFile>(text) {
                Ok(parsed) => {
                    let group_id = parsed.group.id.clone();
                    reg.groups.push(parsed.group);
                    for mut cmd in parsed.command {
                        cmd.group = group_id.clone();
                        for pattern in &cmd.patterns {
                            match parse_pattern(pattern) {
                                Ok(p) => cmd.parsed.push(p),
                                Err(e) => errors
                                    .push(format!("{file}: {}: pattern `{pattern}`: {e}", cmd.id)),
                            }
                        }
                        reg.commands.push(cmd);
                    }
                }
                Err(e) => errors.push(format!("{file}: {e}")),
            }
        }
        if let Some((file, text)) = watch {
            match toml::from_str::<WatchFile>(text) {
                Ok(parsed) => reg.watch = parsed.watch,
                Err(e) => errors.push(format!("{file}: {e}")),
            }
        }
        errors.extend(reg.problems());
        if errors.is_empty() {
            Ok(reg)
        } else {
            Err(errors)
        }
    }

    pub fn find_by_id(&self, id: &str) -> Option<&CommandSpec> {
        self.commands.iter().find(|c| c.id == id)
    }

    pub fn find_by_name(&self, name: &str) -> Option<&CommandSpec> {
        let wanted = name.trim().to_lowercase();
        self.commands.iter().find(|c| c.name == wanted)
    }

    pub fn group(&self, id: &str) -> Option<&GroupMeta> {
        self.groups.iter().find(|g| g.id == id)
    }

    /// Checks every rule the command lists must follow.
    pub fn problems(&self) -> Vec<String> {
        let mut errors = Vec::new();
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        let mut patterns: BTreeMap<String, String> = BTreeMap::new();
        let mut warnings: BTreeMap<String, String> = BTreeMap::new();
        let mut group_ids = BTreeSet::new();

        for g in &self.groups {
            if !group_ids.insert(g.id.clone()) {
                errors.push(format!("group `{}` is defined twice", g.id));
            }
            if g.title.trim().is_empty() || g.summary.trim().is_empty() {
                errors.push(format!("group `{}` needs a title and a summary", g.id));
            }
        }

        for c in &self.commands {
            let id = &c.id;
            if !ids.insert(id.clone()) {
                errors.push(format!("{id}: this id is used twice"));
            }
            if !id.starts_with(&format!("{}.", c.group)) {
                errors.push(format!("{id}: id must start with `{}.`", c.group));
            }
            if c.name.trim().is_empty() || c.name != c.name.to_lowercase() {
                errors.push(format!("{id}: name must be lower-case and not empty"));
            }
            if !names.insert(c.name.clone()) {
                errors.push(format!("{id}: the name `{}` is used twice", c.name));
            }
            for (label, text) in [
                ("summary", &c.summary),
                ("usage", &c.usage),
                ("behind", &c.behind),
            ] {
                if text.trim().is_empty() {
                    errors.push(format!("{id}: `{label}` must not be empty"));
                }
            }
            if !c.summary.trim_end().ends_with('.') {
                errors.push(format!("{id}: summary must end with a full stop"));
            }
            if c.patterns.is_empty() {
                errors.push(format!("{id}: at least one pattern is required"));
            }
            for (text, parsed) in c.patterns.iter().zip(&c.parsed) {
                if !matches!(parsed.first(), Some(PatTok::Lit(_))) {
                    errors.push(format!("{id}: pattern `{text}` must start with a word"));
                }
                let mut seen = BTreeSet::new();
                for t in parsed {
                    if let PatTok::Slot(s) = t {
                        if !seen.insert(s) {
                            errors.push(format!("{id}: pattern `{text}` repeats blank `{s}`"));
                        }
                    }
                }
                for pair in parsed.windows(2) {
                    if matches!(pair, [PatTok::Slot(_), PatTok::Slot(_)]) {
                        errors.push(format!(
                            "{id}: pattern `{text}` has two blanks next to each other"
                        ));
                    }
                }
                let key = parsed
                    .iter()
                    .map(|t| match t {
                        PatTok::Lit(l) => l.as_str(),
                        PatTok::Slot(_) => "{}",
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                if let Some(other) = patterns.insert(key, id.clone()) {
                    errors.push(format!(
                        "{id}: pattern `{text}` is already used by `{other}`"
                    ));
                }
            }

            errors.extend(line_problems(c));

            match c.risk {
                Risk::Safe => {
                    if c.warning.is_some() {
                        errors.push(format!("{id}: a safe command must not have a warning"));
                    }
                    if c.confirm_word.is_some() {
                        errors.push(format!("{id}: a safe command must not have a confirm word"));
                    }
                    if c.admin {
                        errors.push(format!(
                            "{id}: a command that needs administrator rights cannot be safe"
                        ));
                    }
                }
                Risk::Caution | Risk::Critical => {
                    match c.warning.as_deref().map(str::trim) {
                        None | Some("") => errors.push(format!(
                            "{id}: a {} command must have its own warning",
                            c.risk.label().to_lowercase()
                        )),
                        Some(w) => {
                            errors.extend(warning_problems(id, w));
                            let required = c.required_slots();
                            for slot in template_slots(w) {
                                if !required.contains(&slot) {
                                    errors.push(format!(
                                        "{id}: warning uses `{{{slot}}}`, which some phrasings do not fill"
                                    ));
                                }
                            }
                            if let Some(other) = warnings.insert(normalise(w), id.clone()) {
                                errors.push(format!(
                                    "{id}: warning is the same as the warning of `{other}`"
                                ));
                            }
                        }
                    }
                    errors.extend(confirm_word_problems(id, c.risk, c.confirm_word.as_deref()));
                }
            }
        }

        let mut watch_ids = BTreeSet::new();
        for w in &self.watch {
            let id = &w.id;
            if !watch_ids.insert(id.clone()) || ids.contains(id) {
                errors.push(format!("{id}: this id is used twice"));
            }
            if w.title.trim().is_empty() {
                errors.push(format!("{id}: title must not be empty"));
            }
            if w.programs.is_empty() {
                errors.push(format!("{id}: at least one program is required"));
            }
            for p in w.programs.iter().chain(&w.flags_any).chain(&w.flags_all) {
                if p.trim().is_empty() || *p != p.to_lowercase() {
                    errors.push(format!("{id}: `{p}` must be lower-case and not empty"));
                }
            }
            if w.risk == Risk::Safe {
                errors.push(format!("{id}: a watch-list entry cannot be safe"));
            }
            errors.extend(warning_problems(id, w.warning.trim()));
            if !template_slots(&w.warning).is_empty() {
                errors.push(format!("{id}: a watch-list warning cannot use blanks"));
            }
            if let Some(other) = warnings.insert(normalise(&w.warning), id.clone()) {
                errors.push(format!(
                    "{id}: warning is the same as the warning of `{other}`"
                ));
            }
            errors.extend(confirm_word_problems(id, w.risk, w.confirm_word.as_deref()));
        }
        errors
    }
}

/// Names of the blanks used inside a warning, for example `{drive}`.
pub fn template_slots(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        match after.find('}') {
            Some(end) => {
                out.push(after[..end].to_string());
                rest = &after[end + 1..];
            }
            None => break,
        }
    }
    out
}

/// Checks the fields of a command that is written entirely in the list.
fn line_problems(c: &CommandSpec) -> Vec<String> {
    let id = &c.id;
    let mut errors = Vec::new();
    let Some(run) = c.run.as_deref() else {
        let extra = c.via != Shell::Cmd
            || !c.slots.is_empty()
            || c.needs.is_some()
            || c.needs_message.is_some()
            || c.done.is_some()
            || c.fail.is_some();
        if extra {
            errors.push(format!(
                "{id}: via, slots, needs, done and fail belong to a command with a `run` line"
            ));
        }
        return errors;
    };
    if run.trim().is_empty() || run.contains(['\n', '\r']) {
        errors.push(format!("{id}: run must be one line and not empty"));
    }
    let required = c.required_slots();
    let bytes = run.as_bytes();
    for (start, end, name) in line_slots(run) {
        if !required.contains(&name) {
            errors.push(format!(
                "{id}: run uses `{{{name}}}`, which some phrasings do not fill"
            ));
        }
        let before = if start > 0 { bytes[start - 1] } else { b' ' };
        let after = bytes.get(end).copied().unwrap_or(b' ');
        if matches!(before, b'\'' | b'"') || matches!(after, b'\'' | b'"') {
            errors.push(format!(
                "{id}: `{{{name}}}` must not be written between quotes; the shell quotes it"
            ));
        }
    }
    for (label, text) in [("done", &c.done), ("fail", &c.fail)] {
        let Some(text) = text else { continue };
        if !text.trim_end().ends_with('.') {
            errors.push(format!("{id}: {label} must end with a full stop"));
        }
        for (_, _, name) in line_slots(text) {
            if !required.contains(&name) {
                errors.push(format!(
                    "{id}: {label} uses `{{{name}}}`, which some phrasings do not fill"
                ));
            }
        }
    }
    let all = c.all_slots();
    for (name, kind) in &c.slots {
        if !all.contains(name) {
            errors.push(format!("{id}: slots names `{name}`, which is not a blank"));
        }
        if *kind == SlotKind::Math && (c.via != Shell::PowerShell || c.admin) {
            errors.push(format!(
                "{id}: an arithmetic blank needs PowerShell without administrator rights"
            ));
        }
    }
    if c.via == Shell::PowerShell {
        if run.contains('"') {
            errors.push(format!(
                "{id}: a PowerShell line must use single quotes, not double quotes"
            ));
        }
        if c.admin && (run.contains('%') || run.trim_end().ends_with('\\')) {
            errors.push(format!(
                "{id}: an administrator PowerShell line must not contain % or end with a backslash"
            ));
        }
    }
    match (&c.needs, &c.needs_message) {
        (Some(program), Some(message)) => {
            let ok = !program.is_empty()
                && program.chars().all(|ch| {
                    ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '.' | '_' | '-')
                });
            if !ok {
                errors.push(format!("{id}: needs must be one lower-case program name"));
            }
            if !message.trim_end().ends_with('.') {
                errors.push(format!("{id}: needs_message must end with a full stop"));
            }
        }
        (None, None) => {}
        _ => errors.push(format!("{id}: needs and needs_message go together")),
    }
    errors
}

fn normalise(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn warning_problems(id: &str, warning: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let length = warning.chars().count();
    if length < 40 {
        errors.push(format!("{id}: warning is too short to explain the danger"));
    }
    if length > 220 {
        errors.push(format!("{id}: warning must fit in one or two lines"));
    }
    if !warning.ends_with('.') {
        errors.push(format!("{id}: warning must end with a full stop"));
    }
    if warning.contains('\n') {
        errors.push(format!("{id}: warning must be written on one line"));
    }
    errors
}

fn confirm_word_problems(id: &str, risk: Risk, word: Option<&str>) -> Vec<String> {
    let mut errors = Vec::new();
    match (risk, word) {
        (Risk::Critical, None) => {
            errors.push(format!("{id}: a critical command needs a confirm word"))
        }
        (Risk::Critical, Some(w)) => {
            let ok = w.len() >= 4 && w.chars().all(|c| c.is_ascii_uppercase());
            if !ok {
                errors.push(format!(
                    "{id}: confirm word must be one upper-case word of four letters or more"
                ));
            }
        }
        (_, Some(_)) => errors.push(format!(
            "{id}: only a critical command can have a confirm word"
        )),
        (_, None) => {}
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    const GROUP: &str = "[group]\nid = \"demo\"\ntitle = \"Demo\"\nsummary = \"Demo group.\"\n";

    fn load(body: &str) -> Result<Registry, Vec<String>> {
        let text = format!("{GROUP}{body}");
        Registry::from_sources(&[("demo.toml", text.as_str())], None)
    }

    fn command(extra: &str) -> String {
        format!(
            "[[command]]\nid = \"demo.one\"\nname = \"one\"\nsummary = \"Does one thing.\"\nusage = \"one <x>\"\npatterns = [\"one {{x}}\"]\nbehind = \"Nothing.\"\n{extra}\n"
        )
    }

    fn has(errors: &[String], needle: &str) -> bool {
        errors.iter().any(|e| e.contains(needle))
    }

    #[test]
    fn embedded_lists_are_valid() {
        let reg = Registry::embedded().unwrap_or_else(|e| panic!("{}", e.join("\n")));
        assert!(!reg.commands.is_empty());
        assert!(!reg.watch.is_empty());
    }

    #[test]
    fn a_plain_safe_command_loads() {
        let reg = load(&command("")).unwrap();
        assert_eq!(reg.commands[0].group, "demo");
        assert_eq!(reg.commands[0].risk, Risk::Safe);
    }

    #[test]
    fn caution_without_warning_is_rejected() {
        let errors = load(&command("risk = \"caution\"")).unwrap_err();
        assert!(has(&errors, "must have its own warning"), "{errors:?}");
    }

    #[test]
    fn critical_without_warning_is_rejected() {
        let errors = load(&command("risk = \"critical\"\nconfirm_word = \"ERASE\"")).unwrap_err();
        assert!(has(&errors, "must have its own warning"), "{errors:?}");
    }

    #[test]
    fn critical_without_confirm_word_is_rejected() {
        let errors = load(&command(
            "risk = \"critical\"\nwarning = \"This removes the thing for good and it cannot be brought back.\"",
        ))
        .unwrap_err();
        assert!(has(&errors, "needs a confirm word"), "{errors:?}");
    }

    #[test]
    fn duplicated_warning_is_rejected() {
        let w = "warning = \"This closes the thing at once and unsaved work in it will be lost.\"";
        let second = command(&format!("risk = \"caution\"\n{w}"))
            .replace("demo.one", "demo.two")
            .replace("\"one\"", "\"two\"")
            .replace("one {x}", "two {x}");
        let body = format!("{}{}", command(&format!("risk = \"caution\"\n{w}")), second);
        let errors = load(&body).unwrap_err();
        assert!(has(&errors, "same as the warning"), "{errors:?}");
    }

    #[test]
    fn warning_on_safe_command_is_rejected() {
        let errors = load(&command(
            "warning = \"This is a long enough sentence that explains a danger.\"",
        ))
        .unwrap_err();
        assert!(has(&errors, "safe command must not have a warning"));
    }

    #[test]
    fn short_warning_is_rejected() {
        let errors = load(&command("risk = \"caution\"\nwarning = \"Be careful.\"")).unwrap_err();
        assert!(has(&errors, "too short"));
    }

    #[test]
    fn warning_blank_must_exist_in_every_phrasing() {
        let errors = load(&command(
            "risk = \"caution\"\nwarning = \"This erases everything on drive {drive} and it cannot be undone.\"",
        ))
        .unwrap_err();
        assert!(has(&errors, "some phrasings do not fill"), "{errors:?}");
    }

    #[test]
    fn duplicated_pattern_is_rejected() {
        let second = command("")
            .replace("demo.one", "demo.two")
            .replace("\"one\"", "\"two\"")
            .replace("one {x}", "one {y}");
        let errors = load(&format!("{}{}", command(""), second)).unwrap_err();
        assert!(has(&errors, "already used by"), "{errors:?}");
    }

    #[test]
    fn pattern_must_start_with_a_word() {
        let errors = load(&command("").replace("one {x}", "{x} one")).unwrap_err();
        assert!(has(&errors, "must start with a word"));
    }

    #[test]
    fn unknown_field_is_rejected() {
        assert!(load(&command("colour = \"red\"")).is_err());
    }

    #[test]
    fn parse_pattern_splits_words_and_blanks() {
        assert_eq!(
            parse_pattern("copy {source} to {destination}").unwrap(),
            vec![
                PatTok::Lit("copy".into()),
                PatTok::Slot("source".into()),
                PatTok::Lit("to".into()),
                PatTok::Slot("destination".into()),
            ]
        );
        assert!(parse_pattern("Copy {x}").is_err());
        assert!(parse_pattern("a{x}").is_err());
        assert!(parse_pattern("  ").is_err());
    }

    #[test]
    fn template_slots_are_found() {
        assert_eq!(template_slots("Drive {drive} and {x}."), vec!["drive", "x"]);
        assert!(template_slots("No blanks.").is_empty());
    }
}
