//! Disk: drives, free space, what takes space, and drive maintenance.

use super::files::{self, Totals};
use super::Handler;
use crate::admin;
use crate::platform::{self, DriveInfo, DriveKind, PlatformError};
use crate::shell::{CmdResult, Session};
use crate::ui::{self, Style};
use crate::understand::Args;
use std::fs;
use std::path::{Path, PathBuf};

pub const HANDLERS: &[Handler] = &[
    Handler {
        id: "disk.drives",
        run: drives,
        preview: None,
    },
    Handler {
        id: "disk.disk-space",
        run: disk_space,
        preview: None,
    },
    Handler {
        id: "disk.folder-sizes",
        run: folder_sizes,
        preview: None,
    },
    Handler {
        id: "disk.big-files",
        run: big_files,
        preview: None,
    },
    Handler {
        id: "disk.eject-usb",
        run: eject_usb,
        preview: None,
    },
    Handler {
        id: "disk.clean-temp",
        run: clean_temp,
        preview: Some(clean_temp_preview),
    },
    Handler {
        id: "disk.check-disk",
        run: check_disk,
        preview: Some(check_disk_preview),
    },
    Handler {
        id: "disk.format-drive",
        run: format_drive,
        preview: Some(format_drive_preview),
    },
];

fn text(error: PlatformError) -> String {
    error.to_string()
}

/// Reads a drive letter typed as `e`, `E:` or `E:\`.
pub fn parse_drive(typed: &str) -> Result<char, String> {
    let cleaned = typed.trim().trim_matches('"').trim_end_matches(['\\', '/']);
    let cleaned = cleaned.strip_suffix(':').unwrap_or(cleaned);
    let mut letters = cleaned.chars();
    match (letters.next(), letters.next()) {
        (Some(letter), None) if letter.is_ascii_alphabetic() => Ok(letter.to_ascii_uppercase()),
        _ => Err(format!(
            "\"{}\" is not a drive letter. Give one letter, for example: E",
            typed.trim()
        )),
    }
}

fn find_drive(all: &[DriveInfo], letter: char) -> Result<&DriveInfo, String> {
    all.iter().find(|d| d.letter == letter).ok_or_else(|| {
        format!("There is no drive {letter}: on this PC. Type `drives` to see them.")
    })
}

/// The letter of the drive Windows is installed on.
fn system_drive() -> char {
    std::env::var("SystemDrive")
        .ok()
        .and_then(|v| v.chars().next())
        .map(|c| c.to_ascii_uppercase())
        .unwrap_or('C')
}

fn percent_free(drive: &DriveInfo) -> String {
    if drive.total == 0 {
        String::new()
    } else {
        format!(
            "{:.0}% free",
            drive.free as f64 / drive.total as f64 * 100.0
        )
    }
}

fn drive_row(drive: &DriveInfo) -> String {
    if !drive.ready {
        return format!(
            "{}:  {}  (no disk inserted)",
            drive.letter,
            ui::fit(drive.kind.label(), 10)
        );
    }
    format!(
        "{}:  {}  {}  {}  {} free of {}  {}",
        drive.letter,
        ui::fit(drive.kind.label(), 10),
        ui::fit(
            if drive.label.is_empty() {
                "(no name)"
            } else {
                &drive.label
            },
            16
        ),
        ui::fit(&drive.file_system, 6),
        ui::fit_right(&ui::human_size(drive.free), 8),
        ui::fit_right(&ui::human_size(drive.total), 8),
        percent_free(drive)
    )
}

fn drives(s: &mut Session, _args: &Args) -> CmdResult {
    let all = platform::drives().map_err(text)?;
    s.blank();
    for drive in &all {
        let line = drive_row(drive);
        s.say(line.trim_end());
    }
    s.blank();
    Ok(())
}

fn disk_space(s: &mut Session, args: &Args) -> CmdResult {
    let all = platform::drives().map_err(text)?;
    let Some(typed) = args.get("drive") else {
        s.blank();
        for drive in all.iter().filter(|d| d.ready) {
            let used = drive.total.saturating_sub(drive.free);
            let line = format!(
                "{}:  {} used, {} free of {}  ({})",
                drive.letter,
                ui::human_size(used),
                ui::human_size(drive.free),
                ui::human_size(drive.total),
                percent_free(drive)
            );
            s.say(&line);
        }
        s.blank();
        return Ok(());
    };
    let drive = find_drive(&all, parse_drive(typed)?)?;
    if !drive.ready {
        return Err(format!("Drive {}: has no disk in it.", drive.letter));
    }
    let used = drive.total.saturating_sub(drive.free);
    let line = format!(
        "Drive {}: {} used, {} free of {} ({}).",
        drive.letter,
        ui::human_size(used),
        ui::human_size(drive.free),
        ui::human_size(drive.total),
        percent_free(drive)
    );
    s.say(&line);
    Ok(())
}

fn folder_argument(s: &Session, args: &Args) -> Result<PathBuf, String> {
    let folder = match args.get("path") {
        Some(p) => s.resolve(p),
        None => s.folder.clone(),
    };
    if !folder.is_dir() {
        return Err(format!("\"{}\" is not a folder.", folder.display()));
    }
    Ok(folder)
}

fn folder_sizes(s: &mut Session, args: &Args) -> CmdResult {
    let folder = folder_argument(s, args)?;
    let entries =
        fs::read_dir(&folder).map_err(|e| format!("The folder could not be opened: {e}."))?;
    let mut rows: Vec<(u64, String)> = Vec::new();
    let mut loose = 0u64;
    let mut skipped = 0;
    let mut stopped = false;
    for entry in entries.flatten() {
        let Ok(meta) = fs::symlink_metadata(entry.path()) else {
            continue;
        };
        if meta.is_dir() {
            let totals = files::measure(&entry.path());
            skipped += totals.skipped;
            rows.push((
                totals.bytes,
                entry.file_name().to_string_lossy().into_owned(),
            ));
            if totals.stopped {
                stopped = true;
                break;
            }
        } else {
            loose += meta.len();
        }
    }
    rows.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    s.blank();
    s.say_styled(Style::Dim, &folder.display().to_string());
    for (bytes, name) in &rows {
        let line = format!("{}  {name}", ui::fit_right(&ui::human_size(*bytes), 10));
        s.say(&line);
    }
    let line = format!(
        "{}  (files directly in this folder)",
        ui::fit_right(&ui::human_size(loose), 10)
    );
    s.say(&line);
    let total: u64 = rows.iter().map(|r| r.0).sum::<u64>() + loose;
    s.say_styled(Style::Dim, &format!("Total: {}", ui::human_size(total)));
    if stopped {
        s.say_styled(
            Style::Dim,
            "Stopped because Ctrl+C was pressed. The list is not complete.",
        );
    }
    if skipped > 0 {
        let note = format!(
            "{} could not be opened and {} not counted.",
            ui::plural(skipped, "folder", "folders"),
            if skipped == 1 { "was" } else { "were" }
        );
        s.say_styled(Style::Dim, &note);
    }
    s.blank();
    Ok(())
}

/// How many files `big files` shows.
pub const BIG_FILES_SHOWN: usize = 20;

/// The largest files below a folder, largest first.
pub fn largest_files(folder: &Path, count: usize) -> (Vec<(u64, PathBuf)>, Totals) {
    let mut top: Vec<(u64, PathBuf)> = Vec::new();
    let totals = files::walk(folder, &mut |path, meta| {
        let size = meta.len();
        if top.len() < count || top.last().is_some_and(|smallest| size > smallest.0) {
            top.push((size, path.to_path_buf()));
            top.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            top.truncate(count);
        }
        true
    });
    (top, totals)
}

fn big_files(s: &mut Session, args: &Args) -> CmdResult {
    let folder = folder_argument(s, args)?;
    let (top, totals) = largest_files(&folder, BIG_FILES_SHOWN);
    if top.is_empty() {
        s.say(&format!("There are no files in {}.", folder.display()));
        return Ok(());
    }
    s.blank();
    for (size, path) in &top {
        let line = format!(
            "{}  {}",
            ui::fit_right(&ui::human_size(*size), 10),
            path.display()
        );
        s.say(&line);
    }
    let note = format!(
        "The {} largest of {} looked at.",
        top.len(),
        ui::plural(totals.files, "file", "files")
    );
    s.say_styled(Style::Dim, &note);
    if totals.stopped {
        s.say_styled(
            Style::Dim,
            "Stopped because Ctrl+C was pressed. The list is not complete.",
        );
    }
    s.blank();
    Ok(())
}

fn eject_usb(s: &mut Session, args: &Args) -> CmdResult {
    let letter = parse_drive(args.get("drive").unwrap_or_default())?;
    let all = platform::drives().map_err(text)?;
    let drive = find_drive(&all, letter)?;
    if drive.kind != DriveKind::Removable && drive.kind != DriveKind::Optical {
        return Err(format!(
            "Drive {letter}: is not a removable drive ({}), so it is not ejected.",
            drive.kind.label().to_lowercase()
        ));
    }
    if s.folder
        .to_string_lossy()
        .to_uppercase()
        .starts_with(&format!("{letter}:"))
    {
        return Err(format!(
            "You are inside drive {letter}: now. Go to another drive first, for example: go home"
        ));
    }
    platform::eject(letter).map_err(|e| match e {
        PlatformError::AccessDenied => format!(
            "Drive {letter}: is still in use. Close the files and programs that use it, then try again."
        ),
        other => format!("Drive {letter}: could not be ejected. {other}"),
    })?;
    s.say_styled(
        Style::Good,
        &format!("Drive {letter}: can now be removed safely."),
    );
    Ok(())
}

/// The temporary folder of the current user.
fn temp_folder(s: &Session) -> PathBuf {
    s.temp_override.clone().unwrap_or_else(std::env::temp_dir)
}

/// A temporary folder is only cleaned when it really looks like one: its
/// own name, or the name of the folder it is in, must say "temp" or "tmp"
/// (Windows sometimes uses a numbered folder inside Temp).
pub fn looks_like_temp(folder: &Path) -> bool {
    let has_parent = folder.parent().is_some_and(|p| p.parent().is_some());
    let named_temp = folder.components().rev().take(2).any(|part| {
        let name = part.as_os_str().to_string_lossy().to_lowercase();
        name == "temp" || name.starts_with("tmp") || name.ends_with("temp")
    });
    has_parent && named_temp
}

fn checked_temp_folder(s: &Session) -> Result<PathBuf, String> {
    let folder = temp_folder(s);
    if !folder.is_dir() {
        return Err("The temporary folder could not be found. Nothing was changed.".to_string());
    }
    if !looks_like_temp(&folder) {
        return Err(format!(
            "The temporary folder of this PC is set to \"{}\", which does not look like a temporary folder. Nothing was changed.",
            folder.display()
        ));
    }
    Ok(folder)
}

fn clean_temp_preview(s: &mut Session, _args: &Args) -> Result<Option<String>, String> {
    let folder = checked_temp_folder(s)?;
    let totals = files::measure(&folder);
    if totals.files == 0 && totals.folders == 0 {
        return Err("The temporary folder is already empty.".to_string());
    }
    Ok(Some(format!(
        "Folder: {}\nContains: {} in {}.",
        folder.display(),
        ui::human_size(totals.bytes),
        ui::plural(totals.files, "file", "files")
    )))
}

/// Result of cleaning a folder.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Cleaned {
    pub removed: u64,
    pub bytes: u64,
    /// Files that were in use and stayed.
    pub kept: u64,
}

/// Deletes what is inside a folder, never the folder itself. Files in use
/// are left alone. Links are removed, never followed.
pub fn clean_folder(folder: &Path) -> Cleaned {
    let mut result = Cleaned::default();
    let Ok(entries) = fs::read_dir(folder) else {
        return result;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            let inner = clean_folder(&path);
            result.removed += inner.removed;
            result.bytes += inner.bytes;
            result.kept += inner.kept;
            // Only succeeds when the folder is empty now.
            let _ = fs::remove_dir(&path);
        } else {
            match fs::remove_file(&path) {
                Ok(()) => {
                    result.removed += 1;
                    result.bytes += meta.len();
                }
                Err(_) => result.kept += 1,
            }
        }
    }
    result
}

fn clean_temp(s: &mut Session, _args: &Args) -> CmdResult {
    let folder = checked_temp_folder(s)?;
    let cleaned = clean_folder(&folder);
    s.say_styled(
        Style::Good,
        &format!(
            "Removed {} and freed {}.",
            ui::plural(cleaned.removed, "temporary file", "temporary files"),
            ui::human_size(cleaned.bytes)
        ),
    );
    if cleaned.kept > 0 {
        let note = format!(
            "{} in use and {} left in place.",
            ui::plural(cleaned.kept, "file is", "files are"),
            if cleaned.kept == 1 { "was" } else { "were" }
        );
        s.say_styled(Style::Dim, &note);
    }
    Ok(())
}

fn ready_drive(args: &Args) -> Result<DriveInfo, String> {
    let letter = parse_drive(args.get("drive").unwrap_or_default())?;
    let all = platform::drives().map_err(text)?;
    let drive = find_drive(&all, letter)?.clone();
    if !drive.ready {
        return Err(format!("Drive {letter}: has no disk in it."));
    }
    Ok(drive)
}

fn check_disk_preview(_s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let drive = ready_drive(args)?;
    if drive.kind == DriveKind::Network || drive.kind == DriveKind::Optical {
        return Err(format!(
            "Drive {}: is a {} drive. Windows can only check local disks.",
            drive.letter,
            drive.kind.label()
        ));
    }
    Ok(Some(format!(
        "Drive {}: {} ({}, {}).",
        drive.letter,
        if drive.label.is_empty() {
            "(no name)"
        } else {
            &drive.label
        },
        drive.file_system,
        ui::human_size(drive.total)
    )))
}

/// The Windows command behind `check disk`. It only reads; nothing is repaired.
pub fn check_disk_command(letter: char) -> String {
    format!("chkdsk {letter}:")
}

fn check_disk(s: &mut Session, args: &Args) -> CmdResult {
    let drive = ready_drive(args)?;
    admin::run_in_admin_window(&check_disk_command(drive.letter), &s.folder).map_err(text)?;
    s.say_styled(
        Style::Good,
        &format!(
            "The check of drive {}: is running in a separate administrator window. Its result is shown there.",
            drive.letter
        ),
    );
    Ok(())
}

/// Reads the file system typed after `as`.
pub fn parse_file_system(typed: Option<&str>, kind: DriveKind) -> Result<&'static str, String> {
    match typed.map(|t| t.trim().to_lowercase()) {
        None => Ok(if kind == DriveKind::Removable {
            "exFAT"
        } else {
            "NTFS"
        }),
        Some(t) => match t.as_str() {
            "ntfs" => Ok("NTFS"),
            "exfat" => Ok("exFAT"),
            "fat32" => Ok("FAT32"),
            _ => Err(format!(
                "\"{t}\" is not a file system offered here. Choose ntfs, exfat or fat32."
            )),
        },
    }
}

/// Decides whether a drive may be formatted. Returns the file system.
pub fn format_plan(
    drive: &DriveInfo,
    file_system: Option<&str>,
    system_drive: char,
    current_folder: &str,
) -> Result<&'static str, String> {
    let letter = drive.letter;
    if letter == system_drive {
        return Err(format!(
            "Drive {letter}: holds Windows itself. It cannot be formatted from inside Windows, and it is never formatted here."
        ));
    }
    match drive.kind {
        DriveKind::Fixed | DriveKind::Removable => {}
        other => {
            return Err(format!(
                "Drive {letter}: is a {} drive. Only local disks and removable drives can be formatted.",
                other.label()
            ))
        }
    }
    if current_folder
        .to_uppercase()
        .starts_with(&format!("{letter}:"))
    {
        return Err(format!(
            "You are inside drive {letter}: now. Go to another drive first, for example: go home"
        ));
    }
    let chosen = parse_file_system(file_system, drive.kind)?;
    if chosen == "FAT32" && drive.total > 32 * 1024 * 1024 * 1024 {
        return Err(format!(
            "Drive {letter}: is larger than 32 GB. Windows cannot format it as FAT32; choose exfat or ntfs."
        ));
    }
    Ok(chosen)
}

fn format_details(s: &Session, args: &Args) -> Result<(DriveInfo, &'static str), String> {
    let letter = parse_drive(args.get("drive").unwrap_or_default())?;
    let all = platform::drives().map_err(text)?;
    let drive = find_drive(&all, letter)?.clone();
    let file_system = format_plan(
        &drive,
        args.get("filesystem"),
        system_drive(),
        &s.folder.to_string_lossy(),
    )?;
    Ok((drive, file_system))
}

fn format_drive_preview(s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let (drive, file_system) = format_details(s, args)?;
    let contents = if drive.ready {
        format!(
            "{} of {} in use",
            ui::human_size(drive.total.saturating_sub(drive.free)),
            ui::human_size(drive.total)
        )
    } else {
        "size unknown".to_string()
    };
    Ok(Some(format!(
        "Drive {}: {} ({}, {contents}).\nNew file system: {file_system} (quick format).",
        drive.letter,
        if drive.label.is_empty() {
            "(no name)"
        } else {
            &drive.label
        },
        drive.kind.label()
    )))
}

/// The Windows command behind `format drive`.
pub fn format_command(letter: char, file_system: &str) -> String {
    format!("format {letter}: /FS:{file_system} /Q")
}

fn format_drive(s: &mut Session, args: &Args) -> CmdResult {
    let (drive, file_system) = format_details(s, args)?;
    admin::run_in_admin_window(&format_command(drive.letter, file_system), &s.folder)
        .map_err(text)?;
    s.say_styled(
        Style::Good,
        &format!(
            "The format of drive {}: continues in a separate administrator window. Windows asks its own final question there.",
            drive.letter
        ),
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive(letter: char, kind: DriveKind, gb: u64) -> DriveInfo {
        DriveInfo {
            letter,
            kind,
            label: "DATA".to_string(),
            file_system: "NTFS".to_string(),
            total: gb * 1024 * 1024 * 1024,
            free: gb * 1024 * 1024 * 512,
            ready: true,
        }
    }

    #[test]
    fn drive_letters_are_read_in_every_usual_form() {
        for typed in ["e", "E", "e:", "E:\\", " e:/ ", "\"E:\""] {
            assert_eq!(parse_drive(typed), Ok('E'), "{typed}");
        }
        for typed in ["", "ee", "1", "E:\\Folder", "drive"] {
            assert!(parse_drive(typed).is_err(), "{typed}");
        }
    }

    #[test]
    fn the_windows_drive_is_never_formatted() {
        let c = drive('C', DriveKind::Fixed, 500);
        let reason = format_plan(&c, None, 'C', "D:\\").unwrap_err();
        assert!(reason.contains("holds Windows itself"));
    }

    #[test]
    fn format_checks_kind_location_and_file_system() {
        let usb = drive('E', DriveKind::Removable, 16);
        assert_eq!(format_plan(&usb, None, 'C', "C:\\Users"), Ok("exFAT"));
        assert_eq!(format_plan(&usb, Some("FAT32"), 'C', "C:\\"), Ok("FAT32"));
        assert_eq!(format_plan(&usb, Some("ntfs"), 'C', "C:\\"), Ok("NTFS"));
        assert!(format_plan(&usb, Some("ext4"), 'C', "C:\\")
            .unwrap_err()
            .contains("ntfs, exfat or fat32"));
        assert!(format_plan(&usb, None, 'C', "e:\\photos")
            .unwrap_err()
            .contains("inside drive E:"));
        let big = drive('F', DriveKind::Removable, 64);
        assert!(format_plan(&big, Some("fat32"), 'C', "C:\\")
            .unwrap_err()
            .contains("larger than 32 GB"));
        let data = drive('D', DriveKind::Fixed, 500);
        assert_eq!(format_plan(&data, None, 'C', "C:\\"), Ok("NTFS"));
        for kind in [
            DriveKind::Network,
            DriveKind::Optical,
            DriveKind::RamDisk,
            DriveKind::Unknown,
        ] {
            assert!(format_plan(&drive('Z', kind, 1), None, 'C', "C:\\").is_err());
        }
    }

    #[test]
    fn windows_commands_are_built_exactly() {
        assert_eq!(check_disk_command('D'), "chkdsk D:");
        assert_eq!(format_command('E', "exFAT"), "format E: /FS:exFAT /Q");
    }

    #[test]
    fn only_real_temp_folders_are_cleaned() {
        let (good, bad): (&[&str], &[&str]) = if cfg!(windows) {
            (
                &["C:\\Users\\Ali\\AppData\\Local\\Temp", "D:\\Temp\\2"],
                &[
                    "C:\\",
                    "C:\\Users\\Ali",
                    "C:\\Users\\Ali\\Documents",
                    "C:\\Temp",
                    "C:\\Temp\\a\\Work",
                ],
            )
        } else {
            (
                &[
                    "/tmp/x",
                    "/var/tmp/work",
                    "/home/a/tmp123/y",
                    "/home/a/AppData/Local/Temp",
                    "/home/a/Temp/2",
                ],
                &[
                    "/",
                    "/home/ali",
                    "/home/ali/Documents",
                    "/tmp",
                    "/tmp/a/Documents/Work",
                ],
            )
        };
        for path in good {
            assert!(looks_like_temp(Path::new(path)), "{path}");
        }
        for path in bad {
            assert!(!looks_like_temp(Path::new(path)), "{path}");
        }
    }

    #[test]
    fn drive_rows_read_clearly() {
        let row = drive_row(&drive('D', DriveKind::Fixed, 100));
        assert!(row.starts_with("D:  Local disk"));
        assert!(row.contains("50.0 GB free of   100 GB"));
        assert!(row.ends_with("50% free"));
        let mut empty = drive('E', DriveKind::Optical, 0);
        empty.ready = false;
        assert!(drive_row(&empty).contains("no disk inserted"));
    }
}
