//! Files and folders.

use super::Handler;
use crate::platform::{self, PlatformError};
use crate::shell::{CmdResult, Session};
use crate::ui::{self, Style};
use crate::understand::Args;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const HANDLERS: &[Handler] = &[
    Handler {
        id: "files.list",
        run: list,
        preview: None,
    },
    Handler {
        id: "files.go-to",
        run: go_to,
        preview: None,
    },
    Handler {
        id: "files.where-am-i",
        run: where_am_i,
        preview: None,
    },
    Handler {
        id: "files.open",
        run: open,
        preview: None,
    },
    Handler {
        id: "files.make-folder",
        run: make_folder,
        preview: None,
    },
    Handler {
        id: "files.make-file",
        run: make_file,
        preview: None,
    },
    Handler {
        id: "files.copy",
        run: copy,
        preview: None,
    },
    Handler {
        id: "files.move",
        run: move_item,
        preview: None,
    },
    Handler {
        id: "files.rename",
        run: rename,
        preview: None,
    },
    Handler {
        id: "files.delete",
        run: delete,
        preview: Some(delete_preview),
    },
    Handler {
        id: "files.delete-forever",
        run: delete_forever,
        preview: Some(delete_preview),
    },
    Handler {
        id: "files.find-file",
        run: find_file,
        preview: None,
    },
    Handler {
        id: "files.find-text",
        run: find_text,
        preview: None,
    },
    Handler {
        id: "files.size-of",
        run: size_of,
        preview: None,
    },
    Handler {
        id: "files.read-file",
        run: read_file,
        preview: None,
    },
    Handler {
        id: "files.zip",
        run: zip_item,
        preview: None,
    },
    Handler {
        id: "files.unzip",
        run: unzip,
        preview: None,
    },
    Handler {
        id: "files.empty-recycle-bin",
        run: empty_recycle_bin,
        preview: Some(recycle_preview),
    },
];

/// The most results a search prints.
pub const MAX_RESULTS: usize = 200;
/// Files larger than this are not searched for text or printed.
pub const MAX_TEXT_FILE: u64 = 10 * 1024 * 1024;

fn show(path: &Path) -> String {
    path.display().to_string()
}

fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| show(path))
}

fn io_message(action: &str, path: &Path, error: &std::io::Error) -> String {
    use std::io::ErrorKind;
    let reason = match error.kind() {
        ErrorKind::NotFound => "it does not exist".to_string(),
        ErrorKind::PermissionDenied => {
            "Windows did not allow access (it may be in use or protected)".to_string()
        }
        ErrorKind::AlreadyExists => "something with that name already exists".to_string(),
        _ => error.to_string(),
    };
    format!("Could not {action} \"{}\": {reason}.", show(path))
}

fn must_exist(path: &Path) -> CmdResult {
    if fs::symlink_metadata(path).is_ok() {
        Ok(())
    } else {
        Err(format!("\"{}\" does not exist.", show(path)))
    }
}

/// Totals collected while walking through a folder.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Totals {
    pub files: u64,
    pub folders: u64,
    pub bytes: u64,
    /// Folders that could not be opened.
    pub skipped: u64,
    /// True when Ctrl+C stopped the walk early.
    pub stopped: bool,
}

/// Visits every file below a folder. Links are not followed, so a link can
/// never lead the walk outside the folder. `visit` returns false to stop.
pub fn walk(root: &Path, visit: &mut dyn FnMut(&Path, &fs::Metadata) -> bool) -> Totals {
    let mut totals = Totals::default();
    let mut pending = vec![root.to_path_buf()];
    while let Some(folder) = pending.pop() {
        if platform::take_interrupt() {
            totals.stopped = true;
            break;
        }
        let Ok(entries) = fs::read_dir(&folder) else {
            totals.skipped += 1;
            continue;
        };
        let mut entries: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        entries.sort();
        for path in entries {
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.is_dir() {
                totals.folders += 1;
                pending.push(path);
            } else {
                totals.files += 1;
                totals.bytes += meta.len();
                if !visit(&path, &meta) {
                    return totals;
                }
            }
        }
    }
    totals
}

/// Size and contents of a file or folder.
pub fn measure(path: &Path) -> Totals {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => walk(path, &mut |_, _| true),
        Ok(meta) => Totals {
            files: 1,
            bytes: meta.len(),
            ..Totals::default()
        },
        Err(_) => Totals::default(),
    }
}

fn contents_text(totals: &Totals) -> String {
    format!(
        "{} in {} and {}",
        ui::human_size(totals.bytes),
        ui::plural(totals.files, "file", "files"),
        ui::plural(totals.folders, "folder", "folders")
    )
}

fn list(s: &mut Session, args: &Args) -> CmdResult {
    let folder = match args.get("path") {
        Some(p) => s.resolve(p),
        None => s.folder.clone(),
    };
    must_exist(&folder)?;
    if !folder.is_dir() {
        return Err(format!(
            "\"{}\" is a file. To see its contents, type: read file {}",
            show(&folder),
            name_of(&folder)
        ));
    }
    let entries = fs::read_dir(&folder).map_err(|e| io_message("open", &folder, &e))?;
    let mut folders = Vec::new();
    let mut files = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let modified = meta
            .modified()
            .map(|t| platform::local_time(t).to_string())
            .unwrap_or_default();
        if meta.is_dir() {
            folders.push((name, modified, 0));
        } else {
            files.push((name, modified, meta.len()));
        }
    }
    folders.sort_by_key(|f| f.0.to_lowercase());
    files.sort_by_key(|f| f.0.to_lowercase());
    s.blank();
    s.say_styled(Style::Dim, &show(&folder));
    if folders.is_empty() && files.is_empty() {
        s.say("This folder is empty.");
        s.blank();
        return Ok(());
    }
    let mut total = 0;
    for (name, modified, _) in &folders {
        let line = format!(
            "{}  {}  {}",
            ui::fit(modified, 16),
            ui::fit_right("<folder>", 10),
            s.paint(Style::Accent, name)
        );
        s.say(&line);
    }
    for (name, modified, size) in &files {
        total += size;
        s.say(&format!(
            "{}  {}  {name}",
            ui::fit(modified, 16),
            ui::fit_right(&ui::human_size(*size), 10)
        ));
    }
    let summary = format!(
        "{}, {} ({})",
        ui::plural(folders.len() as u64, "folder", "folders"),
        ui::plural(files.len() as u64, "file", "files"),
        ui::human_size(total)
    );
    s.say_styled(Style::Dim, &summary);
    s.blank();
    Ok(())
}

fn go_to(s: &mut Session, args: &Args) -> CmdResult {
    let typed = args.get("path").unwrap_or_default().trim();
    let home = s.home();
    let target = match typed.to_lowercase().as_str() {
        "back" => match s.previous_folder.clone() {
            Some(p) => p,
            None => return Err("There is no earlier folder to go back to.".to_string()),
        },
        "up" => match s.folder.parent() {
            Some(p) => p.to_path_buf(),
            None => return Err("This is the top of the drive.".to_string()),
        },
        "home" => home.ok_or("The home folder could not be found.")?,
        word @ ("desktop" | "documents" | "downloads" | "pictures" | "music" | "videos")
            if !s.resolve(typed).is_dir() =>
        {
            let mut name = word.to_string();
            name[..1].make_ascii_uppercase();
            home.ok_or("The home folder could not be found.")?
                .join(name)
        }
        _ => s.resolve(typed),
    };
    s.change_folder(&target)
}

fn where_am_i(s: &mut Session, _args: &Args) -> CmdResult {
    let text = show(&s.folder);
    s.say(&text);
    Ok(())
}

fn is_web_address(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("www.")
}

fn open(s: &mut Session, args: &Args) -> CmdResult {
    let typed = args
        .get("target")
        .unwrap_or_default()
        .trim()
        .trim_matches('"');
    let target = if is_web_address(typed) {
        if typed.to_lowercase().starts_with("www.") {
            format!("https://{typed}")
        } else {
            typed.to_string()
        }
    } else {
        let path = s.resolve(typed);
        if fs::metadata(&path).is_err() {
            return Err(format!(
                "\"{}\" does not exist. To start a program by name, type: run {typed}",
                show(&path)
            ));
        }
        show(&path)
    };
    platform::open_item(&target, &s.folder).map_err(|e| match e {
        PlatformError::Other(text) => text,
        other => format!("Could not open \"{target}\". {other}"),
    })?;
    s.say_styled(Style::Good, &format!("Opened {target}."));
    Ok(())
}

fn make_folder(s: &mut Session, args: &Args) -> CmdResult {
    let path = s.resolve(args.get("name").unwrap_or_default());
    if fs::symlink_metadata(&path).is_ok() {
        return Err(format!("\"{}\" already exists.", show(&path)));
    }
    fs::create_dir_all(&path).map_err(|e| io_message("create", &path, &e))?;
    s.say_styled(Style::Good, &format!("Created the folder {}.", show(&path)));
    Ok(())
}

fn make_file(s: &mut Session, args: &Args) -> CmdResult {
    let path = s.resolve(args.get("name").unwrap_or_default());
    // create_new never replaces a file that is already there.
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => {
                format!("\"{}\" already exists. Nothing was changed.", show(&path))
            }
            std::io::ErrorKind::NotFound => format!(
                "The folder for \"{}\" does not exist. Create it first with: make folder",
                show(&path)
            ),
            _ => io_message("create", &path, &e),
        })?;
    s.say_styled(
        Style::Good,
        &format!("Created the empty file {}.", show(&path)),
    );
    Ok(())
}

/// Works out where a copy or move ends up: inside the destination when it
/// is an existing folder, otherwise exactly at the destination.
fn landing_place(source: &Path, destination: &Path) -> Result<PathBuf, String> {
    let place = if destination.is_dir() {
        destination.join(source.file_name().ok_or("That source cannot be used.")?)
    } else {
        destination.to_path_buf()
    };
    if fs::symlink_metadata(&place).is_ok() {
        return Err(format!(
            "\"{}\" already exists. Nothing was overwritten; choose another name or remove it first.",
            show(&place)
        ));
    }
    match place.parent() {
        Some(parent) if parent.is_dir() => Ok(place),
        _ => Err(format!(
            "The destination folder for \"{}\" does not exist. Create it first with: make folder",
            show(&place)
        )),
    }
}

fn copy_tree(source: &Path, destination: &Path) -> std::io::Result<Totals> {
    let mut totals = Totals::default();
    let mut pending = vec![(source.to_path_buf(), destination.to_path_buf())];
    while let Some((from, to)) = pending.pop() {
        fs::create_dir(&to)?;
        totals.folders += 1;
        for entry in fs::read_dir(&from)? {
            let entry = entry?;
            let meta = fs::symlink_metadata(entry.path())?;
            let target = to.join(entry.file_name());
            if meta.is_dir() {
                pending.push((entry.path(), target));
            } else if meta.is_file() {
                fs::copy(entry.path(), &target)?;
                totals.bytes += meta.len();
                totals.files += 1;
            } else {
                // Links are left out: copying them could point outside.
                totals.skipped += 1;
            }
        }
    }
    Ok(totals)
}

fn copy_item(source: &Path, place: &Path) -> Result<Totals, String> {
    let meta = fs::metadata(source).map_err(|e| io_message("copy", source, &e))?;
    if meta.is_dir() {
        if place.starts_with(source) {
            return Err("A folder cannot be copied or moved into itself.".to_string());
        }
        copy_tree(source, place).map_err(|e| io_message("copy", source, &e))
    } else {
        fs::copy(source, place).map_err(|e| io_message("copy", source, &e))?;
        // The size is read from the copy itself, which is right on every system.
        let bytes = fs::metadata(place).map(|m| m.len()).unwrap_or(0);
        Ok(Totals {
            files: 1,
            bytes,
            ..Totals::default()
        })
    }
}

fn copy(s: &mut Session, args: &Args) -> CmdResult {
    let source = s.resolve(args.get("source").unwrap_or_default());
    let destination = s.resolve(args.get("destination").unwrap_or_default());
    must_exist(&source)?;
    let place = landing_place(&source, &destination)?;
    let totals = copy_item(&source, &place)?;
    let what = if totals.folders > 0 {
        contents_text(&totals)
    } else {
        ui::human_size(totals.bytes)
    };
    s.say_styled(
        Style::Good,
        &format!("Copied to {} ({what}).", show(&place)),
    );
    if totals.skipped > 0 {
        let note = format!(
            "{} left out.",
            ui::plural(totals.skipped, "link was", "links were")
        );
        s.say(&note);
    }
    Ok(())
}

fn move_item(s: &mut Session, args: &Args) -> CmdResult {
    let source = s.resolve(args.get("source").unwrap_or_default());
    let destination = s.resolve(args.get("destination").unwrap_or_default());
    must_exist(&source)?;
    if s.folder.starts_with(&source) {
        return Err("That is the folder you are in. Go to another folder first.".to_string());
    }
    let place = landing_place(&source, &destination)?;
    if source.is_dir() && place.starts_with(&source) {
        return Err("A folder cannot be copied or moved into itself.".to_string());
    }
    if fs::rename(&source, &place).is_err() {
        // Another drive: copy everything first, remove the original only
        // after the copy is complete.
        copy_item(&source, &place)?;
        let removed = if source.is_dir() {
            fs::remove_dir_all(&source)
        } else {
            fs::remove_file(&source)
        };
        if let Err(e) = removed {
            return Err(format!(
                "Copied to \"{}\", but the original could not be removed: {e}.",
                show(&place)
            ));
        }
    }
    s.say_styled(Style::Good, &format!("Moved to {}.", show(&place)));
    Ok(())
}

fn rename(s: &mut Session, args: &Args) -> CmdResult {
    let source = s.resolve(args.get("source").unwrap_or_default());
    let new_name = args
        .get("name")
        .unwrap_or_default()
        .trim()
        .trim_matches('"');
    must_exist(&source)?;
    if new_name.is_empty() || new_name.contains(['\\', '/', ':']) {
        return Err(
            "The new name must be a name only, without a folder. To move it, use: move".to_string(),
        );
    }
    if s.folder.starts_with(&source) {
        return Err("That is the folder you are in. Go to another folder first.".to_string());
    }
    let place = source
        .parent()
        .ok_or("A drive cannot be renamed here.")?
        .join(new_name);
    if fs::symlink_metadata(&place).is_ok() && !same_ignoring_case(&source, &place) {
        return Err(format!(
            "\"{}\" already exists. Nothing was changed.",
            show(&place)
        ));
    }
    fs::rename(&source, &place).map_err(|e| io_message("rename", &source, &e))?;
    s.say_styled(Style::Good, &format!("Renamed to {}.", show(&place)));
    Ok(())
}

fn same_ignoring_case(a: &Path, b: &Path) -> bool {
    cfg!(windows) && a != b && show(a).to_lowercase() == show(b).to_lowercase()
}

fn same_path(a: &Path, b: &Path) -> bool {
    if cfg!(windows) {
        show(a).to_lowercase() == show(b).to_lowercase()
    } else {
        a == b
    }
}

fn inside(path: &Path, folder: &Path) -> bool {
    if cfg!(windows) {
        Path::new(&show(path).to_lowercase()).starts_with(show(folder).to_lowercase())
    } else {
        path.starts_with(folder)
    }
}

/// Places that must never be deleted through the shell.
pub struct Protected {
    /// The Windows folder. Nothing inside it may be deleted either.
    pub system: Vec<PathBuf>,
    /// Folders that may not be deleted as a whole (their contents may).
    pub whole: Vec<(PathBuf, &'static str)>,
}

impl Protected {
    pub fn from_this_pc() -> Protected {
        let var = |name: &str| {
            std::env::var_os(name)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        let mut whole = Vec::new();
        let named: [(&str, &'static str); 6] = [
            ("ProgramFiles", "the Program Files folder"),
            ("ProgramFiles(x86)", "the Program Files folder"),
            ("ProgramData", "the shared program data folder"),
            ("USERPROFILE", "your user folder"),
            ("PUBLIC", "the shared Public folder"),
            ("APPDATA", "the folder where your apps keep their settings"),
        ];
        for (name, label) in named {
            if let Some(path) = var(name) {
                if let Some(parent) = path.parent() {
                    if name == "USERPROFILE" && parent.parent().is_some() {
                        whole.push((parent.to_path_buf(), "the folder of all user accounts"));
                    }
                }
                whole.push((path, label));
            }
        }
        if !cfg!(windows) {
            if let Some(home) = var("HOME") {
                whole.push((home, "your user folder"));
            }
        }
        Protected {
            system: var("SystemRoot").into_iter().collect(),
            whole,
        }
    }

    /// Returns the reason when a path must not be deleted.
    pub fn reason(&self, path: &Path, current: &Path) -> Option<String> {
        if path.parent().is_none() {
            return Some(
                "That is a whole drive. A drive cannot be deleted; see: help format drive"
                    .to_string(),
            );
        }
        for system in &self.system {
            if inside(path, system) {
                return Some(
                    "That is part of Windows itself. Deleting it could stop the PC from starting."
                        .to_string(),
                );
            }
            if inside(system, path) {
                return Some("That folder contains Windows itself.".to_string());
            }
        }
        for (folder, label) in &self.whole {
            if same_path(path, folder) {
                return Some(format!(
                    "That is {label}. It cannot be deleted as a whole; delete items inside it instead."
                ));
            }
            if inside(folder, path) {
                return Some(format!("That folder contains {label}."));
            }
        }
        if inside(current, path) {
            return Some("That is the folder you are in. Go to another folder first.".to_string());
        }
        None
    }
}

fn delete_target(s: &Session, args: &Args) -> PathBuf {
    s.resolve(args.get("target").unwrap_or_default())
}

/// Checks the item and describes it, before the user is asked.
fn delete_preview(s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let typed = args.get("target").unwrap_or_default();
    if typed.contains(['*', '?']) {
        return Err(
            "Wildcards such as * are not accepted here, so that nothing is deleted by surprise. Name one file or folder."
                .to_string(),
        );
    }
    let path = delete_target(s, args);
    let meta = fs::symlink_metadata(&path)
        .map_err(|_| format!("\"{}\" does not exist. Nothing was deleted.", show(&path)))?;
    if let Some(reason) = Protected::from_this_pc().reason(&path, &s.folder) {
        return Err(format!("{reason} Nothing was deleted."));
    }
    let detail = if meta.is_dir() {
        let totals = measure(&path);
        format!(
            "Folder: {}\nContains: {}",
            show(&path),
            contents_text(&totals)
        )
    } else {
        format!("File: {} ({})", show(&path), ui::human_size(meta.len()))
    };
    Ok(Some(detail))
}

fn delete(s: &mut Session, args: &Args) -> CmdResult {
    let path = delete_target(s, args);
    platform::recycle(&path).map_err(|e| match e {
        PlatformError::Unsupported => {
            "The Recycle Bin exists on Windows only. Nothing was deleted.".to_string()
        }
        PlatformError::Cancelled => {
            "Windows cancelled the action. Nothing was deleted.".to_string()
        }
        other => format!(
            "\"{}\" could not be moved to the Recycle Bin. {other}",
            show(&path)
        ),
    })?;
    s.say_styled(
        Style::Good,
        &format!("Moved {} to the Recycle Bin.", name_of(&path)),
    );
    Ok(())
}

fn delete_forever(s: &mut Session, args: &Args) -> CmdResult {
    let path = delete_target(s, args);
    let meta = fs::symlink_metadata(&path).map_err(|e| io_message("delete", &path, &e))?;
    let result = if meta.is_dir() {
        fs::remove_dir_all(&path)
    } else {
        fs::remove_file(&path)
    };
    result.map_err(|e| io_message("delete", &path, &e))?;
    s.say_styled(
        Style::Good,
        &format!("Deleted {} permanently.", name_of(&path)),
    );
    Ok(())
}

/// Compares a name with a pattern where `*` stands for any letters and `?`
/// for one letter. Upper and lower case are treated the same.
pub fn wildcard_match(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.to_lowercase().chars().collect();
    let n: Vec<char> = name.to_lowercase().chars().collect();
    let (mut pi, mut ni) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while ni < n.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == n[ni]) {
            pi += 1;
            ni += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some((pi, ni));
            pi += 1;
        } else if let Some((sp, sn)) = star {
            pi = sp + 1;
            ni = sn + 1;
            star = Some((sp, sn + 1));
        } else {
            return false;
        }
    }
    p[pi..].iter().all(|c| *c == '*')
}

fn search_root(s: &Session, args: &Args) -> Result<PathBuf, String> {
    let root = match args.get("path") {
        Some(p) => s.resolve(p),
        None => s.folder.clone(),
    };
    must_exist(&root)?;
    Ok(root)
}

fn walk_notes(s: &mut Session, totals: &Totals, shown: usize) {
    if shown >= MAX_RESULTS {
        let note = format!("Stopped after the first {MAX_RESULTS} results. Search a smaller folder to see the rest.");
        s.say_styled(Style::Dim, &note);
    }
    if totals.stopped {
        s.say_styled(Style::Dim, "Stopped because Ctrl+C was pressed.");
    }
    if totals.skipped > 0 {
        let note = format!(
            "{} could not be opened and {} skipped.",
            ui::plural(totals.skipped, "folder", "folders"),
            if totals.skipped == 1 { "was" } else { "were" }
        );
        s.say_styled(Style::Dim, &note);
    }
}

fn find_file(s: &mut Session, args: &Args) -> CmdResult {
    let wanted = args
        .get("name")
        .unwrap_or_default()
        .trim()
        .trim_matches('"')
        .to_string();
    if wanted.is_empty() {
        return Err("Please give a name, or part of a name, to look for.".to_string());
    }
    let root = search_root(s, args)?;
    if !root.is_dir() {
        return Err(format!("\"{}\" is not a folder.", show(&root)));
    }
    let pattern = if wanted.contains(['*', '?']) {
        wanted.clone()
    } else {
        format!("*{wanted}*")
    };
    let mut found: Vec<(PathBuf, u64)> = Vec::new();
    let totals = walk(&root, &mut |path, meta| {
        if wildcard_match(&pattern, &name_of(path)) {
            found.push((path.to_path_buf(), meta.len()));
        }
        found.len() < MAX_RESULTS
    });
    for (path, size) in &found {
        s.say(&format!(
            "{}  {}",
            ui::fit_right(&ui::human_size(*size), 10),
            show(path)
        ));
    }
    if found.is_empty() {
        s.say(&format!(
            "No file with \"{wanted}\" in its name was found in {}.",
            show(&root)
        ));
    } else {
        let note = format!("{} found.", ui::plural(found.len() as u64, "file", "files"));
        s.say_styled(Style::Dim, &note);
    }
    walk_notes(s, &totals, found.len());
    Ok(())
}

/// Text read from a file, or the reason it cannot be shown.
#[derive(Debug, PartialEq, Eq)]
pub enum TextFile {
    Text(String),
    Binary,
    TooLarge(u64),
}

/// True when the start of a file is clearly not text: it has a zero byte,
/// or more than a few control characters that text never contains.
fn looks_binary(bytes: &[u8]) -> bool {
    let sample = &bytes[..bytes.len().min(8192)];
    let odd = sample
        .iter()
        .filter(|b| **b < 0x20 && !matches!(**b, b'\t' | b'\n' | b'\r' | 0x0C | 0x1B))
        .count();
    sample.contains(&0) || odd * 20 > sample.len()
}

/// Turns the bytes of a file into text. UTF-8 and UTF-16 are understood.
pub fn decode_text(bytes: &[u8]) -> Option<String> {
    let utf16 = |big: bool, data: &[u8]| {
        let units: Vec<u16> = data
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| {
                if big {
                    u16::from_be_bytes(*pair)
                } else {
                    u16::from_le_bytes(*pair)
                }
            })
            .collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => Some(utf16(false, rest)),
        [0xFE, 0xFF, rest @ ..] => Some(utf16(true, rest)),
        [0xEF, 0xBB, 0xBF, rest @ ..] => Some(String::from_utf8_lossy(rest).into_owned()),
        _ if looks_binary(bytes) => None,
        _ => Some(String::from_utf8_lossy(bytes).into_owned()),
    }
}

pub fn read_text(path: &Path) -> std::io::Result<TextFile> {
    let size = fs::metadata(path)?.len();
    if size > MAX_TEXT_FILE {
        return Ok(TextFile::TooLarge(size));
    }
    let mut bytes = Vec::new();
    fs::File::open(path)?.read_to_end(&mut bytes)?;
    Ok(match decode_text(&bytes) {
        Some(text) => TextFile::Text(text),
        None => TextFile::Binary,
    })
}

fn shorten(line: &str, width: usize) -> String {
    let line = line.trim();
    if line.chars().count() <= width {
        line.to_string()
    } else {
        format!("{}...", line.chars().take(width).collect::<String>())
    }
}

fn find_text(s: &mut Session, args: &Args) -> CmdResult {
    let wanted = args
        .get("text")
        .unwrap_or_default()
        .trim()
        .trim_matches('"')
        .to_string();
    if wanted.is_empty() {
        return Err("Please give the words to look for.".to_string());
    }
    let root = search_root(s, args)?;
    let needle = wanted.to_lowercase();
    let mut hits: Vec<(PathBuf, usize, String)> = Vec::new();
    let mut files_with_hits = 0u64;
    let mut search = |path: &Path| {
        if let Ok(TextFile::Text(text)) = read_text(path) {
            let before = hits.len();
            for (number, line) in text.lines().enumerate() {
                if line.to_lowercase().contains(&needle) {
                    hits.push((path.to_path_buf(), number + 1, shorten(line, 160)));
                    if hits.len() >= MAX_RESULTS {
                        break;
                    }
                }
            }
            if hits.len() > before {
                files_with_hits += 1;
            }
        }
        hits.len() < MAX_RESULTS
    };
    let totals = if root.is_dir() {
        walk(&root, &mut |path, _| search(path))
    } else {
        search(&root);
        Totals::default()
    };
    let mut last: Option<&Path> = None;
    let mut lines = Vec::new();
    for (path, number, text) in &hits {
        if last != Some(path.as_path()) {
            lines.push((Style::Accent, show(path)));
            last = Some(path);
        }
        lines.push((
            Style::Bold,
            format!("{}  {text}", ui::fit_right(&number.to_string(), 6)),
        ));
    }
    for (style, line) in lines {
        if style == Style::Accent {
            s.say_styled(style, &line);
        } else {
            s.say(&line);
        }
    }
    if hits.is_empty() {
        s.say(&format!("\"{wanted}\" was not found in {}.", show(&root)));
    } else {
        let note = format!(
            "{} in {}.",
            ui::plural(hits.len() as u64, "line", "lines"),
            ui::plural(files_with_hits, "file", "files")
        );
        s.say_styled(Style::Dim, &note);
    }
    walk_notes(s, &totals, hits.len());
    Ok(())
}

fn size_of(s: &mut Session, args: &Args) -> CmdResult {
    let path = s.resolve(args.get("target").unwrap_or_default());
    must_exist(&path)?;
    let totals = measure(&path);
    let text = if path.is_dir() {
        format!("{}: {}", show(&path), contents_text(&totals))
    } else {
        format!(
            "{}: {} ({} bytes)",
            show(&path),
            ui::human_size(totals.bytes),
            totals.bytes
        )
    };
    s.say(&text);
    walk_notes(s, &totals, 0);
    Ok(())
}

fn read_file(s: &mut Session, args: &Args) -> CmdResult {
    let path = s.resolve(args.get("path").unwrap_or_default());
    must_exist(&path)?;
    if path.is_dir() {
        return Err(format!(
            "\"{}\" is a folder. To see what is in it, type: list {}",
            show(&path),
            name_of(&path)
        ));
    }
    match read_text(&path).map_err(|e| io_message("read", &path, &e))? {
        TextFile::Text(text) => {
            s.io.write(&text);
            if !text.ends_with('\n') {
                s.io.write("\n");
            }
            Ok(())
        }
        TextFile::Binary => Err(format!(
            "\"{}\" is not a text file, so it is not printed here. To open it with its own program, type: open {}",
            show(&path),
            name_of(&path)
        )),
        TextFile::TooLarge(size) => Err(format!(
            "\"{}\" is {} - too large to print here. To open it with its own program, type: open {}",
            show(&path),
            ui::human_size(size),
            name_of(&path)
        )),
    }
}

fn zip_error(e: zip::result::ZipError) -> std::io::Error {
    std::io::Error::other(e.to_string())
}

/// Packs a file or folder into a new archive. Returns files and bytes packed.
pub fn zip_create(source: &Path, archive: &Path) -> std::io::Result<Totals> {
    use zip::write::SimpleFileOptions;
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .large_file(true);
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(archive)?;
    let mut writer = zip::ZipWriter::new(file);
    let mut totals = Totals::default();
    let top = name_of(source);
    let add_file = |writer: &mut zip::ZipWriter<fs::File>,
                    path: &Path,
                    name: String,
                    totals: &mut Totals|
     -> std::io::Result<()> {
        writer.start_file(name, options).map_err(zip_error)?;
        let mut input = fs::File::open(path)?;
        totals.bytes += std::io::copy(&mut input, writer)?;
        totals.files += 1;
        Ok(())
    };
    if source.is_dir() {
        let mut pending = vec![(source.to_path_buf(), top)];
        while let Some((folder, prefix)) = pending.pop() {
            writer
                .add_directory(format!("{prefix}/"), options)
                .map_err(zip_error)?;
            totals.folders += 1;
            let mut entries: Vec<PathBuf> =
                fs::read_dir(&folder)?.flatten().map(|e| e.path()).collect();
            entries.sort();
            for path in entries {
                // The archive being written may be inside the folder.
                if path == archive {
                    continue;
                }
                let meta = fs::symlink_metadata(&path)?;
                let name = format!("{prefix}/{}", name_of(&path));
                if meta.is_dir() {
                    pending.push((path, name));
                } else if meta.is_file() {
                    add_file(&mut writer, &path, name, &mut totals)?;
                } else {
                    totals.skipped += 1;
                }
            }
        }
    } else {
        add_file(&mut writer, source, top, &mut totals)?;
    }
    writer.finish().map_err(zip_error)?.flush()?;
    Ok(totals)
}

/// Unpacks an archive into a folder. Nothing is overwritten, and entries
/// that try to leave the folder are refused.
pub fn zip_extract(archive: &Path, destination: &Path) -> std::io::Result<Totals> {
    let mut zip = zip::ZipArchive::new(fs::File::open(archive)?).map_err(zip_error)?;
    let mut totals = Totals::default();
    // Check every entry before writing anything.
    let mut places = Vec::new();
    for index in 0..zip.len() {
        let entry = zip.by_index(index).map_err(zip_error)?;
        let Some(inner) = entry.enclosed_name() else {
            return Err(std::io::Error::other(format!(
                "entry {} of the archive has an unsafe path",
                index + 1
            )));
        };
        let place = destination.join(inner);
        if !entry.is_dir() && fs::symlink_metadata(&place).is_ok() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                format!("{} already exists", place.display()),
            ));
        }
        places.push(place);
    }
    fs::create_dir_all(destination)?;
    for (index, place) in places.iter().enumerate() {
        let mut entry = zip.by_index(index).map_err(zip_error)?;
        if entry.is_dir() {
            fs::create_dir_all(place)?;
            totals.folders += 1;
            continue;
        }
        if let Some(parent) = place.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut output = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(place)?;
        totals.bytes += std::io::copy(&mut entry, &mut output)?;
        totals.files += 1;
    }
    Ok(totals)
}

fn zip_item(s: &mut Session, args: &Args) -> CmdResult {
    let source = s.resolve(args.get("source").unwrap_or_default());
    must_exist(&source)?;
    let archive = match args.get("archive") {
        Some(name) => {
            let mut path = s.resolve(name);
            let has_zip = path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
            if !has_zip {
                let mut text = path.into_os_string();
                text.push(".zip");
                path = PathBuf::from(text);
            }
            path
        }
        None => {
            let stem = source
                .file_stem()
                .ok_or("That item cannot be zipped; name a file or folder.")?;
            let mut name = stem.to_os_string();
            name.push(".zip");
            s.folder.join(name)
        }
    };
    if fs::symlink_metadata(&archive).is_ok() {
        return Err(format!(
            "\"{}\" already exists. Nothing was overwritten; choose another name with: zip {} to <name>",
            show(&archive),
            name_of(&source)
        ));
    }
    match zip_create(&source, &archive) {
        Ok(totals) => {
            let packed = fs::metadata(&archive).map(|m| m.len()).unwrap_or(0);
            s.say_styled(
                Style::Good,
                &format!(
                    "Created {} ({} from {}, {} before packing).",
                    show(&archive),
                    ui::human_size(packed),
                    ui::plural(totals.files, "file", "files"),
                    ui::human_size(totals.bytes)
                ),
            );
            Ok(())
        }
        Err(e) => {
            // Do not leave a half-written archive behind.
            if e.kind() != std::io::ErrorKind::AlreadyExists {
                let _ = fs::remove_file(&archive);
            }
            Err(io_message("create", &archive, &e))
        }
    }
}

fn unzip(s: &mut Session, args: &Args) -> CmdResult {
    let archive = s.resolve(args.get("archive").unwrap_or_default());
    must_exist(&archive)?;
    if archive.is_dir() {
        return Err(format!(
            "\"{}\" is a folder, not a zip file.",
            show(&archive)
        ));
    }
    let destination = match args.get("destination") {
        Some(d) => s.resolve(d),
        None => {
            let stem = archive.file_stem().ok_or("That archive cannot be used.")?;
            let place = s.folder.join(stem);
            if fs::symlink_metadata(&place).is_ok() {
                return Err(format!(
                    "\"{}\" already exists. Choose where to unpack with: unzip {} to <folder>",
                    show(&place),
                    name_of(&archive)
                ));
            }
            place
        }
    };
    if destination.is_file() {
        return Err(format!(
            "\"{}\" is a file, not a folder.",
            show(&destination)
        ));
    }
    let totals = zip_extract(&archive, &destination).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => {
            format!("Nothing was unpacked: {e}. Nothing was overwritten.")
        }
        _ => format!("\"{}\" could not be unpacked: {e}.", show(&archive)),
    })?;
    s.say_styled(
        Style::Good,
        &format!(
            "Unpacked {} ({}) into {}.",
            ui::plural(totals.files, "file", "files"),
            ui::human_size(totals.bytes),
            show(&destination)
        ),
    );
    Ok(())
}

fn recycle_preview(_s: &mut Session, _args: &Args) -> Result<Option<String>, String> {
    match platform::recycle_bin_info() {
        Ok(info) if info.items == 0 => Err("The Recycle Bin is already empty.".to_string()),
        Ok(info) => Ok(Some(format!(
            "The Recycle Bin holds {} ({}).",
            ui::plural(info.items, "item", "items"),
            ui::human_size(info.bytes)
        ))),
        Err(PlatformError::Unsupported) => {
            Err("The Recycle Bin exists on Windows only.".to_string())
        }
        // The size is only information. Not knowing it must not block the command.
        Err(_) => Ok(None),
    }
}

fn empty_recycle_bin(s: &mut Session, _args: &Args) -> CmdResult {
    platform::empty_recycle_bin()
        .map_err(|e| format!("The Recycle Bin could not be emptied. {e}"))?;
    s.say_styled(Style::Good, "The Recycle Bin is empty.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wildcards_match_like_windows() {
        assert!(wildcard_match("*.txt", "Notes.TXT"));
        assert!(wildcard_match("*report*", "2026-Report-final.docx"));
        assert!(wildcard_match("a?c", "abc"));
        assert!(wildcard_match("*", ""));
        assert!(wildcard_match("**a**", "banana"));
        assert!(!wildcard_match("*.txt", "notes.txt.bak"));
        assert!(!wildcard_match("a?c", "ac"));
        assert!(!wildcard_match("abc", "abcd"));
        assert!(!wildcard_match("", "x"));
    }

    #[test]
    fn text_is_decoded_and_binary_is_refused() {
        assert_eq!(decode_text(b"plain").as_deref(), Some("plain"));
        assert_eq!(decode_text(b"\xEF\xBB\xBFbom").as_deref(), Some("bom"));
        assert_eq!(
            decode_text(&[0xFF, 0xFE, b'h', 0, b'i', 0]).as_deref(),
            Some("hi")
        );
        assert_eq!(
            decode_text(&[0xFE, 0xFF, 0, b'h', 0, b'i']).as_deref(),
            Some("hi")
        );
        assert_eq!(decode_text(b"MZ\x00\x01"), None);
        assert_eq!(decode_text(&[1u8; 400]), None);
        assert!(decode_text(b"col1\tcol2\r\nline\x1b[0m\n").is_some());
        assert_eq!(decode_text(b"").as_deref(), Some(""));
    }

    #[test]
    fn protected_places_are_refused_with_a_reason() {
        let root = if cfg!(windows) { "C:\\" } else { "/" };
        let p = |tail: &str| PathBuf::from(format!("{root}{tail}"));
        let guard = Protected {
            system: vec![p("Windows")],
            whole: vec![
                (p("Users"), "the folder of all user accounts"),
                (p("Users/Ali"), "your user folder"),
                (p("Program Files"), "the Program Files folder"),
            ],
        };
        let here = p("Users/Ali/Work");
        let refused = |tail: &str| guard.reason(&p(tail), &here);
        assert!(refused("").unwrap().contains("whole drive"));
        assert!(refused("Windows").unwrap().contains("Windows itself"));
        assert!(refused("Windows/System32/drivers")
            .unwrap()
            .contains("Windows itself"));
        assert!(refused("Users").unwrap().contains("all user accounts"));
        assert!(refused("Users/Ali").unwrap().contains("your user folder"));
        assert!(refused("Program Files").unwrap().contains("Program Files"));
        assert!(refused("Users/Ali/Work")
            .unwrap()
            .contains("folder you are in"));
        assert_eq!(refused("Users/Ali/Work/old"), None);
        assert_eq!(refused("Users/Ali/Desktop/notes.txt"), None);
        assert_eq!(refused("Program Files/SomeApp"), None);
        assert_eq!(refused("Data"), None);
    }

    #[test]
    fn shorten_keeps_lines_readable() {
        assert_eq!(shorten("  short  ", 10), "short");
        assert_eq!(shorten("abcdefghij", 4), "abcd...");
    }

    #[test]
    fn web_addresses_are_recognised() {
        assert!(is_web_address("https://example.com"));
        assert!(is_web_address("WWW.example.com"));
        assert!(!is_web_address("notes.txt"));
        assert!(!is_web_address("C:\\web"));
    }
}
