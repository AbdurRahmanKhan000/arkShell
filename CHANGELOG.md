# Changelog

All notable changes to arkShell are listed here.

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
