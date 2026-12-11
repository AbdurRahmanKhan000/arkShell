//! System: facts about this PC, variables, startup apps and services.

use super::Handler;
use crate::platform::{self, Battery};
use crate::shell::{CmdResult, Session};
use crate::tools::{parse_reg, reg_number, safe_in_quotes, RegKey, ToolError, ToolOutput};
use crate::ui::{self, Style};
use crate::understand::Args;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

pub const HANDLERS: &[Handler] = &[
    Handler {
        id: "system.system-info",
        run: system_info,
        preview: None,
    },
    Handler {
        id: "system.windows-version",
        run: windows_version,
        preview: None,
    },
    Handler {
        id: "system.uptime",
        run: uptime,
        preview: None,
    },
    Handler {
        id: "system.cpu",
        run: cpu,
        preview: None,
    },
    Handler {
        id: "system.memory",
        run: memory,
        preview: None,
    },
    Handler {
        id: "system.battery",
        run: battery,
        preview: None,
    },
    Handler {
        id: "system.who-am-i",
        run: who_am_i,
        preview: None,
    },
    Handler {
        id: "system.variables",
        run: variables,
        preview: None,
    },
    Handler {
        id: "system.set-variable",
        run: set_variable,
        preview: Some(set_variable_preview),
    },
    Handler {
        id: "system.startup-apps",
        run: startup_apps,
        preview: None,
    },
    Handler {
        id: "system.disable-startup-app",
        run: disable_startup_app,
        preview: Some(disable_startup_app_preview),
    },
    Handler {
        id: "system.services",
        run: services,
        preview: None,
    },
    Handler {
        id: "system.start-service",
        run: start_service,
        preview: Some(start_service_preview),
    },
    Handler {
        id: "system.stop-service",
        run: stop_service,
        preview: Some(stop_service_preview),
    },
    Handler {
        id: "system.restart-service",
        run: restart_service,
        preview: Some(restart_service_preview),
    },
];

fn tool_text(error: ToolError) -> String {
    error.to_string()
}

fn capture(s: &mut Session, program: &str, tail: &str) -> Result<ToolOutput, String> {
    s.tools.capture(program, tail).map_err(tool_text)
}

/// Reads one Registry key. A key that does not exist gives an empty key.
fn reg_key(s: &mut Session, path: &str) -> Result<RegKey, String> {
    let output = capture(s, "reg", &format!("query \"{path}\""))?;
    Ok(parse_reg(&output.text)
        .into_iter()
        .next()
        .unwrap_or_default())
}

fn fact(s: &mut Session, label: &str, value: &str) {
    s.say(&format!("{}  {value}", ui::fit(label, 14)));
}

// ---------- Windows version, system info ----------

const WINDOWS_KEY: &str = "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
const BIOS_KEY: &str = "HKLM\\HARDWARE\\DESCRIPTION\\System\\BIOS";
const PROCESSOR_KEY: &str = "HKLM\\HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0";

/// The Windows name, version and build, from the Registry values of
/// `CurrentVersion`. The Registry still says "Windows 10" on Windows 11,
/// so the name is decided by the build number: 22000 and later is 11.
pub fn windows_description(key: &RegKey) -> Option<(String, String, String)> {
    let build = key.get("CurrentBuild").or(key.get("CurrentBuildNumber"))?;
    let number: u32 = build.trim().parse().ok()?;
    let mut name = key.get("ProductName").unwrap_or("Windows").to_string();
    if number >= 22000 {
        name = name.replace("Windows 10", "Windows 11");
    }
    let version = key
        .get("DisplayVersion")
        .or(key.get("ReleaseId"))
        .unwrap_or("")
        .to_string();
    let build = match key.get("UBR").and_then(reg_number) {
        Some(update) => format!("{number}.{update}"),
        None => number.to_string(),
    };
    Some((name, version, build))
}

/// Makers leave placeholders in the model name; those are not shown.
pub fn real_model(text: &str) -> Option<&str> {
    let text = text.trim();
    let lower = text.to_lowercase();
    let placeholder = text.is_empty()
        || lower.contains("o.e.m")
        || lower == "system product name"
        || lower == "system manufacturer"
        || lower == "default string"
        || lower == "not applicable";
    (!placeholder).then_some(text)
}

fn system_type() -> String {
    match std::env::var("PROCESSOR_ARCHITECTURE")
        .unwrap_or_default()
        .to_uppercase()
        .as_str()
    {
        "AMD64" => "64-bit (x64)".to_string(),
        "ARM64" => "64-bit (ARM)".to_string(),
        "X86" => "32-bit".to_string(),
        "" => "not reported".to_string(),
        other => other.to_string(),
    }
}

fn windows_line(s: &mut Session) -> Result<String, String> {
    let key = reg_key(s, WINDOWS_KEY)?;
    let (name, version, build) = windows_description(&key)
        .ok_or_else(|| "Windows did not report its version.".to_string())?;
    Ok(if version.is_empty() {
        format!("{name}, build {build}")
    } else {
        format!("{name}, version {version}, build {build}")
    })
}

fn windows_version(s: &mut Session, _args: &Args) -> CmdResult {
    let line = windows_line(s)?;
    fact(s, "Windows", &line);
    fact(s, "System type", &system_type());
    Ok(())
}

fn processor_name(s: &mut Session) -> Result<String, String> {
    let key = reg_key(s, PROCESSOR_KEY)?;
    Ok(key
        .get("ProcessorNameString")
        .map(|n| n.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "not reported by this PC".to_string()))
}

fn system_info(s: &mut Session, _args: &Args) -> CmdResult {
    let windows = windows_line(s)?;
    let bios = reg_key(s, BIOS_KEY)?;
    let processor = processor_name(s)?;
    let maker = bios.get("SystemManufacturer").and_then(real_model);
    let model = bios.get("SystemProductName").and_then(real_model);
    s.blank();
    fact(
        s,
        "PC name",
        &std::env::var("COMPUTERNAME").unwrap_or_else(|_| "not reported".to_string()),
    );
    let model_text = match (maker, model) {
        (Some(maker), Some(model)) => format!("{maker} {model}"),
        (None, Some(model)) => model.to_string(),
        (Some(maker), None) => format!("{maker} (model not reported by this PC)"),
        (None, None) => "not reported by this PC".to_string(),
    };
    fact(s, "Model", &model_text);
    fact(s, "Windows", &windows);
    fact(s, "System type", &system_type());
    fact(
        s,
        "Processor",
        &format!(
            "{processor} ({} logical processors)",
            platform::processor_count()
        ),
    );
    if let Ok(memory) = platform::memory() {
        fact(
            s,
            "Memory",
            &format!("{} usable", ui::human_size(memory.total)),
        );
    }
    if let Ok(seconds) = platform::uptime_seconds() {
        fact(s, "Running for", &duration_words(seconds));
    }
    Ok(())
}

// ---------- uptime, cpu, memory, battery ----------

/// "2 days 3 hours 5 minutes".
pub fn duration_words(seconds: u64) -> String {
    let (days, hours, minutes) = (seconds / 86_400, seconds / 3600 % 24, seconds / 60 % 60);
    let mut parts = Vec::new();
    if days > 0 {
        parts.push(ui::plural(days, "day", "days"));
    }
    if hours > 0 {
        parts.push(ui::plural(hours, "hour", "hours"));
    }
    if minutes > 0 || parts.is_empty() {
        parts.push(if seconds < 60 {
            "less than a minute".to_string()
        } else {
            ui::plural(minutes, "minute", "minutes")
        });
    }
    parts.join(" ")
}

fn uptime(s: &mut Session, _args: &Args) -> CmdResult {
    let seconds = platform::uptime_seconds().map_err(|e| e.to_string())?;
    let started = platform::local_time(SystemTime::now() - Duration::from_secs(seconds));
    fact(s, "Running for", &duration_words(seconds));
    fact(s, "Started", &started.to_string());
    s.say_styled(
        Style::Dim,
        "With Fast Startup on, this counts from the last restart, not the last shutdown.",
    );
    Ok(())
}

/// The share of time the processors were busy between two readings.
pub fn busy_percent(before: (u64, u64), after: (u64, u64)) -> f64 {
    let idle = after.0.saturating_sub(before.0) as f64;
    let total = after.1.saturating_sub(before.1) as f64;
    if total <= 0.0 {
        return 0.0;
    }
    ((total - idle) / total * 100.0).clamp(0.0, 100.0)
}

fn cpu(s: &mut Session, _args: &Args) -> CmdResult {
    let name = processor_name(s)?;
    let before = platform::cpu_times().map_err(|e| e.to_string())?;
    std::thread::sleep(Duration::from_millis(1000));
    let after = platform::cpu_times().map_err(|e| e.to_string())?;
    fact(s, "Processor", &name);
    fact(
        s,
        "Logical",
        &format!("{} processors", platform::processor_count()),
    );
    fact(
        s,
        "Busy now",
        &format!(
            "{:.0}% (measured over one second)",
            busy_percent(before, after)
        ),
    );
    s.say_styled(Style::Dim, "To see which programs use it, type: top cpu");
    Ok(())
}

fn memory(s: &mut Session, _args: &Args) -> CmdResult {
    let memory = platform::memory().map_err(|e| e.to_string())?;
    let used = memory.total.saturating_sub(memory.available);
    let percent = (used * 100).checked_div(memory.total).unwrap_or(0);
    fact(s, "Usable memory", &ui::human_size(memory.total));
    fact(
        s,
        "In use",
        &format!("{} ({percent}%)", ui::human_size(used)),
    );
    fact(s, "Free", &ui::human_size(memory.available));
    s.say_styled(Style::Dim, "To see which programs use it, type: top memory");
    Ok(())
}

/// The battery state in one or two plain sentences.
pub fn battery_words(battery: &Battery) -> String {
    if !battery.present {
        return "This PC has no battery. It runs on mains power only.".to_string();
    }
    let level = match battery.percent {
        Some(percent) => format!("Battery: {percent}%"),
        None => "Battery: level not reported".to_string(),
    };
    let state = if battery.charging {
        ", charging"
    } else {
        match battery.plugged_in {
            Some(true) => ", plugged in",
            Some(false) => ", on battery",
            None => "",
        }
    };
    let time = match battery.seconds_left {
        Some(seconds) if battery.plugged_in != Some(true) => {
            format!("Time left: about {}.", duration_words(u64::from(seconds)))
        }
        _ if battery.plugged_in == Some(true) && battery.percent == Some(100) => {
            "Fully charged.".to_string()
        }
        _ => "Time left: not known yet.".to_string(),
    };
    format!("{level}{state}. {time}")
}

fn battery(s: &mut Session, _args: &Args) -> CmdResult {
    let battery = platform::battery().map_err(|e| e.to_string())?;
    s.say(&battery_words(&battery));
    Ok(())
}

// ---------- who am i ----------

/// The security identifier of the Administrators group on every Windows.
const ADMINISTRATORS_SID: &str = "S-1-5-32-544";

fn who_am_i(s: &mut Session, _args: &Args) -> CmdResult {
    let name = capture(s, "whoami", "")?;
    let groups = capture(s, "whoami", "/groups")?;
    let name = name.text.trim().to_string();
    if name.is_empty() {
        return Err("Windows did not report the signed-in user.".to_string());
    }
    fact(s, "User", &name);
    fact(
        s,
        "Account type",
        if groups.text.contains(ADMINISTRATORS_SID) {
            "administrator"
        } else {
            "standard user"
        },
    );
    fact(
        s,
        "This window",
        if platform::is_elevated() {
            "running with administrator rights"
        } else {
            "running with normal rights (commands that need more ask first)"
        },
    );
    Ok(())
}

// ---------- variables ----------

/// Variables Windows itself sets. They are not changed from the shell.
const WINDOWS_OWNED: &[&str] = &[
    "systemroot",
    "windir",
    "comspec",
    "pathext",
    "userprofile",
    "appdata",
    "localappdata",
    "temp",
    "tmp",
    "username",
    "userdomain",
    "computername",
    "homedrive",
    "homepath",
    "programfiles",
    "programfiles(x86)",
    "programdata",
    "systemdrive",
    "os",
    "number_of_processors",
];

/// Checks the name and value of `set variable`.
pub fn check_variable(name: &str, value: &str) -> Result<(), String> {
    let lower = name.to_lowercase();
    if lower == "path" {
        return Err("PATH is not changed with this command, because replacing it can stop programs from being found.".to_string());
    }
    if WINDOWS_OWNED.contains(&lower.as_str()) || lower.starts_with("processor_") {
        return Err(format!(
            "{name} is managed by Windows and is not changed from here."
        ));
    }
    let valid = !name.is_empty()
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !valid {
        return Err("A variable name may have letters, digits and underscores only, and must not start with a digit.".to_string());
    }
    if value.is_empty() {
        return Err("Please give a value after the word to.".to_string());
    }
    if value.chars().count() > 1024 {
        return Err("The value is longer than 1024 characters, which Windows would cut off. Nothing was changed.".to_string());
    }
    if !safe_in_quotes(value) || value.contains('%') {
        return Err("The value must not contain a double quote or a percent sign, and must not end with a backslash.".to_string());
    }
    Ok(())
}

fn variable_value(name: &str) -> Option<(String, String)> {
    std::env::vars().find(|(key, _)| key.eq_ignore_ascii_case(name))
}

fn variables(s: &mut Session, args: &Args) -> CmdResult {
    if let Some(name) = args.get("name") {
        let name = name.trim().trim_matches('%');
        return match variable_value(name) {
            Some((key, value)) => {
                s.say(&format!("{key} = {value}"));
                Ok(())
            }
            None => Err(format!("There is no variable named {name}.")),
        };
    }
    let mut all: Vec<(String, String)> = std::env::vars().collect();
    all.sort_by_key(|(key, _)| key.to_lowercase());
    s.blank();
    for (key, value) in &all {
        s.say(&format!(
            "{} = {}",
            s.paint(Style::Accent, key),
            ui::fit(value, 80).trim_end()
        ));
    }
    s.blank();
    s.say_styled(
        Style::Dim,
        &format!(
            "{} Long values are shortened; type variable <name> to see one in full.",
            ui::plural(all.len() as u64, "variable.", "variables.")
        ),
    );
    Ok(())
}

fn variable_parts(args: &Args) -> Result<(String, String), String> {
    let name = args.get("name").unwrap_or_default().trim().to_string();
    let value = args
        .get("value")
        .unwrap_or_default()
        .trim()
        .trim_matches('"')
        .to_string();
    check_variable(&name, &value)?;
    Ok((name, value))
}

fn set_variable_preview(_s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let (name, value) = variable_parts(args)?;
    Ok(Some(match variable_value(&name) {
        Some((_, current)) => format!("Current value: {current}. New value: {value}"),
        None => format!("This variable does not exist yet. New value: {value}"),
    }))
}

fn set_variable(s: &mut Session, args: &Args) -> CmdResult {
    let (name, value) = variable_parts(args)?;
    let output = capture(s, "setx", &format!("{name} \"{value}\""))?;
    if output.code != 0 {
        return Err("Windows did not save the variable. Nothing was changed.".to_string());
    }
    // The shell is single-threaded here; its own copy follows at once.
    std::env::set_var(&name, &value);
    s.say_styled(
        Style::Good,
        &format!("{name} was saved for your user account."),
    );
    s.say_styled(
        Style::Dim,
        "Programs that are already open keep the old value until they are started again.",
    );
    Ok(())
}

// ---------- startup apps ----------

/// Where Windows keeps the programs that start at sign-in:
/// `(Run key, the key with the on/off switch, applies to all users)`.
const RUN_KEYS: &[(&str, &str, bool)] = &[
    (
        "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run",
        "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run",
        false,
    ),
    (
        "HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Run",
        "HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run",
        true,
    ),
    (
        "HKLM\\Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run",
        "HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run32",
        true,
    ),
];
const FOLDER_SWITCH_USER: &str =
    "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\StartupFolder";
const FOLDER_SWITCH_ALL: &str =
    "HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\StartupFolder";
/// The value Task Manager writes when an entry is switched off.
pub const DISABLED_VALUE: &str = "030000000000000000000000";

/// A program that starts when the user signs in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupEntry {
    /// The name of the Registry value, or the file name in a Startup folder.
    pub name: String,
    /// What is started.
    pub command: String,
    pub all_users: bool,
    pub enabled: bool,
    /// The key that holds the on/off switch of this entry.
    pub switch_key: String,
}

/// The switch of Task Manager: the entry is off when the first byte of
/// its value is odd (03), on when it is even (02) or when there is none.
pub fn switch_is_on(switches: &RegKey, name: &str) -> bool {
    switches
        .get(name)
        .and_then(|data| u8::from_str_radix(data.get(..2)?, 16).ok())
        .is_none_or(|first| first & 1 == 0)
}

/// The entries of one Run key.
pub fn run_entries(
    run: &RegKey,
    switches: &RegKey,
    switch_key: &str,
    all_users: bool,
) -> Vec<StartupEntry> {
    run.values
        .iter()
        .filter(|(name, _, command)| name != "(Default)" && !command.trim().is_empty())
        .map(|(name, _, command)| StartupEntry {
            name: name.clone(),
            command: command.clone(),
            all_users,
            enabled: switch_is_on(switches, name),
            switch_key: switch_key.to_string(),
        })
        .collect()
}

fn startup_folders() -> Vec<(PathBuf, &'static str, bool)> {
    let mut folders = Vec::new();
    for (variable, switch, all_users) in [
        ("APPDATA", FOLDER_SWITCH_USER, false),
        ("ProgramData", FOLDER_SWITCH_ALL, true),
    ] {
        if let Some(base) = std::env::var_os(variable).filter(|v| !v.is_empty()) {
            folders.push((
                PathBuf::from(base).join("Microsoft\\Windows\\Start Menu\\Programs\\Startup"),
                switch,
                all_users,
            ));
        }
    }
    folders
}

fn startup_entries(s: &mut Session) -> Result<Vec<StartupEntry>, String> {
    let mut entries = Vec::new();
    for (run, switch, all_users) in RUN_KEYS {
        let run_key = reg_key(s, run)?;
        let switches = reg_key(s, switch)?;
        entries.extend(run_entries(&run_key, &switches, switch, *all_users));
    }
    for (folder, switch, all_users) in startup_folders() {
        let Ok(files) = std::fs::read_dir(&folder) else {
            continue;
        };
        let switches = reg_key(s, switch)?;
        for file in files.flatten() {
            let name = file.file_name().to_string_lossy().into_owned();
            if name.eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            entries.push(StartupEntry {
                enabled: switch_is_on(&switches, &name),
                command: file.path().display().to_string(),
                name,
                all_users,
                switch_key: switch.to_string(),
            });
        }
    }
    entries.sort_by_key(|e| e.name.to_lowercase());
    Ok(entries)
}

fn scope(entry: &StartupEntry) -> &'static str {
    if entry.all_users {
        "all users"
    } else {
        "this user"
    }
}

fn startup_apps(s: &mut Session, _args: &Args) -> CmdResult {
    let entries = startup_entries(s)?;
    if entries.is_empty() {
        s.say("No startup apps were found for this PC.");
    } else {
        s.blank();
        s.say_styled(
            Style::Dim,
            &format!("{}  {}  Scope", ui::fit("Name", 36), ui::fit("State", 8)),
        );
        for entry in &entries {
            let state = if entry.enabled {
                s.paint(Style::Good, &ui::fit("enabled", 8))
            } else {
                s.paint(Style::Dim, &ui::fit("disabled", 8))
            };
            s.say(&format!(
                "{}  {state}  {}",
                ui::fit(&entry.name, 36),
                scope(entry)
            ));
        }
        s.blank();
    }
    s.say_styled(
        Style::Dim,
        "Some Store apps manage their own startup and appear only in Settings > Apps > Startup.",
    );
    Ok(())
}

/// Finds the one startup entry a typed name means. Never guesses.
pub fn pick_startup<'a>(
    entries: &'a [StartupEntry],
    typed: &str,
) -> Result<&'a StartupEntry, String> {
    let typed = typed.trim().trim_matches('"');
    if entries.is_empty() {
        return Err("No startup apps were found for this PC.".to_string());
    }
    let lower = typed.to_lowercase();
    let exact: Vec<&StartupEntry> = entries
        .iter()
        .filter(|e| e.name.to_lowercase() == lower)
        .collect();
    let found = if exact.is_empty() {
        entries
            .iter()
            .filter(|e| !lower.is_empty() && e.name.to_lowercase().contains(&lower))
            .collect()
    } else {
        exact
    };
    let names = |list: &[&StartupEntry]| {
        list.iter()
            .map(|e| e.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    match found.as_slice() {
        [only] => Ok(only),
        [] => Err(format!(
            "No startup app matches \"{typed}\". The startup apps are: {}.",
            names(&entries.iter().collect::<Vec<_>>())
        )),
        several => Err(format!(
            "Several startup apps match \"{typed}\": {}. Type the full name of the one you mean.",
            names(several)
        )),
    }
}

/// The Windows command that switches a startup entry off, exactly as
/// Task Manager does. The entry itself is kept, so it can be enabled again.
pub fn disable_command(entry: &StartupEntry) -> String {
    format!(
        "reg add \"{}\" /v \"{}\" /t REG_BINARY /d {DISABLED_VALUE} /f",
        entry.switch_key, entry.name
    )
}

fn startup_target(s: &mut Session, args: &Args) -> Result<StartupEntry, String> {
    let entries = startup_entries(s)?;
    let entry = pick_startup(&entries, args.get("name").unwrap_or_default())?.clone();
    if !entry.enabled {
        return Err(format!("{} is already disabled.", entry.name));
    }
    if !safe_in_quotes(&entry.name) {
        return Err(format!(
            "{} has a name this command cannot handle. Use Task Manager > Startup apps instead.",
            entry.name
        ));
    }
    Ok(entry)
}

fn disable_startup_app_preview(s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let entry = startup_target(s, args)?;
    let mut detail = format!(
        "Startup app: {} ({}). It starts: {}",
        entry.name,
        scope(&entry),
        entry.command
    );
    if entry.all_users && !platform::is_elevated() {
        detail.push_str(
            ". This entry applies to all users, so Windows will ask for administrator permission",
        );
    }
    s.picked = Some(entry.name.clone());
    Ok(Some(detail))
}

fn disable_startup_app(s: &mut Session, args: &Args) -> CmdResult {
    let entry = startup_target(s, args)?;
    if s.picked.as_deref() != Some(entry.name.as_str()) {
        return Err("The startup apps changed in the meantime. Nothing was changed.".to_string());
    }
    let line = disable_command(&entry);
    if entry.all_users && !platform::is_elevated() {
        let folder = s.folder.clone();
        s.tools.elevated(&line, &folder).map_err(tool_text)?;
        s.say_styled(
            Style::Good,
            &format!(
                "{} is being disabled in a separate administrator window. Type startup apps to check.",
                entry.name
            ),
        );
    } else {
        let (program, tail) = line.split_once(' ').unwrap_or((&line, ""));
        let output = capture(s, program, tail)?;
        if output.code != 0 {
            return Err(
                "Windows did not allow this change. This PC may be managed by an organisation."
                    .to_string(),
            );
        }
        s.say_styled(
            Style::Good,
            &format!("{} will no longer start when you sign in.", entry.name),
        );
    }
    s.say_styled(
        Style::Dim,
        "To turn it on again, open Task Manager > Startup apps.",
    );
    Ok(())
}

// ---------- services ----------

/// A Windows service as `sc query` reports it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Service {
    /// The short name, for example `Spooler`.
    pub name: String,
    /// The name people see, for example `Print Spooler`.
    pub display: String,
    /// The state number of Windows: 1 stopped, 4 running, others in between.
    pub state: u32,
    pub stoppable: bool,
}

impl Service {
    pub fn state_word(&self) -> &'static str {
        match self.state {
            1 => "stopped",
            2 => "starting",
            3 => "stopping",
            4 => "running",
            5 => "continuing",
            6 => "pausing",
            7 => "paused",
            _ => "unknown",
        }
    }
}

/// Reads the blocks printed by `sc query` and `sc enumdepend`.
pub fn parse_services(text: &str) -> Vec<Service> {
    let mut services: Vec<Service> = Vec::new();
    for line in text.lines().map(crate::tools::clean_line) {
        let Some((label, value)) = line.split_once(':') else {
            // The line after STATE lists what the service accepts.
            if let Some(service) = services.last_mut() {
                let flags = line.trim();
                if flags.starts_with('(') && flags.contains("STOPPABLE") {
                    service.stoppable = !flags.contains("NOT_STOPPABLE");
                }
            }
            continue;
        };
        let (label, value) = (label.trim(), value.trim());
        match label {
            "SERVICE_NAME" => services.push(Service {
                name: value.to_string(),
                ..Service::default()
            }),
            "DISPLAY_NAME" => {
                if let Some(service) = services.last_mut() {
                    service.display = value.to_string();
                }
            }
            "STATE" => {
                if let Some(service) = services.last_mut() {
                    service.state = value
                        .split_whitespace()
                        .next()
                        .and_then(|n| n.parse().ok())
                        .unwrap_or(0);
                }
            }
            _ => {}
        }
    }
    services
}

/// The startup type from `sc qc`: 2 automatic, 3 manual, 4 disabled.
pub fn parse_start_type(text: &str) -> Option<u32> {
    text.lines().find_map(|line| {
        let (label, value) = line.split_once(':')?;
        (label.trim() == "START_TYPE")
            .then(|| value.split_whitespace().next()?.parse().ok())
            .flatten()
    })
}

fn start_type_word(kind: Option<u32>) -> &'static str {
    match kind {
        Some(0) | Some(1) => "started by Windows itself",
        Some(2) => "automatic",
        Some(3) => "manual",
        Some(4) => "disabled",
        _ => "not reported",
    }
}

/// Services Windows needs to keep running. They are never stopped here.
pub const NEEDED_SERVICES: &[&str] = &[
    "rpcss",
    "rpceptmapper",
    "dcomlaunch",
    "lsm",
    "samss",
    "power",
    "plugplay",
    "brokerinfrastructure",
    "coremessagingregistrar",
    "systemeventsbroker",
    "schedule",
    "profsvc",
    "gpsvc",
    "usermanager",
    "eventlog",
    "cryptsvc",
    "winmgmt",
    "bfe",
    "mpssvc",
    "windefend",
    "wscsvc",
    "trustedinstaller",
];

fn all_services(s: &mut Session) -> Result<Vec<Service>, String> {
    let output = capture(s, "sc", "query type= service state= all")?;
    let services = parse_services(&output.text);
    if services.is_empty() {
        return Err("Windows did not report its services.".to_string());
    }
    Ok(services)
}

/// Finds the one service a typed name means: the short name or the name
/// people see, in any letter case. Never guesses between several.
pub fn pick_service<'a>(services: &'a [Service], typed: &str) -> Result<&'a Service, String> {
    let typed = typed.trim().trim_matches('"');
    let lower = typed.to_lowercase();
    if let Some(service) = services
        .iter()
        .find(|v| v.name.to_lowercase() == lower || v.display.to_lowercase() == lower)
    {
        return Ok(service);
    }
    let close: Vec<&Service> = services
        .iter()
        .filter(|v| !lower.is_empty() && v.display.to_lowercase().contains(&lower))
        .collect();
    match close.as_slice() {
        [only] => Ok(only),
        [] => Err(format!(
            "No service named \"{typed}\" was found. Type services to see the names."
        )),
        several => Err(format!(
            "Several services match \"{typed}\": {}. Type the short name of the one you mean.",
            several
                .iter()
                .take(8)
                .map(|v| format!("{} ({})", v.name, v.display))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

fn services(s: &mut Session, args: &Args) -> CmdResult {
    let all = all_services(s)?;
    if let Some(typed) = args.get("name") {
        let service = pick_service(&all, typed)?.clone();
        let kind = parse_start_type(&capture(s, "sc", &format!("qc \"{}\"", service.name))?.text);
        let description = capture(s, "sc", &format!("qdescription \"{}\"", service.name))
            .ok()
            .and_then(|o| {
                o.text
                    .split_once("DESCRIPTION:")
                    .map(|(_, text)| text.split_whitespace().collect::<Vec<_>>().join(" "))
            })
            .filter(|d| !d.is_empty());
        fact(
            s,
            "Service",
            &format!("{} ({})", service.display, service.name),
        );
        fact(s, "State", service.state_word());
        fact(s, "Startup", start_type_word(kind));
        if let Some(description) = description {
            fact(s, "Description", &description);
        }
        return Ok(());
    }
    let everything = args.phrase_has("all");
    let mut shown: Vec<&Service> = all.iter().filter(|v| everything || v.state == 4).collect();
    shown.sort_by_key(|v| v.name.to_lowercase());
    s.blank();
    s.say_styled(
        Style::Dim,
        &format!(
            "{}  {}  Display name",
            ui::fit("Name", 30),
            ui::fit("State", 8)
        ),
    );
    for service in &shown {
        s.say(&format!(
            "{}  {}  {}",
            ui::fit(&service.name, 30),
            ui::fit(service.state_word(), 8),
            service.display
        ));
    }
    s.blank();
    let note = if everything {
        format!("{}.", ui::plural(shown.len() as u64, "service", "services"))
    } else {
        format!(
            "{} of {}. Type all services to see the stopped ones too.",
            ui::plural(shown.len() as u64, "running service", "running services"),
            all.len()
        )
    };
    s.say_styled(Style::Dim, &note);
    Ok(())
}

fn service_target(s: &mut Session, args: &Args) -> Result<Service, String> {
    let all = all_services(s)?;
    let service = pick_service(&all, args.get("name").unwrap_or_default())?.clone();
    if !safe_in_quotes(&service.name) {
        return Err("That service has a name this command cannot handle.".to_string());
    }
    Ok(service)
}

fn start_service_preview(s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let service = service_target(s, args)?;
    if service.state == 4 {
        return Err(format!("{} is already running.", service.display));
    }
    let kind = parse_start_type(&capture(s, "sc", &format!("qc \"{}\"", service.name))?.text);
    if kind == Some(4) {
        return Err(format!(
            "{} is disabled in Windows. Its startup type must be changed first, which this command does not do.",
            service.display
        ));
    }
    let detail = format!(
        "Service: {} ({}), now {}, startup type {}.",
        service.display,
        service.name,
        service.state_word(),
        start_type_word(kind)
    );
    s.picked = Some(service.name);
    Ok(Some(detail))
}

fn stop_service_preview(s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let service = service_target(s, args)?;
    if NEEDED_SERVICES.contains(&service.name.to_lowercase().as_str()) {
        return Err(format!(
            "{} ({}) is not stopped here: Windows needs this service to keep running.",
            service.display, service.name
        ));
    }
    if service.state == 1 {
        return Err(format!("{} is already stopped.", service.display));
    }
    if !service.stoppable {
        return Err(format!(
            "Windows reports that {} cannot be stopped while it is running.",
            service.display
        ));
    }
    let dependents: Vec<String> =
        parse_services(&capture(s, "sc", &format!("enumdepend \"{}\"", service.name))?.text)
            .into_iter()
            .filter(|d| d.state != 1)
            .map(|d| {
                if d.display.is_empty() {
                    d.name
                } else {
                    d.display
                }
            })
            .collect();
    let mut detail = format!(
        "Service: {} ({}), now {}.",
        service.display,
        service.name,
        service.state_word()
    );
    if !dependents.is_empty() {
        detail.push_str(&format!(
            " These depend on it and are affected too: {}.",
            dependents.join(", ")
        ));
    }
    s.picked = Some(service.name);
    Ok(Some(detail))
}

/// Starts or stops the picked service and reports what really happened.
fn change_service(s: &mut Session, verb: &str, wanted: u32) -> CmdResult {
    let Some(name) = s.picked.clone() else {
        return Err("The service could not be found again. Nothing was changed.".to_string());
    };
    let line = format!("sc {verb} \"{name}\"");
    if platform::is_elevated() {
        capture(s, "sc", &format!("{verb} \"{name}\""))?;
    } else {
        let folder = s.folder.clone();
        s.tools.elevated(&line, &folder).map_err(tool_text)?;
    }
    // The permission window and the service both take a moment.
    let mut state = 0;
    for _ in 0..40 {
        s.tools.pause(500);
        let output = capture(s, "sc", &format!("query \"{name}\""))?;
        state = parse_services(&output.text)
            .first()
            .map(|v| v.state)
            .unwrap_or(0);
        if state == wanted {
            break;
        }
    }
    if state == wanted {
        let word = if wanted == 4 { "running" } else { "stopped" };
        s.say_styled(Style::Good, &format!("{name} is now {word}."));
        Ok(())
    } else {
        Err(format!(
            "{name} did not change. If you declined the Windows permission window, or this account is not an administrator, nothing was changed."
        ))
    }
}

/// The process number of a service, from `sc queryex`. A restarted
/// service runs in a new process, so the number shows a real restart.
pub fn parse_service_pid(text: &str) -> Option<u32> {
    text.lines().find_map(|line| {
        let (label, value) = line.split_once(':')?;
        (label.trim() == "PID")
            .then(|| value.trim().parse().ok())
            .flatten()
    })
}

fn service_pid(s: &mut Session, name: &str) -> Option<u32> {
    capture(s, "sc", &format!("queryex \"{name}\""))
        .ok()
        .and_then(|output| parse_service_pid(&output.text))
}

fn restart_service_preview(s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let service = service_target(s, args)?;
    if service.state == 1 {
        return Err(format!(
            "{} is stopped, so there is nothing to restart. Type start service {} to start it.",
            service.display, service.name
        ));
    }
    // The same checks as for stopping; the service name is kept.
    stop_service_preview(s, args)
        .map_err(|message| message.replace("is not stopped here", "is not restarted here"))
}

/// Stops the picked service and starts it again: one permission window.
fn restart_service(s: &mut Session, _args: &Args) -> CmdResult {
    let Some(name) = s.picked.clone() else {
        return Err("The service could not be found again. Nothing was changed.".to_string());
    };
    let before = service_pid(s, &name);
    let state_of = |s: &mut Session| -> Result<u32, String> {
        let output = capture(s, "sc", &format!("query \"{name}\""))?;
        Ok(parse_services(&output.text)
            .first()
            .map(|v| v.state)
            .unwrap_or(0))
    };
    if platform::is_elevated() {
        capture(s, "sc", &format!("stop \"{name}\""))?;
        let mut stopped = false;
        for _ in 0..40 {
            s.tools.pause(500);
            if state_of(s)? == 1 {
                stopped = true;
                break;
            }
        }
        if !stopped {
            return Err(format!(
                "{name} did not stop in time, so it was not started again. Type services {name} to see its state."
            ));
        }
        capture(s, "sc", &format!("start \"{name}\""))?;
    } else {
        // `net stop` waits until the service has stopped; `&&` starts it
        // again only when stopping worked.
        let line = format!("net stop \"{name}\" /y && net start \"{name}\"");
        let folder = s.folder.clone();
        s.tools.elevated(&line, &folder).map_err(tool_text)?;
    }
    for _ in 0..60 {
        s.tools.pause(500);
        if state_of(s)? == 4 {
            let after = service_pid(s, &name);
            if after.is_some() && after != before {
                s.say_styled(
                    Style::Good,
                    &format!("{name} was restarted and is running."),
                );
                return Ok(());
            }
        }
    }
    if state_of(s)? == 4 {
        Err(format!(
            "{name} is running, but a restart could not be confirmed. If you declined the Windows permission window, or this account is not an administrator, nothing was changed."
        ))
    } else {
        Err(format!(
            "{name} is not running now. Type start service {name} to start it, or look at the administrator window for the reason."
        ))
    }
}

fn start_service(s: &mut Session, _args: &Args) -> CmdResult {
    change_service(s, "start", 4)
}

fn stop_service(s: &mut Session, _args: &Args) -> CmdResult {
    change_service(s, "stop", 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(values: &[(&str, &str, &str)]) -> RegKey {
        RegKey {
            path: "HKEY_LOCAL_MACHINE\\X".to_string(),
            values: values
                .iter()
                .map(|(n, k, d)| (n.to_string(), k.to_string(), d.to_string()))
                .collect(),
        }
    }

    #[test]
    fn windows_11_is_recognised_by_its_build_number() {
        let eleven = key(&[
            ("ProductName", "REG_SZ", "Windows 10 Pro"),
            ("DisplayVersion", "REG_SZ", "24H2"),
            ("CurrentBuild", "REG_SZ", "26100"),
            ("UBR", "REG_DWORD", "0x9d0"),
        ]);
        assert_eq!(
            windows_description(&eleven),
            Some((
                "Windows 11 Pro".to_string(),
                "24H2".to_string(),
                "26100.2512".to_string()
            ))
        );
        let ten = key(&[
            ("ProductName", "REG_SZ", "Windows 10 Home"),
            ("DisplayVersion", "REG_SZ", "22H2"),
            ("CurrentBuild", "REG_SZ", "19045"),
        ]);
        assert_eq!(
            windows_description(&ten),
            Some((
                "Windows 10 Home".to_string(),
                "22H2".to_string(),
                "19045".to_string()
            ))
        );
        assert_eq!(windows_description(&key(&[])), None);
    }

    #[test]
    fn placeholder_model_names_are_not_shown() {
        assert_eq!(real_model("To be filled by O.E.M."), None);
        assert_eq!(real_model("System Product Name"), None);
        assert_eq!(real_model("  "), None);
        assert_eq!(real_model("Latitude 5420"), Some("Latitude 5420"));
    }

    #[test]
    fn durations_and_processor_load_read_naturally() {
        assert_eq!(duration_words(30), "less than a minute");
        assert_eq!(duration_words(60), "1 minute");
        assert_eq!(duration_words(3 * 3600), "3 hours");
        assert_eq!(
            duration_words(2 * 86_400 + 3 * 3600 + 5 * 60),
            "2 days 3 hours 5 minutes"
        );
        assert_eq!(busy_percent((100, 1000), (150, 1200)), 75.0);
        assert_eq!(busy_percent((0, 0), (0, 0)), 0.0);
        assert_eq!(busy_percent((0, 0), (500, 100)), 0.0);
    }

    #[test]
    fn the_battery_is_described_in_plain_words() {
        let none = platform::battery_from_status(1, 128, 255, u32::MAX);
        assert_eq!(
            battery_words(&none),
            "This PC has no battery. It runs on mains power only."
        );
        let charging = platform::battery_from_status(1, 8, 76, u32::MAX);
        assert_eq!(
            battery_words(&charging),
            "Battery: 76%, charging. Time left: not known yet."
        );
        let on_battery = platform::battery_from_status(0, 0, 50, 5400);
        assert_eq!(
            battery_words(&on_battery),
            "Battery: 50%, on battery. Time left: about 1 hour 30 minutes."
        );
        let full = platform::battery_from_status(1, 0, 100, u32::MAX);
        assert_eq!(
            battery_words(&full),
            "Battery: 100%, plugged in. Fully charged."
        );
    }

    #[test]
    fn variables_windows_owns_are_refused() {
        assert!(check_variable("EDITOR", "notepad").is_ok());
        assert!(check_variable("JAVA_HOME", "C:\\Program Files\\Java\\jdk-21").is_ok());
        for name in ["PATH", "Path", "path"] {
            assert!(check_variable(name, "x")
                .unwrap_err()
                .starts_with("PATH is not changed"));
        }
        for name in [
            "TEMP",
            "SystemRoot",
            "USERNAME",
            "PROCESSOR_ARCHITECTURE",
            "ComSpec",
        ] {
            assert!(
                check_variable(name, "x")
                    .unwrap_err()
                    .contains("managed by Windows"),
                "{name}"
            );
        }
        for name in ["MY VAR", "A=B", "1ST", "", "a&b"] {
            assert!(check_variable(name, "x").is_err(), "{name}");
        }
        assert!(check_variable("OK", "").is_err());
        assert!(check_variable("OK", "a\"b").is_err());
        assert!(check_variable("OK", "%PATH%;x").is_err());
        assert!(check_variable("OK", &"x".repeat(1025)).is_err());
        assert!(check_variable("OK", &"x".repeat(1024)).is_ok());
    }

    fn entries() -> Vec<StartupEntry> {
        let run = key(&[
            (
                "Spotify",
                "REG_SZ",
                "\"C:\\Users\\Ali\\AppData\\Roaming\\Spotify\\Spotify.exe\" --autostart",
            ),
            (
                "OneDrive",
                "REG_EXPAND_SZ",
                "\"C:\\Program Files\\Microsoft OneDrive\\OneDrive.exe\" /background",
            ),
            ("OneDriveSetup", "REG_SZ", "C:\\Windows\\OneDriveSetup.exe"),
            ("(Default)", "REG_SZ", ""),
        ]);
        let switches = key(&[
            ("Spotify", "REG_BINARY", "020000000000000000000000"),
            ("OneDrive", "REG_BINARY", "0300000052A1B2C3D4E5F601"),
        ]);
        run_entries(&run, &switches, RUN_KEYS[0].1, false)
    }

    #[test]
    fn startup_entries_carry_the_switch_of_task_manager() {
        let entries = entries();
        assert_eq!(entries.len(), 3);
        assert!(entries[0].enabled, "02 is on");
        assert!(!entries[1].enabled, "03 is off");
        assert!(entries[2].enabled, "no switch is on");
        assert_eq!(pick_startup(&entries, "spotify").unwrap().name, "Spotify");
        // The exact name wins over a longer name that contains it.
        assert_eq!(pick_startup(&entries, "onedrive").unwrap().name, "OneDrive");
        let several = pick_startup(&entries, "one").unwrap_err();
        assert!(several.contains("OneDrive, OneDriveSetup"), "{several}");
        let none = pick_startup(&entries, "steam").unwrap_err();
        assert!(none.contains("Spotify, OneDrive, OneDriveSetup"), "{none}");
        assert!(pick_startup(&[], "x")
            .unwrap_err()
            .contains("No startup apps"));
        assert_eq!(
            disable_command(&entries[0]),
            "reg add \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run\" /v \"Spotify\" /t REG_BINARY /d 030000000000000000000000 /f"
        );
    }

    const SC_QUERY: &str = "\r\nSERVICE_NAME: Spooler\r\nDISPLAY_NAME: Print Spooler\r\n        TYPE               : 110  WIN32_OWN_PROCESS  (interactive)\r\n        STATE              : 4  RUNNING \r\n                                (STOPPABLE, NOT_PAUSABLE, IGNORES_SHUTDOWN)\r\n        WIN32_EXIT_CODE    : 0  (0x0)\r\n\r\nSERVICE_NAME: RpcSs\r\nDISPLAY_NAME: Remote Procedure Call (RPC)\r\n        TYPE               : 20  WIN32_SHARE_PROCESS  \r\n        STATE              : 4  RUNNING \r\n                                (NOT_STOPPABLE, NOT_PAUSABLE, IGNORES_SHUTDOWN)\r\n\r\nSERVICE_NAME: Fax\r\nDISPLAY_NAME: Fax\r\n        TYPE               : 10  WIN32_OWN_PROCESS  \r\n        STATE              : 1  STOPPED \r\n        WIN32_EXIT_CODE    : 1077  (0x435)\r\n\r\nSERVICE_NAME: PrintNotify\r\nDISPLAY_NAME: Printer Extensions and Notifications\r\n        STATE              : 1  STOPPED \r\n";

    #[test]
    fn services_are_read_and_found_by_either_name() {
        let services = parse_services(SC_QUERY);
        assert_eq!(services.len(), 4);
        assert_eq!(
            services[0],
            Service {
                name: "Spooler".to_string(),
                display: "Print Spooler".to_string(),
                state: 4,
                stoppable: true
            }
        );
        assert!(!services[1].stoppable);
        assert_eq!(services[2].state_word(), "stopped");
        assert_eq!(pick_service(&services, "spooler").unwrap().name, "Spooler");
        assert_eq!(
            pick_service(&services, "Print Spooler").unwrap().name,
            "Spooler"
        );
        assert_eq!(
            pick_service(&services, "remote procedure").unwrap().name,
            "RpcSs"
        );
        let several = pick_service(&services, "print").unwrap_err();
        assert!(several.starts_with("Several services match"), "{several}");
        let none = pick_service(&services, "nothing").unwrap_err();
        assert!(none.contains("Type services"), "{none}");
        assert_eq!(
            parse_start_type("        TYPE               : 10  WIN32_OWN_PROCESS\r\n        START_TYPE         : 4   DISABLED\r\n"),
            Some(4)
        );
        assert_eq!(parse_start_type("nothing"), None);
        for needed in ["RpcSs", "EventLog", "WinDefend"] {
            assert!(NEEDED_SERVICES.contains(&needed.to_lowercase().as_str()));
        }
    }
}
