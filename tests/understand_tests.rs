//! How typed lines are understood: exact phrases, polite forms, blanks,
//! unfinished commands, typing mistakes and unknown input.

use arkshell::registry::{Registry, Risk};
use arkshell::understand::{self, Outcome};

fn reg() -> Registry {
    Registry::embedded().expect("the command lists are valid")
}

/// The command id and the typed values for a line that must be understood
/// at once.
fn understood(reg: &Registry, line: &str) -> (String, Vec<(String, String)>) {
    match understand::exact(reg, line) {
        Some(Outcome::Run(m)) => (
            reg.commands[m.index].id.clone(),
            m.args
                .values()
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        ),
        other => panic!("`{line}` was not understood directly: {other:?}"),
    }
}

fn id_of(reg: &Registry, line: &str) -> String {
    understood(reg, line).0
}

fn value(reg: &Registry, line: &str, blank: &str) -> String {
    understood(reg, line)
        .1
        .into_iter()
        .find(|(k, _)| k == blank)
        .map(|(_, v)| v)
        .unwrap_or_else(|| panic!("`{line}` has no value for {blank}"))
}

#[test]
fn there_are_exactly_the_planned_commands() {
    let reg = reg();
    let count = |group: &str| reg.commands.iter().filter(|c| c.group == group).count();
    assert_eq!(count("basics"), 8);
    assert_eq!(count("appearance"), 6);
    assert_eq!(count("files"), 18);
    assert_eq!(count("processes"), 10);
    assert_eq!(count("disk"), 8);
    assert_eq!(count("network"), 18);
    assert_eq!(count("system"), 15);
    assert_eq!(count("apps"), 8);
    assert_eq!(count("power"), 8);
    // The groups written entirely in the lists.
    let listed = reg.commands.iter().filter(|c| c.run.is_some()).count();
    assert_eq!(listed, 1068);
    assert_eq!(reg.commands.len(), 1167);
    assert_eq!(reg.groups.len(), 83);
}

#[test]
fn every_command_is_understood_by_its_own_name() {
    let reg = reg();
    for command in &reg.commands {
        // Fill every blank of the first phrasing that starts with the name.
        let pattern = command
            .patterns
            .iter()
            .find(|p| p.starts_with(&command.name))
            .or_else(|| {
                // A list command may carry its blank in the middle of the
                // name ("first <n> lines"); its first phrasing stands in.
                command.run.as_ref().and(command.patterns.first())
            })
            .unwrap_or_else(|| panic!("{} has no phrasing that starts with its name", command.id));
        let mut line = String::new();
        let mut rest = pattern.as_str();
        while let Some(start) = rest.find('{') {
            let end = rest.find('}').unwrap();
            line.push_str(&rest[..start]);
            line.push_str("x1");
            rest = &rest[end + 1..];
        }
        line.push_str(rest);
        assert_eq!(id_of(&reg, &line), command.id, "typed `{line}`");
    }
}

#[test]
fn every_example_in_the_lists_is_understood_as_its_own_command() {
    let reg = reg();
    for command in &reg.commands {
        assert!(
            !command.examples.is_empty(),
            "{} has no example",
            command.id
        );
        for example in &command.examples {
            assert_eq!(id_of(&reg, example), command.id, "example `{example}`");
        }
    }
}

#[test]
fn every_phrasing_leads_to_its_own_command() {
    let reg = reg();
    for command in &reg.commands {
        for pattern in &command.patterns {
            let line = pattern
                .split_whitespace()
                .map(|w| if w.starts_with('{') { "x1" } else { w })
                .collect::<Vec<_>>()
                .join(" ");
            assert_eq!(id_of(&reg, &line), command.id, "phrasing `{pattern}`");
        }
    }
}

#[test]
fn natural_sentences_are_understood() {
    let reg = reg();
    let cases = [
        ("help", "basics.help"),
        ("what can you do", "basics.help"),
        ("What can you do?", "basics.help"),
        ("please show me the history", "basics.history"),
        ("show history", "basics.history"),
        ("could you list the files please", "files.list"),
        ("list files in Documents", "files.list"),
        ("what is in Downloads", "files.list"),
        ("where am i", "files.where-am-i"),
        ("Where am I?", "files.where-am-i"),
        ("go to Desktop", "files.go-to"),
        ("go back", "files.go-to"),
        ("create folder Reports", "files.make-folder"),
        ("please make a folder Reports", "files.make-folder"),
        ("copy notes.txt to backup", "files.copy"),
        ("i want to move a.txt to archive", "files.move"),
        ("rename old.txt to new.txt", "files.rename"),
        ("delete old.txt", "files.delete"),
        ("remove the file old.txt", "files.delete"),
        ("delete forever old.txt", "files.delete-forever"),
        ("delete old.txt permanently", "files.delete-forever"),
        ("permanently delete old.txt", "files.delete-forever"),
        ("where is report.docx", "files.find-file"),
        ("find text invoice in Documents", "files.find-text"),
        ("how big is Videos", "files.size-of"),
        ("show file notes.txt", "files.read-file"),
        ("zip Photos to holiday", "files.zip"),
        ("extract holiday.zip to Trip", "files.unzip"),
        ("empty the recycle bin", "files.empty-recycle-bin"),
        ("show running apps", "processes.running-apps"),
        ("what is using memory", "processes.top-memory"),
        ("top cpu 5", "processes.top-cpu"),
        ("is chrome running", "processes.find-process"),
        ("which apps are not responding", "processes.not-responding"),
        ("end task notepad", "processes.kill-app"),
        ("kill notepad", "processes.kill-app"),
        ("close all chrome", "processes.kill-all"),
        ("free up port 3000", "processes.kill-port"),
        ("run notepad", "processes.run"),
        ("run notepad as administrator", "processes.run-as-admin"),
        ("show my drives", "disk.drives"),
        ("how much space is left on d", "disk.disk-space"),
        ("what takes space", "disk.folder-sizes"),
        ("largest files in Downloads", "disk.big-files"),
        ("safely remove e", "disk.eject-usb"),
        ("delete temporary files", "disk.clean-temp"),
        ("check e for errors", "disk.check-disk"),
        ("format usb e as fat32", "disk.format-drive"),
        ("set theme to forest", "basics.theme"),
        ("set banner to off", "basics.settings"),
        ("EXIT", "basics.exit"),
        ("quit", "basics.exit"),
    ];
    for (line, id) in cases {
        assert_eq!(id_of(&reg, line), id, "typed `{line}`");
    }
}

#[test]
fn blanks_take_the_typed_values() {
    let reg = reg();
    assert_eq!(value(&reg, "copy a.txt to D:\\Backup", "source"), "a.txt");
    assert_eq!(
        value(&reg, "copy a.txt to D:\\Backup", "destination"),
        "D:\\Backup"
    );
    // Names with spaces work with or without quotes.
    assert_eq!(
        value(&reg, "copy my notes.txt to old notes", "source"),
        "my notes.txt"
    );
    assert_eq!(
        value(&reg, "copy my notes.txt to old notes", "destination"),
        "old notes"
    );
    assert_eq!(
        value(&reg, "copy \"a to b.txt\" to c", "source"),
        "a to b.txt"
    );
    assert_eq!(value(&reg, "delete \"forever\"", "target"), "forever");
    assert_eq!(value(&reg, "delete the report.txt", "target"), "report.txt");
    assert_eq!(
        value(&reg, "delete report.txt please", "target"),
        "report.txt"
    );
    assert_eq!(value(&reg, "kill port 3000", "port"), "3000");
    assert_eq!(value(&reg, "format drive e as exfat", "drive"), "e");
    assert_eq!(
        value(&reg, "format drive e as exfat", "filesystem"),
        "exfat"
    );
    assert_eq!(
        value(&reg, "run notepad my file.txt", "program"),
        "notepad my file.txt"
    );
    assert_eq!(
        value(&reg, "find text hello world in notes", "text"),
        "hello world"
    );
    assert_eq!(
        value(&reg, "find text hello world in notes", "path"),
        "notes"
    );
    assert_eq!(
        value(&reg, "go to C:\\Program Files", "path"),
        "C:\\Program Files"
    );
    // Upper and lower case of command words do not matter; values keep theirs.
    assert_eq!(value(&reg, "DELETE Report.TXT", "target"), "Report.TXT");
}

#[test]
fn the_more_specific_command_wins() {
    let reg = reg();
    assert_eq!(id_of(&reg, "delete forever x"), "files.delete-forever");
    assert_eq!(id_of(&reg, "kill all chrome"), "processes.kill-all");
    assert_eq!(id_of(&reg, "kill port 80"), "processes.kill-port");
    assert_eq!(
        id_of(&reg, "run as admin notepad"),
        "processes.run-as-admin"
    );
    assert_eq!(id_of(&reg, "find file x"), "files.find-file");
    assert_eq!(id_of(&reg, "find process x"), "processes.find-process");
    assert_eq!(id_of(&reg, "size of folders"), "disk.folder-sizes");
    assert_eq!(id_of(&reg, "size of Videos"), "files.size-of");
    assert_eq!(id_of(&reg, "format drive e"), "disk.format-drive");
}

fn names(reg: &Registry, outcome: Option<Outcome>) -> Vec<String> {
    match outcome {
        Some(Outcome::Choices(list)) => list
            .iter()
            .map(|m| reg.commands[m.index].name.clone())
            .collect(),
        other => panic!("expected choices, got {other:?}"),
    }
}

#[test]
fn an_unfinished_command_offers_choices_or_shows_how_to_type_it() {
    let reg = reg();
    assert_eq!(
        names(&reg, understand::partial(&reg, "top")),
        [
            "top memory",
            "top cpu",
            "first lines",
            "top disk",
            "top handles",
            "word frequency",
            "busiest remote addresses"
        ]
    );
    assert_eq!(
        names(&reg, understand::partial(&reg, "kill")),
        ["kill app", "kill all", "kill port"]
    );
    assert_eq!(
        names(&reg, understand::partial(&reg, "find")),
        [
            "find file",
            "find text",
            "find process",
            "who uses port",
            "search apps",
            "settings search"
        ]
    );
    assert_eq!(
        names(&reg, understand::partial(&reg, "delete")),
        [
            "delete",
            "delete forever",
            "clean temp",
            "wifi forget",
            "unset variable",
            "firewall remove rule",
            "user delete",
            "task delete",
            "printer remove",
            "delete branch"
        ]
    );
    for (line, name) in [
        ("copy", "copy"),
        ("rename", "rename"),
        ("go to", "go to"),
        ("unzip", "unzip"),
    ] {
        match understand::partial(&reg, line) {
            Some(Outcome::Incomplete(index)) => assert_eq!(reg.commands[index].name, name),
            other => panic!("`{line}`: {other:?}"),
        }
    }
    // Choices never carry values, so nothing can run by accident.
    if let Some(Outcome::Choices(list)) = understand::partial(&reg, "kill") {
        assert!(list.iter().all(|m| !m.complete));
    }
    assert_eq!(understand::partial(&reg, "dir"), None);
    assert_eq!(understand::partial(&reg, "copy a.txt b.txt"), None);
}

#[test]
fn small_typing_mistakes_in_harmless_commands_are_corrected() {
    let reg = reg();
    for (line, id) in [
        ("lsit", "files.list"),
        ("hlep", "basics.help"),
        ("histroy", "basics.history"),
        ("drivse", "disk.drives"),
        ("runing apps", "processes.running-apps"),
        ("wher am i", "files.where-am-i"),
        ("disk spcae", "disk.disk-space"),
        ("abuot", "basics.about"),
    ] {
        assert_eq!(
            understand::exact(&reg, line),
            None,
            "`{line}` should not match exactly"
        );
        match understand::fuzzy(&reg, line) {
            Some(Outcome::Corrected(m)) => {
                assert_eq!(reg.commands[m.index].id, id, "typed `{line}`");
                assert!(m.edits >= 1);
            }
            other => panic!("`{line}`: {other:?}"),
        }
    }
}

#[test]
fn a_mistyped_dangerous_command_is_never_run_on_a_guess() {
    let reg = reg();
    for (line, id) in [
        ("delte report.txt", "files.delete"),
        ("delete forevr report.txt", "files.delete-forever"),
        ("fromat drive e", "disk.format-drive"),
        ("kil all chrome", "processes.kill-all"),
        ("emtpy recycle bin", "files.empty-recycle-bin"),
        ("claen temp", "disk.clean-temp"),
        // Not dangerous, but it changes something, so it is asked about too.
        ("mkae folder x", "files.make-folder"),
        ("raname a to b", "files.rename"),
    ] {
        match understand::fuzzy(&reg, line) {
            Some(Outcome::Choices(list)) => {
                assert!(
                    list.iter().any(|m| reg.commands[m.index].id == id),
                    "`{line}` should offer {id}"
                );
            }
            other => panic!("`{line}` must be asked about, got {other:?}"),
        }
    }
    // No corrected guess is ever a risky or changing command.
    for command in &reg.commands {
        let mut letters: Vec<char> = command.name.chars().collect();
        if letters.len() >= 5 {
            letters.swap(1, 2);
            let typo: String = letters.into_iter().collect();
            if let Some(Outcome::Corrected(m)) = understand::fuzzy(&reg, &format!("{typo} x1")) {
                let guessed = &reg.commands[m.index];
                assert!(guessed.risk == Risk::Safe && !guessed.changes, "`{typo}`");
            }
        }
    }
}

#[test]
fn short_words_and_unrelated_text_are_not_guessed() {
    let reg = reg();
    for line in [
        "what is the meaning of life",
        "flibber",
        "xyz abc",
        "hello there",
        "rnu notepad",
        "zap",
        "make me a sandwich",
    ] {
        assert_eq!(understand::exact(&reg, line), None, "{line}");
        assert_eq!(understand::fuzzy(&reg, line), None, "{line}");
    }
}

#[test]
fn unknown_text_gets_the_closest_commands() {
    let reg = reg();
    let close = |line: &str| -> Vec<String> {
        understand::suggestions(&reg, line, 3)
            .into_iter()
            .map(|i| reg.commands[i].name.clone())
            .collect()
    };
    assert!(close("folder").contains(&"make folder".to_string()));
    assert!(close("memory").contains(&"top memory".to_string()));
    assert!(close("the port").contains(&"kill port".to_string()));
    assert!(close("qqq zzz").is_empty());
    assert!(close("folder file drive disk").len() <= 3);
}

#[test]
fn empty_input_is_nothing() {
    let reg = reg();
    for line in ["", "   ", "?", "\"\""] {
        assert_eq!(understand::exact(&reg, line), None, "`{line}`");
        assert_eq!(understand::fuzzy(&reg, line), None, "`{line}`");
    }
    assert_eq!(understand::partial(&reg, ""), None);
}

#[test]
fn tab_completion_covers_the_new_groups() {
    use arkshell::editor::{complete, phrase_opening, CompletionSource};
    let reg = reg();
    let mut phrases: Vec<String> = Vec::new();
    for command in &reg.commands {
        phrases.push(command.name.clone());
        for pattern in &command.patterns {
            let opening = phrase_opening(pattern);
            if !opening.is_empty() {
                phrases.push(opening);
            }
        }
    }
    phrases.sort();
    phrases.dedup();
    let mut groups: Vec<String> = vec!["all".to_string()];
    groups.extend(reg.groups.iter().map(|g| g.id.clone()));
    groups.sort();
    groups.dedup();
    let source = CompletionSource {
        phrases,
        groups,
        folder: std::path::PathBuf::from("."),
        history: Vec::new(),
        history_timed: Vec::new(),
    };
    // A command from a 0.6.0 group completes by its opening words.
    let done = complete("mirror fold", 11, &source, false).expect("mirror folder completes");
    assert_eq!(done.line, "mirror folder ");
    let done = complete("battery hea", 11, &source, false).expect("battery health completes");
    assert!(
        done.line.starts_with("battery health"),
        "unexpected completion: {}",
        done.line
    );
    // A 0.6.0 group completes after `help`.
    let done = complete("help mainte", 11, &source, false).expect("maintenance group completes");
    assert_eq!(done.line, "help maintenance ");
    let done = complete("help clust", 10, &source, false).expect("cluster group completes");
    assert_eq!(done.line, "help cluster ");
    // 0.9.0 groups complete the same way, by command and by group.
    let done = complete("check windows hea", 17, &source, false).expect("health completes");
    assert!(
        done.line.starts_with("check windows health"),
        "{}",
        done.line
    );
    let done = complete("who is lock", 11, &source, false).expect("locking completes");
    assert!(done.line.starts_with("who is locking"), "{}", done.line);
    let done = complete("help devfl", 10, &source, false).expect("devflow group completes");
    assert_eq!(done.line, "help devflow ");
    let done = complete("help netse", 10, &source, false).expect("netsec group completes");
    assert_eq!(done.line, "help netsec ");
}
