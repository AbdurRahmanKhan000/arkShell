# Changelog

All notable changes to arkShell are listed here.

## 0.9.0 - 2027-01-01

Past 1,000 commands, and covering almost every portion of Windows. The interface is unchanged from 0.8.0; what grew is what plain words can reach.

### Added

- **257 new commands in 9 new groups** (1,167 commands in 83 groups in all): developer workflow (deeper Git, project scripts, virtual environments, .env keys), system deep settings (dark mode, file extensions, clipboard history, taskbar layout, long paths, core isolation), network and security checks (encrypted DNS, TLS, SMB, remote access services, Defender cloud protection), files and text deep (folder and file-name checks, CSV/JSON/INI facts, transformed copies that never touch the original), everyday extras (media details, downloads, fonts, wallpaper history), settings and accessibility (colour, privacy, language), desktop and windows (virtual desktops, snapping, notifications, search), gaming, sharing and recovery (Game Mode, nearby sharing, troubleshooters, Storage Sense), and devices and peripherals (scanners, printer alerts, Bluetooth battery, USB power, drivers, sensors).
- **`settings search <topic>`** finds the Windows Settings page for a topic in plain words and opens it.
- **`check windows health`** shows one readable report: free disk space, restart waiting, Defender, newest update, device problems and battery.
- **`who is locking <file>`** shows which programs hold a file open; **`keep pc awake <minutes> minutes`** holds off sleep for a while; **`paste as plain text`** strips clipboard formatting.
- Four more dangerous raw Windows commands are stopped first with their own warnings (155 watched in all), including `git branch -d`, `git commit --amend` and `msdt` troubleshooters.

### Notes

- Every new risky command carries its own specific warning, as always. Settings that only open a page were kept to a minimum; the new commands show real information or change something real.
- New command lines are checked by the test suite for the exact line they send; their behaviour on a real Windows PC is, as always, proven by testing there.

## 0.8.0 - 2027-01-01

The developer-friendly interface, chosen from design pictures and built as approved. All 910 commands in 74 groups, their warnings and the watch-list are unchanged; the window around them is what grew up.

### Added

- **Two-line prompt.** The current folder and, inside a Git repository, the branch (`git:main`, or `git:main*` when files have changed) sit on the line above where you type. Outside a repository only the folder shows.
- **Syntax colours while typing.** The command, its values (numbers, quoted text, paths) and its switches (`--oneline`, `-3`, `/s`) each get their own colour, and the colours stay in the scroll-back.
- **Ghost suggestion.** The newest earlier command that starts with what you typed is shown faintly after the cursor; the Right arrow accepts it. Nothing runs until you press Enter.
- **History search with Ctrl+R.** A slim bar searches earlier commands as you type, newest first, with when each ran. Up and Down choose, Enter fills the prompt (nothing runs yet), Esc puts back what you had typed. History now remembers the time each command ran, in the same plain `history.txt` file on this PC; files from older versions are read as they are.
- **Time-and-result note.** Every finished command carries a small note at the right of its line: `0.4 s · ok`, `3.1 s · exit 1` in red when it failed, `cancelled` when you said no at a warning. Time spent reading a warning is not counted.
- **Right-click menu** in the window: Copy, Paste, Select all, Find in output, Search history, Clear, New tab, Close tab.
- **Busy dot on tabs.** A green dot marks a tab where something is running.
- **The ARK logo banner is on the page**, as in earlier versions: every new tab opens with the pixel logo and the name, version, tagline, folder and hint beside it, and `clear` keeps it at the top. The banner can still be switched off in settings.

## 0.7.0 - 2026-12-28

The custom window. arkShell now opens in its own window instead of borrowing the Windows console. All 910 commands in 74 groups, their warnings and the watch-list are unchanged; only the face around them is new.

### Added

- **Its own window with tabs in the title bar.** Each tab keeps its own folder and history. New tab with the **+** button or Ctrl+Shift+T, close with the tab's **x** or Ctrl+Shift+W, switch with Ctrl+Tab or Ctrl+1 to Ctrl+9.
- **Dark theme by default, light theme, or follow Windows**, chosen in the settings panel (gear icon or Ctrl+,) and remembered. Text size, banner on/off and keep-font are there too. "Ask before risky commands" is always on and cannot be switched off.
- **Warning cards.** A risky command shows its own warning in an amber card (red for critical) with clickable buttons beside the typed answer. Enter alone still means no, and critical commands still need their typed word.
- **Completion suggestions as you type**, with a one-line explanation and the risk level; Tab completes, Up and Down choose, Esc closes. Completion only fills in text.
- **Find in output** (Ctrl+F or the search icon), proper scrolling with scroll-back, text selection and copy (Ctrl+Shift+C), and paste (Ctrl+V).
- **Command Prompt and PowerShell programs run inside the tab** under a Windows pseudo-console, so interactive programs and their colours behave as they do in a console. On Windows versions without a pseudo-console, plain pipes are used instead.
- The status bar shows the current folder only.
- **The console face remains**: start with `--console`, or pipe input or output, and arkShell behaves as 0.6.0 did, so scripts are unchanged. `--window` forces the window.

### Changed

- New settings `window_theme` (dark, light or system) and `window_text_size` (11 to 24). `bigger text`, `smaller text`, `font size`, `font name` and `theme` now change the window and are remembered.
- The program is a window program: double-clicking opens the window with no console behind it. `--version`, `--help` and `-c` still print in the console they were started from.

## 0.6.0 - 2026-12-28

391 more commands, filling the gaps between Command Prompt/PowerShell and arkShell so raw Windows lines are rarely needed. 910 commands in 74 groups (667 safe, 221 caution, 22 critical); the watch-list grows from 110 to 151 dangerous raw commands. Passthrough of normal CMD and PowerShell lines is unchanged.

### Added

- **22 new groups:** Everyday folders, Web, Pictures, Documents, Maintenance, Virtual machines, Kubernetes, Cloud accounts, Writing tools, Dates, File operations, File types, Protection, Sign-ins, Network tools, Peripherals, Developer toolchains, App packages, Machine details, Battery, Classic Windows tools and PowerShell helpers.
- **90 commands held back from 0.4.0, reviewed and kept:** more Docker, Git, WSL, runtime, converter, data, file-tool, report, boot, energy, performance, storage, audio, display, certificate, connection, feature and service commands. Settings-page openers and near-duplicates from that draft set were left out.
- **Watch-list:** 41 more dangerous raw forms are stopped first, including `kubectl delete`, `az group delete`, `Invoke-Expression`, `cipher /e`, `compact /c`, `curl -o`, `winget source add`, `Remove-VM`, `taskkill /f` and `cmdkey /delete`, each with its own warning.
- Tab completion covers every new command and group, as it reads the same command lists.

## 0.5.0 - 2026-12-14

Tab completion, and the delivered program file is sealed. Still 519 commands in 52 groups (373 safe, 127 caution, 19 critical); no command was added or removed.

### Added

- **Tab completion.** While typing at the prompt, Tab completes command names and the opening words of phrasings (`disk cl` becomes `disk cleanup`), group names after `help`, command names after `explain`, and file and folder names in the current folder or a typed subfolder. One match is filled in; several matches fill in their common part, and pressing Tab again lists them. A name with a space is quoted for you. Completion only fills in text; it never runs anything.
- **Line editing at the prompt.** Left, Right, Home, End, Backspace and Delete work while typing, Up and Down walk through earlier commands, Ctrl+U or Escape clears the line, and Ctrl+C throws the line away and shows a fresh prompt. When the input is piped or redirected, lines are read exactly as before.
- `help` now mentions Tab completion.

### Changed

- **The delivered `arkShell.exe` is sealed.** It carries a SHA-256 fingerprint of itself and checks it at start; if the file has been changed, it says so in one plain line and does not run. A copy built from source has no seal and runs normally; `tools/stamp.py` adds the seal to a built copy. The README build section explains this.
- **The program file is harder to dig into.** Release builds strip symbols and debug information, and an internal error is reported in one plain line without file paths or internal names. The command lists and warnings are user-facing text and stay readable, as before.
- **The README is the short one**, with the logo and pictures in `docs/images`. The full command list stays in `docs/COMMANDS.md`.

## 0.4.0 - 2026-12-11

The window keeps its font and text size, font commands, and 158 more commands. 519 commands in 52 groups (373 safe, 127 caution, 19 critical).

### Fixed

- **The font and the text area changed after one or two commands** (classic console of Windows 10). arkShell switched the console to code page 65001 (UTF-8) at start. With that code page, Windows PowerShell — which many commands use — makes the classic console fall back to a raster font; the window then kept its old number of rows with smaller letters, so the text stopped above the bottom edge. arkShell no longer changes the code page at all: it writes its own text as Unicode directly, and decodes the output of Windows tools with the code page of the window.
- As a second line of defence, arkShell records the font, text size and code pages of the window at start and checks them after every command and before every `clear`. If a program changed them, they are put back and a maximised window is fitted again. `chcp <number>` typed by hand is undone with a one-line explanation.

### Added

- **Appearance (6):** font, font size, font name, bigger text, smaller text, reset font. Sizes from 10 to 36; only fixed-width fonts the console accepts; a missing font changes nothing. In Windows Terminal they say that the font is set in Windows Terminal's settings. New setting `keep_font` (off by default) remembers the choice for the next start.
- **Sound (8):** volume mixer, sound control panel, recording panel, sound card, restart audio, mute, volume up, volume down.
- **Display (7):** projection menu, duplicate screen, extend screen, pc screen only, second screen only, monitor details, colour calibration.
- **Bluetooth and wireless devices (5):** bluetooth services, restart bluetooth, bluetooth driver, bluetooth file transfer, input devices.
- **Power plans and battery (13):** power plans, active power plan, switch power plan, battery report, energy report, wake devices, supported sleep states, enable hibernation, disable hibernation, screen timeout when plugged in, screen timeout on battery, pc sleep timeout when plugged in, pc sleep timeout on battery.
- **Storage and volumes (9):** partitions, volume details, disk layout, trim status, optimise drive, disk cleanup, change drive label, mount image, dismount image.
- **Performance and diagnostics (8):** performance monitor, reliability monitor, system file check, image health check, repair windows image, memory diagnostic, top disk, page file.
- **Startup and boot (6):** boot mode, bios version, boot configuration, restart to advanced startup, restart to bios, startup folder.
- **Connections (11):** network profile, mark connection private, mark connection public, proxy status, reset system proxy, dns servers, change dns, automatic dns, routing table, enable adapter, disable adapter.
- **Certificates (6):** personal certificates, computer certificates, expiring certificates, certificate details, certificate manager, website certificate.
- **Features (7):** enabled features, feature status, enable feature, disable feature, windows features window, store apps, installed .net versions.
- **Services in depth (6):** service details, stopped automatic services, service automatic start, service manual start, disable service, service dependencies.
- **File tools (14):** compare folders, file details, mark read-only, clear read-only, hide file, unhide file, create link, link target, permissions of, newest files, duplicate files, preview rename, signature of, unblock file.
- **CSV, JSON and XML data (8):** csv sorted by, csv rows where, csv total of, json to csv, json value, check xml, encoding of, lines matching.
- **Calculators and converters (7):** percentage change, convert units, number bases, url encode, url decode, random password, unix time to date.
- **System reports (6):** system report, installed programs report, network report, wifi report, activation status, windows install date.
- **Docker containers (9):** running containers, all containers, container images, container logs, container resource use, container start, container stop, container remove, prune containers.
- **Linux on Windows (7):** linux distributions, linux subsystem status, default linux distribution to, shut down linux, add linux distribution, export linux distribution, unregister linux distribution.
- **Node.js and Python (7):** setup of node, project packages, outdated project packages, project scripts, restore project packages, create virtual environment, check python packages.
- **Git in depth (8):** merged branches, last commit, commits by author, who changed, search commit messages, tags, create tag, untracked files preview.
- Thirty-two more raw Windows commands are stopped first with their own warning (110 in total), among them `chkdsk /f`, `powercfg /delete`, `DISM /ResetBase`, `bcdboot`, `bootrec`, `icacls /grant`, `takeown /r`, `attrib /s`, `Set-Acl`, `Clear-Content`, `wsl --unregister`, `docker rm -f`, `route delete`, `certutil -delstore` and `Disable-NetAdapter`.

### Changed

- The settings list shows `keep_font`, `font` and `font_size`.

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
