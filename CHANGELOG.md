# Changelog

All notable changes to arkShell are listed here.

## 0.3.0 - 2026-12-11

`clear` keeps the logo, and 269 more commands. 361 commands in 32 groups (270 safe, 74 caution, 17 critical).

### Added

- **Windows Settings (24):** windows settings, screen settings, night light settings, sound settings, notification settings, focus assist settings, power settings, storage settings, bluetooth settings, mouse settings, keyboard settings, wifi settings, network settings, proxy settings, background settings, colour settings, apps and features, account settings, sign-in options, clock settings, language settings, camera privacy, microphone privacy, about settings.
- **Windows tools (14):** windows control panel, task manager, resource monitor, disk management, service manager, computer management, system information tool, system configuration, system properties, programs and features, network connections window, registry editor, group policy editor, on-screen keyboard.
- **Screen, audio and Bluetooth (8):** screen resolution, monitors, brightness, set brightness, audio devices, bluetooth devices, bluetooth adapter, cameras.
- **Text and CSV (16):** count lines, first lines, last lines, lines from to, follow file, line numbers, sorted lines, unique lines, duplicate lines, compare files, replace text, csv table, csv columns, csv rows, csv select columns, csv to json.
- **Clipboard (7):** clipboard, clipboard copy, clipboard from file, clipboard copy current folder, clipboard copy path of, save clipboard, clear clipboard.
- **Screenshots (5):** screenshot, screenshot in seconds, snip, screenshots folder, recent screenshots.
- **Date, time and numbers (14):** now, utc time, timezone, week number, calendar, days until, days between, calculate, percent of, what percent, celsius to fahrenheit, fahrenheit to celsius, random number, sync clock.
- **Developer tools (13):** path entries, add to path, hash of file, hash of file with algorithm, encode base64, decode base64, pretty print json, check json, new id, dev check, which program, hosts file, edit hosts file.
- **Git repositories (18):** repo status, repo history, repo history count, branches, new branch, switch branch, stage all, commit all, pull, push, discard changes, discard changes in file, undo last commit, stash changes, restore stash, remotes, what changed, clone repo.
- **Language packages (7):** installed python packages, outdated python packages, python package info, add python package, global node packages, outdated node packages, add global node package.
- **Environment (5):** saved path, check path, take out of path, unset variable, edit variables.
- **Archives and hashing (8):** archive contents, unpack tar, unpack tar to, create tar, check hash, hash text, folder hashes, same content.
- **Registry (10):** registry key, registry value, registry subkeys, registry search, export registry key, change registry value, change registry number, registry delete value, registry delete key, import registry file.
- **Firewall (15):** firewall status, firewall rules, firewall rule, allow port, block port, allow app, block app, firewall remove rule, firewall on, firewall off, firewall reset, firewall export, firewall import, firewall settings, firewall advanced settings.
- **Users (14):** users, user info, my groups, local groups, group members, administrators, signed in users, user add, user password, user disable, user enable, user grant admin, user revoke admin, user delete.
- **Security (12):** defender status, antivirus, quick scan, full scan, scan file, defender update, threat history, bitlocker status, secure boot, tpm status, uac level, windows security.
- **Updates (10):** windows update, check for updates, installed updates, last update, windows update history, updates pause, active hours, optional updates, pending restart, uninstall update.
- **Scheduled tasks (11):** scheduled tasks, running scheduled tasks, failed tasks, task details, task run, task stop, enable task, disable task, task delete, create daily task, task scheduler.
- **Event logs (10):** recent errors, recent warnings, app crashes, startup history, unexpected shutdowns, event logs, events from, event id, clear event log, event viewer.
- **Devices and drivers (13):** device problems, devices, device classes, devices of class, usb devices, drivers, third party drivers, graphics card, disk health, disable device, enable device, scan for hardware changes, device manager.
- **Printers (8):** printers, default printer, change default printer, printer queue, clear printer queue, test page, printer remove, printer settings.
- **Backup and restore (6):** restore points, create restore point, system restore, system protection, file history, backup folder.
- **Remote access (13):** remote shell, remote shell as user, remote desktop, my ssh keys, my public key, new ssh key, known hosts, forget host, test port, remote desktop status, enable remote desktop, disable remote desktop, send file.
- **Network shares (7):** mapped drives, shared folders, shares on, map drive, disconnect drive, browse network path, share sessions.
- **System:** `restart service <name>` — stops and starts a running service in one administrator window, after one question. Services that Windows needs are refused.
- A new kind of command that is written entirely in the command lists: phrasings with blanks, one Windows or PowerShell line, risk level, own warning, administrator flag and an optional check that a tool is installed. The 24 new groups use it.
- Blanks are typed: text, word, number, port, host, drive, path, existing file, sum. Every value is checked and quoted before it reaches the line, so characters such as `&`, `|`, `;`, backtick, `$(`, `>`, `<`, `%`, quotes or a line break can never add a second command. This is tested for every blank of every command.
- `explain <command>` shows the exact line a list command runs and the tool it needs.
- `help <word>` searches names, descriptions and phrasings when the word is not a command or a group.
- 52 more raw Windows commands on the watch-list (78 in total), each with its own warning: Git (`reset --hard`, `clean -f`, forced push, `stash drop`), firewall (`netsh advfirewall` off, reset, import, `Remove-NetFirewallRule`), accounts (`net user /delete`, `net localgroup`, `Remove-LocalUser`), Defender, BitLocker and TPM, scheduled tasks, event logs, drivers, printers, `robocopy /MIR`, registry (`reg add`, `reg import`, `regedit`), time settings, `setx PATH`, pip, npm and docker.
- Watch-list entries can require several words together (`flags_all`), so `netsh advfirewall set allprofiles state off` gets its own warning and not the general netsh one.

### Changed

- `clear`, `cls`, `clear screen` and the other phrasings, and a raw `cls`, `cmd: cls` or `Clear-Host`, now empty the window and its scrollback and then draw the logo again with the current folder and theme. With the banner switched off the window stays empty, as before.
- `help` alone now shows one line per group with its number of commands; `help all` shows the full list that `help` used to show.
- `restart service <name>` is a real command (0.2.0 answered with advice).

### Privacy

- Still no telemetry. New commands that use the network contact only what their job needs: Git, pip, npm, SSH, Remote Desktop, Defender definitions, the Windows time service. See the end of docs/COMMANDS.md.

### Not yet tested on a real Windows PC

- Every line of the 24 new groups was checked for the exact text it sends and, for PowerShell, for correct syntax. None of them has been run on Windows yet.

## 0.2.0 - 2026-12-11

Four new command groups and a new start banner. 92 commands in eight groups.

### Added

- **Network (18):** my ip, public ip, wifi list, wifi saved, wifi password, wifi connect, wifi disconnect, wifi forget, ping, internet check, trace route, dns lookup, flush dns, open ports, who uses port, network adapters, mac address, network reset.
- **System (14):** system info, windows version, uptime, cpu, memory, battery, who am i, variables, set variable, startup apps, disable startup app, services, start service, stop service.
- **Apps (8):** installed apps, search apps, app info, install app, uninstall app, update app, update all apps, default apps (through the Windows package manager, winget).
- **Power (8):** lock, sleep, hibernate, sign out, restart, shutdown, shutdown timer, cancel shutdown.
- Sixteen of the new commands ask first, each with its own warning. `network reset` is critical and continues only after the word RESET is typed.
- Checks before the question: a service Windows needs is never stopped, PATH and Windows' own variables are never replaced by `set variable`, an app is never picked silently when several match a name, and a command says plainly when there is nothing to do (already running, already disabled, already up to date).
- Plain messages when the PC lacks something: no Wi-Fi adapter, Wi-Fi service off, Location permission needed for the Wi-Fi list, no battery, winget missing, sleep or hibernate unavailable.
- Fourteen more raw Windows commands on the watch-list (26 in total), each with its own warning: `netcfg -d`, `netsh ... reset`, `netsh ... delete`, `ipconfig /release`, `shutdown /s`, `shutdown /r`, `shutdown /l`, `Stop-Computer`, `Restart-Computer`, `sc stop`, `sc delete`, `net stop`, `Stop-Service` and `winget uninstall`.
- A new start banner: a pixel logo drawn with block characters in a colour run taken from the active theme, with the name, version, tagline, current folder and hint beside it. It falls back to `#` characters when colours or block characters cannot be shown, and to two plain lines in a narrow window. The program icon shows the same pixel mark.

### Changed

- `ping` and `shutdown` lines that use Windows' own switches (`ping -t host`, `shutdown /a`) go to Windows unchanged.
- `restart service <name>` is answered with the two commands to use instead; it can never be read as `restart`.
- Typing `find` alone now also offers `who uses port` and `search apps`; typing `delete` alone also offers `wifi forget`.

### Privacy

- `public ip` is the only command that asks an internet service for information by itself (one request to api.ipify.org). `internet check` sends two test messages (ping) and looks up one website name. Everything else stays on the PC or contacts only what you name.

## 0.1.0 - 2026-12-11

First version. It contains the shell itself and the first four command groups.

### Added

- The shell: its own window title, welcome lines, prompt with the current folder, colour themes (midnight, forest, ember, paper, plain), settings and command history that are kept between sessions.
- Plain-word understanding that works fully offline: several phrasings per command, polite openings such as "please" or "show me", names with spaces with or without quotes, correction of small typing mistakes, and a numbered "Did you mean" list when a line fits more than one command.
- 44 commands in four groups: Shell basics (8), Files and folders (18), Processes (10) and Disk (8). See [docs/COMMANDS.md](docs/COMMANDS.md).
- Three safety levels. Safe commands run at once. Caution commands show their own reason and ask yes or no. Critical commands show their own reason and continue only after a word is typed. Every risky command has its own warning; the build fails if one is missing or repeated.
- `delete` sends items to the Recycle Bin. `delete forever` is a separate, critical command.
- Protection for the Windows folder, Program Files, the user folder, whole drives, the Windows drive (never formatted) and the processes Windows depends on (never ended).
- Administrator permission is asked for one command at a time; the shell itself runs with normal rights.
- Normal Windows commands run inside the shell: `cmd` commands and programs on PATH through `cmd`, PowerShell commands through PowerShell. `cd`, drive changes such as `D:`, `pushd`, `popd` and `set NAME=value` are handled by the shell so that they last.
- A watch-list of twelve destructive raw Windows commands (for example `format`, `diskpart`, `rd /s`, `Remove-Item -Recurse`) that are stopped and explained before they run.
- `explain <command>` shows what a command does in Windows before it is used.

### Not in this version

- The groups Network, System, Apps, Power and Developer.
- Tab completion and a custom window. The shell uses the standard Windows console window.
- A signed program file. Windows shows an "unknown publisher" notice on first start.
