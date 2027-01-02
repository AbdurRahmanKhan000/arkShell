<p align="center">
  <img src="docs/images/logo.png" alt="arkShell logo" width="300" />
</p>

<h1 align="center">arkShell</h1>

<p align="center"><strong>Easy commands for Windows. Type what you want in plain words.</strong></p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=flat-square" alt="Windows 10 and 11" />
  <img src="https://img.shields.io/badge/Commands-1167-5FD7FF?style=flat-square" alt="1167 commands" />
  <img src="https://img.shields.io/badge/Built%20with-Rust-875FFF?style=flat-square" alt="Built with Rust" />
  <img src="https://img.shields.io/badge/Size-under%203%20MB-brightgreen?style=flat-square" alt="Under 3 MB" />
  <img src="https://img.shields.io/badge/Telemetry-None-lightgrey?style=flat-square" alt="No telemetry" />
</p>

<p align="center">arkShell is a small, fast shell for Windows with its own window and tabs. You write <code>make folder Reports</code>, <code>kill port 3000</code> or <code>my ip</code>, and it runs the right Windows command for you. Everything you already know from Command Prompt and PowerShell still works inside it. The prompt shows your folder and Git branch, commands are coloured as you type, and each finished command carries a small note of how long it took and whether it worked.</p>

![arkShell start screen](docs/images/start.png)

## Why arkShell

- **Its own window.** Tabs in the title bar (a green dot marks a tab that is busy), dark and light themes, find-in-output, a right-click menu, and a settings panel. The old console face is still there with `--console`.
- **A developer's prompt.** The folder and Git branch sit above the line you type (`git:main*` when files have changed). Commands, values and switches are coloured as you type, a faint suggestion from your history completes with the Right arrow, and **Ctrl+R** searches earlier commands. Every finished command shows a quiet note at the right, such as `0.4 s · ok` or `3.1 s · exit 1`.
- **Plain words.** No switches to remember. Small typing mistakes are understood, and Tab completes commands and file names, with suggestions as you type.
- **Safe by design.** Risky commands stop and explain themselves before anything happens, with clear Yes and No buttons beside the typed answer.
- **Fast and light.** One program file, no installation, no account.
- **Nothing hidden.** `explain <command>` shows the real Windows command behind every easy one.
- **Private.** No telemetry and no updater. Your command history, with the times commands ran, stays in a plain text file (`history.txt`) in arkShell's settings folder on this PC.

## Safety first

Every command has a level. Each risky command carries its own warning, written for that command.

| Level | What happens |
| :--- | :--- |
| **Safe** | Runs at once. |
| **Caution** | Shows its warning and asks yes or no. |
| **Critical** | Shows its warning and asks you to type a word such as `DELETE`. |

![A critical command asks for a typed word](docs/images/safety.png)

Dangerous raw Windows commands such as `format`, `del /s` and `shutdown /s` get a warning too.

## Get started

1. Download [`arkShell.exe`](https://github.com/AbdurRahmanKhan000/arkShell/releases/latest) from the latest release and put it in any folder.
2. Double-click it. Windows may show an "unknown publisher" notice. Choose **More info**, then **Run anyway**. The arkShell window opens.
3. Type `help`. Open more tabs with the **+** button or Ctrl+Shift+T; the gear opens settings. Press Ctrl+R to search earlier commands.

## A few commands

| You type | What it does |
| :--- | :--- |
| `list` | Shows the files in the current folder |
| `copy notes.txt to Backup` | Copies a file, never overwriting |
| `find text invoice` | Searches inside text files |
| `disk space` | Shows free space on every drive |
| `my ip` | Shows this PC's addresses |
| `kill port 3000` | Closes the program using a port (asks first) |
| `shutdown in 30 minutes` | Sets a shutdown timer (asks first) |
| `explain delete` | Shows what a command does before you use it |

There are 1,167 commands in 83 groups, covering almost every portion of Windows: files and drives, apps and the Store, settings and accessibility, network and security, devices and printers, gaming and sharing, recovery, developer tools, Docker, Kubernetes and cloud accounts. New in 0.9.0 are plain-word ways into deeper settings, desktop and window behaviour, device checks, file and text inspection, and everyday lists Windows keeps out of sight — plus `settings search <topic>`, `check windows health` and `who is locking <file>`. The full list is in [docs/COMMANDS.md](docs/COMMANDS.md).

## How it works

```mermaid
flowchart LR
    A[You type a line] --> B{arkShell command?}
    B -- Yes --> C{Risk level}
    C -- Safe --> E[Run]
    C -- Caution or Critical --> D[Warn and ask] --> E
    B -- No --> F[Pass to CMD or PowerShell]
```

## Build from source

```
cargo test
cargo build --release
```

The copy handed to users is sealed with its own SHA-256 fingerprint (`python tools/stamp.py arkShell.exe`); a sealed copy checks itself at start and refuses to run if it has been changed. A copy you build from source has no seal and runs normally.

## Author

**Abdur Rahman Khan**

arkShell is part of the **ARK Ecosystem**.

[![GitHub](https://img.shields.io/badge/GitHub-AbdurRahmanKhan000-181717?style=for-the-badge&logo=github&logoColor=white)](https://github.com/AbdurRahmanKhan000)
[![Portfolio](https://img.shields.io/badge/Portfolio-arkmfk-875FFF?style=for-the-badge)](https://portfolio-arkmfk.vercel.app/)
[![LinkedIn](https://img.shields.io/badge/LinkedIn-Abdur%20Rahman%20Khan-0A66C2?style=for-the-badge&logo=linkedin&logoColor=white)](https://www.linkedin.com/in/abdur-rahman-khan-a51ba33ab/)

## License

MIT. See [LICENSE](LICENSE).
