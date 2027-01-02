//! The safety system: warnings in the command lists, the questions asked
//! before a risky command, and the watch-list for raw Windows commands.

use arkshell::registry::{Registry, Risk, SOURCES, WATCH_SOURCE};
use arkshell::risk;
use arkshell::shell::Session;
use arkshell::ui::ScriptIo;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn reg() -> Registry {
    Registry::embedded().expect("the command lists are valid")
}

/// A fresh, empty folder for one test.
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("risk-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs typed lines in a session and returns everything that was shown.
fn session(folder: &Path, lines: &[&str]) -> String {
    let mut io = ScriptIo::new(lines);
    {
        let mut session = Session::new(&mut io, None, folder.to_path_buf()).unwrap();
        session.config.banner = false;
        session.run();
    }
    io.output
}

// ---------- the command lists ----------

#[test]
fn the_risky_commands_are_exactly_the_planned_ones() {
    let reg = reg();
    let ids = |risk: Risk| -> Vec<&str> {
        reg.commands
            .iter()
            .filter(|c| c.risk == risk && c.run.is_none())
            .map(|c| c.id.as_str())
            .collect()
    };
    // The commands with their own code are named here one by one. The
    // commands written in the lists are counted, and each of them is
    // checked with its level in tests/lists_tests.rs.
    let listed = |risk: Risk| {
        reg.commands
            .iter()
            .filter(|c| c.risk == risk && c.run.is_some())
            .count()
    };
    assert_eq!(listed(Risk::Caution), 282);
    assert_eq!(listed(Risk::Critical), 20);
    assert_eq!(
        ids(Risk::Caution),
        [
            "files.delete",
            "processes.kill-app",
            "processes.kill-all",
            "processes.kill-port",
            "processes.run-as-admin",
            "disk.clean-temp",
            "disk.check-disk",
            "network.wifi-password",
            "network.wifi-forget",
            "network.flush-dns",
            "system.set-variable",
            "system.disable-startup-app",
            "system.start-service",
            "system.stop-service",
            "system.restart-service",
            "apps.install-app",
            "apps.uninstall-app",
            "apps.update-app",
            "apps.update-all-apps",
            "power.sign-out",
            "power.restart",
            "power.shutdown",
            "power.shutdown-timer",
        ]
    );
    assert_eq!(
        ids(Risk::Critical),
        [
            "files.delete-forever",
            "files.empty-recycle-bin",
            "disk.format-drive",
            "network.network-reset",
        ]
    );
    let admin: Vec<&str> = reg
        .commands
        .iter()
        .filter(|c| c.admin && c.run.is_none())
        .map(|c| c.id.as_str())
        .collect();
    assert_eq!(
        admin,
        [
            "processes.run-as-admin",
            "disk.check-disk",
            "disk.format-drive",
            "network.network-reset",
            "system.start-service",
            "system.stop-service",
            "system.restart-service",
        ]
    );
    let listed_admin = reg.commands.iter().filter(|c| c.admin && c.run.is_some());
    assert_eq!(listed_admin.count(), 135);
}

#[test]
fn every_risky_command_has_its_own_warning() {
    let reg = reg();
    let mut seen = BTreeSet::new();
    let warnings = reg
        .commands
        .iter()
        .filter(|c| c.risk != Risk::Safe)
        .map(|c| (c.id.as_str(), c.warning.as_deref()))
        .chain(
            reg.watch
                .iter()
                .map(|w| (w.id.as_str(), Some(w.warning.as_str()))),
        );
    let mut count = 0;
    for (id, warning) in warnings {
        let warning = warning.unwrap_or_else(|| panic!("{id} has no warning"));
        assert!(
            warning.len() >= 40,
            "{id}: the warning is too short to explain anything"
        );
        assert!(warning.ends_with('.'), "{id}");
        assert!(!warning.contains('\n'), "{id}");
        let sentences = warning.matches(". ").count() + 1;
        assert!(sentences <= 2, "{id}: a warning is one or two sentences");
        assert!(
            seen.insert(warning.to_lowercase()),
            "{id} repeats another warning"
        );
        count += 1;
    }
    let risky = reg.commands.iter().filter(|c| c.risk != Risk::Safe).count();
    assert_eq!(risky, 329);
    assert_eq!(count, risky + reg.watch.len());
    assert_eq!(reg.watch.len(), 155);
    for command in reg.commands.iter().filter(|c| c.risk == Risk::Safe) {
        assert!(command.warning.is_none(), "{}", command.id);
        assert!(command.confirm_word.is_none(), "{}", command.id);
    }
}

#[test]
fn critical_commands_have_a_word_to_type_and_caution_commands_do_not() {
    let reg = reg();
    for command in &reg.commands {
        match command.risk {
            Risk::Critical => {
                let word = command.confirm_word.as_deref().expect("a word to type");
                assert!(
                    word.len() >= 4 && word.chars().all(|c| c.is_ascii_uppercase()),
                    "{word}"
                );
                assert!(!risk::is_yes(word));
            }
            _ => assert!(command.confirm_word.is_none(), "{}", command.id),
        }
    }
    for entry in &reg.watch {
        assert_ne!(entry.risk, Risk::Safe, "{}", entry.id);
        assert_eq!(
            entry.risk == Risk::Critical,
            entry.confirm_word.is_some(),
            "{}",
            entry.id
        );
    }
}

/// The real lists with one text replaced in one file.
fn tampered(file: &str, from: &str, to: &str) -> Vec<String> {
    let mut found = false;
    let sources: Vec<(&str, String)> = SOURCES
        .iter()
        .map(|(name, text)| {
            if *name == file {
                assert!(text.contains(from), "`{from}` is not in {file}");
                found = true;
                (*name, text.replacen(from, to, 1))
            } else {
                (*name, text.to_string())
            }
        })
        .collect();
    let (watch_name, watch_text) = WATCH_SOURCE;
    let watch = if watch_name == file {
        assert!(watch_text.contains(from), "`{from}` is not in {file}");
        found = true;
        watch_text.replacen(from, to, 1)
    } else {
        watch_text.to_string()
    };
    assert!(found, "no list is named {file}");
    let borrowed: Vec<(&str, &str)> = sources.iter().map(|(n, t)| (*n, t.as_str())).collect();
    match Registry::from_sources(&borrowed, Some((watch_name, &watch))) {
        Ok(_) => Vec::new(),
        Err(problems) => problems,
    }
}

fn file_name(part: &str) -> &'static str {
    SOURCES
        .iter()
        .map(|(name, _)| *name)
        .chain([WATCH_SOURCE.0])
        .find(|name| name.contains(part))
        .unwrap()
}

fn warning_of(reg: &Registry, id: &str) -> String {
    reg.find_by_id(id).unwrap().warning.clone().unwrap()
}

#[test]
fn a_missing_warning_is_a_build_error() {
    let reg = reg();
    let line = format!("warning = \"{}\"\n", warning_of(&reg, "files.delete"));
    let problems = tampered(file_name("files"), &line, "");
    assert!(
        problems
            .iter()
            .any(|p| p.contains("files.delete") && p.contains("warning")),
        "{problems:?}"
    );
}

#[test]
fn a_repeated_warning_is_a_build_error() {
    let reg = reg();
    // Between two commands.
    let problems = tampered(
        file_name("processes"),
        &warning_of(&reg, "processes.kill-all"),
        &warning_of(&reg, "processes.kill-app"),
    );
    assert!(!problems.is_empty(), "a repeated warning must be refused");
    // Between a command and a raw Windows command on the watch-list.
    let problems = tampered(
        file_name("watch"),
        &reg.watch[0].warning,
        &warning_of(&reg, "files.empty-recycle-bin"),
    );
    assert!(
        !problems.is_empty(),
        "a warning copied to the watch-list must be refused"
    );
}

#[test]
fn other_mistakes_in_the_lists_are_build_errors_too() {
    let reg = reg();
    // A critical command without a word to type.
    assert!(!tampered(file_name("files"), "confirm_word = \"DELETE\"\n", "").is_empty());
    // A safe command that carries a warning.
    assert!(!tampered(
        file_name("files"),
        "name = \"where am i\"\n",
        "name = \"where am i\"\nwarning = \"This shows the folder you are in, which is harmless.\"\n"
    )
    .is_empty());
    // A warning that is too short to explain anything.
    assert!(!tampered(
        file_name("disk"),
        &warning_of(&reg, "disk.clean-temp"),
        "Careful."
    )
    .is_empty());
    // The same phrase for two commands.
    assert!(!tampered(file_name("disk"), "\"list drives\"", "\"list\"").is_empty());
    // A warning that mentions a blank the phrase does not have.
    assert!(!tampered(
        file_name("disk"),
        "This erases everything on drive {drive}.",
        "This erases everything on drive {letter}."
    )
    .is_empty());
    // An unknown risk level.
    assert!(!tampered(
        file_name("files"),
        "risk = \"critical\"",
        "risk = \"extreme\""
    )
    .is_empty());
}

// ---------- questions in a running session ----------

#[test]
fn a_critical_command_runs_only_after_the_exact_word() {
    let dir = temp_dir("critical");
    let file = dir.join("old.txt");
    for reply in ["yes", "y", "", "DELET", "no", "delete it"] {
        std::fs::write(&file, "data").unwrap();
        let output = session(&dir, &["delete forever old.txt", reply]);
        assert!(
            output.contains("Critical: delete forever old.txt"),
            "{output}"
        );
        assert!(
            output.contains("This removes old.txt permanently."),
            "{output}"
        );
        assert!(output.contains("Type DELETE to continue"), "{output}");
        assert!(
            output.contains("Cancelled. Nothing was changed."),
            "reply `{reply}`"
        );
        assert!(file.exists(), "reply `{reply}` must not delete the file");
    }
    for reply in ["DELETE", "delete"] {
        std::fs::write(&file, "data").unwrap();
        let output = session(&dir, &["delete forever old.txt", reply]);
        assert!(output.contains("Deleted old.txt permanently."), "{output}");
        assert!(!file.exists(), "reply `{reply}` should delete the file");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_end_of_input_cancels_a_question() {
    let dir = temp_dir("eof");
    std::fs::write(dir.join("old.txt"), "data").unwrap();
    let output = session(&dir, &["delete forever old.txt"]);
    assert!(output.contains("Cancelled. Nothing was changed."));
    assert!(dir.join("old.txt").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_caution_command_shows_its_reason_and_stops_on_no() {
    let dir = temp_dir("caution");
    std::fs::write(dir.join("report.txt"), "12345").unwrap();
    for reply in ["no", "n", "", "maybe"] {
        let output = session(&dir, &["delete report.txt", reply]);
        assert!(output.contains("Caution: delete report.txt"), "{output}");
        assert!(output.contains("report.txt (5 bytes)"), "{output}");
        assert!(
            output.contains("This moves report.txt to the Recycle Bin."),
            "{output}"
        );
        assert!(output.contains("Continue? (yes/no)"), "{output}");
        assert!(
            output.contains("Cancelled. Nothing was changed."),
            "reply `{reply}`"
        );
        assert!(dir.join("report.txt").exists());
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn nothing_is_asked_when_the_command_cannot_run_anyway() {
    let dir = temp_dir("early");
    let output = session(&dir, &["delete forever missing.txt"]);
    assert!(
        output.contains("does not exist. Nothing was deleted."),
        "{output}"
    );
    assert!(!output.contains("Type DELETE"), "{output}");
    let output = session(&dir, &["delete *.txt"]);
    assert!(output.contains("Wildcards"), "{output}");
    assert!(!output.contains("Continue?"), "{output}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn protected_places_are_refused_before_any_question() {
    let dir = temp_dir("protected");
    let inner = dir.join("inner");
    std::fs::create_dir_all(&inner).unwrap();
    let root = if cfg!(windows) { "C:\\" } else { "/" };
    for target in [root, "..", "."] {
        let line = format!("delete forever {target}");
        let output = session(&inner, &[&line]);
        assert!(
            output.contains("Nothing was deleted."),
            "`{line}`: {output}"
        );
        assert!(!output.contains("Type DELETE"), "`{line}`: {output}");
    }
    assert!(inner.exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_mistyped_risky_command_is_confirmed_twice() {
    let dir = temp_dir("typo");
    let file = dir.join("old.txt");
    std::fs::write(&file, "data").unwrap();
    // First "did you mean", then the command's own question.
    let output = session(&dir, &["delte forever old.txt", "no"]);
    assert!(
        output.contains("Did you mean: delete forever old.txt? (yes/no)"),
        "{output}"
    );
    assert!(output.contains("Nothing was run."), "{output}");
    assert!(!output.contains("Type DELETE"), "{output}");
    assert!(file.exists());
    let output = session(&dir, &["delte forever old.txt", "yes", "nope"]);
    assert!(output.contains("Type DELETE to continue"), "{output}");
    assert!(
        output.contains("Cancelled. Nothing was changed."),
        "{output}"
    );
    assert!(file.exists());
    let output = session(&dir, &["delte forever old.txt", "yes", "DELETE"]);
    assert!(output.contains("Deleted old.txt permanently."), "{output}");
    assert!(!file.exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

// ---------- raw Windows commands ----------

#[test]
fn a_dangerous_windows_command_is_stopped_until_confirmed() {
    let dir = temp_dir("watch");
    let marker = dir.join("marker.txt");
    std::fs::write(&marker, "x").unwrap();
    // The line is never handed to Windows when the answer is no.
    for line in [
        "rd /s /q .",
        "cmd: rd /s /q .",
        "del /s *.txt",
        "echo ok & rd /s .",
    ] {
        let output = session(&dir, &[line, "no"]);
        assert!(output.contains("Caution:"), "`{line}`: {output}");
        assert!(
            output.contains(&format!("You typed: {}", line.trim_start_matches("cmd: "))),
            "{output}"
        );
        assert!(
            output.contains("Cancelled. Nothing was changed."),
            "`{line}`: {output}"
        );
        assert!(marker.exists(), "`{line}` must not run");
    }
    let output = session(&dir, &["format e:", "yes"]);
    assert!(output.contains("Critical:"), "{output}");
    assert!(output.contains("Type FORMAT to continue"), "{output}");
    assert!(
        output.contains("Cancelled. Nothing was changed."),
        "{output}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn each_watch_list_entry_is_reachable() {
    let reg = reg();
    for entry in &reg.watch {
        let program = &entry.programs[0];
        let mut words = vec![program.clone()];
        words.extend(entry.flags_all.iter().cloned());
        words.extend(entry.flags_any.first().cloned());
        words.push("target".to_string());
        let line = words.join(" ");
        let hit =
            risk::watch_hit(&reg, &line).unwrap_or_else(|| panic!("`{line}` was not noticed"));
        assert_eq!(hit.id, entry.id, "`{line}`");
    }
}
