//! The Network, System, Apps and Power groups: how their lines are
//! understood next to the older groups, and how the commands behave with
//! the Windows tools replaced by prepared answers.

use arkshell::registry::{Registry, Risk};
use arkshell::understand::{self, Outcome};

fn reg() -> Registry {
    Registry::embedded().expect("the command lists are valid")
}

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
fn network_lines_are_understood() {
    let reg = reg();
    for (line, id) in [
        ("my ip", "network.my-ip"),
        ("ip", "network.my-ip"),
        ("what is my ip address", "network.my-ip"),
        ("show ip", "network.my-ip"),
        ("public ip", "network.public-ip"),
        ("what is my public ip", "network.public-ip"),
        ("wifi list", "network.wifi-list"),
        ("available wifi", "network.wifi-list"),
        ("scan wifi", "network.wifi-list"),
        ("saved wifi", "network.wifi-saved"),
        ("wifi profiles", "network.wifi-saved"),
        ("wifi password", "network.wifi-password"),
        ("connect to wifi Office", "network.wifi-connect"),
        ("wifi disconnect", "network.wifi-disconnect"),
        ("leave wifi", "network.wifi-disconnect"),
        ("forget wifi Cafe Guest", "network.wifi-forget"),
        ("ping google.com", "network.ping"),
        ("is 192.168.1.1 reachable", "network.ping"),
        ("am i online", "network.internet-check"),
        ("check internet", "network.internet-check"),
        ("trace route to github.com", "network.trace-route"),
        ("ip of github.com", "network.dns-lookup"),
        ("resolve github.com", "network.dns-lookup"),
        ("flush dns", "network.flush-dns"),
        ("clear dns cache", "network.flush-dns"),
        ("open ports", "network.open-ports"),
        ("show open ports", "network.open-ports"),
        ("list ports", "network.open-ports"),
        ("who uses port 3000", "network.who-uses-port"),
        ("port 8080", "network.who-uses-port"),
        ("what is using port 443", "network.who-uses-port"),
        ("network adapters", "network.network-adapters"),
        ("adapters", "network.network-adapters"),
        ("mac address", "network.mac-address"),
        ("mac", "network.mac-address"),
        ("network reset", "network.network-reset"),
        ("reset network settings", "network.network-reset"),
        // Older commands keep their meaning.
        ("kill port 3000", "processes.kill-port"),
        ("open notes.txt", "files.open"),
        ("open ports.txt", "files.open"),
        ("reset settings", "basics.settings"),
    ] {
        assert_eq!(id_of(&reg, line), id, "{line}");
    }
    assert_eq!(
        value(&reg, "wifi password of Home Network", "name"),
        "Home Network"
    );
    assert_eq!(value(&reg, "wifi password \"Cafe 2G\"", "name"), "Cafe 2G");
    assert_eq!(value(&reg, "forget wifi Cafe Guest", "name"), "Cafe Guest");
    assert_eq!(value(&reg, "who uses port 3000", "port"), "3000");
    assert_eq!(
        value(&reg, "ping google.com 10 times", "host"),
        "google.com 10 times"
    );
}

#[test]
fn system_lines_are_understood() {
    let reg = reg();
    for (line, id) in [
        ("system info", "system.system-info"),
        ("pc specs", "system.system-info"),
        ("show system information", "system.system-info"),
        ("which windows do i have", "system.windows-version"),
        ("windows build", "system.windows-version"),
        ("uptime", "system.uptime"),
        ("last restart", "system.uptime"),
        ("cpu", "system.cpu"),
        ("processor usage", "system.cpu"),
        ("top cpu", "processes.top-cpu"),
        ("memory", "system.memory"),
        ("how much ram", "system.memory"),
        ("top memory", "processes.top-memory"),
        ("battery", "system.battery"),
        ("how much battery is left", "system.battery"),
        ("who am i", "system.who-am-i"),
        ("am i admin", "system.who-am-i"),
        ("variables", "system.variables"),
        ("list variables", "system.variables"),
        ("variable TEMP", "system.variables"),
        ("set variable EDITOR to notepad", "system.set-variable"),
        ("set banner to off", "basics.settings"),
        ("startup apps", "system.startup-apps"),
        ("list startup apps", "system.startup-apps"),
        ("what starts with windows", "system.startup-apps"),
        ("disable startup app Spotify", "system.disable-startup-app"),
        ("remove spotify from startup", "system.disable-startup-app"),
        ("remove report.txt", "files.delete"),
        ("services", "system.services"),
        ("list services", "system.services"),
        ("service Spooler", "system.services"),
        ("service status Spooler", "system.services"),
        ("is service spooler running", "system.services"),
        ("start service Spooler", "system.start-service"),
        ("start spooler service", "system.start-service"),
        ("start app notepad", "processes.run"),
        ("stop service Spooler", "system.stop-service"),
        ("stop spooler service", "system.stop-service"),
        ("stop app notepad", "processes.kill-app"),
        ("stop port 3000", "processes.kill-port"),
        ("list Documents", "files.list"),
    ] {
        assert_eq!(id_of(&reg, line), id, "{line}");
    }
    assert_eq!(value(&reg, "variable TEMP", "name"), "TEMP");
    assert_eq!(
        value(&reg, "set variable EDITOR to notepad", "name"),
        "EDITOR"
    );
    assert_eq!(
        value(
            &reg,
            "set variable JAVA_HOME to \"C:\\Program Files\\Java\\jdk-21\"",
            "value"
        ),
        "C:\\Program Files\\Java\\jdk-21"
    );
    assert_eq!(value(&reg, "service status Spooler", "name"), "Spooler");
    assert_eq!(value(&reg, "start spooler service", "name"), "spooler");
    assert_eq!(
        value(&reg, "remove spotify from startup", "name"),
        "spotify"
    );
}

#[test]
fn apps_and_power_lines_are_understood() {
    let reg = reg();
    for (line, id) in [
        ("installed apps", "apps.installed-apps"),
        ("list apps", "apps.installed-apps"),
        ("apps", "apps.installed-apps"),
        ("installed apps office", "apps.installed-apps"),
        ("is git installed", "apps.installed-apps"),
        ("do i have python", "apps.installed-apps"),
        ("search apps vlc", "apps.search-apps"),
        ("find software pdf reader", "apps.search-apps"),
        ("find app chrome", "processes.find-process"),
        ("app info vlc", "apps.app-info"),
        ("install app vlc", "apps.install-app"),
        ("install 7zip", "apps.install-app"),
        ("download and install firefox", "apps.install-app"),
        ("uninstall app vlc", "apps.uninstall-app"),
        ("remove app vlc", "apps.uninstall-app"),
        ("remove notes.txt", "files.delete"),
        ("update app vlc", "apps.update-app"),
        ("upgrade vlc", "apps.update-app"),
        ("update all apps", "apps.update-all-apps"),
        ("update all", "apps.update-all-apps"),
        ("update everything", "apps.update-all-apps"),
        ("upgrade all", "apps.update-all-apps"),
        ("update apps", "apps.update-all-apps"),
        ("default apps", "apps.default-apps"),
        ("default browser", "apps.default-apps"),
        ("lock", "power.lock"),
        ("lock screen", "power.lock"),
        ("sleep", "power.sleep"),
        ("put pc to sleep", "power.sleep"),
        ("standby", "power.sleep"),
        ("hibernate", "power.hibernate"),
        ("sign out", "power.sign-out"),
        ("log off", "power.sign-out"),
        ("restart", "power.restart"),
        ("reboot", "power.restart"),
        ("restart pc", "power.restart"),
        ("shutdown", "power.shutdown"),
        ("shut down", "power.shutdown"),
        ("turn off pc", "power.shutdown"),
        ("power off", "power.shutdown"),
        ("shutdown in 30 minutes", "power.shutdown-timer"),
        ("shut down in 30", "power.shutdown-timer"),
        ("shutdown timer 90", "power.shutdown-timer"),
        ("turn off pc in 45 minutes", "power.shutdown-timer"),
        ("cancel shutdown", "power.cancel-shutdown"),
        ("abort shutdown", "power.cancel-shutdown"),
        ("stop shutdown", "power.cancel-shutdown"),
    ] {
        assert_eq!(id_of(&reg, line), id, "{line}");
    }
    assert_eq!(value(&reg, "install app vlc", "name"), "vlc");
    assert_eq!(value(&reg, "install 7zip", "name"), "7zip");
    assert_eq!(value(&reg, "remove app vlc", "name"), "vlc");
    assert_eq!(value(&reg, "upgrade vlc", "name"), "vlc");
    assert_eq!(value(&reg, "shutdown in 30 minutes", "minutes"), "30");
    assert_eq!(value(&reg, "shutdown timer 90", "minutes"), "90");
}

fn asks_first(reg: &Registry, line: &str) {
    assert!(
        understand::exact(reg, line).is_none(),
        "`{line}` must not match exactly"
    );
    match understand::fuzzy(reg, line) {
        Some(Outcome::Choices(_)) | None => {}
        other => panic!("`{line}` must never run on a guess: {other:?}"),
    }
}

#[test]
fn mistyped_lines_that_change_something_are_never_run_on_a_guess() {
    let reg = reg();
    for line in [
        "netwrk reset",
        "shutdwn",
        "restrt",
        "slep",
        "hibernat",
        "instal app vlc",
        "stop servce spooler",
        "sing out",
        "wifi disconect",
        "flsh dns",
        "updat all",
    ] {
        asks_first(&reg, line);
    }
    // A harmless command is corrected and run.
    match understand::fuzzy(&reg, "sytem info") {
        Some(Outcome::Corrected(m)) => {
            assert_eq!(reg.commands[m.index].id, "system.system-info")
        }
        other => panic!("{other:?}"),
    }
    match understand::fuzzy(&reg, "pnig google.com") {
        Some(Outcome::Corrected(m)) => assert_eq!(reg.commands[m.index].id, "network.ping"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn lines_that_only_look_like_power_commands_do_nothing() {
    let reg = reg();
    // None of these may be read as restart, shutdown, sleep or lock.
    for line in [
        "restart spooler",
        "sleep 5",
        "shutdown /s /t 0",
        "shutdown /a",
        "shutdown -r",
        "lock file.txt",
    ] {
        for outcome in [
            understand::exact(&reg, line),
            understand::partial(&reg, line),
            understand::fuzzy(&reg, line),
        ]
        .into_iter()
        .flatten()
        {
            let ids: Vec<&str> = match &outcome {
                Outcome::Run(m) | Outcome::Corrected(m) => vec![reg.commands[m.index].id.as_str()],
                Outcome::Choices(list) => list
                    .iter()
                    .map(|m| reg.commands[m.index].id.as_str())
                    .collect(),
                Outcome::Incomplete(i) => vec![reg.commands[*i].id.as_str()],
            };
            for id in ids {
                assert!(
                    !id.starts_with("power."),
                    "`{line}` was read as {id}: {outcome:?}"
                );
            }
        }
    }
}

#[test]
fn the_new_risk_levels_are_exactly_as_planned() {
    let reg = reg();
    let risky = |group: &str, risk: Risk| -> Vec<String> {
        reg.commands
            .iter()
            .filter(|c| c.group == group && c.risk == risk)
            .map(|c| c.name.clone())
            .collect()
    };
    assert_eq!(
        risky("network", Risk::Caution),
        ["wifi password", "wifi forget", "flush dns"]
    );
    assert_eq!(risky("network", Risk::Critical), ["network reset"]);
    assert_eq!(
        risky("system", Risk::Caution),
        [
            "set variable",
            "disable startup app",
            "start service",
            "stop service",
            "restart service"
        ]
    );
    assert_eq!(
        risky("apps", Risk::Caution),
        [
            "install app",
            "uninstall app",
            "update app",
            "update all apps"
        ]
    );
    assert_eq!(
        risky("power", Risk::Caution),
        ["sign out", "restart", "shutdown", "shutdown timer"]
    );
    for group in ["system", "apps", "power"] {
        assert!(risky(group, Risk::Critical).is_empty());
    }
    let reset = reg.find_by_id("network.network-reset").unwrap();
    assert_eq!(reset.confirm_word.as_deref(), Some("RESET"));
    assert!(reset.admin);
    // Safe commands that act on the PC are never run on a corrected guess.
    for id in [
        "power.lock",
        "power.sleep",
        "power.hibernate",
        "power.cancel-shutdown",
        "network.wifi-connect",
        "network.wifi-disconnect",
        "apps.default-apps",
    ] {
        assert!(reg.find_by_id(id).unwrap().changes, "{id}");
    }
}

// ---------- behaviour, with the Windows tools replaced by prepared answers ----------

use arkshell::shell::Session;
use arkshell::tools::FakeTools;
use arkshell::ui::ScriptIo;
use std::cell::RefCell;
use std::rc::Rc;

/// Runs typed lines with prepared tool answers. Returns what was shown
/// and every tool line the commands wanted to run.
fn play(tools: FakeTools, lines: &[&str]) -> (String, Vec<String>) {
    let log: Rc<RefCell<Vec<String>>> = tools.log.clone();
    let mut io = ScriptIo::new(lines);
    {
        let mut session = Session::new(&mut io, None, std::env::temp_dir()).unwrap();
        session.config.banner = false;
        session.tools = Box::new(tools);
        session.run();
    }
    let log = log.borrow().clone();
    (io.output, log)
}

/// The lines that would have changed something.
fn changes(log: &[String]) -> Vec<&String> {
    log.iter()
        .filter(|l| {
            l.starts_with("admin:")
                || l.starts_with("stream:")
                || [
                    "shutdown",
                    "setx",
                    "reg add",
                    "sc start",
                    "sc stop",
                    "netsh wlan delete",
                    "netsh wlan connect",
                    "netsh wlan disconnect",
                    "ipconfig /flushdns",
                    "rundll32",
                ]
                .iter()
                .any(|c| l.starts_with(&format!("capture: {c}")))
        })
        .collect()
}

const PROFILES: &str = "\r\nUser profiles\r\n-------------\r\n    All User Profile     : Home Network\r\n    All User Profile     : Cafe Guest\r\n";

#[test]
fn on_a_system_without_windows_tools_the_commands_say_so_plainly() {
    // The real tools, on the machine the tests run on.
    if cfg!(windows) {
        return;
    }
    let mut io = ScriptIo::new(&[
        "my ip",
        "wifi list",
        "system info",
        "services",
        "installed apps",
        "lock",
        "sleep",
        "battery",
        "memory",
        "uptime",
        "cancel shutdown",
    ]);
    {
        let mut session = Session::new(&mut io, None, std::env::temp_dir()).unwrap();
        session.config.banner = false;
        session.run();
    }
    assert_eq!(
        io.output
            .matches("This command works on Windows only.")
            .count(),
        11,
        "{}",
        io.output
    );
}

#[test]
fn power_commands_answered_no_never_reach_windows() {
    let (output, log) = play(
        FakeTools::new(),
        &[
            "restart",
            "no",
            "shutdown",
            "n",
            "sign out",
            "",
            "shutdown in 30 minutes",
            "no",
        ],
    );
    assert_eq!(
        output.matches("Nothing was changed.").count(),
        4,
        "{output}"
    );
    assert!(output.contains("This restarts the PC straight away."));
    assert!(output.contains("This turns the PC off now."));
    assert!(output.contains("This signs you out of Windows"));
    assert!(output.contains("This schedules the PC to turn off in 30 minutes."));
    assert!(output.contains("The PC will turn off at "));
    assert!(log.is_empty(), "{log:?}");
}

#[test]
fn power_commands_answered_yes_send_exactly_one_line_to_windows() {
    let (output, log) = play(
        FakeTools::new().answer("shutdown /r /t 0", 0, ""),
        &["restart", "yes", "my ip"],
    );
    assert_eq!(log, ["capture: shutdown /r /t 0"]);
    assert!(output.contains("Restarting..."));
    // The shell stops reading once Windows accepted.
    assert!(!output.contains("my ip"), "{output}");

    let (output, log) = play(
        FakeTools::new().answer("shutdown /s /t 0", 0, ""),
        &["shut down", "y"],
    );
    assert_eq!(log, ["capture: shutdown /s /t 0"]);
    assert!(output.contains("Shutting down..."));

    let (_, log) = play(
        FakeTools::new().answer("shutdown /l", 0, ""),
        &["log off", "y"],
    );
    assert_eq!(log, ["capture: shutdown /l"]);

    let (output, log) = play(
        FakeTools::new().answer("shutdown /s /t 1800", 0, ""),
        &["shutdown in 30 minutes", "yes"],
    );
    assert_eq!(log, ["capture: shutdown /s /t 1800"]);
    assert!(output.contains("Shutdown scheduled for "), "{output}");
    assert!(output.contains("Type cancel shutdown to stop it."));
}

#[test]
fn timers_and_their_cancelling_explain_what_windows_answered() {
    let (output, log) = play(
        FakeTools::new().answer("shutdown /s /t 600", 1190, ""),
        &["shutdown timer 10", "yes"],
    );
    assert!(output.contains("A shutdown is already scheduled. Type cancel shutdown first"));
    assert_eq!(log.len(), 1);
    for bad in [
        "shutdown in 0 minutes",
        "shutdown in abc",
        "shutdown timer 99999",
    ] {
        let (output, log) = play(FakeTools::new(), &[bad]);
        assert!(
            output.contains("Please give the minutes as a number from 1 to 1440."),
            "{output}"
        );
        assert!(log.is_empty());
        assert!(!output.contains("(yes/no)"), "{output}");
    }
    let (output, log) = play(
        FakeTools::new().answer("shutdown /a", 1116, ""),
        &["cancel shutdown"],
    );
    assert_eq!(log, ["capture: shutdown /a"]);
    assert!(output.contains("No shutdown is scheduled."));
    let (output, _) = play(
        FakeTools::new().answer("shutdown /a", 0, ""),
        &["stop shutdown"],
    );
    assert!(output.contains("The scheduled shutdown was cancelled."));
    let (output, log) = play(FakeTools::new().answer("rundll32.exe", 0, ""), &["lock"]);
    assert_eq!(log, ["capture: rundll32.exe user32.dll,LockWorkStation"]);
    assert!(output.contains("The PC is locked."));
}

#[test]
fn restart_service_restarts_the_service_and_never_the_pc() {
    let reg = reg();
    for line in [
        "restart service spooler",
        "restart spooler service",
        "Restart Service Print Spooler",
        "reboot service spooler",
        "please restart the spooler service",
    ] {
        assert_eq!(id_of(&reg, line), "system.restart-service", "{line}");
    }
    assert_eq!(
        value(&reg, "Restart Service Print Spooler", "name"),
        "Print Spooler"
    );
    assert_eq!(id_of(&reg, "restart"), "power.restart");
    let command = reg.find_by_id("system.restart-service").unwrap();
    assert_eq!(command.risk, Risk::Caution);
    assert!(command.admin);

    let tools = || {
        FakeTools::new()
            .answer("sc query type= service state= all", 0, SC_ALL)
            .answer("sc enumdepend", 0, "")
    };
    // Checked before anything is asked.
    for (line, message) in [
        (
            "restart service RpcSs",
            "is not restarted here: Windows needs this service",
        ),
        (
            "restart service fax",
            "Fax is stopped, so there is nothing to restart.",
        ),
        (
            "restart service nothing",
            "No service named \"nothing\" was found.",
        ),
    ] {
        let (output, log) = play(tools(), &[line]);
        assert!(output.contains(message), "{line}: {output}");
        assert!(!output.contains("(yes/no)"), "{line}: {output}");
        assert!(changes(&log).is_empty(), "{line}: {log:?}");
    }
    // Answered no: nothing is sent to Windows.
    let (output, log) = play(tools(), &["restart spooler service", "no"]);
    assert!(
        output.contains("Service: Print Spooler (Spooler), now running."),
        "{output}"
    );
    assert!(output.contains("This stops the spooler service and starts it again."));
    assert!(output.contains("administrator"), "{output}");
    assert!(changes(&log).is_empty(), "{log:?}");
    // Answered yes: one administrator window, and the new process number
    // proves the restart.
    let (output, log) = play(
        tools()
            .once(
                "sc queryex \"Spooler\"",
                0,
                "        PID                : 4120\r\n",
            )
            .answer(
                "sc queryex \"Spooler\"",
                0,
                "        PID                : 9004\r\n",
            )
            .answer(
                "sc query \"Spooler\"",
                0,
                "SERVICE_NAME: Spooler\r\n        STATE              : 4  RUNNING \r\n",
            ),
        &["restart service spooler", "yes"],
    );
    assert_eq!(
        changes(&log),
        ["admin: net stop \"Spooler\" /y && net start \"Spooler\""]
    );
    assert!(
        output.contains("Spooler was restarted and is running."),
        "{output}"
    );
    assert!(!output.contains("Restarting..."));
    // Declined in the Windows window: the process number stays the same.
    let (output, _) = play(
        tools()
            .answer(
                "sc queryex \"Spooler\"",
                0,
                "        PID                : 4120\r\n",
            )
            .answer(
                "sc query \"Spooler\"",
                0,
                "SERVICE_NAME: Spooler\r\n        STATE              : 4  RUNNING \r\n",
            ),
        &["restart service spooler", "yes"],
    );
    assert!(
        output.contains("a restart could not be confirmed"),
        "{output}"
    );
}

#[test]
fn unix_sleep_never_touches_the_power_of_the_pc() {
    let (output, log) = play(FakeTools::new(), &["sleep 5"]);
    // It goes to Windows as typed (a raw line), never to a power command.
    assert_eq!(log, ["raw: sleep 5"]);
    assert!(!output.contains("(yes/no)"), "{output}");
}

#[test]
fn raw_windows_forms_go_to_windows_and_dangerous_ones_are_stopped_first() {
    use arkshell::runner::raw_windows_form;
    assert!(raw_windows_form("ping", "-t google.com"));
    assert!(raw_windows_form("PING.EXE", "/n 2 1.1.1.1"));
    assert!(raw_windows_form("ping", "google.com -n 2"));
    assert!(raw_windows_form("shutdown", "/s /t 0"));
    assert!(raw_windows_form("shutdown", "/?"));
    assert!(raw_windows_form("shutdown", "-r"));
    assert!(!raw_windows_form("ping", "google.com"));
    assert!(!raw_windows_form("ping", "my-host 3 times"));
    assert!(!raw_windows_form("shutdown", "in 30 minutes"));
    assert!(!raw_windows_form("shutdown", ""));
    assert!(!raw_windows_form("restart", "/x"));

    // Each dangerous raw form has its own warning and is not run on "no".
    let reg = reg();
    for (line, id) in [
        ("netcfg -d", "raw.netcfg-d"),
        ("netsh winsock reset", "raw.netsh-reset"),
        ("netsh int ip reset", "raw.netsh-reset"),
        ("netsh wlan delete profile name=*", "raw.netsh-delete"),
        ("ipconfig /release", "raw.ipconfig-release"),
        ("shutdown /s /t 0", "raw.shutdown-off"),
        ("shutdown -s", "raw.shutdown-off"),
        ("shutdown /p", "raw.shutdown-off"),
        ("shutdown /r /t 0", "raw.shutdown-restart"),
        ("shutdown.exe /l", "raw.shutdown-signout"),
        ("sc stop Spooler", "raw.sc-stop"),
        ("sc delete Spooler", "raw.sc-delete"),
        ("net stop spooler", "raw.net-stop"),
        ("winget uninstall VideoLAN.VLC", "raw.winget-uninstall"),
        ("Stop-Computer", "raw.stop-computer"),
        ("Restart-Computer -Force", "raw.restart-computer"),
        ("Stop-Service Spooler", "raw.stop-service"),
        ("cmd /c shutdown /s", "raw.shutdown-off"),
    ] {
        let hit = arkshell::risk::watch_hit(&reg, line)
            .unwrap_or_else(|| panic!("`{line}` should be stopped first"));
        assert_eq!(hit.id, id, "{line}");
    }
    for line in [
        "shutdown /a",
        "shutdown /?",
        "ipconfig",
        "ipconfig /all",
        "ipconfig /renew",
        "netsh wlan show profiles",
        "sc query Spooler",
        "sc start Spooler",
        "net start",
        "winget list",
        "winget install VideoLAN.VLC",
        "ping -t google.com",
    ] {
        assert!(
            arkshell::risk::watch_hit(&reg, line).is_none(),
            "`{line}` should run as usual"
        );
    }
    let (output, _) = play(
        FakeTools::new(),
        &[
            "shutdown /s /t 0",
            "no",
            "sc delete Spooler",
            "delete it",
            "netcfg -d",
            "yes",
        ],
    );
    assert!(
        output.contains("This shutdown line turns the PC off"),
        "{output}"
    );
    assert!(output.contains("sc delete removes a service from Windows permanently."));
    assert!(output.contains("netcfg -d removes every network adapter"));
    assert_eq!(
        output.matches("Nothing was changed.").count(),
        3,
        "{output}"
    );
}

#[test]
fn network_reset_needs_its_word_and_runs_only_in_an_administrator_window() {
    let tools = || FakeTools::new().answer("netsh wlan show profiles", 0, PROFILES);
    for reply in ["yes", "y", "RESTE", "reset now", ""] {
        let (output, log) = play(tools(), &["network reset", reply]);
        assert!(output.contains("Type RESET"), "{output}");
        assert!(
            output.contains("2 saved Wi-Fi networks on this PC."),
            "{output}"
        );
        assert!(output.contains("Nothing was changed."), "{reply}: {output}");
        assert!(changes(&log).is_empty(), "{reply}: {log:?}");
    }
    let (output, log) = play(tools(), &["reset network settings", "RESET"]);
    assert_eq!(log.last().unwrap(), "admin: netcfg -d");
    assert_eq!(changes(&log).len(), 1);
    assert!(output.contains("restart the PC to complete it"));
    // A typing mistake is asked about, and "no" ends it there.
    let (output, log) = play(tools(), &["netwrk reset", "no"]);
    assert!(output.contains("Did you mean"), "{output}");
    assert!(log.is_empty());
}

#[test]
fn wifi_commands_use_the_saved_name_and_respect_no() {
    let tools = || {
        FakeTools::new()
            .answer("netsh wlan show profiles", 0, PROFILES)
            .answer(
                "netsh wlan show interfaces",
                0,
                "    Name                   : Wi-Fi\r\n    SSID                   : Home Network\r\n",
            )
            .answer(
                "netsh wlan show profile name=\"Home Network\" key=clear",
                0,
                "    Security key           : Present\r\n    Key Content            : correct horse 42\r\n",
            )
            .answer("netsh wlan delete profile", 0, "")
            .answer("netsh wlan connect", 0, "")
            .answer("netsh wlan disconnect", 0, "")
    };
    // The password of the connected network, only after yes.
    let (output, _) = play(tools(), &["wifi password", "no"]);
    assert!(output.contains("Network: Home Network"));
    assert!(output.contains("Anyone who can see your screen can read it."));
    assert!(!output.contains("correct horse 42"));
    let (output, _) = play(tools(), &["wifi password of home network", "yes"]);
    assert!(output.contains("Password: correct horse 42"), "{output}");
    // An unknown network ends before any question.
    let (output, log) = play(tools(), &["wifi password Hotel"]);
    assert!(output.contains("No saved network called \"Hotel\""));
    assert!(!output.contains("(yes/no)"));
    assert!(changes(&log).is_empty());
    // Forget: the saved spelling is used, and no means no.
    let (output, log) = play(tools(), &["forget wifi cafe guest", "no"]);
    assert!(
        output.contains("This removes the saved network \"cafe guest\""),
        "{output}"
    );
    assert!(output.contains("Saved network: Cafe Guest"));
    assert!(changes(&log).is_empty());
    let (_, log) = play(tools(), &["forget wifi cafe guest", "yes"]);
    assert_eq!(
        changes(&log),
        ["capture: netsh wlan delete profile name=\"Cafe Guest\""]
    );
    let (output, log) = play(
        tools(),
        &["connect to wifi Airport", "wifi connect home network"],
    );
    assert!(output.contains("Airport is not a saved network."));
    assert_eq!(
        changes(&log),
        ["capture: netsh wlan connect name=\"Home Network\""]
    );
    // A PC without Wi-Fi gets one plain sentence for every Wi-Fi command.
    let none = || {
        FakeTools::new().answer(
            "netsh wlan",
            1,
            "There is no wireless interface on the system.\r\n",
        )
    };
    let (output, _) = play(
        none(),
        &[
            "wifi list",
            "wifi saved",
            "wifi password",
            "wifi disconnect",
            "wifi forget x",
        ],
    );
    assert_eq!(
        output
            .matches("This PC has no Wi-Fi adapter, so Wi-Fi commands are not available here.")
            .count(),
        5,
        "{output}"
    );
    let (output, _) = play(
        FakeTools::new().answer(
            "netsh wlan show networks",
            1,
            "Network shell commands need location permission to access WLAN information.\r\n",
        ),
        &["wifi list"],
    );
    assert!(output.contains("Windows needs Location turned on to list Wi-Fi networks."));
}

#[test]
fn ping_and_public_ip_send_only_checked_values() {
    let (_, log) = play(
        FakeTools::new().answer("ping", 0, ""),
        &[
            "ping https://google.com/ 10 times",
            "ping x&calc",
            "is 192.168.1.1 reachable",
        ],
    );
    assert_eq!(
        log,
        [
            "stream: ping -n 10 google.com",
            "stream: ping -n 4 192.168.1.1"
        ]
    );
    let (output, log) = play(
        FakeTools::new()
            .without("curl.exe")
            .answer("powershell.exe", 0, "203.0.113.7\r\n"),
        &["public ip"],
    );
    assert!(output.contains("Public address: 203.0.113.7"), "{output}");
    assert!(output.contains("api.ipify.org"));
    assert_eq!(log[0], "capture: curl.exe -s -m 8 https://api.ipify.org");
    assert_eq!(log.len(), 2);
    // A sign-in page of a hotel network is not shown as an address.
    let (output, _) = play(
        FakeTools::new()
            .answer("curl.exe", 0, "<html>Sign in</html>")
            .answer("powershell.exe", 1, ""),
        &["public ip"],
    );
    assert!(output.contains("No answer from the internet."), "{output}");
    // No other command of the shell names the address service.
    let reg = reg();
    let mentions: Vec<&str> = reg
        .commands
        .iter()
        .filter(|c| c.behind.contains("ipify"))
        .map(|c| c.id.as_str())
        .collect();
    assert_eq!(mentions, ["network.public-ip"]);
    assert!(reg
        .find_by_id("network.public-ip")
        .unwrap()
        .behind
        .contains("only command"));
}

const SC_ALL: &str = "SERVICE_NAME: Spooler\r\nDISPLAY_NAME: Print Spooler\r\n        STATE              : 4  RUNNING \r\n                                (STOPPABLE, NOT_PAUSABLE, IGNORES_SHUTDOWN)\r\n\r\nSERVICE_NAME: RpcSs\r\nDISPLAY_NAME: Remote Procedure Call (RPC)\r\n        STATE              : 4  RUNNING \r\n                                (NOT_STOPPABLE, NOT_PAUSABLE, IGNORES_SHUTDOWN)\r\n\r\nSERVICE_NAME: Fax\r\nDISPLAY_NAME: Fax\r\n        STATE              : 1  STOPPED \r\n\r\nSERVICE_NAME: Old\r\nDISPLAY_NAME: Old Thing\r\n        STATE              : 1  STOPPED \r\n";

#[test]
fn services_are_checked_before_anything_is_asked() {
    let tools = || {
        FakeTools::new()
            .answer("sc query type= service state= all", 0, SC_ALL)
            .answer("sc qc \"Old\"", 0, "        START_TYPE         : 4   DISABLED\r\n")
            .answer("sc qc", 0, "        START_TYPE         : 3   DEMAND_START\r\n")
            .answer(
                "sc enumdepend \"Spooler\"",
                0,
                "SERVICE_NAME: Fax\r\nDISPLAY_NAME: Fax\r\n        STATE              : 1  STOPPED \r\n\r\nSERVICE_NAME: PrintNotify\r\nDISPLAY_NAME: Printer Extensions\r\n        STATE              : 4  RUNNING \r\n",
            )
    };
    for (line, message) in [
        (
            "stop service RpcSs",
            "Windows needs this service to keep running.",
        ),
        ("stop service fax", "Fax is already stopped."),
        (
            "start service print spooler",
            "Print Spooler is already running.",
        ),
        ("start service old", "Old Thing is disabled in Windows."),
        (
            "stop service nothing",
            "No service named \"nothing\" was found.",
        ),
    ] {
        let (output, log) = play(tools(), &[line]);
        assert!(output.contains(message), "{line}: {output}");
        assert!(!output.contains("(yes/no)"), "{line}: {output}");
        assert!(changes(&log).is_empty(), "{line}: {log:?}");
    }
    // Answered no: nothing is sent to Windows.
    let (output, log) = play(tools(), &["stop spooler service", "no"]);
    assert!(output.contains("Service: Print Spooler (Spooler), now running."));
    assert!(output.contains("These depend on it and are affected too: Printer Extensions."));
    assert!(output.contains("This stops the spooler service."));
    assert!(changes(&log).is_empty(), "{log:?}");
    // Answered yes: one line in an administrator window, then the real
    // state is read again and reported.
    let (output, log) = play(
        tools().answer(
            "sc query \"Spooler\"",
            0,
            "SERVICE_NAME: Spooler\r\n        STATE              : 1  STOPPED \r\n",
        ),
        &["stop service spooler", "yes"],
    );
    assert_eq!(changes(&log), ["admin: sc stop \"Spooler\""]);
    assert!(output.contains("Spooler is now stopped."), "{output}");
    // Declined in the Windows window: the state did not change.
    let (output, _) = play(
        tools().answer(
            "sc query \"Fax\"",
            0,
            "SERVICE_NAME: Fax\r\n        STATE              : 1  STOPPED \r\n",
        ),
        &["start service fax", "yes"],
    );
    assert!(output.contains("Fax did not change."), "{output}");
    // The list shows running services; one service shows its details.
    let (output, _) = play(tools(), &["services", "all services", "service fax"]);
    assert!(output.contains("2 running services of 4."));
    assert!(output.contains("4 services."));
    assert!(output.contains("Fax (Fax)"));
    assert!(output.contains("manual"));
}

#[test]
fn variables_and_startup_apps_are_changed_only_after_yes() {
    let (output, log) = play(
        FakeTools::new(),
        &[
            "set variable PATH to C:\\x",
            "set variable TEMP to C:\\x",
            "set variable MY VAR to 1",
            "set variable ARK_TEST_ONE to hello",
            "no",
        ],
    );
    assert!(output.contains("PATH is not changed with this command"));
    assert!(output.contains("TEMP is managed by Windows"));
    assert!(output.contains("A variable name may have letters"));
    assert!(output.contains("This variable does not exist yet. New value: hello"));
    assert_eq!(output.matches("(yes/no)").count(), 1, "{output}");
    assert!(log.is_empty());
    let (output, log) = play(
        FakeTools::new().answer("setx", 0, "SUCCESS"),
        &[
            "set variable ARK_TEST_TWO to \"two words\"",
            "yes",
            "variable ark_test_two",
            "variable ARK_NOT_THERE",
        ],
    );
    assert_eq!(log, ["capture: setx ARK_TEST_TWO \"two words\""]);
    assert!(output.contains("ARK_TEST_TWO was saved for your user account."));
    assert!(output.contains("ARK_TEST_TWO = two words"), "{output}");
    assert!(output.contains("There is no variable named ARK_NOT_THERE."));

    let run = "HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\r\n    Spotify    REG_SZ    C:\\Spotify.exe --autostart\r\n    Steam    REG_SZ    C:\\Steam.exe -silent\r\n";
    let approved = "HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run\r\n    Steam    REG_BINARY    030000000000000000000000\r\n";
    let machine = "HKEY_LOCAL_MACHINE\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\r\n    SecurityHealth    REG_EXPAND_SZ    %windir%\\system32\\SecurityHealthSystray.exe\r\n";
    let tools = || {
        FakeTools::new()
            .answer("reg query \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\"", 0, run)
            .answer(
                "reg query \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run\"",
                0,
                approved,
            )
            .answer("reg query \"HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\"", 0, machine)
            .answer("reg add", 0, "")
    };
    let (output, _) = play(tools(), &["startup apps"]);
    assert!(output.contains("Spotify") && output.contains("enabled"));
    assert!(output.contains("disabled"));
    assert!(output.contains("all users"));
    let (output, log) = play(
        tools(),
        &[
            "disable startup app steam",
            "disable startup app zoom",
            "remove spotify from startup",
            "no",
        ],
    );
    assert!(output.contains("Steam is already disabled."));
    assert!(output.contains("No startup app matches \"zoom\""));
    assert!(
        output.contains("Startup app: Spotify (this user). It starts: C:\\Spotify.exe --autostart")
    );
    assert!(changes(&log).is_empty(), "{log:?}");
    let (output, log) = play(tools(), &["disable startup app spotify", "yes"]);
    assert_eq!(
        changes(&log),
        ["capture: reg add \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run\" /v \"Spotify\" /t REG_BINARY /d 030000000000000000000000 /f"]
    );
    assert!(output.contains("Spotify will no longer start when you sign in."));
    // An entry for all users goes through the Windows permission window.
    let (output, log) = play(tools(), &["disable startup app securityhealth", "yes"]);
    assert!(output.contains("Windows will ask for administrator permission"));
    assert_eq!(changes(&log).len(), 1);
    assert!(
        changes(&log)[0].starts_with("admin: reg add \"HKLM\\"),
        "{log:?}"
    );
}

const WINGET_SEARCH: &str = "Name                 Id                    Version Match        Source\r\n-----------------------------------------------------------------------\r\nVLC media player     VideoLAN.VLC          3.0.21               winget\r\nVLC UWP              9NBLGGH4VVNH          Unknown              msstore\r\n";
const WINGET_UPGRADE: &str = "Name   Id       Version Available Source\r\n----------------------------------------\r\nGit    Git.Git  2.44.0  2.47.1    winget\r\n1 upgrades available.\r\n";

#[test]
fn apps_are_never_picked_silently_and_no_changes_nothing() {
    // winget missing: one clear message, also for the commands that ask.
    let (output, log) = play(
        FakeTools::new().without("winget"),
        &[
            "search apps vlc",
            "install app vlc",
            "uninstall app vlc",
            "update app vlc",
            "update all apps",
            "app info vlc",
        ],
    );
    assert_eq!(
        output.matches("which is not available on this PC").count(),
        6,
        "{output}"
    );
    assert!(!output.contains("(yes/no)"));
    assert!(
        !log.iter()
            .any(|l| l.contains("install") || l.contains("--id") || l.contains("--all")),
        "{log:?}"
    );

    let tools = || {
        FakeTools::new()
            .answer("winget search \"vlc\"", 0, WINGET_SEARCH)
            .answer("winget search \"VideoLAN.VLC\"", 0, WINGET_SEARCH)
            .answer(
                "winget search",
                1,
                "No package found matching input criteria.\r\n",
            )
            .answer(
                "winget list --id",
                1,
                "No installed package found matching input criteria.\r\n",
            )
            .answer(
                "winget list \"git\"",
                0,
                "Name   Id       Version\r\n------------------------\r\nGit    Git.Git  2.44.0\r\n",
            )
            .answer(
                "winget list",
                1,
                "No installed package found matching input criteria.\r\n",
            )
            .answer("winget upgrade --disable", 0, WINGET_UPGRADE)
            .answer("winget install", 0, "")
            .answer("winget uninstall", 0, "")
            .answer("winget upgrade --id", 0, "")
            .answer("winget upgrade --all", 0, "")
    };
    // Two matches: Enter cancels, and nothing is installed.
    let (output, log) = play(tools(), &["install app vlc", ""]);
    assert!(output.contains("Several apps match \"vlc\"."), "{output}");
    assert!(output.contains("1. VLC media player") && output.contains("2. VLC UWP"));
    assert!(output.contains("Cancelled. Nothing was changed."));
    assert!(changes(&log).is_empty());
    // Picking number 1, then answering no: still nothing.
    let (output, log) = play(tools(), &["install vlc", "1", "no"]);
    assert!(output.contains("VLC media player - VideoLAN.VLC - version 3.0.21 - source: winget"));
    assert!(output.contains("This downloads vlc from the internet"));
    assert!(changes(&log).is_empty(), "{log:?}");
    // The exact id needs no list; yes installs exactly that id.
    let (output, log) = play(tools(), &["install app VideoLAN.VLC", "yes"]);
    assert_eq!(
        changes(&log),
        ["stream: winget install --id \"VideoLAN.VLC\" --exact"]
    );
    assert!(output.contains("VideoLAN.VLC was installed."));
    // Unknown names end before any question.
    let (output, _) = play(
        tools(),
        &[
            "install app nosuchapp",
            "uninstall app nosuchapp",
            "update app nosuchapp",
        ],
    );
    assert!(output.contains("No app named \"nosuchapp\" was found."));
    assert_eq!(
        output
            .matches("No installed app matches \"nosuchapp\".")
            .count(),
        2
    );
    assert!(!output.contains("(yes/no)"));
    // Uninstall and update act on the id winget reported.
    let (_, log) = play(tools(), &["remove app git", "yes"]);
    assert_eq!(
        changes(&log),
        ["stream: winget uninstall --id \"Git.Git\" --exact"]
    );
    let (output, log) = play(tools(), &["upgrade git", "yes"]);
    assert!(
        output.contains("version 2.44.0 is replaced by 2.47.1."),
        "{output}"
    );
    assert_eq!(
        changes(&log),
        ["stream: winget upgrade --id \"Git.Git\" --exact"]
    );
    let (output, log) = play(tools(), &["update all", "no", "update everything", "yes"]);
    assert!(output.contains("1 app has a newer version: Git."));
    assert_eq!(changes(&log), ["stream: winget upgrade --all"]);
    // Nothing to update: said plainly, no question.
    let (output, log) = play(
        FakeTools::new().answer(
            "winget upgrade",
            0,
            "No installed package found matching input criteria.\r\n",
        ),
        &["update all apps"],
    );
    assert!(output.contains("All apps are up to date."));
    assert!(changes(&log).is_empty());
}

#[test]
fn internet_check_stops_at_the_step_that_fails() {
    let ipconfig = "Ethernet adapter Ethernet:\r\n\r\n   IPv4 Address. . . . . . . . . . . : 192.168.1.23\r\n   Subnet Mask . . . . . . . . . . . : 255.255.255.0\r\n   Default Gateway . . . . . . . . . : 192.168.1.1\r\n";
    let reply = "Reply from x: bytes=32 time=1ms TTL=64\r\n";
    let (output, log) = play(
        FakeTools::new()
            .answer("ipconfig", 0, ipconfig)
            .answer("ping -n 1 -w 2000 192.168.1.1", 0, reply)
            .answer("ping -n 1 -w 2000 1.1.1.1", 1, "Request timed out.\r\n"),
        &["internet check"],
    );
    assert!(
        output.contains("1. OK      This PC has a network address (192.168.1.23)."),
        "{output}"
    );
    assert!(output.contains("2. OK      The router (192.168.1.1) answers."));
    assert!(output.contains("3. FAILED  The internet (1.1.1.1) answers."));
    assert!(output.contains("the problem is with your provider or router, not this PC"));
    assert!(!output.contains("4."));
    assert_eq!(log.len(), 3);
    let (output, log) = play(
        FakeTools::new().answer("ipconfig", 0, "Ethernet adapter Ethernet:\r\n\r\n   Media State . . . . . . . . . . . : Media disconnected\r\n"),
        &["am i online", "my ip"],
    );
    assert!(output.contains("1. FAILED  This PC has no network address."));
    assert!(output.contains("This PC is not connected to a network."));
    assert_eq!(log.len(), 2);
}
