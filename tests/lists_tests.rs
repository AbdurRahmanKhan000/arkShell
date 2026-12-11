//! The commands that are written entirely in the lists, the screen clear
//! that keeps the banner, and the cases in `tests/cases/`: for every such
//! command, what is typed, which command it must reach, and the exact
//! Windows line it sends.

use arkshell::registry::{PatTok, Registry, Risk, SlotKind};
use arkshell::shell::Session;
use arkshell::tools::FakeTools;
use arkshell::ui::ScriptIo;
use arkshell::understand::{self, Outcome};
use serde::Deserialize;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

fn reg() -> Registry {
    Registry::embedded().expect("the command lists are valid")
}

struct Played {
    output: String,
    log: Vec<String>,
}

impl Played {
    /// The lines that reached Windows (looking for a program is not one).
    fn sent(&self) -> Vec<&String> {
        self.log
            .iter()
            .filter(|l| l.starts_with("cmd: ") || l.starts_with("ps: ") || l.starts_with("admin: "))
            .collect()
    }
}

fn play_in(folder: &Path, tools: FakeTools, lines: &[&str]) -> Played {
    let log: Rc<RefCell<Vec<String>>> = tools.log.clone();
    let mut io = ScriptIo::new(lines);
    {
        let mut session = Session::new(&mut io, None, folder.to_path_buf()).unwrap();
        session.config.banner = false;
        session.tools = Box::new(tools);
        session.run();
    }
    let log = log.borrow().clone();
    Played {
        output: io.output,
        log,
    }
}

fn work_folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("arkshell-lists-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder.canonicalize().unwrap()
}

// ---------- clear keeps the banner ----------

fn session_output(banner: bool, setup: impl Fn(&mut ScriptIo), lines: &[&str]) -> String {
    let folder = work_folder("clear");
    let mut io = ScriptIo::new(lines);
    setup(&mut io);
    {
        let mut session = Session::new(&mut io, None, folder).unwrap();
        session.config.banner = banner;
        session.tools = Box::new(FakeTools::new());
        session.run();
    }
    io.output
}

const CLEAR: &str = "\x1b[2J\x1b[3J\x1b[H";

#[test]
fn every_way_to_clear_puts_the_banner_back() {
    for line in [
        "clear",
        "cls",
        "CLS",
        "clear screen",
        "please clear the screen",
        "clear the window",
        "clean screen",
        "Clear-Host",
        "cmd: cls",
        "ps: Clear-Host",
        "@cls",
    ] {
        let output = session_output(true, |_| {}, &["echo before", line]);
        let (before, after) = output
            .split_once(CLEAR)
            .unwrap_or_else(|| panic!("`{line}` did not clear the screen: {output}"));
        assert_eq!(output.matches(CLEAR).count(), 1, "{line}");
        // The banner was shown at the start, and again after the clear.
        for part in [before, after] {
            assert!(part.contains(arkshell::VERSION), "{line}: {part}");
            assert!(part.contains("to see what you can do"), "{line}: {part}");
        }
        // Nothing from before the clear is written again, and the banner
        // comes first: the prompt follows it.
        assert!(!after.contains("echo before"), "{line}");
        let banner_at = after.find("to see what you can do").unwrap();
        let prompt_at = after.rfind('>').unwrap();
        assert!(banner_at < prompt_at, "{line}: {after}");
    }
}

#[test]
fn the_banner_after_clear_shows_the_current_folder_and_theme() {
    let folder = work_folder("clear-folder");
    std::fs::create_dir_all(folder.join("Reports")).unwrap();
    let mut io = ScriptIo::new(&["cd Reports", "theme plain", "clear"]);
    io.colour = true;
    io.blocks = true;
    io.width = Some(120);
    {
        let mut session = Session::new(&mut io, None, folder.clone()).unwrap();
        session.tools = Box::new(FakeTools::new());
        session.run();
    }
    let (before, after) = io.output.split_once(CLEAR).expect("cleared");
    let shown = folder.join("Reports").display().to_string();
    assert!(!before[..before.find("cd Reports").unwrap()].contains(&shown));
    assert!(after.contains(&shown), "{after}");
    // The first banner used the colours of the start theme; after
    // `theme plain` the redrawn one has none.
    assert!(before.contains("\x1b["), "{before}");
    assert!(!after.contains("\x1b["), "{after:?}");
}

#[test]
fn clear_follows_the_window_like_the_start_banner() {
    // Each look must be the same at the start and after the clear.
    type Setup = fn(&mut ScriptIo);
    let looks: [(&str, Setup); 4] = [
        ("wide blocks", |io| {
            io.blocks = true;
            io.colour = true;
            io.width = Some(120);
        }),
        ("narrow", |io| {
            io.blocks = true;
            io.colour = true;
            io.width = Some(40);
        }),
        ("ascii", |io| {
            io.width = Some(120);
        }),
        ("unknown width", |_| {}),
    ];
    let mut seen = BTreeSet::new();
    for (name, setup) in looks {
        let output = session_output(true, setup, &["clear"]);
        let (before, after) = output.split_once(CLEAR).expect("cleared");
        // Everything before the first prompt line is the start banner.
        let typed = before.strip_suffix('\n').unwrap_or(before);
        let first_banner = &before[..=typed.rfind('\n').unwrap()];
        assert!(
            after.starts_with(first_banner),
            "{name}: the banner after clear differs from the start banner\n--- start\n{first_banner}\n--- after\n{after}"
        );
        seen.insert(first_banner.to_string());
    }
    // The looks really differ, so the comparison above means something.
    assert!(seen.len() >= 3, "{}", seen.len());
}

#[test]
fn with_the_banner_switched_off_clear_leaves_an_empty_screen() {
    for line in ["clear", "cls", "cmd: cls"] {
        let output = session_output(false, |_| {}, &[line]);
        let (_, after) = output.split_once(CLEAR).expect("cleared");
        assert!(!after.contains(arkshell::VERSION), "{line}: {after}");
        assert!(!after.contains("to see what you can do"), "{line}: {after}");
    }
    // Switched off during the session.
    let output = session_output(true, |_| {}, &["set banner to off", "clear"]);
    let (_, after) = output.split_once(CLEAR).expect("cleared");
    assert!(!after.contains("to see what you can do"), "{after}");
}

#[test]
fn a_line_that_only_starts_like_clear_is_not_a_clear() {
    for line in ["clear dns cache", "clear history", "clearing"] {
        let output = session_output(true, |_| {}, &[line, "no"]);
        assert!(!output.contains(CLEAR), "{line}");
    }
}

// ---------- the cases ----------

#[derive(Deserialize)]
struct CaseFile {
    case: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    #[serde(rename = "type")]
    typed: String,
    id: String,
    line: String,
}

fn all_cases() -> Vec<Case> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&folder)
        .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .collect();
    files.sort();
    let mut cases = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let parsed: CaseFile =
            toml::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        cases.extend(parsed.case);
    }
    cases
}

/// The line as the cases write it: the test folder is shown as `C:\Work`.
fn as_written(line: &str, folder: &Path) -> String {
    let prefix = format!("{}/", folder.display());
    line.replace(&prefix, "C:\\Work\\")
}

fn accepting_word(reg: &Registry, id: &str) -> String {
    let command = reg.find_by_id(id).unwrap();
    match command.risk {
        Risk::Critical => command.confirm_word.clone().unwrap(),
        _ => "yes".to_string(),
    }
}

#[test]
fn every_list_only_command_has_a_case() {
    let reg = reg();
    let covered: BTreeSet<String> = all_cases().into_iter().map(|c| c.id).collect();
    let missing: Vec<&str> = reg
        .commands
        .iter()
        .filter(|c| c.run.is_some() && !covered.contains(&c.id))
        .map(|c| c.id.as_str())
        .collect();
    assert!(missing.is_empty(), "no case for: {missing:?}");
    for id in &covered {
        let command = reg
            .find_by_id(id)
            .unwrap_or_else(|| panic!("a case names {id}, which is not a command"));
        assert!(command.run.is_some(), "{id} is not a list-only command");
    }
}

#[test]
fn every_case_reaches_its_command_and_sends_exactly_its_line() {
    let reg = reg();
    let folder = work_folder("cases");
    let mut failures = Vec::new();
    for case in all_cases() {
        let m = match understand::exact(&reg, &case.typed) {
            Some(Outcome::Run(m)) => m,
            other => {
                failures.push(format!(
                    "`{}` was not understood directly: {other:?}",
                    case.typed
                ));
                continue;
            }
        };
        let command = &reg.commands[m.index];
        if command.id != case.id {
            failures.push(format!(
                "`{}` reached {} instead of {}",
                case.typed, command.id, case.id
            ));
            continue;
        }
        // A blank that names an existing file gets one.
        for (name, value) in m.args.values() {
            if command.slot_kind(name) == SlotKind::Existing {
                std::fs::write(folder.join(value), "x").unwrap();
            }
        }
        let word = accepting_word(&reg, &case.id);
        let played = play_in(&folder, FakeTools::new(), &[&case.typed, &word]);
        let sent: Vec<String> = played
            .sent()
            .iter()
            .map(|l| as_written(l, &folder))
            .collect();
        if sent != [case.line.clone()] {
            failures.push(format!(
                "`{}` sent {sent:?}\n      expected [{:?}]\n      output: {}",
                case.typed, case.line, played.output
            ));
            continue;
        }
        let asked = played.output.contains("(yes/no)") || played.output.contains("to continue");
        if (command.risk != Risk::Safe) != asked {
            failures.push(format!(
                "`{}`: risk {:?} but asked = {asked}",
                case.typed, command.risk
            ));
        }
        if command.admin != case.line.starts_with("admin: ") {
            failures.push(format!("`{}`: admin flag and line disagree", case.typed));
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn every_risky_list_only_command_warns_and_does_nothing_when_refused() {
    let reg = reg();
    let folder = work_folder("refused");
    let mut checked = BTreeSet::new();
    for case in all_cases() {
        let command = reg.find_by_id(&case.id).unwrap().clone();
        if command.risk == Risk::Safe || !checked.insert(case.id.clone()) {
            continue;
        }
        if let Some(Outcome::Run(m)) = understand::exact(&reg, &case.typed) {
            for (name, value) in m.args.values() {
                if command.slot_kind(name) == SlotKind::Existing {
                    std::fs::write(folder.join(value), "x").unwrap();
                }
            }
        }
        // The warning of this command, up to its first blank.
        let warning = command.warning.clone().unwrap();
        let fixed = warning.split('{').next().unwrap().trim_end();
        let answers: &[&str] = match command.risk {
            // A wrong word, the right word in the wrong place, and yes.
            Risk::Critical => &["yes", "no", "wrong"],
            _ => &["no", "n", ""],
        };
        for answer in answers {
            let played = play_in(&folder, FakeTools::new(), &[&case.typed, answer]);
            assert!(
                played.sent().is_empty(),
                "{}: `{answer}` ran {:?}",
                case.id,
                played.log
            );
            assert!(
                played.output.contains(fixed),
                "{}: warning missing\n{}",
                case.id,
                played.output
            );
            // The exact Windows line is shown above the warning.
            let shown = case.line.split_once(": ").unwrap().1;
            let shown = shown
                .strip_prefix("powershell -NoLogo -NoProfile -Command \"")
                .and_then(|l| l.strip_suffix('"'))
                .unwrap_or(shown);
            let output = as_written(&played.output, &folder);
            let before_warning = &output[..output.find(fixed).unwrap()];
            assert!(
                before_warning.contains(shown),
                "{}: line not shown\n{output}",
                case.id
            );
            if command.admin {
                assert!(output.contains("administrator"), "{}: {output}", case.id);
            }
            if command.risk == Risk::Critical {
                let word = command.confirm_word.as_deref().unwrap();
                assert!(output.contains(word), "{}: {output}", case.id);
            }
        }
    }
    assert!(!checked.is_empty());
}

#[test]
fn a_missing_program_is_reported_before_anything_is_asked() {
    let reg = reg();
    let folder = work_folder("needs");
    let mut checked = 0;
    let mut seen = BTreeSet::new();
    for case in all_cases() {
        let command = reg.find_by_id(&case.id).unwrap();
        let Some(program) = command.needs.as_deref() else {
            continue;
        };
        if !seen.insert(case.id.clone()) {
            continue;
        }
        let played = play_in(
            &folder,
            FakeTools::new().without(program),
            &[&case.typed, "yes"],
        );
        assert!(played.sent().is_empty(), "{}: {:?}", case.id, played.log);
        let message = command.needs_message.as_deref().unwrap();
        assert!(
            played.output.contains(message),
            "{}: {}",
            case.id,
            played.output
        );
        assert!(!played.output.contains("(yes/no)"), "{}", case.id);
        checked += 1;
    }
    assert!(checked > 0);
}

// ---------- values can never add a command ----------

const ATTACKS: &[&str] = &[
    "x & calc",
    "x && calc",
    "x | calc",
    "x; calc",
    "x`calc`",
    "$(calc)",
    "x > C:\\out.txt",
    "x < in",
    "x\" & calc & \"",
    "x' ; calc ; '",
    "%COMSPEC%",
    "x ^& calc",
    "!x!",
    "-Force",
    "/s /q",
    "x\u{2019}; calc; \u{2018}",
    "x) ; (calc",
    "x\\",
    "..\\..\\x & calc",
];

/// True when a filled line keeps every typed value inside its own quotes
/// (or the blank accepts no dangerous character at all).
fn value_is_inert(line: &str, run: &str, via_cmd: bool) -> Result<(), String> {
    // Take away the fixed text of the line; what remains came from values.
    let mut rest = line;
    let mut values = Vec::new();
    let mut last = 0;
    let marks = arkshell::registry::line_slots(run);
    for (index, (start, end, _)) in marks.iter().enumerate() {
        let fixed = &run[last..*start];
        rest = rest.strip_prefix(fixed).ok_or("fixed text changed")?;
        let next_fixed = match marks.get(index + 1) {
            Some((next, _, _)) => &run[*end..*next],
            None => &run[*end..],
        };
        let quote = rest.chars().next().filter(|c| *c == '"' || *c == '\'');
        let value_end = if next_fixed.is_empty() {
            rest.len()
        } else if let Some(quote) = quote {
            // A quoted value ends at its first closing quote that the
            // fixed text follows (a doubled '' stays inside the value).
            let mut at = 1;
            loop {
                let close = at + rest[at..].find(quote).ok_or("a quote was not closed")?;
                if quote == '\'' && rest[close + 1..].starts_with('\'') {
                    at = close + 2;
                } else if rest[close + 1..].starts_with(next_fixed) {
                    break close + 1;
                } else {
                    at = close + 1;
                }
            }
        } else {
            // An unquoted value may hold spaces (a sum), so it normally ends
            // at the last place the fixed text fits. When a quoted value
            // follows directly, it ends where that quote opens.
            let before_quote = rest.find(next_fixed).filter(|at| {
                rest[at + next_fixed.len()..].starts_with(['"', '\''])
                    && marks.get(index + 1).is_some()
            });
            match before_quote {
                Some(at) => at,
                None => rest.rfind(next_fixed).ok_or("fixed text changed")?,
            }
        };
        values.push(&rest[..value_end]);
        rest = &rest[value_end..];
        last = *end;
    }
    for value in values {
        let quoted_cmd = value.len() >= 2 && value.starts_with('"') && value.ends_with('"');
        let quoted_ps = value.len() >= 2 && value.starts_with('\'') && value.ends_with('\'');
        if quoted_cmd {
            let inner = &value[1..value.len() - 1];
            let inner = inner.strip_suffix("\\\\").unwrap_or(inner);
            if inner.contains(['"', '%', '^', '!', '`']) || inner.ends_with('\\') {
                return Err(format!("unsafe inside double quotes: {value}"));
            }
        } else if quoted_ps {
            let inner = &value[1..value.len() - 1];
            if inner.replace("''", "").contains('\'') {
                return Err(format!("a single quote ends the value early: {value}"));
            }
            if via_cmd && inner.contains(['"', '%', '^', '!']) {
                return Err(format!("unsafe for an administrator window: {value}"));
            }
        } else if !value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || " .:_-+*/()%".contains(c))
        {
            return Err(format!(
                "an unquoted value with special characters: {value}"
            ));
        } else if value.contains(' ')
            && !value
                .chars()
                .all(|c| c.is_ascii_digit() || " .+-*/()%".contains(c))
        {
            return Err(format!("an unquoted value with a space: {value}"));
        }
    }
    Ok(())
}

#[test]
fn no_blank_of_any_list_only_command_lets_a_value_add_a_command() {
    let reg = reg();
    let folder = work_folder("attacks");
    let mut tried = 0;
    let mut accepted = 0;
    for command in reg.commands.iter().filter(|c| c.run.is_some()) {
        let run = command.run.as_deref().unwrap();
        let through_cmd = command.via == arkshell::registry::Shell::Cmd || command.admin;
        for (position, pattern) in command.parsed.iter().enumerate() {
            let blanks: Vec<&String> = pattern
                .iter()
                .filter_map(|t| match t {
                    PatTok::Slot(name) => Some(name),
                    PatTok::Lit(_) => None,
                })
                .collect();
            if blanks.is_empty() {
                continue;
            }
            for attack in ATTACKS {
                for target in &blanks {
                    let mut args = understand::Args::for_phrase(&command.patterns[position]);
                    for blank in &blanks {
                        args.set(blank, if blank == target { attack } else { "1" });
                    }
                    tried += 1;
                    let built =
                        arkshell::template::build_line(command, &args, &|typed| folder.join(typed));
                    if let Ok(line) = built {
                        accepted += 1;
                        if let Err(problem) = value_is_inert(&line, run, through_cmd) {
                            panic!(
                                "{} with <{target}> = {attack:?}: {problem}\n  line: {line}",
                                command.id
                            );
                        }
                    }
                }
            }
        }
    }
    assert!(tried > 100, "{tried}");
    // Some attacks are accepted as plain text between quotes; most are refused.
    assert!(accepted < tried);
}

#[test]
fn an_attack_typed_at_the_prompt_runs_nothing_extra() {
    let reg = reg();
    let folder = work_folder("typed-attacks");
    // The first case of every command with a blank, with its last word
    // replaced by an attack.
    let mut seen = BTreeSet::new();
    let mut tried = 0;
    for case in all_cases() {
        let command = reg.find_by_id(&case.id).unwrap();
        if command.all_slots().is_empty() || !seen.insert(case.id.clone()) {
            continue;
        }
        let Some((head, _)) = case.typed.rsplit_once(' ') else {
            continue;
        };
        for attack in [
            "x & calc",
            "x; calc",
            "$(calc)",
            "x | calc",
            "x\" & calc & \"",
            "x' ; calc ; '",
        ] {
            let typed = format!("{head} {attack}");
            let word = accepting_word(&reg, &case.id);
            let played = play_in(&folder, FakeTools::new(), &[&typed, &word]);
            tried += 1;
            for line in played.sent() {
                // Whatever was sent is one command of the lists, with the
                // attack held inside quotes.
                let body = line.split_once(": ").unwrap().1;
                let body = body
                    .strip_prefix("powershell -NoLogo -NoProfile -Command \"")
                    .and_then(|l| l.strip_suffix('"'))
                    .unwrap_or(body);
                let owner = reg.commands.iter().filter(|c| c.run.is_some()).find(|c| {
                    let through_cmd = c.via == arkshell::registry::Shell::Cmd || c.admin;
                    value_is_inert(body, c.run.as_deref().unwrap(), through_cmd).is_ok()
                });
                assert!(
                    owner.is_some(),
                    "`{typed}` sent a line no command owns: {line}"
                );
            }
        }
    }
    assert!(tried >= 6, "{tried}");
}

// ---------- how a list-only command behaves ----------

#[test]
fn the_result_of_the_windows_line_is_reported() {
    let reg = reg();
    let folder = work_folder("results");
    // A command with a `fail` text and one with a `done` text, taken from
    // the lists so that the test follows them.
    let safe_with = |wanted: fn(&arkshell::registry::CommandSpec) -> bool| {
        all_cases().into_iter().find(|c| {
            let command = reg.find_by_id(&c.id).unwrap();
            wanted(command)
                && command.risk == Risk::Safe
                && !command.admin
                && command.all_slots().is_empty()
        })
    };
    if let Some(case) = safe_with(|c| c.fail.is_some()) {
        let command = reg.find_by_id(&case.id).unwrap();
        let start = case.line.split_once(": ").unwrap().1;
        let played = play_in(
            &folder,
            FakeTools::new().answer(start, 1, ""),
            &[&case.typed],
        );
        assert!(
            played.output.contains(command.fail.as_deref().unwrap()),
            "{}",
            played.output
        );
    }
    if let Some(case) = safe_with(|c| c.done.is_some()) {
        let command = reg.find_by_id(&case.id).unwrap();
        let played = play_in(&folder, FakeTools::new(), &[&case.typed]);
        assert!(
            played.output.contains(command.done.as_deref().unwrap()),
            "{}",
            played.output
        );
    }
    // Without a fail text, the code Windows gave is reported plainly.
    let plain = safe_with(|c| c.fail.is_none()).expect("a safe command without a fail text");
    let start = plain.line.split_once(": ").unwrap().1;
    let played = play_in(
        &folder,
        FakeTools::new().answer(start, 3, ""),
        &[&plain.typed],
    );
    assert!(
        played
            .output
            .contains("Windows reported a problem (code 3)."),
        "{}",
        played.output
    );
}
