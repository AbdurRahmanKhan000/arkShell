//! Processes: see what is running and stop what is stuck.

use super::{parse_count, Handler};
use crate::admin;
use crate::platform::{self, AppWindow, PlatformError, ProcessInfo};
use crate::shell::{CmdResult, Session};
use crate::ui::{self, Style};
use crate::understand::Args;
use std::time::{Duration, Instant};

pub const HANDLERS: &[Handler] = &[
    Handler {
        id: "processes.running-apps",
        run: running_apps,
        preview: None,
    },
    Handler {
        id: "processes.top-memory",
        run: top_memory,
        preview: None,
    },
    Handler {
        id: "processes.top-cpu",
        run: top_cpu,
        preview: None,
    },
    Handler {
        id: "processes.find-process",
        run: find_process,
        preview: None,
    },
    Handler {
        id: "processes.not-responding",
        run: not_responding,
        preview: None,
    },
    Handler {
        id: "processes.kill-app",
        run: kill_app,
        preview: Some(kill_app_preview),
    },
    Handler {
        id: "processes.kill-all",
        run: kill_all,
        preview: Some(kill_all_preview),
    },
    Handler {
        id: "processes.kill-port",
        run: kill_port,
        preview: Some(kill_port_preview),
    },
    Handler {
        id: "processes.run",
        run,
        preview: None,
    },
    Handler {
        id: "processes.run-as-admin",
        run: run_as_admin,
        preview: Some(run_as_admin_preview),
    },
];

/// Processes Windows itself depends on. Ending one of them can freeze or
/// restart the PC at once, so the shell never ends them.
pub const ESSENTIAL: &[&str] = &[
    "system",
    "system idle process",
    "registry",
    "memory compression",
    "secure system",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "winlogon.exe",
    "services.exe",
    "lsass.exe",
    "lsaiso.exe",
    "svchost.exe",
    "dwm.exe",
    "fontdrvhost.exe",
];

fn text(error: PlatformError) -> String {
    error.to_string()
}

/// "notepad" and "notepad.exe" are the same program.
pub fn same_program(process_name: &str, typed: &str) -> bool {
    let a = process_name.to_lowercase();
    let b = typed.trim().trim_matches('"').to_lowercase();
    a == b || a.strip_suffix(".exe") == Some(b.as_str())
}

/// Why a process must not be ended, if there is a reason.
pub fn refusal(process: &ProcessInfo, own_pid: u32) -> Option<String> {
    if process.pid == own_pid {
        return Some("That is this shell itself. To close it, type: exit".to_string());
    }
    if process.pid <= 4 || ESSENTIAL.contains(&process.name.to_lowercase().as_str()) {
        return Some(format!(
            "{} (PID {}) is part of Windows itself. Ending it can freeze or restart the PC, so it is not ended here.",
            process.name, process.pid
        ));
    }
    None
}

/// The processes a typed name or PID refers to.
pub fn select<'a>(all: &'a [ProcessInfo], typed: &str) -> Vec<&'a ProcessInfo> {
    let typed = typed.trim();
    if let Ok(pid) = typed.parse::<u32>() {
        return all.iter().filter(|p| p.pid == pid).collect();
    }
    all.iter()
        .filter(|p| same_program(&p.name, typed))
        .collect()
}

fn row(process: &ProcessInfo, extra: &str) -> String {
    format!(
        "{}  {}  {}  {extra}",
        ui::fit_right(&process.pid.to_string(), 7),
        ui::fit(&process.name, 28),
        ui::fit_right(&ui::human_size(process.memory), 10)
    )
}

fn header(s: &mut Session, extra: &str) {
    let line = format!(
        "{}  {}  {}  {extra}",
        ui::fit_right("PID", 7),
        ui::fit("Name", 28),
        ui::fit_right("Memory", 10)
    );
    s.blank();
    s.say_styled(Style::Dim, &line);
}

fn running_apps(s: &mut Session, args: &Args) -> CmdResult {
    let mut all = platform::processes().map_err(text)?;
    if args.phrase_has("processes") || args.phrase_has("task") {
        all.sort_by_key(|p| p.name.to_lowercase());
        header(s, "");
        for process in &all {
            let line = row(process, "");
            s.say(line.trim_end());
        }
        let note = format!(
            "{} running.",
            ui::plural(all.len() as u64, "process", "processes")
        );
        s.say_styled(Style::Dim, &note);
        s.blank();
        return Ok(());
    }
    let windows = platform::app_windows().map_err(text)?;
    if windows.is_empty() {
        s.say("No apps with open windows were found. To see everything, type: all processes");
        return Ok(());
    }
    header(s, "Window");
    for window in &windows {
        let process = all
            .iter()
            .find(|p| p.pid == window.pid)
            .cloned()
            .unwrap_or(ProcessInfo {
                pid: window.pid,
                name: "(unknown)".to_string(),
                memory: 0,
                cpu_time: 0,
            });
        let state = if window.hung { " (not responding)" } else { "" };
        let line = row(
            &process,
            &format!("{}{state}", ui::fit(&window.title, 40).trim_end()),
        );
        s.say(&line);
    }
    let note = format!(
        "{} open. To see background processes too, type: all processes",
        ui::plural(windows.len() as u64, "window", "windows")
    );
    s.say_styled(Style::Dim, &note);
    s.blank();
    Ok(())
}

fn top_memory(s: &mut Session, args: &Args) -> CmdResult {
    let count = parse_count(args.get("count"), 10, 100)?;
    let mut all = platform::processes().map_err(text)?;
    all.sort_by_key(|a| std::cmp::Reverse(a.memory));
    header(s, "");
    for process in all.iter().take(count) {
        let line = row(process, "");
        s.say(line.trim_end());
    }
    s.blank();
    Ok(())
}

/// Share of the whole processor used between two readings, in percent.
pub fn cpu_percent(before: u64, after: u64, elapsed: Duration, processors: u32) -> f64 {
    let used = after.saturating_sub(before) as f64 / 10_000_000.0;
    let available = elapsed.as_secs_f64() * f64::from(processors.max(1));
    if available <= 0.0 {
        0.0
    } else {
        (used / available * 100.0).clamp(0.0, 100.0)
    }
}

fn top_cpu(s: &mut Session, args: &Args) -> CmdResult {
    let count = parse_count(args.get("count"), 10, 100)?;
    let first = platform::processes().map_err(text)?;
    s.say_styled(Style::Dim, "Measuring for one second...");
    let started = Instant::now();
    std::thread::sleep(Duration::from_millis(1000));
    let second = platform::processes().map_err(text)?;
    let elapsed = started.elapsed();
    let processors = platform::processor_count();
    let mut rows: Vec<(f64, &ProcessInfo)> = second
        .iter()
        .filter(|p| p.pid != 0)
        .filter_map(|after| {
            let before = first
                .iter()
                .find(|p| p.pid == after.pid && p.name == after.name)?;
            Some((
                cpu_percent(before.cpu_time, after.cpu_time, elapsed, processors),
                after,
            ))
        })
        .collect();
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    header(s, "    CPU");
    for (percent, process) in rows.iter().take(count) {
        let line = row(process, &format!("{percent:5.1} %"));
        s.say(&line);
    }
    s.blank();
    Ok(())
}

fn find_process(s: &mut Session, args: &Args) -> CmdResult {
    let wanted = args
        .get("name")
        .unwrap_or_default()
        .trim()
        .trim_matches('"')
        .to_lowercase();
    let all = platform::processes().map_err(text)?;
    let found: Vec<&ProcessInfo> = match wanted.parse::<u32>() {
        Ok(pid) => all.iter().filter(|p| p.pid == pid).collect(),
        Err(_) => all
            .iter()
            .filter(|p| p.name.to_lowercase().contains(&wanted))
            .collect(),
    };
    if found.is_empty() {
        s.say(&format!("No running process matches \"{wanted}\"."));
        return Ok(());
    }
    header(s, "");
    for process in &found {
        let line = row(process, "");
        s.say(line.trim_end());
    }
    s.blank();
    Ok(())
}

fn not_responding(s: &mut Session, _args: &Args) -> CmdResult {
    let hung: Vec<AppWindow> = platform::app_windows()
        .map_err(text)?
        .into_iter()
        .filter(|w| w.hung)
        .collect();
    if hung.is_empty() {
        s.say_styled(Style::Good, "Every app is responding.");
        return Ok(());
    }
    let all = platform::processes().map_err(text)?;
    header(s, "Window");
    for window in &hung {
        if let Some(process) = all.iter().find(|p| p.pid == window.pid) {
            let line = row(process, &window.title);
            s.say(&line);
        }
    }
    s.say_styled(Style::Dim, "To close one of them, type: kill app <PID>");
    s.blank();
    Ok(())
}

fn describe(process: &ProcessInfo) -> String {
    format!(
        "{} (PID {}, using {})",
        process.name,
        process.pid,
        ui::human_size(process.memory)
    )
}

/// Decides what `kill app` may do with the processes that match.
pub fn kill_app_plan<'a>(
    all: &'a [ProcessInfo],
    typed: &str,
    own_pid: u32,
) -> Result<&'a ProcessInfo, String> {
    let found = select(all, typed);
    match found.as_slice() {
        [] => Err(format!(
            "No running app or process matches \"{}\". Type `running apps` to see the names.",
            typed.trim()
        )),
        [one] => match refusal(one, own_pid) {
            Some(reason) => Err(reason),
            None => Ok(one),
        },
        many => {
            let pids: Vec<String> = many.iter().map(|p| p.pid.to_string()).collect();
            Err(format!(
                "{} processes are named {}: PID {}. Give one PID (kill app {}), or end them all with: kill all {}",
                many.len(),
                many[0].name,
                pids.join(", "),
                pids[0],
                typed.trim()
            ))
        }
    }
}

fn target<'a>(args: &'a Args, name: &str) -> &'a str {
    args.get(name).unwrap_or_default()
}

fn kill_app_preview(_s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let all = platform::processes().map_err(text)?;
    let process = kill_app_plan(&all, target(args, "target"), platform::current_pid())?;
    Ok(Some(format!("This will end {}.", describe(process))))
}

fn end(s: &mut Session, processes: &[ProcessInfo]) {
    let mut ended = 0u64;
    for process in processes {
        match platform::terminate(process.pid) {
            Ok(()) => ended += 1,
            Err(e) => {
                let note = format!("{} (PID {}) was not ended. {e}", process.name, process.pid);
                s.say(&note);
            }
        }
    }
    if ended > 0 {
        let note = format!("Ended {}.", ui::plural(ended, "process", "processes"));
        s.say_styled(Style::Good, &note);
    }
}

fn kill_app(s: &mut Session, args: &Args) -> CmdResult {
    let all = platform::processes().map_err(text)?;
    let process = kill_app_plan(&all, target(args, "target"), platform::current_pid())?.clone();
    end(s, &[process]);
    Ok(())
}

/// The processes `kill all` may end, and those it leaves alone.
pub fn kill_all_plan(
    all: &[ProcessInfo],
    typed: &str,
    own_pid: u32,
) -> Result<(Vec<ProcessInfo>, Vec<String>), String> {
    if typed.trim().parse::<u32>().is_ok() {
        return Err(
            "`kill all` takes a program name. For one PID, use: kill app <PID>".to_string(),
        );
    }
    let found = select(all, typed);
    if found.is_empty() {
        return Err(format!(
            "No running process is named \"{}\". Type `running apps` to see the names.",
            typed.trim()
        ));
    }
    let mut allowed = Vec::new();
    let mut refused = Vec::new();
    for process in found {
        match refusal(process, own_pid) {
            Some(reason) => refused.push(reason),
            None => allowed.push(process.clone()),
        }
    }
    if allowed.is_empty() {
        return Err(refused.remove(0));
    }
    Ok((allowed, refused))
}

fn kill_all_preview(_s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let all = platform::processes().map_err(text)?;
    let (allowed, _) = kill_all_plan(&all, target(args, "name"), platform::current_pid())?;
    let memory: u64 = allowed.iter().map(|p| p.memory).sum();
    let pids: Vec<String> = allowed.iter().map(|p| p.pid.to_string()).collect();
    Ok(Some(format!(
        "This will end {} named {} (PID {}), using {} together.",
        ui::plural(allowed.len() as u64, "process", "processes"),
        allowed[0].name,
        pids.join(", "),
        ui::human_size(memory)
    )))
}

fn kill_all(s: &mut Session, args: &Args) -> CmdResult {
    let all = platform::processes().map_err(text)?;
    let (allowed, refused) = kill_all_plan(&all, target(args, "name"), platform::current_pid())?;
    end(s, &allowed);
    for reason in refused {
        s.say(&reason);
    }
    Ok(())
}

pub fn parse_port(typed: &str) -> Result<u16, String> {
    match typed.trim().trim_start_matches(':').parse::<u16>() {
        Ok(port) if port > 0 => Ok(port),
        _ => Err("A port is a number from 1 to 65535, for example: kill port 3000".to_string()),
    }
}

/// The processes listening on a port that may be ended.
pub fn port_plan(
    listeners: &[(u16, u32)],
    all: &[ProcessInfo],
    port: u16,
    own_pid: u32,
) -> Result<Vec<ProcessInfo>, String> {
    let mut pids: Vec<u32> = listeners
        .iter()
        .filter(|(p, _)| *p == port)
        .map(|(_, pid)| *pid)
        .collect();
    pids.sort_unstable();
    pids.dedup();
    if pids.is_empty() {
        return Err(format!(
            "Nothing is using port {port}. Nothing was changed."
        ));
    }
    let mut allowed = Vec::new();
    for pid in pids {
        let process = all
            .iter()
            .find(|p| p.pid == pid)
            .cloned()
            .unwrap_or(ProcessInfo {
                pid,
                name: "(unknown)".to_string(),
                memory: 0,
                cpu_time: 0,
            });
        if let Some(reason) = refusal(&process, own_pid) {
            return Err(format!("Port {port} is used by Windows itself. {reason}"));
        }
        allowed.push(process);
    }
    Ok(allowed)
}

fn port_processes(args: &Args) -> Result<(u16, Vec<ProcessInfo>), String> {
    let port = parse_port(target(args, "port"))?;
    let listeners = platform::tcp_listeners().map_err(text)?;
    let all = platform::processes().map_err(text)?;
    Ok((
        port,
        port_plan(&listeners, &all, port, platform::current_pid())?,
    ))
}

fn kill_port_preview(_s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let (port, processes) = port_processes(args)?;
    let names: Vec<String> = processes.iter().map(describe).collect();
    Ok(Some(format!(
        "Port {port} is used by {}.",
        names.join(" and ")
    )))
}

fn kill_port(s: &mut Session, args: &Args) -> CmdResult {
    let (port, processes) = port_processes(args)?;
    end(s, &processes);
    let note = format!("Port {port} should be free now.");
    s.say_styled(Style::Dim, &note);
    Ok(())
}

fn start(s: &mut Session, args: &Args, elevated: bool) -> CmdResult {
    let typed = target(args, "program");
    let (program, arguments) = admin::split_program(typed);
    if program.is_empty() {
        return Err("Please name the program to start.".to_string());
    }
    let result = if elevated {
        admin::run_program(&program, &arguments, &s.folder)
    } else {
        platform::launch(&program, &arguments, &s.folder, false)
    };
    result.map_err(|e| match e {
        PlatformError::NotFound => format!(
            "Windows could not find a program named \"{program}\". Check the name, or give its full path."
        ),
        other => format!("\"{program}\" was not started. {other}"),
    })?;
    let how = if elevated { " as administrator" } else { "" };
    s.say_styled(Style::Good, &format!("Started {program}{how}."));
    Ok(())
}

fn run(s: &mut Session, args: &Args) -> CmdResult {
    start(s, args, false)
}

fn run_as_admin_preview(_s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let (program, _) = admin::split_program(target(args, "program"));
    if program.is_empty() {
        return Err("Please name the program to start.".to_string());
    }
    Ok(None)
}

fn run_as_admin(s: &mut Session, args: &Args) -> CmdResult {
    start(s, args, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(pid: u32, name: &str) -> ProcessInfo {
        ProcessInfo {
            pid,
            name: name.to_string(),
            memory: 1024 * 1024,
            cpu_time: 0,
        }
    }

    fn pc() -> Vec<ProcessInfo> {
        vec![
            p(0, "System Idle Process"),
            p(4, "System"),
            p(700, "csrss.exe"),
            p(900, "svchost.exe"),
            p(1500, "explorer.exe"),
            p(2000, "notepad.exe"),
            p(3000, "chrome.exe"),
            p(3001, "chrome.exe"),
            p(4000, "node.exe"),
            p(5000, "shell.exe"),
        ]
    }

    #[test]
    fn names_match_with_or_without_exe() {
        assert!(same_program("notepad.exe", "notepad"));
        assert!(same_program("notepad.exe", "NOTEPAD.EXE"));
        assert!(same_program("Notepad.exe", " \"notepad\" "));
        assert!(!same_program("notepad.exe", "note"));
        assert!(!same_program("notepad++.exe", "notepad"));
    }

    #[test]
    fn kill_app_picks_exactly_one_process() {
        let all = pc();
        assert_eq!(kill_app_plan(&all, "notepad", 5000).unwrap().pid, 2000);
        assert_eq!(kill_app_plan(&all, "3001", 5000).unwrap().pid, 3001);
        let several = kill_app_plan(&all, "chrome", 5000).unwrap_err();
        assert!(several.contains("3000, 3001"));
        assert!(several.contains("kill all chrome"));
        assert!(kill_app_plan(&all, "winword", 5000)
            .unwrap_err()
            .contains("No running app"));
        assert!(kill_app_plan(&all, "99999", 5000)
            .unwrap_err()
            .contains("No running app"));
    }

    #[test]
    fn windows_itself_and_the_shell_are_never_ended() {
        let all = pc();
        for name in ["csrss", "svchost.exe", "System", "4", "0"] {
            let reason = kill_app_plan(&all, name, 5000).unwrap_err();
            assert!(
                reason.contains("part of Windows itself"),
                "{name}: {reason}"
            );
        }
        assert!(kill_app_plan(&all, "5000", 5000)
            .unwrap_err()
            .contains("this shell itself"));
        assert!(kill_all_plan(&all, "svchost", 5000)
            .unwrap_err()
            .contains("part of Windows"));
        assert!(kill_all_plan(&all, "shell", 5000)
            .unwrap_err()
            .contains("this shell itself"));
    }

    #[test]
    fn kill_all_takes_every_instance_of_a_name() {
        let all = pc();
        let (allowed, refused) = kill_all_plan(&all, "chrome", 5000).unwrap();
        assert_eq!(
            allowed.iter().map(|p| p.pid).collect::<Vec<_>>(),
            [3000, 3001]
        );
        assert!(refused.is_empty());
        assert!(kill_all_plan(&all, "3000", 5000)
            .unwrap_err()
            .contains("takes a program name"));
        assert!(kill_all_plan(&all, "winword", 5000).is_err());
    }

    #[test]
    fn ports_are_checked_and_resolved_to_processes() {
        assert_eq!(parse_port("3000"), Ok(3000));
        assert_eq!(parse_port(":8080"), Ok(8080));
        for bad in ["0", "65536", "http", "-1", ""] {
            assert!(parse_port(bad).is_err(), "{bad}");
        }
        let all = pc();
        let listeners = [(3000, 4000), (3000, 4000), (445, 4), (8080, 7777)];
        let plan = port_plan(&listeners, &all, 3000, 5000).unwrap();
        assert_eq!(plan.len(), 1);
        assert_eq!(plan[0].name, "node.exe");
        assert!(port_plan(&listeners, &all, 9999, 5000)
            .unwrap_err()
            .contains("Nothing is using port 9999"));
        assert!(port_plan(&listeners, &all, 445, 5000)
            .unwrap_err()
            .contains("Windows itself"));
        assert_eq!(
            port_plan(&listeners, &all, 8080, 5000).unwrap()[0].name,
            "(unknown)"
        );
    }

    #[test]
    fn cpu_share_is_a_percentage_of_all_processors() {
        let second = Duration::from_secs(1);
        assert_eq!(cpu_percent(0, 10_000_000, second, 1), 100.0);
        assert_eq!(cpu_percent(0, 10_000_000, second, 4), 25.0);
        assert_eq!(cpu_percent(5, 5, second, 4), 0.0);
        assert_eq!(cpu_percent(10, 5, second, 4), 0.0);
        assert_eq!(cpu_percent(0, 90_000_000, second, 2), 100.0);
        assert_eq!(cpu_percent(0, 1, Duration::ZERO, 2), 0.0);
    }
}
