# arkShell command reference

Every command of arkShell 0.1.0, grouped as in `help`. This file is checked against the command lists in `commands/` by the tests, so it cannot drift from the program.

How to read it:

- Words in `<angle brackets>` are blanks you fill in. Words in `[square brackets]` are optional.
- Names with spaces can be typed as they are, or inside double quotes: `copy "my notes.txt" to Backup`.
- **Safe** commands run straight away. **Caution** commands explain the risk and ask yes or no. **Critical** commands explain the risk and continue only after you type the word shown.
- A command marked *administrator* makes Windows ask for permission for that one command.

## Shell basics

Help, history, settings and other commands of the shell itself.

### help

Shows the list of commands, a group of commands, or details of one command.

- How to type it: `help [group or command]`
- Examples: `help`, `help files`, `help copy`
- Also understood: `commands`, `what can you do`, `how do i use <topic>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the command list that is built into arkShell. Nothing is run in Windows.

### explain

Explains what a command does in Windows before you use it.

- How to type it: `explain <command>`
- Examples: `explain delete`, `explain kill port`
- Also understood: `how does <command> work`, `what does <command> do`
- Safety: Safe. Runs straight away.
- In Windows: Shows the Windows action behind a command, its risk level and whether it needs administrator permission. Nothing is run.

### clear

Clears the screen.

- How to type it: `clear`
- Examples: `clear`
- Also understood: `cls`
- Safety: Safe. Runs straight away.
- In Windows: Clears the console window, the same as `cls`.

### history

Shows the commands you typed recently.

- How to type it: `history [number]`
- Examples: `history`, `history 10`
- Also understood: `recent commands`, `last <count> commands`
- Safety: Safe. Runs straight away.
- In Windows: Reads the history file kept in the arkShell settings folder on this PC.

### settings

Shows the settings, changes one of them, or resets them all.

- How to type it: `settings | set <setting> to <value> | reset settings`
- Examples: `settings`, `set banner to off`, `set history_limit to 500`, `reset settings`
- Also understood: `preferences`, `set <key> to <value>`, `change setting <key> to <value>`, `reset settings`
- Safety: Safe. Runs straight away.
- In Windows: Reads or writes the settings file kept in the arkShell settings folder on this PC.

### theme

Shows the colour themes or switches to one of them.

- How to type it: `theme [name]`
- Examples: `theme`, `theme forest`
- Also understood: `use theme <name>`, `change theme to <name>`, `set theme to <name>`
- Safety: Safe. Runs straight away.
- In Windows: Changes the colours arkShell prints with and saves the choice in the settings file.

### about

Shows the version of the program and where it keeps its files.

- How to type it: `about`
- Examples: `about`
- Also understood: `version`
- Safety: Safe. Runs straight away.
- In Windows: Prints the version, the author and the settings folder. Nothing is run in Windows.

### exit

Closes the shell.

- How to type it: `exit`
- Examples: `exit`
- Also understood: `quit`
- Safety: Safe. Runs straight away.
- In Windows: Ends the arkShell program. Programs you started from it keep running.

## Files and folders

Look at, create, copy, move, find and remove files and folders.

### list

Lists the files and folders in the current folder or in the folder you name.

- How to type it: `list [folder]`
- Examples: `list`, `list Documents`, `list files in C:\Projects`
- Also understood: `files`, `files in <path>`, `what is in <path>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the folder contents through Windows, the same information `dir` shows.

### go to

Changes the current folder.

- How to type it: `go to <folder>   (also: go back, go up, go home)`
- Examples: `go to Documents`, `go to D:\Work`, `go up`, `go back`, `go home`
- Also understood: `go <path>`, `change folder to <path>`, `switch to <path>`, `enter <path>`
- Safety: Safe. Runs straight away.
- In Windows: Changes the working folder of the shell, the same as `cd /d`.

### where am i

Shows the full path of the current folder.

- How to type it: `where am i`
- Examples: `where am i`
- Also understood: `current folder`, `current path`, `which folder am i in`
- Safety: Safe. Runs straight away.
- In Windows: Prints the working folder of the shell, the same as `cd` without anything after it.

### open

Opens a file, folder or web address with its usual program.

- How to type it: `open <file, folder or web address>`
- Examples: `open report.pdf`, `open .`, `open https://www.microsoft.com`
- Also understood: `launch file <target>`
- Safety: Safe. Runs straight away.
- In Windows: Asks Windows to open the item with its default program, the same as double-clicking it or using `start`.

### make folder

Creates a new folder.

- How to type it: `make folder <name>`
- Examples: `make folder Reports`, `make folder Projects\2026\Drafts`
- Also understood: `create folder <name>`, `new folder <name>`, `make directory <name>`, `create directory <name>`
- Safety: Safe. Runs straight away.
- In Windows: Creates the folder and any missing parent folders, the same as `mkdir`.

### make file

Creates a new empty file.

- How to type it: `make file <name>`
- Examples: `make file notes.txt`
- Also understood: `create file <name>`, `new file <name>`
- Safety: Safe. Runs straight away.
- In Windows: Creates an empty file. An existing file with the same name is never replaced.

### copy

Copies a file or a whole folder to another place.

- How to type it: `copy <source> to <destination>`
- Examples: `copy report.docx to D:\Backup`, `copy Photos to E:\Photos-2026`
- Also understood: `duplicate <source> to <destination>`
- Safety: Safe. Runs straight away.
- In Windows: Copies the file, or the folder with everything inside it, like `copy` and `xcopy /e`. Existing items are never replaced.

### move

Moves a file or folder to another place.

- How to type it: `move <source> to <destination>`
- Examples: `move draft.txt to Archive`
- Safety: Safe. Runs straight away.
- In Windows: Moves the item, the same as `move`. Existing items are never replaced.

### rename

Gives a file or folder a new name.

- How to type it: `rename <current name> to <new name>`
- Examples: `rename draft.txt to final.txt`
- Also understood: `change name of <source> to <name>`
- Safety: Safe. Runs straight away.
- In Windows: Renames the item inside its folder, the same as `ren`. Existing items are never replaced.

### delete

Moves a file or folder to the Recycle Bin.

- How to type it: `delete <file or folder>`
- Examples: `delete old-notes.txt`, `delete "Draft folder"`
- Also understood: `remove <target>`, `remove file <target>`, `remove folder <target>`, `send <target> to recycle bin`, `recycle <target>`
- Safety: **Caution.** Asks yes or no first. This moves <target> to the Recycle Bin. It stays on the disk and can be restored until the Recycle Bin is emptied.
- In Windows: Sends the item to the Windows Recycle Bin, the same as pressing Delete in File Explorer.

### delete forever

Removes a file or folder permanently, without using the Recycle Bin.

- How to type it: `delete forever <file or folder>`
- Examples: `delete forever temp-export.csv`
- Also understood: `delete <target> forever`, `delete permanently <target>`, `delete <target> permanently`, `permanently delete <target>`, `erase <target>`
- Safety: **Critical.** You must type `DELETE` to continue. This removes <target> permanently. It will not go to the Recycle Bin and cannot be brought back.
- In Windows: Removes the item from the disk directly, like `del` for a file or `rmdir /s` for a folder.

### find file

Searches the current folder and its subfolders for files by name.

- How to type it: `find file <name> [in <folder>]`
- Examples: `find file invoice`, `find file *.pdf in Documents`
- Also understood: `search for file <name>`, `locate <name>`, `where is <name>`
- Safety: Safe. Runs straight away.
- In Windows: Walks through the folders and compares names, like `dir /s /b`. The wildcards * and ? are accepted.

### find text

Searches inside text files for a word or sentence.

- How to type it: `find text <words> [in <file or folder>]`
- Examples: `find text "total due"`, `find text error in logs`
- Also understood: `search for text <text>`, `search for text <text> in <path>`, `search text <text>`, `search text <text> in <path>`, `find word <text>`, `find word <text> in <path>`
- Safety: Safe. Runs straight away.
- In Windows: Reads text files line by line and shows matching lines, like `findstr /s /i /n`. Upper and lower case are treated the same.

### size of

Shows how much space a file or folder uses.

- How to type it: `size of <file or folder>`
- Examples: `size of Downloads`, `how big is video.mp4`
- Also understood: `size <target>`, `how big is <target>`, `how large is <target>`
- Safety: Safe. Runs straight away.
- In Windows: Adds up the sizes of the files, as the Properties window in File Explorer does.

### read file

Shows the text inside a file.

- How to type it: `read file <name>`
- Examples: `read file notes.txt`
- Also understood: `read <path>`, `show file <path>`, `view file <path>`, `print file <path>`, `contents of <path>`
- Safety: Safe. Runs straight away.
- In Windows: Prints the text of the file, the same as `type`. Files that are not text are not printed.

### zip

Packs a file or folder into a .zip archive.

- How to type it: `zip <file or folder> [to <archive name>]`
- Examples: `zip Reports`, `zip Reports to D:\Backup\reports-december.zip`
- Also understood: `compress <source>`, `compress <source> to <archive>`
- Safety: Safe. Runs straight away.
- In Windows: Creates a standard .zip archive, like `Compress-Archive` or Send to > Compressed folder. An existing archive is never replaced.

### unzip

Unpacks a .zip archive into a folder.

- How to type it: `unzip <archive> [to <folder>]`
- Examples: `unzip reports.zip`, `unzip reports.zip to D:\Restored`
- Also understood: `extract <archive>`, `extract <archive> to <destination>`, `extract <archive> into <destination>`
- Safety: Safe. Runs straight away.
- In Windows: Unpacks the archive, like `Expand-Archive` or Extract All. Files that already exist are never replaced.

### empty recycle bin

Removes everything that is in the Recycle Bin.

- How to type it: `empty recycle bin`
- Examples: `empty recycle bin`
- Also understood: `empty bin`, `clear recycle bin`, `empty trash`
- Safety: **Critical.** You must type `EMPTY` to continue. This removes every item in the Recycle Bin on all drives. Files you deleted earlier can no longer be restored.
- In Windows: Empties the Windows Recycle Bin, the same as `Clear-RecycleBin` or Empty Recycle Bin on the desktop.

## Processes

See what is running, find what uses memory or a port, and close or start programs.

### running apps

Lists the apps that have an open window, or every running process.

- How to type it: `running apps | all processes`
- Examples: `running apps`, `all processes`
- Also understood: `running programs`, `open apps`, `apps running`, `all processes`, `running processes`, `processes`, `task list`
- Safety: Safe. Runs straight away.
- In Windows: Reads the list of running processes and open windows from Windows, the information `tasklist` and Task Manager show.

### top memory

Shows the programs that use the most memory.

- How to type it: `top memory [number]`
- Examples: `top memory`, `top memory 5`
- Also understood: `top ram`, `most memory`, `what uses most memory`, `what is using memory`, `memory usage by app`
- Safety: Safe. Runs straight away.
- In Windows: Reads the memory in use by each process from Windows and sorts it, like the Memory column in Task Manager.

### top cpu

Shows the programs that use the most processor time right now.

- How to type it: `top cpu [number]`
- Examples: `top cpu`, `top cpu 5`
- Also understood: `top processor`, `most cpu`, `what uses most cpu`, `what is using cpu`, `cpu usage by app`
- Safety: Safe. Runs straight away.
- In Windows: Measures the processor time of each process over one second and sorts it, like the CPU column in Task Manager.

### find process

Finds running programs by name or by process number (PID).

- How to type it: `find process <name or PID>`
- Examples: `find process chrome`, `is notepad running`
- Also understood: `find app <name>`, `search process <name>`, `is <name> running`, `process <name>`
- Safety: Safe. Runs straight away.
- In Windows: Searches the list of running processes, like `tasklist /fi`.

### not responding

Lists the apps whose window has stopped responding.

- How to type it: `not responding`
- Examples: `not responding`
- Also understood: `frozen apps`, `hung apps`, `apps not responding`, `which apps are not responding`
- Safety: Safe. Runs straight away.
- In Windows: Asks Windows which open windows are not answering, like `tasklist /fi "status eq not responding"`.

### kill app

Closes one running program immediately, by name or by process number (PID).

- How to type it: `kill app <name or PID>`
- Examples: `kill app notepad`, `end task 4312`
- Also understood: `kill <target>`, `end task <target>`, `end app <target>`, `end process <target>`, `force close <target>`, `terminate <target>`, `stop app <target>`, `kill process <target>`
- Safety: **Caution.** Asks yes or no first. This closes <target> immediately. Anything not saved inside it will be lost.
- In Windows: Ends the process, the same as `taskkill /f /pid` or End task in Task Manager.

### kill all

Closes every running copy of a program immediately.

- How to type it: `kill all <name>`
- Examples: `kill all chrome`
- Also understood: `end all <name>`, `close all <name>`, `terminate all <name>`, `end all tasks named <name>`
- Safety: **Caution.** Asks yes or no first. This closes every running copy of <name> at once, including its background windows and tabs. Unsaved work in any of them will be lost.
- In Windows: Ends every process with that name, the same as `taskkill /f /im`.

### kill port

Closes the program that is listening on a network port.

- How to type it: `kill port <number>`
- Examples: `kill port 3000`
- Also understood: `free port <port>`, `free up port <port>`, `close port <port>`, `release port <port>`, `stop port <port>`
- Safety: **Caution.** Asks yes or no first. This closes the program that is using port <port>. A server or app that depends on it stops working and its unsaved data is lost.
- In Windows: Finds the process that listens on the port, like `netstat -ano`, and ends it, like `taskkill /f /pid`.

### run

Starts a program, optionally with extra words passed to it.

- How to type it: `run <program> [arguments]`
- Examples: `run notepad`, `run notepad notes.txt`
- Also understood: `start program <program>`, `launch <program>`, `start app <program>`
- Safety: Safe. Runs straight away.
- In Windows: Starts the program in its own window, the same as `start`.

### run as admin

Starts a program with administrator permission.

- How to type it: `run as admin <program> [arguments]`
- Examples: `run as admin cmd`
- Also understood: `run <program> as admin`, `run <program> as administrator`, `start as admin <program>`, `launch as admin <program>`
- Safety: **Caution.** Asks yes or no first. This starts <program> with full administrator rights. It will be able to change system files and settings, so run only programs you trust.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Starts the program elevated, the same as Run as administrator. Windows shows its own permission window first.

## Disk

See drives and free space, find what fills a disk, and clean, check or format a drive.

### drives

Lists the drives of this PC with their type, name and file system.

- How to type it: `drives`
- Examples: `drives`
- Also understood: `list drives`, `my drives`, `disks`, `list disks`, `volumes`
- Safety: Safe. Runs straight away.
- In Windows: Reads the list of drives from Windows, like `Get-Volume` or This PC in File Explorer.

### disk space

Shows the used and free space of every drive, or of one drive.

- How to type it: `disk space [drive]`
- Examples: `disk space`, `disk space D`
- Also understood: `free space`, `free space on <drive>`, `space on <drive>`, `storage`, `how much space is left`, `how much space is left on <drive>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the size and free space of each drive from Windows, as the drive Properties window shows.

### folder sizes

Shows the size of each folder inside a folder, largest first.

- How to type it: `folder sizes [folder]`
- Examples: `folder sizes`, `folder sizes in D:\Projects`
- Also understood: `size of folders`, `size of folders in <path>`, `what takes space`, `what takes space in <path>`
- Safety: Safe. Runs straight away.
- In Windows: Adds up the files inside every subfolder. Large folders can take some time to read.

### big files

Finds the largest files in a folder and its subfolders.

- How to type it: `big files [folder]`
- Examples: `big files`, `largest files in Downloads`
- Also understood: `largest files`, `largest files in <path>`, `biggest files`, `biggest files in <path>`, `large files`, `large files in <path>`
- Safety: Safe. Runs straight away.
- In Windows: Walks through the folders and keeps the 20 largest files. Large folders can take some time to read.

### eject usb

Prepares a USB drive or memory card for safe removal.

- How to type it: `eject usb <drive letter>`
- Examples: `eject usb E`
- Also understood: `eject <drive>`, `eject drive <drive>`, `safely remove <drive>`, `remove usb <drive>`
- Safety: Safe. Runs straight away.
- In Windows: Closes the removable drive and tells Windows to release it, the same as Eject in File Explorer.

### clean temp

Deletes the temporary files of your user account.

- How to type it: `clean temp`
- Examples: `clean temp`
- Also understood: `clear temp`, `clear temporary files`, `delete temporary files`, `remove temporary files`
- Safety: **Caution.** Asks yes or no first. This deletes temporary files. Programs that are open right now may lose unsaved temporary work.
- In Windows: Deletes what is inside your temporary folder (%TEMP%), like `del /s /q %TEMP%\*`. Files that are in use are left alone.

### check disk

Scans a drive for file system errors and reports them.

- How to type it: `check disk <drive letter>`
- Examples: `check disk C`
- Also understood: `check drive <drive>`, `scan disk <drive>`, `scan drive <drive>`, `check <drive> for errors`
- Safety: **Caution.** Asks yes or no first. This scans drive <drive> for errors, which can take a long time and slows the PC while it runs. It reports problems only and does not repair them.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `chkdsk` for the drive in read-only mode in a separate administrator window.

### format drive

Erases a drive and prepares it as empty.

- How to type it: `format drive <drive letter> [as ntfs | exfat | fat32]`
- Examples: `format drive E`, `format drive E as exfat`
- Also understood: `format disk <drive>`, `format disk <drive> as <filesystem>`, `format usb <drive>`, `format usb <drive> as <filesystem>`, `erase drive <drive>`, `wipe drive <drive>`
- Safety: **Critical.** You must type `FORMAT` to continue. This erases everything on drive <drive>. Photos, documents and programs on it are gone for good.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs the Windows `format` tool (quick format) for the drive in a separate administrator window. The Windows drive itself is always refused.

## Windows commands that are stopped first

Normal Windows commands run inside arkShell unchanged: `cmd` commands and programs through `cmd`, PowerShell commands through PowerShell. The raw commands below are stopped first, with their own warning, because they can destroy data. This check reads the typed line only; it cannot see inside scripts or batch files.

| Command | Level | Warning |
| --- | --- | --- |
| format | Critical, type `FORMAT` | The Windows format command erases the whole drive you name. Every file on that drive is lost and cannot be recovered by Windows. |
| diskpart | Critical, type `DISKPART` | DiskPart changes disks and partitions directly and does not ask before it acts. One wrong line can erase a whole disk, including Windows. |
| del / erase with `/s` | Caution | With /s, del removes matching files in this folder and in every folder below it. The files skip the Recycle Bin and cannot be restored. |
| rd / rmdir with `/s` | Caution | With /s, rd removes the folder together with all files and folders inside it. Nothing goes to the Recycle Bin. |
| reg with `delete` | Caution | This removes keys or values from the Windows Registry. Windows or installed programs can stop working if a needed entry is removed, and there is no undo. |
| bcdedit with `/set` or `/delete` or `/deletevalue` | Caution | This changes the boot configuration of Windows. A wrong value can stop the PC from starting until it is repaired from recovery media. |
| cipher with `/w` | Caution | This overwrites all free space on the drive so that deleted files can never be recovered. It can run for hours and cannot be reversed. |
| vssadmin with `delete` | Caution | This deletes shadow copies, which System Restore and Previous Versions depend on. Earlier restore points are lost for good. |
| remove-item / rm with `-recurse` or `-rf` or `-fr` | Caution | With -Recurse, Remove-Item deletes the folder and everything below it without using the Recycle Bin. The items cannot be restored afterwards. |
| format-volume | Critical, type `FORMAT` | Format-Volume erases the selected volume completely. All data stored on it is removed and Windows cannot bring it back. |
| clear-disk | Critical, type `CLEAR` | Clear-Disk removes all partitions and data from an entire physical disk, not just one drive letter. Everything on that disk is lost. |
| remove-partition | Critical, type `REMOVE` | Remove-Partition deletes a partition and the drive letter that belongs to it. All files stored on that partition become unreachable. |

44 commands in this version.
