# Changelog

All notable changes to arkShell are listed here.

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
