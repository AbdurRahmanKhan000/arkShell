# arkShell

**arkShell — easy commands for Windows.**

arkShell is a small, fast command line for Windows 10 and 11. You type what you want in plain words — `list`, `copy notes.txt to Backup`, `kill port 3000`, `disk space`, `my ip`, `shutdown in 30 minutes` — and arkShell does it. Commands that can lose data explain the risk and ask first. Everything you already know from Command Prompt and PowerShell still works inside it.

It is one program file. It needs no installation and no account, and it sends nothing about you anywhere. It works without an internet connection; only the few commands whose job is the internet use it (see [Settings and privacy](#settings-and-privacy)).

## What it looks like

```
    ######    ########    ##      ##   arkShell 0.3.0
  ##      ##  ##      ##  ##    ##     easy commands for Windows
  ##########  ########    ######
  ##      ##  ##    ##    ##    ##     C:\Users\Ali
  ##      ##  ##      ##  ##      ##   Type help to see what you can do, or exit to close.

arkShell C:\Users\Ali> make folder Reports
  Created the folder C:\Users\Ali\Reports.
arkShell C:\Users\Ali> lsit
  Understood as: list
  ...
arkShell C:\Users\Ali> delete forever old-backup

  Critical: delete forever old-backup
  Folder: C:\Users\Ali\old-backup
  Contains: 1.4 GB in 312 files and 18 folders
  This removes old-backup permanently. It will not go to the Recycle Bin and cannot be brought back.
  Type DELETE to continue, or press Enter to cancel:
  Cancelled. Nothing was changed.
```

In a Windows 10 or 11 console the logo is drawn with solid blocks in the colours of the active theme. Where that is not possible (colours switched off, output sent to a file, an old console font) it is drawn with `#` as above, and a window narrower than 66 columns gets two plain lines instead. `set banner to off` or `--no-banner` hides it.

## Getting started

1. Download `arkShell.exe` and put it in any folder.
2. Double-click it. Windows may show an "unknown publisher" notice because the file is not signed yet; choose **More info**, then **Run anyway**.
3. Type `help`.

To open it from any Command Prompt or PowerShell window, put the folder that holds `arkShell.exe` on your PATH.

## Commands

This version has 361 commands in 32 groups: 270 safe, 74 caution and 17 critical. The full reference, with every phrasing, every warning and the Windows line behind each command, is in [docs/COMMANDS.md](docs/COMMANDS.md).

| Group | Count | Commands |
| --- | --- | --- |
| Shell basics | 8 | help, explain, clear, history, settings, theme, about, exit |
| Files and folders | 18 | list, go to, where am i, open, make folder, make file, copy, move, rename, delete, delete forever, find file, find text, size of, read file, zip, unzip, empty recycle bin |
| Processes | 10 | running apps, top memory, top cpu, find process, not responding, kill app, kill all, kill port, run, run as admin |
| Disk | 8 | drives, disk space, folder sizes, big files, eject usb, clean temp, check disk, format drive |
| Network | 18 | my ip, public ip, wifi list, wifi saved, wifi password, wifi connect, wifi disconnect, wifi forget, ping, internet check, trace route, dns lookup, flush dns, open ports, who uses port, network adapters, mac address, network reset |
| System | 15 | system info, windows version, uptime, cpu, memory, battery, who am i, variables, set variable, startup apps, disable startup app, services, start service, stop service, restart service |
| Apps | 8 | installed apps, search apps, app info, install app, uninstall app, update app, update all apps, default apps |
| Power | 8 | lock, sleep, hibernate, sign out, restart, shutdown, shutdown timer, cancel shutdown |
| Windows Settings | 24 | windows settings, screen settings, night light settings, sound settings, notification settings, focus assist settings, power settings, storage settings, bluetooth settings, mouse settings, keyboard settings, wifi settings, network settings, proxy settings, background settings, colour settings, apps and features, account settings, sign-in options, clock settings, language settings, camera privacy, microphone privacy, about settings |
| Windows tools | 14 | windows control panel, task manager, resource monitor, disk management, service manager, computer management, system information tool, system configuration, system properties, programs and features, network connections window, registry editor, group policy editor, on-screen keyboard |
| Screen, audio and Bluetooth | 8 | screen resolution, monitors, brightness, set brightness, audio devices, bluetooth devices, bluetooth adapter, cameras |
| Text and CSV | 16 | count lines, first lines, last lines, lines from to, follow file, line numbers, sorted lines, unique lines, duplicate lines, compare files, replace text, csv table, csv columns, csv rows, csv select columns, csv to json |
| Clipboard | 7 | clipboard, clipboard copy, clipboard from file, clipboard copy current folder, clipboard copy path of, save clipboard, clear clipboard |
| Screenshots | 5 | screenshot, screenshot in seconds, snip, screenshots folder, recent screenshots |
| Date, time and numbers | 14 | now, utc time, timezone, week number, calendar, days until, days between, calculate, percent of, what percent, celsius to fahrenheit, fahrenheit to celsius, random number, sync clock |
| Developer tools | 13 | path entries, add to path, hash of file, hash of file with algorithm, encode base64, decode base64, pretty print json, check json, new id, dev check, which program, hosts file, edit hosts file |
| Git repositories | 18 | repo status, repo history, repo history count, branches, new branch, switch branch, stage all, commit all, pull, push, discard changes, discard changes in file, undo last commit, stash changes, restore stash, remotes, what changed, clone repo |
| Language packages | 7 | installed python packages, outdated python packages, python package info, add python package, global node packages, outdated node packages, add global node package |
| Environment | 5 | saved path, check path, take out of path, unset variable, edit variables |
| Archives and hashing | 8 | archive contents, unpack tar, unpack tar to, create tar, check hash, hash text, folder hashes, same content |
| Registry | 10 | registry key, registry value, registry subkeys, registry search, export registry key, change registry value, change registry number, registry delete value, registry delete key, import registry file |
| Firewall | 15 | firewall status, firewall rules, firewall rule, allow port, block port, allow app, block app, firewall remove rule, firewall on, firewall off, firewall reset, firewall export, firewall import, firewall settings, firewall advanced settings |
| Users | 14 | users, user info, my groups, local groups, group members, administrators, signed in users, user add, user password, user disable, user enable, user grant admin, user revoke admin, user delete |
| Security | 12 | defender status, antivirus, quick scan, full scan, scan file, defender update, threat history, bitlocker status, secure boot, tpm status, uac level, windows security |
| Updates | 10 | windows update, check for updates, installed updates, last update, windows update history, updates pause, active hours, optional updates, pending restart, uninstall update |
| Scheduled tasks | 11 | scheduled tasks, running scheduled tasks, failed tasks, task details, task run, task stop, enable task, disable task, task delete, create daily task, task scheduler |
| Event logs | 10 | recent errors, recent warnings, app crashes, startup history, unexpected shutdowns, event logs, events from, event id, clear event log, event viewer |
| Devices and drivers | 13 | device problems, devices, device classes, devices of class, usb devices, drivers, third party drivers, graphics card, disk health, disable device, enable device, scan for hardware changes, device manager |
| Printers | 8 | printers, default printer, change default printer, printer queue, clear printer queue, test page, printer remove, printer settings |
| Backup and restore | 6 | restore points, create restore point, system restore, system protection, file history, backup folder |
| Remote access | 13 | remote shell, remote shell as user, remote desktop, my ssh keys, my public key, new ssh key, known hosts, forget host, test port, remote desktop status, enable remote desktop, disable remote desktop, send file |
| Network shares | 7 | mapped drives, shared folders, shares on, map drive, disconnect drive, browse network path, share sessions |

Inside arkShell:

- `help` shows the groups with the number of commands in each. `help git` lists one group, `help all` lists every command, and `help printer` searches for a word. `help copy` shows how one command is typed, with examples.
- `explain delete` tells you what a command does in Windows, how risky it is and whether it needs administrator permission — before you use it. For most commands it shows the exact Windows line that will run.
- `clear` (or `cls`) empties the window and draws the logo again with the current folder. With the banner switched off (`set banner to off`, or `--no-banner`) it leaves an empty window.

### Typing commands

- Commands can be typed in more than one way: `delete report.txt`, `remove the file report.txt` and `please delete report.txt` mean the same.
- Names with spaces work as they are, or in double quotes: `copy my notes.txt to Backup` or `copy "my notes.txt" to Backup`.
- A small typing mistake in a harmless command is corrected and shown ("Understood as: list"). A mistake in a command that changes something is never guessed: arkShell asks "Did you mean ...?" first.
- If a line fits more than one command, arkShell shows a numbered list and waits for your choice.

## Safety

Every command has one of three levels.

| Level | What happens | Examples |
| --- | --- | --- |
| Safe | Runs straight away. | list, find file, drives |
| Caution | Shows what will be affected and why it is risky, then asks yes or no. Only `yes` or `y` continues. | delete, kill app, clean temp |
| Critical | Shows the same, then continues only after you type a word such as `DELETE` or `FORMAT`. | delete forever, empty recycle bin, format drive |

More protection is built in:

- Each risky command has its own warning that says what that command does. No two warnings are the same.
- `delete` moves items to the Recycle Bin, so they can be restored. Permanent removal is a separate command.
- Copy, move, rename, zip and unzip never overwrite an existing file.
- The Windows folder, Program Files, your user folder and whole drives cannot be deleted. The drive that holds Windows is never formatted. Processes that Windows depends on are never ended.
- arkShell runs with normal rights. When one command needs administrator permission, Windows asks for it for that command only.

## Windows commands work too

Anything that is not an arkShell command is passed to Windows unchanged:

- Command Prompt commands and programs on your PATH — `dir`, `ipconfig /all`, `git status`, `python script.py` — run through `cmd`.
- PowerShell commands — `Get-Process`, `Get-ChildItem | Sort-Object Length` — run through PowerShell.
- `cd`, `D:`, `pushd`, `popd` and `set NAME=value` behave as in Command Prompt.
- Programs that ask questions or draw on the screen keep the console, so they work as usual.

A few words belong to both worlds (for example `help`, `copy ... to ...`, `kill`, `ping`, `shutdown`). arkShell's meaning comes first, with one exception: a `ping` or `shutdown` line that uses Windows' own switches, such as `ping -t google.com` or `shutdown /a`, goes to Windows unchanged. To send a line straight to Windows, start it with `cmd:` or `ps:`

```
cmd: help
ps: Get-Help Get-Process
```

Seventy-eight dangerous raw commands — among them `format`, `diskpart`, `del /s`, `rd /s`, `Remove-Item -Recurse`, `shutdown /s`, `sc delete`, `netsh advfirewall ... off`, `net user /delete`, `reg add`, `schtasks /delete`, `wevtutil cl`, `robocopy /MIR`, `git reset --hard` and `git clean -f` — are stopped first and explained with their own warning. This check reads the line you typed; it cannot look inside scripts or batch files.

## Settings and privacy

- `settings` shows the settings, `set <setting> to <value>` changes one, `theme` shows the colour themes.
- Settings and history are plain text files in `%APPDATA%\arkShell`. To keep them somewhere else, set the environment variable `ARKSHELL_HOME` to a folder.
- arkShell has no telemetry and no updater.
- `public ip` is the only command that asks an internet service for information by itself: it sends one request to api.ipify.org and shows the address that comes back. `internet check` sends two test messages (ping) and looks up one website name. `ping`, `trace route` and `dns lookup` contact only the address you type, and the app commands that search, install or update let the Windows package manager (winget) contact its catalogue. Nothing else uses the network.
- Commands that reach other computers or services contact only what their job needs: Git its server, pip and npm their package indexes, winget its catalogue, SSH and Remote Desktop the computer you name. The list is at the end of [docs/COMMANDS.md](docs/COMMANDS.md).
- The commands work through Windows' own tools (`ipconfig`, `netsh`, `sc`, `reg`, `winget`, `shutdown`, PowerShell cmdlets and others); `explain <command>` shows the line behind each one.

## Options when starting

```
arkShell.exe                 Open the shell.
arkShell.exe -c "<line>"     Run one line and close.
arkShell.exe --no-banner     Open the shell without the welcome lines.
arkShell.exe --version       Show the version.
arkShell.exe --help          Show this text.
```

## Known limits of this version

- The 268 commands added in 0.3.0 are written as lists (`commands/*.toml`): each one sends one Windows or PowerShell line. Commands that go through PowerShell take a moment longer to start than the built-in ones.
- Some commands need a tool or a Windows edition that not every PC has (Git, Python, Node.js, OpenSSH, BitLocker, Group Policy Editor, a laptop screen for brightness). arkShell says so in plain words when the tool is missing.
- The Wi-Fi, service and app commands read the English output of Windows' tools. On a Windows set to another language some details (Wi-Fi password, service state) may not be recognised; the raw Windows command still works.
- `wifi connect` joins only networks this PC has already saved. `open ports` and `who uses port` list TCP ports. `installed apps` reads the classic list of installed programs, so apps from the Microsoft Store are not in it.
- The app commands need the Windows package manager (winget). arkShell says so plainly when it is missing.
- `network reset` hands over to `netcfg -d` in an administrator window; restart the PC afterwards yourself.
- There is no Tab completion yet. The arrow keys recall earlier lines as in any console window.
- `check disk` reports problems only; it does not repair them. `format drive` hands over to the Windows format tool in an administrator window, where Windows asks its own final question.
- On a drive that has no Recycle Bin (some network and removable drives), Windows itself asks before `delete` removes an item permanently.

## Building from source

arkShell is written in Rust.

```
cargo test
cargo build --release
```

The program file is `target\release\arkShell.exe`.

How the source is organised:

| Path | Contents |
| --- | --- |
| `commands/*.toml` | The command lists: names, phrasings, help text, risk levels and warnings. A command can be complete here: a `run` line with blanks, sent to `cmd` or PowerShell. |
| `src/brand.rs` | The product name, in one place. |
| `src/registry.rs` | Reads and checks the command lists. The build stops if a warning is missing or repeated. |
| `src/understand.rs` | Turns a typed line into a command. |
| `src/risk.rs` | The questions asked before a risky command, and the watch-list check. |
| `src/template.rs` | Fills the blanks of a `run` line. Every typed value is checked and quoted so it can never add a second command. |
| `src/runner.rs` | Passes Windows commands on to `cmd` or PowerShell. |
| `src/shell.rs` | The read–understand–run loop. |
| `src/commands/` | The code behind each group of commands. |
| `src/platform/` | Every direct call into Windows. |
| `tests/` | Tests for understanding, safety and the commands. `tests/cases/*.toml` holds, for every list command, what is typed and the exact line it must send. |

## License

MIT. See [LICENSE](LICENSE).

Author: Abdur Rahman Khan
