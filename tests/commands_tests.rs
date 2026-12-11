//! The commands themselves, run through a real session in temporary
//! folders. Windows-only actions are checked for a clear answer here and
//! are exercised on Windows.

use arkshell::brand;
use arkshell::commands::{disk, files};
use arkshell::registry::{Registry, Risk};
use arkshell::shell::Session;
use arkshell::ui::ScriptIo;
use std::fs;
use std::path::{Path, PathBuf};

/// A fresh, empty folder for one test.
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cmd-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::canonicalize(&dir).unwrap()
}

/// Runs typed lines in `folder` and returns everything that was shown.
fn run_in(folder: &Path, data: Option<&Path>, lines: &[&str]) -> String {
    let mut io = ScriptIo::new(lines);
    {
        let mut session =
            Session::new(&mut io, data.map(Path::to_path_buf), folder.to_path_buf()).unwrap();
        session.config.banner = false;
        session.run();
    }
    io.output
}

fn run(folder: &Path, lines: &[&str]) -> String {
    run_in(folder, None, lines)
}

// ---------- shell basics ----------

#[test]
fn the_banner_and_prompt_carry_the_name_and_folder() {
    let dir = temp_dir("banner");
    let mut io = ScriptIo::new(&["exit"]);
    {
        let mut session = Session::new(&mut io, None, dir.clone()).unwrap();
        session.run();
        assert!(session.exit_requested);
    }
    assert!(io.output.contains(brand::NAME));
    assert!(io.output.contains(brand::TAGLINE));
    assert!(io
        .output
        .contains(&format!("{} {}> exit", brand::NAME, dir.display())));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn exit_stops_the_session_at_once() {
    let dir = temp_dir("exit");
    let output = run(&dir, &["exit", "make folder never"]);
    assert!(!dir.join("never").exists());
    assert!(!output.contains("never"));
    let output = run(&dir, &["quit", "make folder never"]);
    assert!(!dir.join("never").exists(), "{output}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn help_lists_commands_and_explains_one() {
    let dir = temp_dir("help");
    let output = run(
        &dir,
        &[
            "help",
            "help all",
            "help copy",
            "help disk",
            "explain delete",
            "help nonsense",
        ],
    );
    assert!(output.contains("help files"));
    assert!(output.contains("Files and folders"));
    assert!(output.contains("How to type it:  copy <source> to <destination>"));
    assert!(output.contains("format drive <drive letter>"));
    assert!(output.contains("In Windows:"));
    assert!(output.contains("no help topic named \"nonsense\""));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn about_shows_name_version_and_author() {
    let dir = temp_dir("about");
    let output = run(&dir, &["about"]);
    assert!(output.contains(&format!("{} {}", brand::NAME, arkshell::VERSION)));
    assert!(output.contains(&format!("Author: {}", brand::AUTHOR)));
    let reg = Registry::embedded().unwrap();
    assert!(output.contains(&format!(
        "Commands in this version: {}, in {} groups.",
        reg.commands.len(),
        reg.groups.len()
    )));
    assert!(output.contains("There is no tracking of any kind."));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn history_is_numbered_and_kept_between_sessions() {
    let dir = temp_dir("history");
    let data = dir.join("data");
    run_in(&dir, Some(&data), &["where am i", "about"]);
    let output = run_in(&dir, Some(&data), &["history"]);
    assert!(output.contains("    1  where am i"), "{output}");
    assert!(output.contains("    2  about"), "{output}");
    assert!(output.contains("    3  history"), "{output}");
    let output = run_in(&dir, Some(&data), &["history 1"]);
    assert!(!output.contains("where am i"), "{output}");
    let output = run_in(&dir, Some(&data), &["history zero"]);
    assert!(
        output.contains("Please give a number from 1 to"),
        "{output}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn settings_are_shown_changed_saved_and_reset() {
    let dir = temp_dir("settings");
    let data = dir.join("data");
    let output = run_in(
        &dir,
        Some(&data),
        &["settings", "set banner to off", "theme forest"],
    );
    assert!(output.contains("history_limit"), "{output}");
    assert!(output.contains("banner is now off."), "{output}");
    assert!(output.contains("The theme is now forest."), "{output}");
    let saved = fs::read_to_string(data.join("settings.toml")).unwrap();
    assert!(
        saved.contains("banner = false") && saved.contains("theme = \"forest\""),
        "{saved}"
    );
    // A new session starts with the saved values.
    let output = run_in(&dir, Some(&data), &["settings"]);
    assert!(output.contains("forest"), "{output}");
    let output = run_in(
        &dir,
        Some(&data),
        &[
            "set theme to neon",
            "set history_limit to 3",
            "set volume to 9",
            "theme",
        ],
    );
    assert!(output.contains("no theme named \"neon\""), "{output}");
    assert!(
        output.contains("must be a number from 10 to 10000"),
        "{output}"
    );
    assert!(output.contains("no setting named \"volume\""), "{output}");
    assert!(output.contains("(in use)"), "{output}");
    let output = run_in(&dir, Some(&data), &["reset settings", "settings"]);
    assert!(output.contains("back to their defaults"), "{output}");
    assert!(output.contains("midnight"), "{output}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn unknown_input_gets_a_polite_and_useful_answer() {
    let dir = temp_dir("unknown");
    let output = run(&dir, &["flibber the folder"]);
    assert!(
        output.contains("\"flibber\" is not a command of"),
        "{output}"
    );
    assert!(output.contains("Closest commands:"), "{output}");
    assert!(output.contains("make folder"), "{output}");
    let output = run(&dir, &["qqqq"]);
    assert!(
        output.contains("Type help to see every command."),
        "{output}"
    );
    for rude in ["stupid", "idiot", "oops", "huh", "dumb", "!!"] {
        assert!(!output.to_lowercase().contains(rude), "{rude}");
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_typo_is_corrected_and_an_unclear_word_offers_choices() {
    let dir = temp_dir("typo");
    fs::write(dir.join("a.txt"), "x").unwrap();
    let output = run(&dir, &["lsit"]);
    assert!(output.contains("Understood as: list"), "{output}");
    assert!(output.contains("a.txt"), "{output}");
    // Pressing Enter at the choices runs nothing.
    let output = run(&dir, &["find", ""]);
    assert!(output.contains("Did you mean:"), "{output}");
    assert!(output.contains("1. find file"), "{output}");
    assert!(output.contains("3. find process"), "{output}");
    assert!(output.contains("Nothing was run."), "{output}");
    // Choosing a number shows how to type the command.
    let output = run(&dir, &["find", "1"]);
    assert!(
        output.contains("How to type it: find file <name> [in <folder>]"),
        "{output}"
    );
    // A number outside the list runs nothing.
    let output = run(&dir, &["find", "9"]);
    assert!(output.contains("Nothing was run."), "{output}");
    // A command without its details shows how to type it.
    let output = run(&dir, &["copy"]);
    assert!(
        output.contains("How to type it: copy <source> to <destination>"),
        "{output}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

// ---------- files and folders ----------

#[test]
fn folders_and_files_are_made_listed_and_never_overwritten() {
    let dir = temp_dir("make");
    let output = run(
        &dir,
        &[
            "make folder Reports",
            "make file Reports/notes.txt",
            "make file \"my list.txt\"",
            "list",
            "list Reports",
        ],
    );
    assert!(dir.join("Reports").is_dir());
    assert!(dir.join("Reports/notes.txt").is_file());
    assert!(dir.join("my list.txt").is_file());
    assert!(output.contains("<folder>  Reports"), "{output}");
    assert!(output.contains("1 folder, 1 file (0 bytes)"), "{output}");
    fs::write(dir.join("my list.txt"), "keep me").unwrap();
    let output = run(
        &dir,
        &[
            "make file \"my list.txt\"",
            "make folder Reports",
            "make file nowhere/x.txt",
        ],
    );
    assert!(
        output.contains("already exists. Nothing was changed."),
        "{output}"
    );
    assert!(output.contains("Reports\" already exists."), "{output}");
    assert!(
        output.contains("does not exist. Create it first"),
        "{output}"
    );
    assert_eq!(
        fs::read_to_string(dir.join("my list.txt")).unwrap(),
        "keep me"
    );
    let output = run(&dir, &["list nowhere", "list \"my list.txt\""]);
    assert!(output.contains("does not exist."), "{output}");
    assert!(output.contains("is a file."), "{output}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn moving_around_keeps_track_of_the_folder() {
    let dir = temp_dir("goto");
    fs::create_dir_all(dir.join("a/b")).unwrap();
    let mut io = ScriptIo::new(&[]);
    let mut session = Session::new(&mut io, None, dir.clone()).unwrap();
    session.execute_line("go to a/b");
    assert_eq!(session.folder, dir.join("a/b"));
    session.execute_line("go up");
    assert_eq!(session.folder, dir.join("a"));
    session.execute_line("go back");
    assert_eq!(session.folder, dir.join("a/b"));
    session.execute_line("cd ..");
    assert_eq!(session.folder, dir.join("a"));
    session.execute_line("cd..");
    assert_eq!(session.folder, dir);
    session.execute_line("pushd a/b");
    assert_eq!(session.folder, dir.join("a/b"));
    session.execute_line("popd");
    assert_eq!(session.folder, dir);
    session.execute_line("go to missing");
    session.execute_line("go to a/../a/./b");
    assert_eq!(session.folder, dir.join("a/b"));
    session.execute_line("where am i");
    session.execute_line("cd");
    drop(session);
    assert!(io.output.contains("The folder \""), "{}", io.output);
    assert!(io.output.contains("does not exist."), "{}", io.output);
    let shown = format!("  {}\n", dir.join("a/b").display());
    assert_eq!(io.output.matches(&shown).count(), 2, "{}", io.output);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn copy_move_and_rename_work_and_refuse_to_overwrite() {
    let dir = temp_dir("copy");
    fs::write(dir.join("a.txt"), "alpha").unwrap();
    fs::create_dir_all(dir.join("box/inner")).unwrap();
    fs::write(dir.join("box/inner/deep.txt"), "deep").unwrap();
    let output = run(
        &dir,
        &[
            "copy a.txt to b.txt",
            "copy a.txt to box",
            "copy box to box2",
            "move b.txt to box2",
            "rename a.txt to first.txt",
        ],
    );
    assert_eq!(fs::read_to_string(dir.join("box/a.txt")).unwrap(), "alpha");
    assert_eq!(
        fs::read_to_string(dir.join("box2/inner/deep.txt")).unwrap(),
        "deep"
    );
    assert_eq!(fs::read_to_string(dir.join("box2/b.txt")).unwrap(), "alpha");
    assert!(!dir.join("b.txt").exists());
    assert!(dir.join("first.txt").exists() && !dir.join("a.txt").exists());
    assert_eq!(output.matches("Copied to").count(), 3, "{output}");
    assert!(output.contains("b.txt (5 bytes)."), "{output}");

    fs::write(dir.join("other.txt"), "other").unwrap();
    let output = run(
        &dir,
        &[
            "copy first.txt to other.txt",
            "move first.txt to other.txt",
            "rename first.txt to other.txt",
            "copy missing.txt to x.txt",
            "copy first.txt to nowhere/x.txt",
            "copy box to box/inside",
            "move box to box/inner",
            "rename first.txt to box/first.txt",
        ],
    );
    assert_eq!(
        output.matches("Nothing was overwritten").count(),
        2,
        "{output}"
    );
    assert!(
        output.contains("already exists. Nothing was changed."),
        "{output}"
    );
    assert!(output.contains("missing.txt\" does not exist."), "{output}");
    assert!(output.contains("destination folder"), "{output}");
    assert_eq!(
        output
            .matches("cannot be copied or moved into itself")
            .count(),
        2,
        "{output}"
    );
    assert!(output.contains("must be a name only"), "{output}");
    assert_eq!(fs::read_to_string(dir.join("other.txt")).unwrap(), "other");
    assert_eq!(fs::read_to_string(dir.join("first.txt")).unwrap(), "alpha");
    assert!(dir.join("box/inner/deep.txt").exists());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn files_are_found_by_name_and_by_text() {
    let dir = temp_dir("find");
    fs::create_dir_all(dir.join("docs/old")).unwrap();
    fs::write(
        dir.join("docs/Report-2026.txt"),
        "Total: 42\nnothing here\n",
    )
    .unwrap();
    fs::write(dir.join("docs/old/report-2025.md"), "the TOTAL was 40").unwrap();
    fs::write(
        dir.join("docs/photo.bin"),
        [0u8, 1, 2, b't', b'o', b't', b'a', b'l'],
    )
    .unwrap();
    let output = run(&dir, &["find file report"]);
    assert!(
        output.contains("Report-2026.txt") && output.contains("report-2025.md"),
        "{output}"
    );
    assert!(output.contains("2 files found."), "{output}");
    let output = run(&dir, &["find file *.md in docs", "find file nothing"]);
    assert!(output.contains("1 file found."), "{output}");
    assert!(
        output.contains("No file with \"nothing\" in its name"),
        "{output}"
    );
    let output = run(&dir, &["find text total"]);
    assert!(output.contains("     1  Total: 42"), "{output}");
    assert!(output.contains("the TOTAL was 40"), "{output}");
    assert!(output.contains("2 lines in 2 files."), "{output}");
    assert!(
        !output.contains("photo.bin"),
        "binary files are skipped: {output}"
    );
    let output = run(
        &dir,
        &[
            "find text total in docs/old/report-2025.md",
            "find text zebra",
        ],
    );
    assert!(output.contains("1 line in 1 file."), "{output}");
    assert!(output.contains("\"zebra\" was not found"), "{output}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn sizes_and_file_contents_are_shown() {
    let dir = temp_dir("size");
    fs::create_dir_all(dir.join("data/sub")).unwrap();
    fs::write(dir.join("data/a.bin"), vec![1u8; 1500]).unwrap();
    fs::write(dir.join("data/sub/b.bin"), vec![1u8; 548]).unwrap();
    fs::write(dir.join("note.txt"), "first line\nsecond line").unwrap();
    fs::write(dir.join("wide.txt"), [0xFF, 0xFE, b'o', 0, b'k', 0]).unwrap();
    let output = run(
        &dir,
        &["size of data", "size of note.txt", "how big is missing"],
    );
    assert!(
        output.contains("2.0 KB in 2 files and 1 folder"),
        "{output}"
    );
    assert!(output.contains("22 bytes (22 bytes)"), "{output}");
    assert!(output.contains("missing\" does not exist."), "{output}");
    let output = run(
        &dir,
        &[
            "read file note.txt",
            "read wide.txt",
            "read data/a.bin",
            "read data",
        ],
    );
    assert!(output.contains("first line\nsecond line\n"), "{output}");
    assert!(output.contains("\nok\n"), "{output}");
    assert!(output.contains("is not a text file"), "{output}");
    assert!(output.contains("is a folder."), "{output}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn zip_and_unzip_round_trip_without_overwriting() {
    let dir = temp_dir("zip");
    fs::create_dir_all(dir.join("album/day one")).unwrap();
    fs::write(dir.join("album/cover.txt"), "cover ".repeat(500)).unwrap();
    fs::write(dir.join("album/day one/p1.txt"), "picture one").unwrap();
    fs::create_dir_all(dir.join("album/empty")).unwrap();
    let output = run(
        &dir,
        &[
            "zip album",
            "zip album/cover.txt to single",
            "unzip album.zip to out",
            "unzip single.zip",
        ],
    );
    assert!(output.contains("from 2 files"), "{output}");
    assert!(dir.join("album.zip").is_file() && dir.join("single.zip").is_file());
    assert!(
        fs::metadata(dir.join("album.zip")).unwrap().len() < 3000,
        "the archive is compressed"
    );
    assert_eq!(
        fs::read_to_string(dir.join("out/album/day one/p1.txt")).unwrap(),
        "picture one"
    );
    assert_eq!(
        fs::read_to_string(dir.join("out/album/cover.txt"))
            .unwrap()
            .len(),
        3000
    );
    assert!(dir.join("out/album/empty").is_dir());
    assert!(dir.join("single/cover.txt").is_file());

    fs::write(dir.join("out/album/cover.txt"), "changed").unwrap();
    let output = run(
        &dir,
        &[
            "zip album",
            "unzip album.zip to out",
            "unzip single.zip",
            "unzip album",
            "unzip missing.zip",
        ],
    );
    assert!(
        output.contains("album.zip\" already exists. Nothing was overwritten"),
        "{output}"
    );
    assert!(output.contains("Nothing was unpacked"), "{output}");
    assert!(output.contains("single\" already exists."), "{output}");
    assert!(output.contains("is a folder, not a zip file."), "{output}");
    assert!(output.contains("missing.zip\" does not exist."), "{output}");
    assert_eq!(
        fs::read_to_string(dir.join("out/album/cover.txt")).unwrap(),
        "changed"
    );

    fs::write(dir.join("fake.zip"), "this is not an archive").unwrap();
    let output = run(&dir, &["unzip fake.zip"]);
    assert!(output.contains("could not be unpacked"), "{output}");
    assert!(!dir.join("fake").exists());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_archive_cannot_write_outside_its_folder() {
    use std::io::Write;
    let dir = temp_dir("zipslip");
    let archive = dir.join("evil.zip");
    {
        let mut writer = zip::ZipWriter::new(fs::File::create(&archive).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        writer.start_file("fine.txt", options).unwrap();
        writer.write_all(b"fine").unwrap();
        writer.start_file("../escaped.txt", options).unwrap();
        writer.write_all(b"escaped").unwrap();
        writer.finish().unwrap();
    }
    let target = dir.join("inside/deeper");
    let result = files::zip_extract(&archive, &target);
    assert!(result.is_err(), "the archive must be refused");
    assert!(!dir.join("inside/escaped.txt").exists());
    assert!(!dir.join("escaped.txt").exists());
    assert!(
        !target.join("fine.txt").exists(),
        "nothing is unpacked from a refused archive"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn delete_forever_removes_a_folder_only_after_the_word() {
    let dir = temp_dir("forever");
    fs::create_dir_all(dir.join("old/sub")).unwrap();
    fs::write(dir.join("old/sub/x.txt"), "12345").unwrap();
    let output = run(&dir, &["delete forever old", "DELETE"]);
    assert!(
        output.contains("Contains: 5 bytes in 1 file and 1 folder"),
        "{output}"
    );
    assert!(output.contains("Deleted old permanently."), "{output}");
    assert!(!dir.join("old").exists());
    fs::remove_dir_all(&dir).unwrap();
}

#[cfg(not(windows))]
#[test]
fn windows_only_commands_say_so_clearly() {
    let dir = temp_dir("windows-only");
    fs::write(dir.join("a.txt"), "x").unwrap();
    let output = run(
        &dir,
        &[
            "delete a.txt",
            "yes",
            "empty recycle bin",
            "drives",
            "disk space",
            "running apps",
            "top memory",
            "not responding",
            "kill app notepad",
            "kill all notepad",
            "kill port 3000",
            "run notepad",
            "open a.txt",
            "eject usb e",
            "check disk d",
            "format drive e",
        ],
    );
    assert!(
        output.contains("The Recycle Bin exists on Windows only. Nothing was deleted."),
        "{output}"
    );
    assert!(dir.join("a.txt").exists());
    assert!(output.matches("Windows only").count() >= 12, "{output}");
    assert!(!output.contains("Type FORMAT"), "{output}");
    assert!(!output.contains("panicked"), "{output}");
    fs::remove_dir_all(&dir).unwrap();
}

// ---------- disk ----------

#[test]
fn folder_sizes_and_big_files_are_sorted_largest_first() {
    let dir = temp_dir("sizes");
    fs::create_dir_all(dir.join("small")).unwrap();
    fs::create_dir_all(dir.join("large/deep")).unwrap();
    fs::write(dir.join("small/s.bin"), vec![0u8; 100]).unwrap();
    fs::write(dir.join("large/deep/l.bin"), vec![0u8; 5000]).unwrap();
    fs::write(dir.join("large/m.bin"), vec![0u8; 2000]).unwrap();
    fs::write(dir.join("loose.bin"), vec![0u8; 10]).unwrap();
    let output = run(&dir, &["folder sizes"]);
    let large = output.find("  large").unwrap();
    let small = output.find("  small").unwrap();
    assert!(large < small, "{output}");
    assert!(output.contains("6.8 KB  large"), "{output}");
    assert!(
        output.contains("10 bytes  (files directly in this folder)"),
        "{output}"
    );
    assert!(output.contains("Total: 6.9 KB"), "{output}");
    let output = run(
        &dir,
        &["big files", "big files in small", "big files in missing"],
    );
    let first = output.find("l.bin").unwrap();
    let second = output.find("m.bin").unwrap();
    assert!(first < second, "{output}");
    assert!(
        output.contains("The 4 largest of 4 files looked at."),
        "{output}"
    );
    assert!(output.contains("is not a folder."), "{output}");
    let (top, totals) = disk::largest_files(&dir, 2);
    assert_eq!(top.iter().map(|t| t.0).collect::<Vec<_>>(), [5000, 2000]);
    assert_eq!(totals.files, 4);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn clean_temp_asks_first_and_only_empties_the_temporary_folder() {
    let dir = temp_dir("clean");
    let temp = dir.join("Temp");
    let keep = dir.join("Documents").join("Work");
    fs::create_dir_all(temp.join("cache/deep")).unwrap();
    fs::create_dir_all(&keep).unwrap();
    fs::write(temp.join("a.tmp"), vec![0u8; 1024 * 1024]).unwrap();
    fs::write(temp.join("cache/deep/b.tmp"), vec![0u8; 1024 * 1024]).unwrap();
    fs::write(keep.join("thesis.docx"), "important").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&keep, temp.join("link-to-documents")).unwrap();

    let clean = |reply: &str| -> String {
        let mut io = ScriptIo::new(&["clean temp", reply]);
        {
            let mut session = Session::new(&mut io, None, dir.clone()).unwrap();
            session.config.banner = false;
            session.temp_override = Some(temp.clone());
            session.run();
        }
        io.output
    };
    let output = clean("no");
    assert!(output.contains("Caution: clean temp"), "{output}");
    assert!(output.contains("Contains: 2.0 MB in"), "{output}");
    assert!(
        output.contains("Cancelled. Nothing was changed."),
        "{output}"
    );
    assert!(temp.join("a.tmp").exists());

    let output = clean("yes");
    assert!(output.contains("freed 2.0 MB"), "{output}");
    assert!(temp.is_dir(), "the temporary folder itself stays");
    assert_eq!(fs::read_dir(&temp).unwrap().count(), 0);
    assert_eq!(
        fs::read_to_string(keep.join("thesis.docx")).unwrap(),
        "important"
    );

    let mut io = ScriptIo::new(&["clean temp"]);
    {
        let mut session = Session::new(&mut io, None, dir.clone()).unwrap();
        session.temp_override = Some(temp.clone());
        session.config.banner = false;
        session.run();
    }
    assert!(io.output.contains("already empty"), "{}", io.output);

    // A folder that does not look like a temporary folder is never cleaned.
    let mut io = ScriptIo::new(&["clean temp"]);
    {
        let mut session = Session::new(&mut io, None, dir.clone()).unwrap();
        session.temp_override = Some(keep.clone());
        session.config.banner = false;
        session.run();
    }
    assert!(
        io.output.contains("does not look like a temporary folder"),
        "{}",
        io.output
    );
    assert!(keep.join("thesis.docx").exists());
    fs::remove_dir_all(&dir).unwrap();
}

// ---------- Windows commands inside the shell ----------

#[test]
fn windows_commands_run_in_the_current_folder() {
    let dir = temp_dir("passthrough");
    fs::create_dir_all(dir.join("sub")).unwrap();
    let mut io = ScriptIo::new(&[]);
    let mut session = Session::new(&mut io, None, dir.clone()).unwrap();
    // `echo` is a built-in of cmd; here it runs through the system shell.
    session.execute_line("echo passed > proof.txt");
    assert_eq!(session.last_exit_code, 0);
    session.execute_line("go to sub");
    session.execute_line("echo deeper > proof.txt");
    session.execute_line("cmd: echo forced > forced.txt");
    session.execute_line("set ARK_TEST_VALUE=from the shell");
    let show = if cfg!(windows) {
        "echo %ARK_TEST_VALUE% > value.txt"
    } else {
        "echo $ARK_TEST_VALUE > value.txt"
    };
    session.execute_line(show);
    drop(session);
    assert_eq!(
        fs::read_to_string(dir.join("proof.txt")).unwrap().trim(),
        "passed"
    );
    assert_eq!(
        fs::read_to_string(dir.join("sub/proof.txt"))
            .unwrap()
            .trim(),
        "deeper"
    );
    assert_eq!(
        fs::read_to_string(dir.join("sub/forced.txt"))
            .unwrap()
            .trim(),
        "forced"
    );
    assert_eq!(
        fs::read_to_string(dir.join("sub/value.txt"))
            .unwrap()
            .trim(),
        "from the shell"
    );
    fs::remove_dir_all(&dir).unwrap();
}

// ---------- the project itself ----------

fn project_files(folder: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap().flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "target" || name.starts_with(".git") {
            continue;
        }
        if path.is_dir() {
            project_files(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn the_product_name_is_written_in_one_place_only() {
    let root = project_root();
    let mut files = Vec::new();
    for part in ["src", "commands", "tests", "build.rs"] {
        let path = root.join(part);
        if path.is_dir() {
            project_files(&path, &mut files);
        } else {
            files.push(path);
        }
    }
    assert!(files.len() > 20, "the source files were found");
    let allowed = root.join("src").join("brand.rs");
    for file in files {
        if file == allowed {
            continue;
        }
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        assert!(
            !text.contains(brand::NAME),
            "{} contains the product name; use the constants in src/brand.rs",
            file.display()
        );
    }
}

fn joiner_is_space(name: &str) -> bool {
    name.contains(' ')
}

#[test]
fn no_earlier_working_name_is_left_anywhere() {
    let root = project_root();
    let mut files = Vec::new();
    project_files(&root, &mut files);
    // Built from parts so that this file does not contain them itself.
    let old: Vec<String> = [" ", "", "_", "-"]
        .iter()
        .map(|joiner| format!("easy{joiner}command"))
        .collect();
    for file in files {
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        let lower = text.to_lowercase();
        for name in &old {
            for (position, _) in lower.match_indices(name.as_str()) {
                // The tagline "easy commands" is the one allowed wording.
                let after = lower[position + name.len()..].chars().next();
                assert!(
                    joiner_is_space(name) && after == Some('s'),
                    "{} still contains \"{name}\"",
                    file.display()
                );
            }
        }
    }
}

#[test]
fn the_command_reference_matches_the_command_lists() {
    let reg = Registry::embedded().unwrap();
    let text = fs::read_to_string(project_root().join("docs").join("COMMANDS.md"))
        .expect("docs/COMMANDS.md exists");
    for group in &reg.groups {
        assert!(
            text.contains(&format!("## {}", group.title)),
            "{}",
            group.title
        );
    }
    for command in &reg.commands {
        assert!(
            text.contains(&format!("### {}\n", command.name)),
            "docs/COMMANDS.md has no section for `{}`",
            command.name
        );
        assert!(
            text.contains(&format!("`{}`", command.usage)),
            "usage of `{}`",
            command.name
        );
        if command.risk != Risk::Safe {
            let warning = command.warning.as_deref().unwrap();
            let shown = warning.replace('{', "<").replace('}', ">");
            assert!(text.contains(&shown), "warning of `{}`", command.name);
        }
        if let Some(word) = &command.confirm_word {
            assert!(
                text.contains(&format!("type `{word}`")),
                "word of `{}`",
                command.name
            );
        }
    }
    for entry in &reg.watch {
        assert!(
            text.contains(&entry.warning),
            "watch-list entry {}",
            entry.id
        );
    }
    assert_eq!(text.matches("\n### ").count(), reg.commands.len());
}
