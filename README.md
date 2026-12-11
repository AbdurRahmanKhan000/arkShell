# arkShell

**arkShell — easy commands for Windows.**

arkShell is a small, fast command line for Windows 10 and 11. You type what you want in plain words — `list`, `copy notes.txt to Backup`, `kill port 3000`, `disk space`, `my ip`, `shutdown in 30 minutes` — and arkShell does it. Commands that can lose data explain the risk and ask first. Everything you already know from Command Prompt and PowerShell still works inside it.

It is one program file. It needs no installation and no account, and it sends nothing about you anywhere. It works without an internet connection; only the few commands whose job is the internet use it (see [Settings and privacy](#settings-and-privacy)).

## What it looks like

```
    ######    ########    ##      ##   arkShell 0.2.0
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

This version has 92 commands in eight groups. The full reference, with every phrasing and every warning, is in [docs/COMMANDS.md](docs/COMMANDS.md).

| Group | Commands |
| --- | --- |
| Shell basics | help, explain, clear, history, settings, theme, about, exit |
| Files and folders | list, go to, where am i, open, make folder, make file, copy, move, rename, delete, delete forever, find file, find text, size of, read file, zip, unzip, empty recycle bin |
| Processes | running apps, top memory, top cpu, find process, not responding, kill app, kill all, kill port, run, run as admin |
| Disk | drives, disk space, folder sizes, big files, eject usb, clean temp, check disk, format drive |
| Network | my ip, public ip, wifi list, wifi saved, wifi password, wifi connect, wifi disconnect, wifi forget, ping, internet check, trace route, dns lookup, flush dns, open ports, who uses port, network adapters, mac address, network reset |
| System | system info, windows version, uptime, cpu, memory, battery, who am i, variables, set variable, startup apps, disable startup app, services, start service, stop service |
| Apps | installed apps, search apps, app info, install app, uninstall app, update app, update all apps, default apps |
| Power | lock, sleep, hibernate, sign out, restart, shutdown, shutdown timer, cancel shutdown |

Inside arkShell:

- `help` lists every command. `help copy` shows how one command is typed, with examples.
- `explain delete` tells you what a command does in Windows, how risky it is and whether it needs administrator permission — before you use it.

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

Twenty-six dangerous raw commands — among them `format`, `diskpart`, `del /s`, `rd /s`, `Remove-Item -Recurse`, `shutdown /s`, `sc delete`, `netsh ... reset` and `ipconfig /release` — are stopped first and explained with their own warning. This check reads the line you typed; it cannot look inside scripts or batch files.

## Settings and privacy

- `settings` shows the settings, `set <setting> to <value>` changes one, `theme` shows the colour themes.
- Settings and history are plain text files in `%APPDATA%\arkShell`. To keep them somewhere else, set the environment variable `ARKSHELL_HOME` to a folder.
- arkShell has no telemetry and no updater.
- `public ip` is the only command that asks an internet service for information by itself: it sends one request to api.ipify.org and shows the address that comes back. `internet check` sends two test messages (ping) and looks up one website name. `ping`, `trace route` and `dns lookup` contact only the address you type, and the app commands that search, install or update let the Windows package manager (winget) contact its catalogue. Nothing else uses the network.
- The network, system, apps and power commands work through Windows' own tools (`ipconfig`, `netsh`, `sc`, `reg`, `winget`, `shutdown`); `explain <command>` names the tool behind each one.

## Options when starting

```
arkShell.exe                 Open the shell.
arkShell.exe -c "<line>"     Run one line and close.
arkShell.exe --no-banner     Open the shell without the welcome lines.
arkShell.exe --version       Show the version.
arkShell.exe --help          Show this text.
```

## Known limits of this version

- The Developer group is planned and not included yet.
- The Wi-Fi, service and app commands read the English output of Windows' tools. On a Windows set to another language some details (Wi-Fi password, service state) may not be recognised; the raw Windows command still works.
- `wifi connect` joins only networks this PC has already saved. `open ports` and `who uses port` list TCP ports. `installed apps` reads the classic list of installed programs, so apps from the Microsoft Store are not in it.
- The app commands need the Windows package manager (winget). arkShell says so plainly when it is missing.
- `network reset` hands over to `netcfg -d` in an administrator window; restart the PC afterwards yourself.
- There is no `restart service` command yet: use `stop service`, then `start service`.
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
| `commands/*.toml` | The command lists: names, phrasings, help text, risk levels and warnings. A new command starts here. |
| `src/brand.rs` | The product name, in one place. |
| `src/registry.rs` | Reads and checks the command lists. The build stops if a warning is missing or repeated. |
| `src/understand.rs` | Turns a typed line into a command. |
| `src/risk.rs` | The questions asked before a risky command, and the watch-list check. |
| `src/runner.rs` | Passes Windows commands on to `cmd` or PowerShell. |
| `src/shell.rs` | The read–understand–run loop. |
| `src/commands/` | The code behind each group of commands. |
| `src/platform/` | Every direct call into Windows. |
| `tests/` | Tests for understanding, safety and the commands. |

## License

MIT. See [LICENSE](LICENSE).

Author: Abdur Rahman Khan
