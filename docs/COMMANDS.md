# arkShell command reference

Every command of arkShell 0.4.0, grouped as in `help`. This file is checked against the command lists in `commands/` by the tests, so it cannot drift from the program.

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

Clears the screen and keeps the banner at the top.

- How to type it: `clear`
- Examples: `clear`
- Also understood: `cls`, `clean screen`, `clean window`, `wipe screen`, `reset screen`
- Safety: Safe. Runs straight away.
- In Windows: Clears the console window and its scroll-back, the same as `cls`, and then draws the banner again with the current folder. With the banner switched off the window is left empty.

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

## Appearance

The font and the text size of this window. They change only when you ask.

### font

Shows the font and text size of this window and the fonts you can choose.

- How to type it: `font`
- Examples: `font`
- Also understood: `current font`, `which font`, `text font`, `console font`
- Safety: Safe. Runs straight away.
- In Windows: Asks Windows for the font of the console window. Nothing is changed.

### font size

Sets the text size of this window, from 10 to 36.

- How to type it: `font size <number>`
- Examples: `font size 20`, `set text size to 16`
- Also understood: `set font size to <size>`, `change font size to <size>`, `text size <size>`, `set text size to <size>`, `change text size to <size>`
- Safety: Safe. Runs straight away.
- In Windows: Asks Windows to draw the console window with the same font at the new height in pixels. Only this window changes; other windows and the Windows settings stay as they are.

### font name

Switches this window to another fixed-width font, for example Consolas.

- How to type it: `font name <font>`
- Examples: `font name Consolas`, `set font to Cascadia Mono`, `use font Lucida Console`
- Also understood: `font <name>`, `set font to <name>`, `change font to <name>`, `use font <name>`, `text font <name>`
- Safety: Safe. Runs straight away.
- In Windows: Asks Windows to draw the console window with the named font at the current size. The console accepts fixed-width fonts that are installed on this PC; when Windows cannot use the font, the old one stays.

### bigger text

Makes the text of this window one step larger.

- How to type it: `bigger text`
- Examples: `bigger text`
- Also understood: `larger text`, `bigger font`, `larger font`, `increase font size`, `increase text size`, `make text bigger`, `make text larger`, `zoom in`
- Safety: Safe. Runs straight away.
- In Windows: Raises the font height of the console window by two pixels, up to 36.

### smaller text

Makes the text of this window one step smaller.

- How to type it: `smaller text`
- Examples: `smaller text`
- Also understood: `smaller font`, `decrease font size`, `decrease text size`, `reduce font size`, `reduce text size`, `make text smaller`, `zoom out`
- Safety: Safe. Runs straight away.
- In Windows: Lowers the font height of the console window by two pixels, down to 10.

### reset font

Puts back the font and text size this window had when arkShell started.

- How to type it: `reset font`
- Examples: `reset font`
- Also understood: `reset text size`, `default font`, `restore font`, `original font`, `normal text size`, `reset zoom`
- Safety: Safe. Runs straight away.
- In Windows: Asks Windows to draw the console window with the font and size that were in use when arkShell started, and forgets a font kept in the settings.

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

## Network

See your addresses, manage Wi-Fi, test a connection and find what uses a port.

### my ip

Shows the address of this PC on your local network.

- How to type it: `my ip`
- Examples: `my ip`
- Also understood: `ip`, `ip address`, `local ip`, `local ip address`, `show ip`, `show ip address`, `what is my ip`, `what is my ip address`
- Safety: Safe. Runs straight away.
- In Windows: Reads the IPv4 and IPv6 address, subnet mask and gateway of each connected adapter from Windows, the information `ipconfig` shows.

### public ip

Shows the address the internet sees for your connection.

- How to type it: `public ip`
- Examples: `public ip`
- Also understood: `external ip`, `external ip address`, `internet ip`, `what is my public ip`, `show public ip`
- Safety: Safe. Runs straight away.
- In Windows: Sends one request to the public address service api.ipify.org and shows the address it answers with, like `curl https://api.ipify.org`. This is the only command of arkShell that asks an internet service for information by itself; nothing about you or this PC is sent with it.

### wifi list

Lists the Wi-Fi networks in range with their signal strength and security.

- How to type it: `wifi list`
- Examples: `wifi list`
- Also understood: `list wifi`, `wifi networks`, `list wifi networks`, `available wifi`, `available networks`, `nearby wifi`, `scan wifi`, `show wifi networks`
- Safety: Safe. Runs straight away.
- In Windows: Asks the Wi-Fi adapter which networks it can see, the same as `netsh wlan show networks mode=bssid`.

### wifi saved

Lists the Wi-Fi networks this PC remembers.

- How to type it: `wifi saved`
- Examples: `wifi saved`
- Also understood: `saved wifi`, `saved wifi networks`, `saved networks`, `known wifi`, `known networks`, `wifi profiles`, `remembered wifi`
- Safety: Safe. Runs straight away.
- In Windows: Reads the saved Wi-Fi profiles, the same as `netsh wlan show profiles`.

### wifi password

Shows the saved password of the current Wi-Fi network or of a saved network you name.

- How to type it: `wifi password [network name]`
- Examples: `wifi password`, `wifi password "Home Network"`
- Also understood: `show wifi password`, `show wifi password of <name>`, `password of wifi <name>`, `wifi key`, `wifi key <name>`
- Safety: **Caution.** Asks yes or no first. This shows the saved Wi-Fi password on screen. Anyone who can see your screen can read it.
- In Windows: Reads the saved profile with its key, the same as `netsh wlan show profile name="<network>" key=clear`.

### wifi connect

Connects to a Wi-Fi network that this PC already remembers.

- How to type it: `wifi connect <network name>`
- Examples: `wifi connect "Home Network"`
- Also understood: `connect wifi <name>`, `connect to wifi <name>`, `connect to network <name>`, `join wifi <name>`, `join network <name>`
- Safety: Safe. Runs straight away.
- In Windows: Asks Windows to join the saved network, the same as `netsh wlan connect name="<network>"`.

### wifi disconnect

Disconnects this PC from the current Wi-Fi network.

- How to type it: `wifi disconnect`
- Examples: `wifi disconnect`
- Also understood: `disconnect wifi`, `disconnect from wifi`, `wifi off`, `leave wifi`, `leave network`
- Safety: Safe. Runs straight away.
- In Windows: Asks Windows to leave the current Wi-Fi network, the same as `netsh wlan disconnect`. The network stays saved.

### wifi forget

Removes a saved Wi-Fi network and its password from this PC.

- How to type it: `wifi forget <network name>`
- Examples: `wifi forget "Cafe Guest"`
- Also understood: `forget wifi <name>`, `forget network <name>`, `forget wifi network <name>`, `remove wifi <name>`, `remove saved wifi <name>`, `delete wifi <name>`, `delete saved wifi <name>`
- Safety: **Caution.** Asks yes or no first. This removes the saved network <name> and its password from this PC. To use that network again you must type its password again.
- In Windows: Deletes the saved profile, the same as `netsh wlan delete profile name="<network>"`.

### ping

Tests whether a website or device answers, and how quickly.

- How to type it: `ping <address> [number of times]`
- Examples: `ping google.com`, `ping 192.168.1.1 10 times`
- Also understood: `is <host> reachable`, `can i reach <host>`, `check connection to <host>`, `test connection to <host>`
- Safety: Safe. Runs straight away.
- In Windows: Sends four small test messages to the address and times the replies, the same as `ping -n 4 <address>`. A line with ping switches, such as `ping -t google.com`, goes to the Windows ping unchanged.

### internet check

Checks step by step whether this PC can reach the internet.

- How to type it: `internet check`
- Examples: `internet check`
- Also understood: `check internet`, `check internet connection`, `internet status`, `test internet`, `am i online`, `am i connected`, `is internet working`, `connection check`
- Safety: Safe. Runs straight away.
- In Windows: Checks in order that this PC has a network address, that the router answers, that the public address 1.1.1.1 answers and that a website name can be found, like `ipconfig`, `ping` and `nslookup` run one after another.

### trace route

Shows each step the connection takes to reach a website or device.

- How to type it: `trace route <address>`
- Examples: `trace route google.com`
- Also understood: `trace <host>`, `route to <host>`, `path to <host>`, `show route to <host>`
- Safety: Safe. Runs straight away.
- In Windows: Follows the route hop by hop, the same as `tracert <address>`. It can take a minute, and Ctrl+C stops it.

### dns lookup

Finds the addresses that belong to a website name.

- How to type it: `dns lookup <website name>`
- Examples: `dns lookup microsoft.com`, `ip of github.com`
- Also understood: `dns <host>`, `lookup <host>`, `look up <host>`, `resolve <host>`, `ip of <host>`, `what is ip of <host>`, `address of <host>`
- Safety: Safe. Runs straight away.
- In Windows: Asks Windows to find the addresses of the name through your DNS server, like `nslookup <name>` or `Resolve-DnsName`.

### flush dns

Clears the list of website addresses that Windows remembers.

- How to type it: `flush dns`
- Examples: `flush dns`
- Also understood: `clear dns`, `clear dns cache`, `reset dns cache`, `empty dns cache`
- Safety: **Caution.** Asks yes or no first. This clears the website addresses Windows has remembered. The next visit to each site is slightly slower while its address is looked up again.
- In Windows: Empties the DNS resolver cache, the same as `ipconfig /flushdns`.

### open ports

Lists the TCP ports on this PC that programs are listening on.

- How to type it: `open ports`
- Examples: `open ports`
- Also understood: `listening ports`, `list ports`, `list open ports`, `ports in use`, `used ports`, `show open ports`, `which ports are open`
- Safety: Safe. Runs straight away.
- In Windows: Reads the listening TCP ports with the program behind each one, the information `netstat -ano` and `tasklist` show together.

### who uses port

Shows which program is using a network port.

- How to type it: `who uses port <number>`
- Examples: `who uses port 3000`
- Also understood: `who is using port <port>`, `what uses port <port>`, `what is using port <port>`, `which app uses port <port>`, `which program uses port <port>`, `port <port>`, `find port <port>`, `check port <port>`
- Safety: Safe. Runs straight away.
- In Windows: Finds the connection on that port and the program that owns it, like `netstat -ano | findstr :<port>` followed by `tasklist /fi "pid eq <number>"`.

### network adapters

Lists every network adapter of this PC with its addresses and details.

- How to type it: `network adapters`
- Examples: `network adapters`
- Also understood: `adapters`, `list adapters`, `list network adapters`, `network cards`, `network interfaces`, `network connections`, `show adapters`
- Safety: Safe. Runs straight away.
- In Windows: Reads every network adapter with its description, addresses and state from Windows, the information `ipconfig /all` shows.

### mac address

Shows the hardware (MAC) address of each network adapter.

- How to type it: `mac address`
- Examples: `mac address`
- Also understood: `mac`, `physical address`, `hardware address`, `show mac address`, `what is my mac address`
- Safety: Safe. Runs straight away.
- In Windows: Reads the physical address of each adapter from Windows, the information `getmac /v` and `ipconfig /all` show.

### network reset

Removes and reinstalls all network adapters and returns network settings to their defaults.

- How to type it: `network reset`
- Examples: `network reset`
- Also understood: `reset network`, `reset network settings`, `reset all network settings`, `reset network adapters`, `full network reset`
- Safety: **Critical.** You must type `RESET` to continue. This removes all saved Wi-Fi networks and network settings. You will have to reconnect and the PC must restart.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `netcfg -d` in a separate administrator window, the same clean-up as Network reset in Windows Settings. The PC is not restarted for you; restart it yourself to finish.

## System

See details of this PC and of Windows, and manage variables, startup apps and services.

### system info

Shows a short overview of this PC: name, maker and model, Windows edition, processor and memory.

- How to type it: `system info`
- Examples: `system info`, `pc specs`
- Also understood: `pc info`, `computer info`, `about this pc`, `pc specs`, `specs`, `computer specs`
- Safety: Safe. Runs straight away.
- In Windows: Reads the computer name, model, Windows edition, processor and installed memory from Windows, a short form of what `systeminfo` and Settings > System > About show.

### windows version

Shows the Windows edition, version and build number.

- How to type it: `windows version`
- Examples: `windows version`
- Also understood: `windows build`, `os version`, `which windows`, `which windows do i have`, `which version of windows`
- Safety: Safe. Runs straight away.
- In Windows: Reads the edition, version (for example 23H2) and build number from Windows, the same facts the `winver` window and the `ver` command show.

### uptime

Shows how long the PC has been running since it last started.

- How to type it: `uptime`
- Examples: `uptime`
- Also understood: `up time`, `last boot`, `last restart`, `how long has pc been on`, `how long has computer been on`, `when did pc start`
- Safety: Safe. Runs straight away.
- In Windows: Reads the last start time from Windows, like `(Get-CimInstance Win32_OperatingSystem).LastBootUpTime`, and works out the time since then.

### cpu

Shows the processor model, its logical processors and how busy it is right now.

- How to type it: `cpu`
- Examples: `cpu`
- Also understood: `processor`, `processor info`, `processor usage`, `how busy is cpu`
- Safety: Safe. Runs straight away.
- In Windows: Reads the processor name and the number of logical processors from Windows, like `Get-CimInstance Win32_Processor`, and measures the load over one second, like the CPU graph in Task Manager.

### memory

Shows how much memory (RAM) is installed, in use and free.

- How to type it: `memory`
- Examples: `memory`
- Also understood: `ram`, `ram info`, `ram usage`, `how much ram`, `how much memory`, `free memory`
- Safety: Safe. Runs straight away.
- In Windows: Reads the installed, used and free memory from Windows, the numbers the Memory page of Task Manager shows.

### battery

Shows the battery charge, whether the charger is connected and the estimated time left.

- How to type it: `battery`
- Examples: `battery`
- Also understood: `how much battery`, `how much battery is left`, `is pc charging`
- Safety: Safe. Runs straight away.
- In Windows: Reads the power status from Windows, the same information the battery icon in the taskbar shows. A PC without a battery is reported as such.

### who am i

Shows the user account you are signed in with, the PC name and whether the account is an administrator.

- How to type it: `who am i`
- Examples: `who am i`
- Also understood: `current user`, `user name`, `username`, `which user am i`, `signed in user`, `am i administrator`, `am i admin`
- Safety: Safe. Runs straight away.
- In Windows: Reads the signed-in account and its groups from Windows, like `whoami` and `whoami /groups`.

### variables

Lists the environment variables, or shows the value of one of them.

- How to type it: `variables | variable <name>`
- Examples: `variables`, `variable TEMP`
- Also understood: `environment variables`, `list variables`, `env variables`, `variable <name>`, `environment variable <name>`, `value of variable <name>`, `value of <name> variable`
- Safety: Safe. Runs straight away.
- In Windows: Reads the environment variables this shell runs with, the same as `set` for all of them or `echo %NAME%` for one.

### set variable

Saves an environment variable for your user account.

- How to type it: `set variable <name> to <value>`
- Examples: `set variable JAVA_HOME to "C:\Program Files\Java\jdk-21"`, `set variable EDITOR to notepad`
- Also understood: `set environment variable <name> to <value>`, `change variable <name> to <value>`, `create variable <name> with value <value>`, `save variable <name> as <value>`
- Safety: **Caution.** Asks yes or no first. This saves the variable <name> for your user account and replaces any value it already has. Programs that read it may behave differently the next time they start.
- In Windows: Stores the variable for your account, the same as `setx NAME value`. Programs that are already open keep the old value until they are restarted.

### startup apps

Lists the apps that start automatically when you sign in to Windows.

- How to type it: `startup apps`
- Examples: `startup apps`
- Also understood: `startup programs`, `startup items`, `apps at startup`, `list startup apps`, `what starts with windows`, `what runs at startup`
- Safety: Safe. Runs straight away.
- In Windows: Reads the startup entries from the Run keys of the Registry and the Startup folders, the list the Startup apps page of Task Manager shows, with each entry marked enabled or disabled.

### disable startup app

Stops an app from starting automatically when you sign in. The app itself stays installed.

- How to type it: `disable startup app <name>`
- Examples: `disable startup app Spotify`
- Also understood: `disable startup <name>`, `turn off startup app <name>`, `remove <name> from startup`, `stop <name> from starting with windows`, `disable <name> at startup`
- Safety: **Caution.** Asks yes or no first. This stops <name> from starting when you sign in to Windows. Background features it provides, such as syncing or update checks, will not run until you open the app yourself.
- In Windows: Marks the startup entry as disabled, the same as Disable on the Startup apps page of Task Manager. The entry is kept, so it can be enabled there again.

### services

Lists the Windows services with their state, or shows the details of one service.

- How to type it: `services | service <name>`
- Examples: `services`, `running services`, `service Spooler`
- Also understood: `list services`, `windows services`, `running services`, `all services`, `service <name>`, `service status <name>`, `status of service <name>`, `is service <name> running`
- Safety: Safe. Runs straight away.
- In Windows: Reads the service list from Windows, like `sc query` or `Get-Service`. Nothing is started or stopped.

### start service

Starts a Windows service.

- How to type it: `start service <name>`
- Examples: `start service Spooler`
- Also understood: `start <name> service`, `start windows service <name>`, `turn on service <name>`, `enable service <name>`
- Safety: **Caution.** Asks yes or no first. This starts the <name> service with administrator rights. It keeps running in the background and uses memory and processor time until it is stopped again.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Starts the service, the same as `sc start` or `net start` in an administrator window. The startup type of the service is not changed.

### stop service

Stops a running Windows service.

- How to type it: `stop service <name>`
- Examples: `stop service Spooler`
- Also understood: `stop <name> service`, `stop windows service <name>`, `turn off service <name>`, `end service <name>`
- Safety: **Caution.** Asks yes or no first. This stops the <name> service. Windows features and apps that depend on it stop working until the service is started again or the PC restarts.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Stops the service, the same as `sc stop` or `net stop` in an administrator window. Services that Windows needs in order to keep running are always refused.

### restart service

Stops a Windows service and starts it again.

- How to type it: `restart service <name>`
- Examples: `restart service Spooler`
- Also understood: `restart <name> service`, `restart windows service <name>`, `reboot service <name>`, `reboot <name> service`
- Safety: **Caution.** Asks yes or no first. This stops the <name> service and starts it again. Work that the service is doing is interrupted, and services that depend on it are stopped and are not started again.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `net stop` and then `net start` for the service in one administrator window, and then checks that the service is running in a new process. Services that Windows needs in order to keep running are always refused. The PC itself is never restarted.

## Apps

See installed apps, and find, install, update or remove apps with winget.

### installed apps

Lists the apps installed on this PC, or only those whose name contains a word.

- How to type it: `installed apps [name]`
- Examples: `installed apps`, `installed apps office`, `is git installed`
- Also understood: `installed programs`, `installed programs <name>`, `installed software`, `list apps`, `list installed apps`, `apps`, `is <name> installed`, `do i have <name>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the uninstall entries of the Registry, the list Settings > Apps > Installed apps is built from. Apps from the Microsoft Store are not in that list; `winget list` shows those too.

### search apps

Searches the Windows package manager for apps that can be installed.

- How to type it: `search apps <name>`
- Examples: `search apps vlc`, `find software pdf reader`
- Also understood: `search app <name>`, `search for app <name>`, `search for apps <name>`, `find app to install <name>`, `find software <name>`, `look up app <name>`, `available apps <name>`
- Safety: Safe. Runs straight away.
- In Windows: Searches the winget catalogue over the internet, the same as `winget search`. Nothing is downloaded or installed.

### app info

Shows the details of an app: publisher, version, home page and where it is downloaded from.

- How to type it: `app info <name>`
- Examples: `app info vlc`
- Also understood: `app details <name>`, `info about app <name>`, `details of app <name>`, `about app <name>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the package details from the winget catalogue, the same as `winget show`. Nothing is installed.

### install app

Downloads and installs an app with the Windows package manager.

- How to type it: `install app <name>`
- Examples: `install app vlc`, `install 7zip`
- Also understood: `install <name>`, `install program <name>`, `install software <name>`, `download and install <name>`, `get app <name>`, `add app <name>`
- Safety: **Caution.** Asks yes or no first. This downloads <name> from the internet and installs it on this PC. Install only software you know and trust, because an installer can change system settings.
- In Windows: Installs the exact package found for the name, the same as `winget install --id <package> --exact`. The installer may show its own windows and Windows may ask for administrator permission.

### uninstall app

Removes an installed app from this PC.

- How to type it: `uninstall app <name>`
- Examples: `uninstall app vlc`
- Also understood: `uninstall <name>`, `uninstall program <name>`, `uninstall software <name>`, `remove app <name>`, `remove program <name>`, `remove software <name>`
- Safety: **Caution.** Asks yes or no first. This removes <name> from this PC. Settings and data stored inside the app may be deleted with it, and it must be installed again before it can be used.
- In Windows: Runs the uninstaller of the app, the same as `winget uninstall --id <package> --exact` or Uninstall in Settings > Apps.

### update app

Updates one installed app to its newest version.

- How to type it: `update app <name>`
- Examples: `update app vlc`
- Also understood: `update <name>`, `update program <name>`, `update software <name>`, `upgrade app <name>`, `upgrade <name>`, `upgrade program <name>`
- Safety: **Caution.** Asks yes or no first. This replaces <name> with its newest version. The app is closed while it is updated, so save your work in it first; returning to the old version is not offered.
- In Windows: Updates the package, the same as `winget upgrade --id <package> --exact`. Windows may ask for administrator permission.

### update all apps

Updates every installed app that has a newer version.

- How to type it: `update all apps`
- Examples: `update all apps`
- Also understood: `update all`, `update all programs`, `update all software`, `update everything`, `upgrade all apps`, `upgrade all`, `upgrade everything`, `update apps`
- Safety: **Caution.** Asks yes or no first. This updates every app that has a newer version, one after another. It can take a long time, uses a lot of internet data and closes open apps while they are updated.
- In Windows: Shows the apps with a newer version, like `winget upgrade`, then updates them all, the same as `winget upgrade --all`.

### default apps

Opens the Windows page where the default browser, mail app and other default apps are chosen.

- How to type it: `default apps`
- Examples: `default apps`
- Also understood: `default programs`, `default app settings`, `change default apps`, `choose default apps`, `default browser`
- Safety: Safe. Runs straight away.
- In Windows: Opens Settings > Apps > Default apps, the same as `start ms-settings:defaultapps`. Windows lets only the user change a default, so nothing is changed by the shell.

## Power

Lock the PC, put it to sleep, sign out, restart it or shut it down, now or after a delay.

### lock

Locks the PC. Apps stay open and the password or PIN is needed to return.

- How to type it: `lock`
- Examples: `lock`
- Safety: Safe. Runs straight away.
- In Windows: Locks the session, the same as pressing Windows+L or `rundll32.exe user32.dll,LockWorkStation`.

### sleep

Puts the PC to sleep. Open apps are kept in memory and return when the PC wakes.

- How to type it: `sleep`
- Examples: `sleep`
- Also understood: `put pc to sleep`, `put computer to sleep`, `suspend`, `standby`
- Safety: Safe. Runs straight away.
- In Windows: Asks Windows to enter sleep, the same as Power > Sleep in the Start menu.

### hibernate

Saves the open session to disk and turns the PC off. Everything returns at the next start.

- How to type it: `hibernate`
- Examples: `hibernate`
- Also understood: `hibernation`, `put pc to hibernate`
- Safety: Safe. Runs straight away.
- In Windows: Asks Windows to hibernate, the same as `shutdown /h`. It works only when hibernation is switched on (`powercfg /a` lists what the PC supports).

### sign out

Signs you out of Windows. The PC stays on.

- How to type it: `sign out`
- Examples: `sign out`
- Also understood: `sign off`, `log out`, `log off`, `log out of windows`
- Safety: **Caution.** Asks yes or no first. This signs you out of Windows and closes every app in your session. Work that has not been saved in an open app will be lost.
- In Windows: Ends your Windows session, the same as `shutdown /l` or Sign out in the Start menu.

### restart

Restarts the PC immediately.

- How to type it: `restart`
- Examples: `restart`
- Also understood: `reboot`, `reboot pc`, `reboot computer`
- Safety: **Caution.** Asks yes or no first. This restarts the PC straight away. Every open app is closed, unsaved work is lost, and downloads or file copies in progress are interrupted.
- In Windows: Restarts Windows, the same as `shutdown /r /t 0` or Power > Restart in the Start menu.

### shutdown

Turns the PC off immediately.

- How to type it: `shutdown`
- Examples: `shutdown`
- Also understood: `shut down`, `shut down pc`, `shut down computer`, `turn off pc`, `turn off computer`, `power off`, `switch off pc`
- Safety: **Caution.** Asks yes or no first. This turns the PC off now. Unsaved work in open apps is lost, and the PC stays off until the power button is pressed.
- In Windows: Shuts Windows down, the same as `shutdown /s /t 0` or Power > Shut down in the Start menu.

### shutdown timer

Schedules the PC to turn off after a number of minutes.

- How to type it: `shutdown in <minutes> minutes`
- Examples: `shutdown in 30 minutes`, `shutdown timer 90`
- Also understood: `shutdown in <minutes> minutes`, `shutdown in <minutes>`, `shut down in <minutes> minutes`, `shut down in <minutes>`, `shutdown after <minutes> minutes`, `shut down after <minutes> minutes`, `turn off pc in <minutes> minutes`, `turn off in <minutes> minutes`, `power off in <minutes> minutes`, `schedule shutdown in <minutes> minutes`
- Safety: **Caution.** Asks yes or no first. This schedules the PC to turn off in <minutes> minutes. Anything still unsaved at that moment is lost; type cancel shutdown before then to stop the timer.
- In Windows: Starts the Windows shutdown timer, the same as `shutdown /s /t <seconds>`. Windows shows a notice shortly before the PC turns off.

### cancel shutdown

Cancels a shutdown or restart that was scheduled with a timer.

- How to type it: `cancel shutdown`
- Examples: `cancel shutdown`
- Also understood: `cancel shut down`, `cancel restart`, `abort shutdown`, `stop shutdown`, `stop shutdown timer`, `do not shut down`
- Safety: Safe. Runs straight away.
- In Windows: Cancels the Windows shutdown timer, the same as `shutdown /a`. When no shutdown is scheduled, the shell says so.

## Windows Settings

Open the page of the Windows Settings app you name, such as display or sound.

### windows settings

Opens the Windows Settings app on its home page.

- How to type it: `windows settings`
- Examples: `windows settings`
- Also understood: `pc settings`, `computer settings`, `system settings`, `settings app`, `launch windows settings`, `open windows settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app with `ms-settings:`, the same window the gear icon in the Start menu opens. Nothing is changed until you change it there.
- The line it runs (cmd): `start ms-settings:`

### screen settings

Opens the Display page of Windows Settings. Resolution, scaling, orientation and multiple screens are set there.

- How to type it: `screen settings`
- Examples: `screen settings`
- Also understood: `monitor settings`, `settings for display`, `resolution settings`, `scaling settings`, `launch display settings`, `display settings`, `open display settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:display` (System > Display on Windows 10, System > Display on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:display`

### night light settings

Opens the Night light page of Windows Settings.

- How to type it: `night light settings`
- Examples: `night light settings`
- Also understood: `night light`, `blue light settings`, `night mode settings`, `launch night light settings`, `open night light settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:nightlight` (System > Display > Night light settings on Windows 10, System > Display > Night light on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:nightlight`

### sound settings

Opens the Sound page of Windows Settings. Output and input devices and their volume are chosen there.

- How to type it: `sound settings`
- Examples: `sound settings`
- Also understood: `audio settings`, `volume settings`, `speaker settings`, `launch sound settings`, `open sound settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:sound` (System > Sound on Windows 10, System > Sound on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:sound`

### notification settings

Opens the Notifications page of Windows Settings.

- How to type it: `notification settings`
- Examples: `notification settings`
- Also understood: `notifications settings`, `settings for notifications`, `app notification settings`, `launch notification settings`, `open notification settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:notifications` (System > Notifications & actions on Windows 10, System > Notifications on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:notifications`

### focus assist settings

Opens the Focus assist page of Windows Settings. Windows 11 calls this page Focus and keeps Do not disturb under Notifications.

- How to type it: `focus assist settings`
- Examples: `focus assist settings`
- Also understood: `focus assist`, `focus settings`, `do not disturb settings`, `quiet hours settings`, `launch focus settings`, `open focus settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:quiethours` (System > Focus assist on Windows 10, System > Focus on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:quiethours`

### power settings

Opens the Power & sleep page of Windows Settings. Screen and sleep timers are set there.

- How to type it: `power settings`
- Examples: `power settings`
- Also understood: `power and sleep settings`, `screen timeout settings`, `power and battery settings`, `launch power settings`, `open power settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:powersleep` (System > Power & sleep on Windows 10, System > Power & battery on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:powersleep`

### storage settings

Opens the Storage page of Windows Settings. It shows what uses the system drive and holds Storage Sense.

- How to type it: `storage settings`
- Examples: `storage settings`
- Also understood: `storage sense settings`, `settings for storage`, `storage usage settings`, `launch storage settings`, `open storage settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:storagesense` (System > Storage on Windows 10, System > Storage on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:storagesense`

### bluetooth settings

Opens the Bluetooth page of Windows Settings. Bluetooth is switched on or off and devices are paired there.

- How to type it: `bluetooth settings`
- Examples: `bluetooth settings`
- Also understood: `bluetooth and devices settings`, `pair bluetooth device`, `add bluetooth device`, `launch bluetooth settings`, `open bluetooth settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:bluetooth` (Devices > Bluetooth & other devices on Windows 10, Bluetooth & devices on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:bluetooth`

### mouse settings

Opens the Mouse page of Windows Settings.

- How to type it: `mouse settings`
- Examples: `mouse settings`
- Also understood: `pointer settings`, `mouse speed settings`, `settings for mouse`, `launch mouse settings`, `open mouse settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:mousetouchpad` (Devices > Mouse on Windows 10, Bluetooth & devices > Mouse on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:mousetouchpad`

### keyboard settings

Opens the Typing page of Windows Settings. Autocorrect, text suggestions and the advanced keyboard options are there.

- How to type it: `keyboard settings`
- Examples: `keyboard settings`
- Also understood: `typing settings`, `autocorrect settings`, `settings for keyboard`, `launch keyboard settings`, `open keyboard settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:typing` (Devices > Typing on Windows 10, Time & language > Typing on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:typing`

### wifi settings

Opens the Wi-Fi page of Windows Settings. The page exists only on a PC with a Wi-Fi adapter.

- How to type it: `wifi settings`
- Examples: `wifi settings`
- Also understood: `wi-fi settings`, `wireless settings`, `settings for wifi`, `launch wifi settings`, `open wifi settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:network-wifi` (Network & Internet > Wi-Fi on Windows 10, Network & internet > Wi-Fi on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:network-wifi`

### network settings

Opens the Network & internet page of Windows Settings.

- How to type it: `network settings`
- Examples: `network settings`
- Also understood: `network status`, `network and internet settings`, `internet settings`, `launch network settings`, `open network settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:network-status` (Network & Internet > Status on Windows 10, Network & internet on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:network-status`

### proxy settings

Opens the Proxy page of Windows Settings.

- How to type it: `proxy settings`
- Examples: `proxy settings`
- Also understood: `proxy server settings`, `settings for proxy`, `internet proxy settings`, `launch proxy settings`, `open proxy settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:network-proxy` (Network & Internet > Proxy on Windows 10, Network & internet > Proxy on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:network-proxy`

### background settings

Opens the Background page of Windows Settings. The desktop picture is chosen there.

- How to type it: `background settings`
- Examples: `background settings`
- Also understood: `wallpaper settings`, `desktop background settings`, `change wallpaper`, `change desktop background`, `launch background settings`, `open background settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:personalization-background` (Personalization > Background on Windows 10, Personalization > Background on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:personalization-background`

### colour settings

Opens the Colors page of Windows Settings. Dark or light mode and the accent colour are chosen there.

- How to type it: `colour settings`
- Examples: `colour settings`
- Also understood: `colours settings`, `colors settings`, `dark mode settings`, `light mode settings`, `accent colour settings`, `launch colour settings`, `open colour settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:personalization-colors` (Personalization > Colors on Windows 10, Personalization > Colors on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:personalization-colors`

### apps and features

Opens the Apps & features page of Windows Settings. Installed apps can be repaired, moved or uninstalled there.

- How to type it: `apps and features`
- Examples: `apps and features`
- Also understood: `apps settings`, `installed apps settings`, `app settings`, `launch apps settings`, `open apps settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:appsfeatures` (Apps > Apps & features on Windows 10, Apps > Installed apps on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:appsfeatures`

### account settings

Opens the Your info page of Windows Settings.

- How to type it: `account settings`
- Examples: `account settings`
- Also understood: `accounts settings`, `your info`, `microsoft account settings`, `user account settings`, `launch account settings`, `open account settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:yourinfo` (Accounts > Your info on Windows 10, Accounts > Your info on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:yourinfo`

### sign-in options

Opens the Sign-in options page of Windows Settings. The password, PIN, fingerprint and face sign-in are managed there.

- How to type it: `sign-in options`
- Examples: `sign-in options`
- Also understood: `sign in options`, `sign-in settings`, `password settings`, `pin settings`, `windows hello settings`, `launch sign-in options`, `open sign-in options`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:signinoptions` (Accounts > Sign-in options on Windows 10, Accounts > Sign-in options on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:signinoptions`

### clock settings

Opens the Date & time page of Windows Settings.

- How to type it: `clock settings`
- Examples: `clock settings`
- Also understood: `settings for date and time`, `change date and time`, `timezone settings`, `change time zone`, `launch date and time settings`, `open date and time settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:dateandtime` (Time & Language > Date & time on Windows 10, Time & language > Date & time on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:dateandtime`

### language settings

Opens the Language page of Windows Settings.

- How to type it: `language settings`
- Examples: `language settings`
- Also understood: `languages settings`, `language and region settings`, `keyboard language settings`, `add language`, `launch language settings`, `open language settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:regionlanguage` (Time & Language > Language on Windows 10, Time & language > Language & region on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:regionlanguage`

### camera privacy

Opens the Camera privacy page of Windows Settings. It lists which apps may use the camera.

- How to type it: `camera privacy`
- Examples: `camera privacy`
- Also understood: `camera permissions`, `camera access`, `which apps can use camera`, `launch camera privacy settings`, `open camera privacy settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:privacy-webcam` (Privacy > Camera on Windows 10, Privacy & security > Camera on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:privacy-webcam`

### microphone privacy

Opens the Microphone privacy page of Windows Settings. It lists which apps may use the microphone.

- How to type it: `microphone privacy`
- Examples: `microphone privacy`
- Also understood: `microphone permissions`, `microphone access`, `which apps can use microphone`, `launch microphone privacy settings`, `open microphone privacy settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:privacy-microphone` (Privacy > Microphone on Windows 10, Privacy & security > Microphone on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:privacy-microphone`

### about settings

Opens the About page of Windows Settings. It shows the device name, processor, memory and Windows edition, and has the Rename this PC button.

- How to type it: `about settings`
- Examples: `about settings`
- Also understood: `about page`, `device specifications`, `pc name settings`, `about pc settings`, `launch about settings`, `open about settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings app at `ms-settings:about` (System > About on Windows 10, System > About on Windows 11). Nothing is changed until you change it on that page.
- The line it runs (cmd): `start ms-settings:about`

## Windows tools

Open the classic Windows tools by name, such as Task Manager or Disk Management.

### windows control panel

Opens the classic Windows Control Panel.

- How to type it: `windows control panel`
- Examples: `windows control panel`
- Also understood: `classic control panel`, `old control panel`, `launch control panel`, `control panel`, `open control panel`
- Safety: Safe. Runs straight away.
- In Windows: Starts `control.exe`, the classic Control Panel window.
- The line it runs (cmd): `start control`

### task manager

Opens Windows Task Manager.

- How to type it: `task manager`
- Examples: `task manager`
- Also understood: `windows task manager`, `launch task manager`, `open task manager`
- Safety: Safe. Runs straight away.
- In Windows: Starts `taskmgr.exe`, the window that Ctrl+Shift+Esc opens.
- The line it runs (cmd): `start taskmgr`

### resource monitor

Opens Resource Monitor, which shows live processor, memory, disk and network use per program.

- How to type it: `resource monitor`
- Examples: `resource monitor`
- Also understood: `windows resource monitor`, `launch resource monitor`, `open resource monitor`
- Safety: Safe. Runs straight away.
- In Windows: Starts `resmon.exe`. Windows asks for administrator permission first when the account is not already elevated.
- The line it runs (cmd): `start resmon`

### disk management

Opens the Disk Management console, which shows every disk and its partitions.

- How to type it: `disk management`
- Examples: `disk management`
- Also understood: `disk manager`, `partition manager`, `launch disk management`, `open disk management`
- Safety: Safe. Runs straight away.
- In Windows: Opens the `diskmgmt.msc` console. Windows asks for administrator permission first; nothing on a disk changes unless you choose an action in that window.
- The line it runs (cmd): `start diskmgmt.msc`

### service manager

Opens the Services console, where Windows services are started, stopped and configured.

- How to type it: `service manager`
- Examples: `service manager`
- Also understood: `windows services console`, `manage services`, `launch services console`, `open services console`
- Safety: Safe. Runs straight away.
- In Windows: Opens the `services.msc` console. A service changes only when you act on it in that window.
- The line it runs (cmd): `start services.msc`

### computer management

Opens Computer Management, which gathers Event Viewer, Task Scheduler, Device Manager, Disk Management and Services in one window.

- How to type it: `computer management`
- Examples: `computer management`
- Also understood: `launch computer management`, `open computer management`
- Safety: Safe. Runs straight away.
- In Windows: Opens the `compmgmt.msc` console. Windows asks for administrator permission first.
- The line it runs (cmd): `start compmgmt.msc`

### system information tool

Opens the Windows System Information window with the full hardware and software report.

- How to type it: `system information tool`
- Examples: `system information tool`
- Also understood: `system information window`, `system information app`, `launch system information`, `full system report`, `open system information`
- Safety: Safe. Runs straight away.
- In Windows: Starts `msinfo32.exe`, the System Information tool. It only shows information.
- The line it runs (cmd): `start msinfo32`

### system configuration

Opens System Configuration, the Windows tool for boot options and diagnostic start-up.

- How to type it: `system configuration`
- Examples: `system configuration`
- Also understood: `boot options tool`, `launch system configuration`, `open system configuration`
- Safety: Safe. Runs straight away.
- In Windows: Starts `msconfig.exe`. Windows asks for administrator permission first; boot options change only when you press OK or Apply in that window.
- The line it runs (cmd): `start msconfig`

### system properties

Opens the classic System Properties window (computer name, hardware, advanced, system protection, remote).

- How to type it: `system properties`
- Examples: `system properties`
- Also understood: `advanced system settings`, `classic system properties`, `launch system properties`, `open system properties`
- Safety: Safe. Runs straight away.
- In Windows: Opens the `sysdm.cpl` control panel item.
- The line it runs (cmd): `start sysdm.cpl`

### programs and features

Opens the classic Programs and Features window, where desktop programs are uninstalled or changed.

- How to type it: `programs and features`
- Examples: `programs and features`
- Also understood: `add or remove programs`, `classic uninstall window`, `launch programs and features`, `open programs and features`
- Safety: Safe. Runs straight away.
- In Windows: Opens the `appwiz.cpl` control panel item. A program is removed only when you choose Uninstall in that window.
- The line it runs (cmd): `start appwiz.cpl`

### network connections window

Opens the classic Network Connections window with every network adapter.

- How to type it: `network connections window`
- Examples: `network connections window`
- Also understood: `network connections folder`, `adapter settings`, `change adapter options`, `launch network connections`, `open network connections`
- Safety: Safe. Runs straight away.
- In Windows: Opens the `ncpa.cpl` control panel item, the window that Change adapter options opens.
- The line it runs (cmd): `start ncpa.cpl`

### registry editor

Opens Registry Editor, the tool that edits the Windows registry directly.

- How to type it: `registry editor`
- Examples: `registry editor`
- Also understood: `windows registry editor`, `launch registry editor`, `edit registry`, `open registry editor`
- Safety: **Caution.** Asks yes or no first. Registry Editor edits the Windows registry directly. Changes made there apply at once, have no undo, and a wrong edit can stop programs or Windows itself from starting.
- In Windows: Starts `regedit.exe` after the Windows administrator permission prompt.
- The line it runs (cmd): `start regedit`

### group policy editor

Opens Local Group Policy Editor (Pro, Enterprise and Education editions of Windows only).

- How to type it: `group policy editor`
- Examples: `group policy editor`
- Also understood: `local group policy editor`, `policy editor`, `launch group policy editor`, `open group policy editor`
- Safety: **Caution.** Asks yes or no first. Local Group Policy Editor changes Windows policies for every user of this PC. A wrong policy can lock settings or switch off features until it is set back by hand.
- In Windows: Opens the `gpedit.msc` console after the Windows administrator permission prompt. Windows Home does not include it.
- The line it runs (cmd): `start gpedit.msc`
- Needs `gpedit.msc` to be installed.

### on-screen keyboard

Opens the Windows On-Screen Keyboard, which can be used with the mouse or touch.

- How to type it: `on-screen keyboard`
- Examples: `on-screen keyboard`
- Also understood: `on screen keyboard`, `screen keyboard`, `virtual keyboard`, `launch on-screen keyboard`, `open on-screen keyboard`
- Safety: Safe. Runs straight away.
- In Windows: Starts `osk.exe`, the On-Screen Keyboard.
- The line it runs (cmd): `start osk`

## Screen, audio and Bluetooth

See screens, audio, Bluetooth devices and cameras, and set the screen brightness.

### screen resolution

Shows the current resolution and refresh rate for each graphics adapter.

- How to type it: `screen resolution`
- Examples: `screen resolution`
- Also understood: `resolution`, `current resolution`, `monitor resolution`, `refresh rate`, `screen refresh rate`
- Safety: Safe. Runs straight away.
- In Windows: Reads the current mode of each graphics adapter from `Win32_VideoController`. An adapter that drives several screens reports one mode only, and an adapter with no screen attached shows blanks.
- The line it runs (PowerShell): `Get-CimInstance Win32_VideoController | Select-Object Name, @{ n = 'Width'; e = { $_.CurrentHorizontalResolution } }, @{ n = 'Height'; e = { $_.CurrentVerticalResolution } }, @{ n = 'RefreshHz'; e = { $_.CurrentRefreshRate } } | Format-Table -AutoSize`

### monitors

Shows the maker, model name and year of manufacture of each connected monitor.

- How to type it: `monitors`
- Examples: `monitors`
- Also understood: `monitor models`, `monitor names`, `monitor info`, `connected monitors`, `which monitor do i have`
- Safety: Safe. Runs straight away.
- In Windows: Reads the identification each monitor sends to Windows (`WmiMonitorID`). The maker is a three-letter code, and built-in laptop panels often send no model name.
- The line it runs (PowerShell): `Get-CimInstance -Namespace root/wmi -ClassName WmiMonitorID | ForEach-Object { [pscustomobject]@{ Maker = -join [char[]]($_.ManufacturerName | Where-Object { $_ }); Model = -join [char[]]($_.UserFriendlyName | Where-Object { $_ }); Year = $_.YearOfManufacture; Active = $_.Active } } | Format-Table -AutoSize`

### brightness

Shows the current screen brightness as a percentage (built-in laptop and tablet screens).

- How to type it: `brightness`
- Examples: `brightness`
- Also understood: `screen brightness`, `current brightness`, `how bright is screen`
- Safety: Safe. Runs straight away.
- In Windows: Reads `WmiMonitorBrightness` from Windows. Only built-in screens report it; an external monitor on a desktop PC does not.
- The line it runs (PowerShell): `$b = Get-CimInstance -Namespace root/wmi -ClassName WmiMonitorBrightness -ErrorAction SilentlyContinue; if ($b) { $b | ForEach-Object { 'Screen brightness: ' + $_.CurrentBrightness + ' percent' } } else { 'This screen does not report its brightness to Windows. That is usual for desktop monitors; use the buttons on the monitor.' }`

### set brightness

Sets the screen brightness to a percentage from 0 to 100 (built-in laptop and tablet screens).

- How to type it: `brightness <percent>`
- Examples: `brightness 60`
- Also understood: `brightness <level>`, `brightness <level> percent`, `brightness to <level>`, `brightness to <level> percent`, `change brightness to <level>`, `change brightness to <level> percent`, `screen brightness <level>`, `adjust brightness to <level>`
- Safety: Safe. Runs straight away.
- In Windows: Calls `WmiSetBrightness` on the built-in screen, the same control as the brightness slider in Windows. A value above 100 is treated as 100. It can be changed back at any time.
- The line it runs (PowerShell): `$m = Get-CimInstance -Namespace root/wmi -ClassName WmiMonitorBrightnessMethods -ErrorAction SilentlyContinue; if ($m) { $v = [Math]::Min(100, <level> ); $m | Invoke-CimMethod -MethodName WmiSetBrightness -Arguments @{ Timeout = [uint32]1; Brightness = [byte]$v } | Out-Null; 'Screen brightness set to ' + $v + ' percent.' } else { 'This screen does not let Windows set its brightness. That is usual for desktop monitors; use the buttons on the monitor.' }`

### audio devices

Lists the speakers, headphones and microphones Windows currently has available.

- How to type it: `audio devices`
- Examples: `audio devices`
- Also understood: `sound devices`, `speakers and microphones`, `playback devices`, `recording devices`, `microphones`
- Safety: Safe. Runs straight away.
- In Windows: Lists the present audio endpoints with `Get-PnpDevice -Class AudioEndpoint`, the devices offered in the Windows sound output and input lists.
- The line it runs (PowerShell): `Get-PnpDevice -Class AudioEndpoint -PresentOnly -ErrorAction SilentlyContinue | Sort-Object FriendlyName | Select-Object FriendlyName, Status | Format-Table -AutoSize`

### bluetooth devices

Lists the Bluetooth adapter and the Bluetooth devices this PC knows.

- How to type it: `bluetooth devices`
- Examples: `bluetooth devices`
- Also understood: `paired devices`, `paired bluetooth devices`, `bluetooth device list`, `known bluetooth devices`
- Safety: Safe. Runs straight away.
- In Windows: Lists the Bluetooth device class with `Get-PnpDevice -Class Bluetooth`. The list includes the adapter and its Windows helper entries; Status OK means present now, Unknown means known but not present.
- The line it runs (PowerShell): `Get-PnpDevice -Class Bluetooth -ErrorAction SilentlyContinue | Sort-Object FriendlyName | Select-Object FriendlyName, Status | Format-Table -AutoSize`

### bluetooth adapter

Shows whether this PC has a working Bluetooth adapter and whether the Windows Bluetooth service is running.

- How to type it: `bluetooth adapter`
- Examples: `bluetooth adapter`
- Also understood: `bluetooth check`, `is bluetooth available`, `does this pc have bluetooth`, `has bluetooth`
- Safety: Safe. Runs straight away.
- In Windows: Looks for present devices of the Bluetooth class and reads the state of the Bluetooth Support Service (`bthserv`). It does not read the on/off switch in Settings; use `bluetooth settings` for that.
- The line it runs (PowerShell): `$a = Get-PnpDevice -Class Bluetooth -PresentOnly -ErrorAction SilentlyContinue; if ($a) { 'A Bluetooth adapter is present.'; Get-Service -Name bthserv | Select-Object DisplayName, Status, StartType | Format-Table -AutoSize } else { 'No working Bluetooth adapter was found on this PC.' }`

### cameras

Lists the webcams and other cameras connected to this PC.

- How to type it: `cameras`
- Examples: `cameras`
- Also understood: `webcams`, `webcam`, `camera devices`, `camera list`, `connected cameras`
- Safety: Safe. Runs straight away.
- In Windows: Lists the present devices of the Camera and Image classes with `Get-PnpDevice`. Scanners also belong to the Image class and can appear in the list.
- The line it runs (PowerShell): `Get-PnpDevice -Class Camera, Image -PresentOnly -ErrorAction SilentlyContinue | Sort-Object FriendlyName | Select-Object FriendlyName, Class, Status | Format-Table -AutoSize`

## Text and CSV

Count, slice, sort, compare and replace the text of a file, and read CSV files as tables.

### count lines

Counts the lines, words and characters of a text file.

- How to type it: `count lines of <file>`
- Examples: `count lines of notes.txt`, `word count of report.txt`
- Also understood: `count words of <file>`, `count words in <file>`, `count characters of <file>`, `count characters in <file>`, `line count of <file>`, `word count of <file>`, `how many lines in <file>`, `how many words in <file>`, `count words <file>`, `line count <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file with `Get-Content` and counts with `Measure-Object`. Empty lines are counted as lines; line breaks are not counted as characters.
- The line it runs (PowerShell): `$l = @(Get-Content -LiteralPath <file>); $m = $l | Measure-Object -Word -Character; [pscustomobject]@{ Lines = $l.Count; Words = [int]$m.Words; Characters = [int]$m.Characters } | Format-List`

### first lines

Shows the first lines of a text file.

- How to type it: `first <number> lines of <file>`
- Examples: `first 20 lines of server.log`
- Also understood: `first <count> lines of <file>`, `first <count> lines in <file>`, `top <count> lines of <file>`, `head <count> lines of <file>`, `beginning <count> lines of <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads only the start of the file, the same as `Get-Content -TotalCount`.
- The line it runs (PowerShell): `Get-Content -LiteralPath <file> -TotalCount <count>`

### last lines

Shows the last lines of a text file.

- How to type it: `last <number> lines of <file>`
- Examples: `last 50 lines of server.log`
- Also understood: `last <count> lines of <file>`, `last <count> lines in <file>`, `bottom <count> lines of <file>`, `tail <count> lines of <file>`, `end <count> lines of <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads only the end of the file, the same as `Get-Content -Tail`.
- The line it runs (PowerShell): `Get-Content -LiteralPath <file> -Tail <count>`

### lines from to

Shows a range of lines of a text file, counted from line 1.

- How to type it: `lines <first> to <last> of <file>`
- Examples: `lines 100 to 120 of server.log`
- Also understood: `lines <from> to <to> of <file>`, `lines <from> to <to> in <file>`, `lines <from> through <to> of <file>`, `lines from <from> to <to> of <file>`, `range <from> to <to> of <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file up to the last line you asked for and skips the lines before the first one, with `Get-Content -TotalCount` and `Select-Object -Skip`.
- The line it runs (PowerShell): `Get-Content -LiteralPath <file> -TotalCount <to> | Select-Object -Skip ([math]::Max(<from> - 1, 0))`

### follow file

Shows the last ten lines of a file and keeps printing new lines as they are added, until you press Ctrl+C.

- How to type it: `follow file <file>`
- Examples: `follow file server.log`
- Also understood: `follow <file>`, `follow log <file>`, `watch file <file>`, `watch log <file>`, `tail file <file>`, `live view of <file>`
- Safety: Safe. Runs straight away.
- In Windows: Keeps the file open for reading with `Get-Content -Tail 10 -Wait`. The file is not changed or locked. Press Ctrl+C to stop.
- The line it runs (PowerShell): `Get-Content -LiteralPath <file> -Tail 10 -Wait`

### line numbers

Shows a text file with a number in front of every line.

- How to type it: `line numbers of <file>`
- Examples: `line numbers of script.py`
- Also understood: `number lines of <file>`, `numbered lines of <file>`, `read <file> with line numbers`, `read file <file> with line numbers`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file with `Get-Content` and prints each line after its number. The file is not changed.
- The line it runs (PowerShell): `$i = 0; Get-Content -LiteralPath <file> | ForEach-Object { $i++; ([string]$i).PadLeft(5) + '  ' + $_ }`

### sorted lines

Shows the lines of a text file in alphabetical order. The file itself is not changed.

- How to type it: `sorted lines of <file>`
- Examples: `sorted lines of names.txt`
- Also understood: `lines of <file> sorted`, `order lines of <file>`, `alphabetical lines of <file>`, `lines of <file> in alphabetical order`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file and prints the lines through `Sort-Object`. Upper and lower case are treated the same. Nothing is written to the file.
- The line it runs (PowerShell): `Get-Content -LiteralPath <file> | Sort-Object`

### unique lines

Shows the lines of a text file with every repeated line printed only once. The file itself is not changed.

- How to type it: `unique lines of <file>`
- Examples: `unique lines of emails.txt`
- Also understood: `distinct lines of <file>`, `lines of <file> without duplicates`, `lines of <file> without repeats`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file and keeps the first copy of each line in its original order, with `Select-Object -Unique`. Upper and lower case count as different. Nothing is written to the file.
- The line it runs (PowerShell): `Get-Content -LiteralPath <file> | Select-Object -Unique`

### duplicate lines

Lists the lines that occur more than once in a text file, with the number of times each one occurs.

- How to type it: `duplicate lines of <file>`
- Examples: `duplicate lines of emails.txt`
- Also understood: `repeated lines of <file>`, `repeated lines in <file>`, `which lines repeat in <file>`
- Safety: Safe. Runs straight away.
- In Windows: Groups equal lines with `Group-Object -CaseSensitive` and shows the groups that hold more than one line. The file is not changed.
- The line it runs (PowerShell): `$g = @(Get-Content -LiteralPath <file> | Group-Object -CaseSensitive | Where-Object { $_.Count -gt 1 }); if ($g.Count -eq 0) { 'No line occurs more than once.' } else { $g | Sort-Object Count -Descending | Select-Object @{ n = 'Times'; e = { $_.Count } }, @{ n = 'Line'; e = { $_.Name } } | Format-Table -AutoSize -Wrap }`

### compare files

Shows the lines that are in only one of two text files.

- How to type it: `compare files <first file> and <second file>`
- Examples: `compare files old.txt and new.txt`, `difference between config.ini and config-backup.ini`
- Also understood: `compare <first> with <second>`, `compare file <first> with <second>`, `compare text of <first> and <second>`, `difference between <first> and <second>`, `differences between <first> and <second>`
- Safety: Safe. Runs straight away.
- In Windows: Reads both files and compares their lines with `Compare-Object -CaseSensitive`. Only the differences are printed, and the position of a line in its file is not compared. Neither file is changed.
- The line it runs (PowerShell): `$a = @(Get-Content -LiteralPath <first>); $b = @(Get-Content -LiteralPath <second>); if ($a.Count -eq 0 -or $b.Count -eq 0) { if ($a.Count -eq $b.Count) { 'Both files are empty.' } else { 'One of the files is empty, so every line of the other file is a difference.' } } else { $d = @(Compare-Object $a $b -CaseSensitive); if ($d.Count -eq 0) { 'The two files contain the same lines.' } else { $d | Select-Object @{ n = 'Found only in'; e = { if ($_.SideIndicator -eq '<=') { 'first file' } else { 'second file' } } }, @{ n = 'Line'; e = { $_.InputObject } } | Format-Table -AutoSize -Wrap } }`

### replace text

Replaces every occurrence of a piece of text inside one file with other text.

- How to type it: `change text <old text> to <new text> in <file>`
- Examples: `change text 2025 to 2026 in footer.html`, `substitute "Draft version" with "Final version" in report.txt`
- Also understood: `change text <old> to <new> in <file>`, `swap text <old> for <new> in <file>`, `substitute <old> with <new> in <file>`, `text replace <old> with <new> in <file>`, `in file <file> replace <old> with <new>`
- Safety: **Caution.** Asks yes or no first. This rewrites <file> with every exact, case-sensitive occurrence of the old text replaced. No backup copy is kept, so the change cannot be undone; copy the file first if it matters.
- In Windows: Reads the whole file, replaces the exact text with the .NET `String.Replace` method (no wildcards or regular expressions, upper and lower case must match) and writes the file back in the encoding it was read in. Line endings are kept. Put quotation marks around text that contains the words to, for, with or in.
- The line it runs (PowerShell): `$ErrorActionPreference = 'Stop'; $p = <file>; $o = <old>; $n = <new>; $r = New-Object System.IO.StreamReader($p, (New-Object System.Text.UTF8Encoding($false, $true)), $true); try { $t = $r.ReadToEnd(); $e = $r.CurrentEncoding } catch { $r.Close(); $r = New-Object System.IO.StreamReader($p, [System.Text.Encoding]::Default, $true); $t = $r.ReadToEnd(); $e = $r.CurrentEncoding } finally { $r.Close() }; $c = ($t.Length - $t.Replace($o, '').Length) / $o.Length; if ($c -eq 0) { 'Nothing was changed: the text was not found in the file.' } else { [System.IO.File]::WriteAllText($p, $t.Replace($o, $n), $e); 'Replaced ' + $c + ' occurrence(s) in ' + $p }`

### csv table

Shows a CSV file as a table with one column per field.

- How to type it: `csv table <file>`
- Examples: `csv table customers.csv`
- Also understood: `csv <file> as table`, `table of csv <file>`, `table from csv <file>`, `read csv <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file with `Import-Csv` (comma-separated, first line holds the column names) and prints it with `Format-Table -AutoSize`. Columns that do not fit the window width are cut off.
- The line it runs (PowerShell): `Import-Csv -LiteralPath <file> | Format-Table -AutoSize`

### csv columns

Lists the column names of a CSV file.

- How to type it: `csv columns of <file>`
- Examples: `csv columns of customers.csv`
- Also understood: `csv headers of <file>`, `csv header of <file>`, `column names of <file>`, `columns of csv <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads only the first line of the file and splits it into names with `ConvertFrom-Csv`.
- The line it runs (PowerShell): `$h = Get-Content -LiteralPath <file> -TotalCount 1; ($h, $h | ConvertFrom-Csv).PSObject.Properties.Name`

### csv rows

Counts the data rows of a CSV file, not counting the line with the column names.

- How to type it: `csv rows of <file>`
- Examples: `csv rows of customers.csv`
- Also understood: `csv row count of <file>`, `count rows of <file>`, `count rows in <file>`, `how many rows in <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file with `Import-Csv` and counts the records, so a field that contains a line break is still one row.
- The line it runs (PowerShell): `'Rows: ' + @(Import-Csv -LiteralPath <file>).Count`

### csv select columns

Shows only the columns you name from a CSV file. Separate several column names with commas.

- How to type it: `csv columns <column, column> of <file>`
- Examples: `csv columns name, email of customers.csv`, `csv column city from customers.csv`
- Also understood: `csv columns <columns> of <file>`, `csv columns <columns> from <file>`, `csv column <columns> of <file>`, `csv column <columns> from <file>`, `csv select <columns> from <file>`, `columns <columns> of csv <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file with `Import-Csv` and keeps the named columns with `Select-Object`. A name that is not a column of the file gives an empty column. The file is not changed.
- The line it runs (PowerShell): `$c = (<columns>).Split(',').Trim(); Import-Csv -LiteralPath <file> | Select-Object -Property $c | Format-Table -AutoSize`

### csv to json

Prints the rows of a CSV file as JSON. No file is written.

- How to type it: `csv to json <file>`
- Examples: `csv to json customers.csv`
- Also understood: `csv <file> to json`, `csv <file> as json`, `json from csv <file>`, `json of csv <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file with `Import-Csv` and prints it with `ConvertTo-Json` as a list of objects. Every value is written as text, as it is in the CSV file.
- The line it runs (PowerShell): `ConvertTo-Json -InputObject @(Import-Csv -LiteralPath <file>)`

## Clipboard

Read the clipboard, put text or a path on it, save it to a file or clear it.

### clipboard

Shows the text that is on the clipboard.

- How to type it: `clipboard`
- Examples: `clipboard`, `what is on the clipboard`
- Also understood: `paste`, `paste clipboard`, `in clipboard`, `on clipboard`
- Safety: Safe. Runs straight away.
- In Windows: Reads the clipboard with `Get-Clipboard -Raw` and prints it. The clipboard is not changed. Pictures and copied files are not shown.
- The line it runs (PowerShell): `$c = Get-Clipboard -Raw; if ($null -eq $c -or $c -eq '') { 'The clipboard holds no text.' } else { $c }`

### clipboard copy

Puts the text you type on the clipboard, ready to paste with Ctrl+V.

- How to type it: `clipboard copy <text>`
- Examples: `clipboard copy Invoice 2026-118`, `put "Kind regards, A. Khan" on clipboard`
- Also understood: `clipboard set <text>`, `put <text> on clipboard`, `put text <text> on clipboard`, `place <text> on clipboard`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Set-Clipboard -Value` with your text. Whatever was on the clipboard before is replaced.
- The line it runs (PowerShell): `Set-Clipboard -Value <text>`

### clipboard from file

Puts the whole text of a file on the clipboard.

- How to type it: `clipboard from file <file>`
- Examples: `clipboard from file notes.txt`
- Also understood: `clipboard copy contents of <file>`, `clipboard copy text of <file>`, `put contents of <file> on clipboard`, `put text of <file> on clipboard`, `load <file> into clipboard`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file with `Get-Content -Raw` and passes the text to `Set-Clipboard`. Whatever was on the clipboard before is replaced. The file is not changed.
- The line it runs (PowerShell): `Get-Content -LiteralPath <file> -Raw | Set-Clipboard`

### clipboard copy current folder

Puts the full path of the current folder on the clipboard.

- How to type it: `clipboard copy current folder`
- Examples: `clipboard copy current folder`
- Also understood: `clipboard copy folder path`, `clipboard copy current path`, `put current folder on clipboard`, `put current path on clipboard`, `put folder path on clipboard`, `current folder to clipboard`
- Safety: Safe. Runs straight away.
- In Windows: Passes the working folder, `(Get-Location).Path`, to `Set-Clipboard`. Whatever was on the clipboard before is replaced.
- The line it runs (PowerShell): `$p = (Get-Location).Path; Set-Clipboard -Value $p; 'On the clipboard: ' + $p`

### clipboard copy path of

Puts the full path of a file or folder on the clipboard.

- How to type it: `clipboard copy path of <file or folder>`
- Examples: `clipboard copy path of report.pdf`
- Also understood: `clipboard copy full path of <target>`, `put path of <target> on clipboard`, `put full path of <target> on clipboard`, `full path of <target> to clipboard`
- Safety: Safe. Runs straight away.
- In Windows: Works out the full path of the item and passes it to `Set-Clipboard`. Whatever was on the clipboard before is replaced. The item itself is not copied.
- The line it runs (PowerShell): `$p = <target>; Set-Clipboard -Value $p; 'On the clipboard: ' + $p`

### save clipboard

Saves the text on the clipboard to a new file. An existing file is never replaced.

- How to type it: `save clipboard to <file>`
- Examples: `save clipboard to snippet.txt`
- Also understood: `clipboard to file <file>`, `paste clipboard into file <file>`, `paste clipboard to file <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the clipboard with `Get-Clipboard -Raw` and writes the text to a new UTF-8 file. If a file with that name already exists, or the clipboard holds no text, nothing is written.
- The line it runs (PowerShell): `$p = <file>; $c = Get-Clipboard -Raw; if (Test-Path -LiteralPath $p) { 'Not saved: ' + $p + ' already exists. Choose another name.' } elseif ($null -eq $c -or $c -eq '') { 'Not saved: the clipboard holds no text.' } else { $s = New-Object System.IO.FileStream($p, [System.IO.FileMode]::CreateNew); $w = New-Object System.IO.StreamWriter($s, (New-Object System.Text.UTF8Encoding($true))); $w.Write($c); $w.Close(); 'Saved the clipboard text to ' + $p }`

### clear clipboard

Removes whatever is on the clipboard.

- How to type it: `clear clipboard`
- Examples: `clear clipboard`
- Also understood: `empty clipboard`, `clipboard clear`, `wipe clipboard`, `discard clipboard`
- Safety: Safe. Runs straight away.
- In Windows: Calls the Windows clipboard `Clear` function through .NET. Items already kept in the Windows clipboard history (Win+V) stay there; clear those in Settings > System > Clipboard.
- The line it runs (PowerShell): `Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Clipboard]::Clear(); 'The clipboard is empty.'`

## Screenshots

Capture the screen or an area to a picture file and see saved screenshots.

### screenshot

Captures the whole screen now and saves it as a PNG picture in Pictures\Screenshots.

- How to type it: `screenshot`
- Examples: `screenshot`, `take a screenshot`
- Also understood: `take screenshot`, `take screenshot of screen`, `capture screen`, `screen capture`
- Safety: Safe. Runs straight away.
- In Windows: Copies the picture of all connected screens with the .NET `Graphics.CopyFromScreen` method and saves it as `Screenshot <date> <time>.png` in the Screenshots folder inside your Pictures folder, which is created if it is missing. This window is part of the picture; use `screenshot in 5 seconds` to switch to another window first.
- The line it runs (PowerShell): `Add-Type -Namespace Native -Name Dpi -MemberDefinition ('[DllImport(' + [char]34 + 'user32.dll' + [char]34 + ')] public static extern bool SetProcessDPIAware();'); [Native.Dpi]::SetProcessDPIAware() | Out-Null; Add-Type -AssemblyName System.Windows.Forms, System.Drawing; $d = Join-Path ([Environment]::GetFolderPath('MyPictures')) 'Screenshots'; New-Item -ItemType Directory -Force -Path $d | Out-Null; $f = Join-Path $d ('Screenshot ' + (Get-Date -Format 'yyyy-MM-dd HH-mm-ss') + '.png'); $b = [System.Windows.Forms.SystemInformation]::VirtualScreen; $i = New-Object System.Drawing.Bitmap($b.Width, $b.Height); $g = [System.Drawing.Graphics]::FromImage($i); $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size); $g.Dispose(); $i.Save($f, [System.Drawing.Imaging.ImageFormat]::Png); $i.Dispose(); 'Saved ' + $f`

### screenshot in seconds

Waits the number of seconds you give, then captures the whole screen and saves it as a PNG picture in Pictures\Screenshots.

- How to type it: `screenshot in <seconds> seconds`
- Examples: `screenshot in 5 seconds`
- Also understood: `screenshot in <seconds> seconds`, `screenshot in <seconds>`, `screenshot after <seconds> seconds`, `take screenshot in <seconds> seconds`, `take screenshot after <seconds> seconds`, `capture screen in <seconds> seconds`, `delayed screenshot <seconds>`
- Safety: Safe. Runs straight away.
- In Windows: Waits with `Start-Sleep`, so that you can bring another window to the front, then copies the picture of all connected screens with the .NET `Graphics.CopyFromScreen` method and saves it as `Screenshot <date> <time>.png` in the Screenshots folder inside your Pictures folder.
- The line it runs (PowerShell): `Add-Type -Namespace Native -Name Dpi -MemberDefinition ('[DllImport(' + [char]34 + 'user32.dll' + [char]34 + ')] public static extern bool SetProcessDPIAware();'); [Native.Dpi]::SetProcessDPIAware() | Out-Null; Add-Type -AssemblyName System.Windows.Forms, System.Drawing; 'Capturing the screen in ' + <seconds> + ' seconds.'; Start-Sleep -Seconds <seconds>; $d = Join-Path ([Environment]::GetFolderPath('MyPictures')) 'Screenshots'; New-Item -ItemType Directory -Force -Path $d | Out-Null; $f = Join-Path $d ('Screenshot ' + (Get-Date -Format 'yyyy-MM-dd HH-mm-ss') + '.png'); $b = [System.Windows.Forms.SystemInformation]::VirtualScreen; $i = New-Object System.Drawing.Bitmap($b.Width, $b.Height); $g = [System.Drawing.Graphics]::FromImage($i); $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size); $g.Dispose(); $i.Save($f, [System.Drawing.Imaging.ImageFormat]::Png); $i.Dispose(); 'Saved ' + $f`

### snip

Opens the Windows screen-snipping bar so that you can select the area, window or screen to capture.

- How to type it: `snip`
- Examples: `snip`, `screenshot area`
- Also understood: `screen snip`, `screenshot area`, `screenshot of area`, `screenshot region`, `capture area`, `capture area of screen`
- Safety: Safe. Runs straight away.
- In Windows: Opens the address `ms-screenclip:`, which starts the snipping bar of Snip & Sketch on Windows 10 and of Snipping Tool on Windows 11, the same as pressing Win+Shift+S. Windows puts the capture on the clipboard.
- The line it runs (cmd): `start ms-screenclip:`

### screenshots folder

Opens the Screenshots folder of your Pictures folder in File Explorer.

- How to type it: `screenshots folder`
- Examples: `screenshots folder`
- Also understood: `screenshot folder`, `browse screenshots`, `screenshots in explorer`, `screenshots location`, `folder of screenshots`
- Safety: Safe. Runs straight away.
- In Windows: Finds your Pictures folder through Windows, so a Pictures folder that was moved to OneDrive is followed, and opens its Screenshots folder with `Invoke-Item`. Win+PrtScn saves its pictures in the same folder.
- The line it runs (PowerShell): `$d = Join-Path ([Environment]::GetFolderPath('MyPictures')) 'Screenshots'; if (Test-Path -LiteralPath $d) { Invoke-Item -LiteralPath $d; 'Opened ' + $d } else { 'There is no Screenshots folder yet. It will be created at ' + $d + ' when the first screenshot is saved.' }`

### recent screenshots

Lists the fifteen newest files in the Screenshots folder, newest first.

- How to type it: `recent screenshots`
- Examples: `recent screenshots`
- Also understood: `latest screenshots`, `last screenshots`, `newest screenshots`, `screenshots`, `saved screenshots`
- Safety: Safe. Runs straight away.
- In Windows: Reads the Screenshots folder inside your Pictures folder with `Get-ChildItem` and sorts the files by the time they were last written.
- The line it runs (PowerShell): `$d = Join-Path ([Environment]::GetFolderPath('MyPictures')) 'Screenshots'; if (Test-Path -LiteralPath $d) { Get-ChildItem -LiteralPath $d -File | Sort-Object LastWriteTime -Descending | Select-Object -First 15 -Property Name, LastWriteTime, @{ n = 'Size (KB)'; e = { [math]::Ceiling($_.Length / 1KB) } } | Format-Table -AutoSize } else { 'There is no Screenshots folder yet: ' + $d }`

## Date, time and numbers

Clock, calendar, days between dates, sums, percentages and temperatures.

### now

Shows the current date and time of this PC.

- How to type it: `now`
- Examples: `now`, `what time is it`
- Also understood: `current time`, `current date`, `current date and time`, `today`, `todays date`, `what time is it`, `what day is it`, `clock`
- Safety: Safe. Runs straight away.
- In Windows: Reads the PC clock with `Get-Date` and prints the weekday, the date and the time in 24-hour form.
- The line it runs (PowerShell): `Get-Date -Format 'dddd, d MMMM yyyy, HH:mm:ss'`

### utc time

Shows the current date and time in Coordinated Universal Time (UTC).

- How to type it: `utc time`
- Examples: `utc time`
- Also understood: `utc`, `utc now`, `current utc time`, `universal time`, `gmt time`, `gmt`
- Safety: Safe. Runs straight away.
- In Windows: Reads the PC clock with `Get-Date` and converts it with `ToUniversalTime`.
- The line it runs (PowerShell): `(Get-Date).ToUniversalTime().ToString('dddd, d MMMM yyyy, HH:mm:ss') + ' UTC'`

### timezone

Shows the time zone this PC is set to and its present difference from UTC.

- How to type it: `timezone`
- Examples: `timezone`
- Also understood: `current timezone`, `current time zone`, `which time zone`, `which time zone am i in`, `utc offset`
- Safety: Safe. Runs straight away.
- In Windows: Reads the time zone setting with `Get-TimeZone`. Nothing is changed.
- The line it runs (PowerShell): `$z = Get-TimeZone; $n = Get-Date; [pscustomobject]@{ 'Time zone' = $z.DisplayName; 'Windows name' = $z.Id; 'UTC offset now' = $z.GetUtcOffset($n).ToString(); 'Daylight saving time now' = $z.IsDaylightSavingTime($n) } | Format-List`

### week number

Shows the ISO week number of today, the day of the year and the days left in the year.

- How to type it: `week number`
- Examples: `week number`
- Also understood: `week of year`, `current week`, `which week is it`, `iso week`, `day of year`, `days left in year`
- Safety: Safe. Runs straight away.
- In Windows: Works the numbers out from the PC clock. The week number follows ISO 8601: weeks start on Monday and week 1 is the week with the first Thursday of the year.
- The line it runs (PowerShell): `$d = Get-Date; $t = $d.AddDays(3 - (([int]$d.DayOfWeek + 6) % 7)); [pscustomobject]@{ 'Date' = $d.ToString('dddd, d MMMM yyyy'); 'ISO week number' = [int][math]::Floor(($t.DayOfYear - 1) / 7) + 1; 'Day of year' = $d.DayOfYear; 'Days left in year' = (Get-Date -Year $d.Year -Month 12 -Day 31).DayOfYear - $d.DayOfYear } | Format-List`

### calendar

Shows a calendar of the current month, with weeks starting on Monday.

- How to type it: `calendar`
- Examples: `calendar`
- Also understood: `month calendar`, `this month`
- Safety: Safe. Runs straight away.
- In Windows: Builds the month from the PC clock and prints one line per week. Nothing is read from a calendar account.
- The line it runs (PowerShell): `$t = Get-Date; $f = Get-Date -Year $t.Year -Month $t.Month -Day 1; $t.ToString('MMMM yyyy'); 'Mo Tu We Th Fr Sa Su'; $l = '   ' * (([int]$f.DayOfWeek + 6) % 7); 1..([datetime]::DaysInMonth($t.Year, $t.Month)) | ForEach-Object { $l += ([string]$_).PadLeft(2) + ' '; if ($l.Length -ge 21) { $l; $l = '' } }; if ($l) { $l }`

### days until

Counts the days from today to a date, or since a date that has passed.

- How to type it: `days until <date>`
- Examples: `days until 2027-01-01`, `days until 25 December 2026`
- Also understood: `days till <date>`, `days to <date>`, `days since <date>`, `days between today and <date>`, `how many days until <date>`, `how many days since <date>`, `how many days to <date>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the date with the .NET `DateTime.Parse` method, which follows the date format of your Windows region, and subtracts today. The date is printed back in full so that you can see how it was read.
- The line it runs (PowerShell): `$d = [datetime]::Parse(<date>).Date; $n = ($d - (Get-Date).Date).Days; $s = $d.ToString('dddd, d MMMM yyyy'); if ($n -gt 0) { [string]$n + ' days until ' + $s } elseif ($n -lt 0) { [string](-$n) + ' days since ' + $s } else { 'That date is today: ' + $s }`

### days between

Counts the days between two dates.

- How to type it: `days between <date> and <date>`
- Examples: `days between 2026-12-11 and 2027-03-01`
- Also understood: `days from <from> to <to>`, `how many days between <from> and <to>`, `how many days from <from> to <to>`, `number of days between <from> and <to>`
- Safety: Safe. Runs straight away.
- In Windows: Reads both dates with the .NET `DateTime.Parse` method, which follows the date format of your Windows region, and subtracts one from the other. Both dates are printed back in full so that you can see how they were read.
- The line it runs (PowerShell): `$a = [datetime]::Parse(<from>).Date; $b = [datetime]::Parse(<to>).Date; [string][math]::Abs(($b - $a).Days) + ' days between ' + $a.ToString('dddd, d MMMM yyyy') + ' and ' + $b.ToString('dddd, d MMMM yyyy')`

### calculate

Works out an arithmetic expression with numbers, brackets and the signs + - * / and % (remainder).

- How to type it: `calculate <expression>`
- Examples: `calculate (1250 + 380) * 1.17`, `how much is 4096 / 3`
- Also understood: `compute <expression>`, `evaluate <expression>`, `work out <expression>`, `how much is <expression>`, `result of <expression>`
- Safety: Safe. Runs straight away.
- In Windows: Passes the expression to PowerShell, which follows the usual order of operations. Only digits, spaces, the decimal point, brackets and + - * / % are accepted; anything else is refused before PowerShell sees it.
- The line it runs (PowerShell): `<expression>`

### percent of

Works out a percentage of a number, for example 15 percent of 2400.

- How to type it: `percent <percentage> of <number>`
- Examples: `what is 15 percent of 2400`, `percent 7.5 of 1200`
- Also understood: `percent <percent> of <total>`, `percentage <percent> of <total>`, `what is <percent> percent of <total>`, `how much is <percent> percent of <total>`, `calculate <percent> percent of <total>`
- Safety: Safe. Runs straight away.
- In Windows: Multiplies the two numbers and divides by 100 in PowerShell. Decimal points are accepted.
- The line it runs (PowerShell): `(<percent>) * (<total>) / 100`

### what percent

Works out what percentage one number is of another, for example 45 of 60 is 75 percent.

- How to type it: `what percent is <part> of <total>`
- Examples: `what percent is 45 of 60`
- Also understood: `percent that <part> is of <total>`, `share of <part> in <total>`, `ratio of <part> to <total> in percent`
- Safety: Safe. Runs straight away.
- In Windows: Divides the first number by the second and multiplies by 100 in PowerShell, rounded to two decimal places.
- The line it runs (PowerShell): `[string][math]::Round((<part>) / (<total>) * 100, 2) + ' percent'`

### celsius to fahrenheit

Converts a temperature from degrees Celsius to degrees Fahrenheit.

- How to type it: `celsius to fahrenheit <degrees>`
- Examples: `celsius to fahrenheit 37.5`, `celsius -5 to fahrenheit`
- Also understood: `celsius <value> to fahrenheit`, `celsius <value> in fahrenheit`, `c to f <value>`, `fahrenheit of <value> celsius`
- Safety: Safe. Runs straight away.
- In Windows: Multiplies by 9, divides by 5 and adds 32 in PowerShell, rounded to one decimal place.
- The line it runs (PowerShell): `[string][math]::Round((<value>) * 9 / 5 + 32, 1) + ' F'`

### fahrenheit to celsius

Converts a temperature from degrees Fahrenheit to degrees Celsius.

- How to type it: `fahrenheit to celsius <degrees>`
- Examples: `fahrenheit to celsius 98.6`
- Also understood: `fahrenheit <value> to celsius`, `fahrenheit <value> in celsius`, `f to c <value>`, `celsius of <value> fahrenheit`
- Safety: Safe. Runs straight away.
- In Windows: Subtracts 32, multiplies by 5 and divides by 9 in PowerShell, rounded to one decimal place.
- The line it runs (PowerShell): `[string][math]::Round(((<value>) - 32) * 5 / 9, 1) + ' C'`

### random number

Picks a random whole number between two numbers, both included.

- How to type it: `random number between <lowest> and <highest>`
- Examples: `random number between 1 and 100`
- Also understood: `random between <low> and <high>`, `random from <low> to <high>`, `pick number between <low> and <high>`, `pick number from <low> to <high>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Get-Random` with the lowest number as the minimum and the highest number plus one as the maximum, so that both ends can be picked.
- The line it runs (PowerShell): `Get-Random -Minimum <low> -Maximum (<high> + 1)`

### sync clock

Sets the PC clock from the internet time server that Windows is configured to use.

- How to type it: `sync clock`
- Examples: `sync clock`
- Also understood: `sync time`, `synchronise clock`, `synchronize clock`, `resync clock`, `correct clock`, `fix clock`, `clock sync`
- Safety: **Caution.** Asks yes or no first. This sets the PC clock from the internet time server now. The clock can jump forwards or backwards, which may disturb programs that are timing, recording or logging; the old time is not kept.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `w32tm /resync` in an administrator window, which asks the Windows Time service to synchronise straight away. The time server and the time zone are not changed.
- The line it runs (cmd): `w32tm /resync`

## Developer tools

Helpers for programmers: PATH, hashes, Base64, JSON, new identifiers, hosts file.

### path entries

Lists the folders of PATH, one per line, in the order Windows searches them for programs.

- How to type it: `path entries`
- Examples: `folders in path`
- Also understood: `folders in path`, `entries in path`, `search path`, `environment path`, `program search folders`
- Safety: Safe. Runs straight away.
- In Windows: Splits the PATH variable this shell runs with at every semicolon, the same list `echo %PATH%` prints on one long line.
- The line it runs (PowerShell): `$env:Path -split ';' | Where-Object { $_ }`

### add to path

Adds a folder to the PATH of your user account, so programs in it can be started by name.

- How to type it: `add <folder> to path`
- Examples: `add tools to path`, `add "C:\Program Files\MyTool\bin" to path`
- Also understood: `add <folder> to path`, `add <folder> to user path`, `add folder <folder> to path`, `append <folder> to path`, `put <folder> in path`
- Safety: **Caution.** Asks yes or no first. This adds <folder> to the PATH of your user account. Programs in that folder can then be started by name from any window, and they are found only by windows opened afterwards.
- In Windows: Reads the user PATH, appends the folder if it is not already listed and saves it with `[Environment]::SetEnvironmentVariable`. It does not use `setx`, which can cut a long PATH short. The system PATH is not touched.
- The line it runs (PowerShell): `$d = <folder>; if (-not (Test-Path -LiteralPath $d -PathType Container)) { 'This is a file, not a folder. PATH takes folders only. Nothing was changed.'; return }; $p = @([Environment]::GetEnvironmentVariable('Path', 'User') -split ';' | Where-Object { $_ }); if (@($p | Where-Object { $_.TrimEnd('\') -eq $d.TrimEnd('\') }).Count -gt 0) { 'This folder is already in your user PATH. Nothing was changed.' } else { [Environment]::SetEnvironmentVariable('Path', (($p + $d) -join ';'), 'User'); 'Added to your user PATH. Open a new window to use it.' }`

### hash of file

Calculates the SHA-256 hash of a file, for comparing it with a published checksum.

- How to type it: `hash of <file>`
- Examples: `hash of setup.exe`
- Also understood: `hash of <file>`, `hash <file>`, `checksum of <file>`, `sha256 of <file>`, `file hash <file>`, `fingerprint of <file>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Get-FileHash -Algorithm SHA256` on the file. The file is only read.
- The line it runs (PowerShell): `Get-FileHash -Algorithm SHA256 -LiteralPath <file> | Format-List`

### hash of file with algorithm

Calculates the hash of a file with the algorithm you name: MD5, SHA1, SHA256, SHA384 or SHA512.

- How to type it: `hash of <file> with <algorithm>`
- Examples: `hash of setup.exe with md5`, `checksum of backup.zip using sha1`
- Also understood: `hash of <file> with <algorithm>`, `hash <file> with <algorithm>`, `hash of <file> using <algorithm>`, `checksum of <file> with <algorithm>`, `checksum of <file> using <algorithm>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Get-FileHash` with the algorithm you name. MD5 and SHA1 are suitable for comparing with an older published checksum, not for security.
- The line it runs (PowerShell): `Get-FileHash -Algorithm <algorithm> -LiteralPath <file> | Format-List`

### encode base64

Converts text to Base64.

- How to type it: `encode <text> to base64`
- Examples: `encode hello world to base64`
- Also understood: `encode <text> to base64`, `base64 encode <text>`, `base64 of <text>`, `convert <text> to base64`, `text to base64 <text>`
- Safety: Safe. Runs straight away.
- In Windows: Takes the UTF-8 bytes of the text and prints them as Base64 with `[Convert]::ToBase64String`.
- The line it runs (PowerShell): `[Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes(<text>))`

### decode base64

Converts Base64 back to readable text.

- How to type it: `decode base64 <text>`
- Examples: `decode base64 aGVsbG8gd29ybGQ=`
- Also understood: `base64 decode <text>`, `decode <text> from base64`, `convert base64 <text> to text`, `base64 to text <text>`
- Safety: Safe. Runs straight away.
- In Windows: Decodes the Base64 with `[Convert]::FromBase64String` and prints the bytes as UTF-8 text.
- The line it runs (PowerShell): `[Text.Encoding]::UTF8.GetString([Convert]::FromBase64String(<text>))`

### pretty print json

Prints a JSON file with line breaks and indentation so it is easy to read. The file is not changed.

- How to type it: `pretty print json <file>`
- Examples: `pretty print json package.json`
- Also understood: `pretty json <file>`, `tidy json <file>`, `beautify json <file>`, `json format <file>`, `readable json <file>`, `format json <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file as UTF-8, parses it with `ConvertFrom-Json` and prints it again with `ConvertTo-Json -Depth 100`. Nothing is written to the file.
- The line it runs (PowerShell): `ConvertTo-Json -InputObject (Get-Content -Raw -Encoding UTF8 -LiteralPath <file> | ConvertFrom-Json) -Depth 100`

### check json

Checks whether a file contains valid JSON and reports the first problem if it does not.

- How to type it: `check json <file>`
- Examples: `check json settings.json`
- Also understood: `validate json <file>`, `is <file> valid json`, `json check <file>`, `test json <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file as UTF-8 and parses it with `ConvertFrom-Json`. The file is only read.
- The line it runs (PowerShell): `try { $null = Get-Content -Raw -Encoding UTF8 -LiteralPath <file> -ErrorAction Stop | ConvertFrom-Json -ErrorAction Stop; 'Valid JSON.' } catch { 'Not valid JSON: ' + $_.Exception.Message }`

### new id

Creates a new random unique identifier (GUID, also called UUID).

- How to type it: `new id`
- Examples: `new id`, `new guid`
- Also understood: `new guid`, `new uuid`, `generate id`, `generate guid`, `generate uuid`, `random guid`
- Safety: Safe. Runs straight away.
- In Windows: Prints the result of `[guid]::NewGuid()`, a random version 4 identifier.
- The line it runs (PowerShell): `[guid]::NewGuid().ToString()`

### dev check

Shows which developer tools are installed and their versions: Git, Node.js, npm, Python, pip, Java, .NET, Visual Studio Code and Docker.

- How to type it: `dev check`
- Examples: `dev check`
- Also understood: `developer check`, `developer tools`, `dev tools`, `check dev tools`, `installed developer tools`, `which developer tools are installed`, `tool versions`
- Safety: Safe. Runs straight away.
- In Windows: Looks for git, node, npm, python, pip, java, dotnet, code and docker in the folders of PATH and asks each one it finds for its version (`--version`, or `-version` for Java). A missing tool is shown as not installed.
- The line it runs (PowerShell): `'git','node','npm','python','pip','java','dotnet','code','docker' | ForEach-Object { $n = $_; $c = Get-Command $n -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1; $v = 'not installed'; if ($c) { $a = if ($n -eq 'java') { '-version' } else { '--version' }; $global:LASTEXITCODE = 0; $o = & $c.Source $a 2>&1; if ($LASTEXITCODE -eq 0 -and $o) { $v = ([string]@($o)[0]).Trim() } elseif ($c.Source -like '*\WindowsApps\*') { $v = 'not installed (only the Microsoft Store shortcut is present)' } else { $v = 'found, but it did not report a version' } }; [pscustomobject]@{ Tool = $n; Version = $v } } | Format-Table -AutoSize`

### which program

Shows the full path of the program that runs when you type a command name.

- How to type it: `which <name>`
- Examples: `which python`, `location of command git`
- Also understood: `which <name>`, `location of program <name>`, `location of command <name>`, `full path of command <name>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `where`, which searches the current folder and the folders of PATH. When several copies exist, the first line is the one Windows starts.
- The line it runs (cmd): `where <name>`

### hosts file

Shows the Windows hosts file, which maps host names to IP addresses before DNS is asked.

- How to type it: `hosts file`
- Examples: `hosts file`
- Also understood: `hosts`, `hosts entries`, `read hosts file`, `contents of hosts file`
- Safety: Safe. Runs straight away.
- In Windows: Prints `C:\Windows\System32\drivers\etc\hosts` with `type`. The file is only read.
- The line it runs (cmd): `type %SystemRoot%\System32\drivers\etc\hosts`

### edit hosts file

Opens the Windows hosts file in Notepad with administrator rights so it can be changed and saved.

- How to type it: `edit hosts file`
- Examples: `edit hosts file`
- Also understood: `edit hosts`, `change hosts file`, `modify hosts file`, `hosts file in notepad`
- Safety: **Caution.** Asks yes or no first. This opens the hosts file in Notepad as administrator. A wrong line saved there can stop websites or local servers from being reached on this PC until the line is removed again.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Starts Notepad as administrator with `C:\Windows\System32\drivers\etc\hosts`. Nothing changes unless you save the file in Notepad.
- The line it runs (cmd): `start notepad %SystemRoot%\System32\drivers\etc\hosts`

## Git repositories

Git in the current folder: status, history, branches, commits, pull, push, stash.

### repo status

Shows the current branch and which files are changed, staged or new in this Git repository.

- How to type it: `repo status`
- Examples: `repo status`
- Also understood: `repository status`, `status of repo`, `status of repository`, `uncommitted changes`, `working tree status`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git status` in the current folder.
- The line it runs (cmd): `git status`
- Needs `git` to be installed.

### repo history

Shows the last 15 commits of the current branch, one line each.

- How to type it: `repo history`
- Examples: `repo history`
- Also understood: `repository history`, `commit history`, `commit log`, `recent commits`, `last commits`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git log --oneline --decorate -n 15` without the pager.
- The line it runs (cmd): `git --no-pager log --oneline --decorate -n 15`
- Needs `git` to be installed.

### repo history count

Shows the number of most recent commits you ask for, one line each.

- How to type it: `repo history <count>`
- Examples: `repo history 30`, `last 5 commits`
- Also understood: `repo history <count>`, `repository history <count>`, `commit history <count>`, `recent commits <count>`, `last <count> commits`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git log --oneline --decorate -n` with your number, without the pager.
- The line it runs (cmd): `git --no-pager log --oneline --decorate -n <count>`
- Needs `git` to be installed.

### branches

Lists the local and remote branches of this repository and marks the one you are on.

- How to type it: `branches`
- Examples: `branches`
- Also understood: `repo branches`, `all branches`, `current branch`, `which branch am i on`, `branch overview`, `list branches`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git branch --all -vv` without the pager. The current branch is marked with a star.
- The line it runs (cmd): `git --no-pager branch --all -vv`
- Needs `git` to be installed.

### new branch

Creates a new branch from the current commit and switches to it.

- How to type it: `new branch <name>`
- Examples: `new branch feature/login`
- Also understood: `create branch <name>`, `branch named <name>`, `branch off as <name>`, `create and switch to branch <name>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git switch -c` (Git 2.23 or newer). Your uncommitted changes come along to the new branch.
- The line it runs (cmd): `git switch -c <name>`
- Needs `git` to be installed.

### switch branch

Switches the working folder to another existing branch.

- How to type it: `switch branch <name>`
- Examples: `switch branch main`, `switch to branch feature/login`
- Also understood: `switch to branch <name>`, `change branch to <name>`, `checkout branch <name>`, `use branch <name>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git switch` (Git 2.23 or newer). Git refuses the switch when it would overwrite uncommitted changes, so no work is lost.
- The line it runs (cmd): `git switch <name>`
- Needs `git` to be installed.

### stage all

Stages every change in the repository, including new and deleted files, for the next commit.

- How to type it: `stage all`
- Examples: `stage all`
- Also understood: `stage everything`, `stage changes`, `add all changes`, `add all files to commit`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git add --all`. Files matched by .gitignore are left out. Staging can be reversed with `git restore --staged .`.
- The line it runs (cmd): `git add --all`
- Needs `git` to be installed.

### commit all

Stages every change and saves it as one commit with your message.

- How to type it: `commit all <message>`
- Examples: `commit all Fix the login redirect`, `commit all with message Add unit tests`
- Also understood: `commit everything <message>`, `commit changes <message>`, `commit <message>`, `save commit <message>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git add --all` and then `git commit -m` with your message. The commit stays on this PC until you push, and it can be taken back with `undo last commit`.
- The line it runs (cmd): `git add --all && git commit -m <message>`
- Needs `git` to be installed.

### pull

Downloads the new commits of the current branch from the remote and merges them into your branch.

- How to type it: `pull`
- Examples: `pull`
- Also understood: `get latest changes`, `sync from remote`, `download latest commits`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git pull`. Git stops without changing your files when the incoming commits would overwrite uncommitted changes.
- The line it runs (cmd): `git pull`
- Needs `git` to be installed.

### push

Uploads the commits of the current branch to the remote repository.

- How to type it: `push`
- Examples: `push`
- Also understood: `upload commits`, `publish commits`, `send commits to remote`
- Safety: **Caution.** Asks yes or no first. This uploads your local commits to the remote repository, where other people can see and download them. Once others have pulled them, they cannot be cleanly taken back.
- In Windows: Runs `git push` for the current branch. Nothing is forced: Git refuses when the remote has commits you do not have yet.
- The line it runs (cmd): `git push`
- Needs `git` to be installed.

### discard changes

Throws away every uncommitted change to tracked files and returns them to the last commit.

- How to type it: `discard changes`
- Examples: `discard changes`
- Also understood: `discard all changes`, `discard local changes`, `discard uncommitted changes`, `throw away changes`, `undo all changes`, `reset repo to last commit`
- Safety: **Critical.** You must type `DISCARD` to continue. This returns every tracked file to the last commit. All edits you have not committed, staged or not, are lost for good; Git keeps no copy and the Recycle Bin is not used.
- In Windows: Runs `git reset --hard HEAD`. New files that Git does not track yet are left in place.
- The line it runs (cmd): `git reset --hard HEAD`
- Needs `git` to be installed.

### discard changes in file

Throws away the uncommitted changes of one file and returns it to the last commit.

- How to type it: `discard changes in <file>`
- Examples: `discard changes in index.html`
- Also understood: `discard changes in <file>`, `discard changes to <file>`, `discard changes of <file>`, `undo changes in <file>`, `throw away changes in <file>`, `reset file <file> to last commit`
- Safety: **Critical.** You must type `DISCARD` to continue. This returns <file> to its state in the last commit. Every edit to it that you have not committed is lost for good; Git keeps no copy of uncommitted work.
- In Windows: Runs `git restore --staged --worktree` on the file (Git 2.23 or newer). Other files are not touched.
- The line it runs (cmd): `git restore --staged --worktree -- <file>`
- Needs `git` to be installed.

### undo last commit

Takes back the last commit but keeps all of its changes staged in your files.

- How to type it: `undo last commit`
- Examples: `undo last commit`
- Also understood: `undo commit`, `uncommit`, `take back last commit`, `cancel last commit`
- Safety: **Caution.** Asks yes or no first. This removes the last commit from the current branch and keeps its changes staged. If that commit was already pushed, your branch and the remote will no longer agree.
- In Windows: Runs `git reset --soft HEAD~1`. No file content changes. It cannot be used on the very first commit of a repository.
- The line it runs (cmd): `git reset --soft HEAD~1`
- Needs `git` to be installed.

### stash changes

Puts your uncommitted changes, including new files, aside so the working folder is clean.

- How to type it: `stash changes`
- Examples: `stash changes`
- Also understood: `stash`, `stash my work`, `shelve changes`, `put changes aside`, `save changes for later`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git stash push --include-untracked`. The changes are kept in the stash until you bring them back with `restore stash`.
- The line it runs (cmd): `git stash push --include-untracked`
- Needs `git` to be installed.

### restore stash

Brings the most recently stashed changes back into the working folder.

- How to type it: `restore stash`
- Examples: `restore stash`
- Also understood: `unstash`, `pop stash`, `apply stash`, `bring back stashed changes`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git stash pop`. If the changes conflict with the current files, Git reports the conflict and keeps the stash.
- The line it runs (cmd): `git stash pop`
- Needs `git` to be installed.

### remotes

Lists the remote repositories this repository is connected to, with their addresses.

- How to type it: `remotes`
- Examples: `remotes`
- Also understood: `repo remotes`, `remote repositories`, `remote urls`, `remote addresses`, `remote list`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git remote -v`.
- The line it runs (cmd): `git remote -v`
- Needs `git` to be installed.

### what changed

Shows which files differ from the last commit and how many lines were added and removed in each.

- How to type it: `what changed`
- Examples: `what changed`
- Also understood: `repo changes`, `changed files`, `change summary`, `summary of changes`, `changes since last commit`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git diff --stat HEAD` without the pager. Staged and unstaged changes are counted; new untracked files are not.
- The line it runs (cmd): `git --no-pager diff --stat HEAD`
- Needs `git` to be installed.

### clone repo

Downloads a copy of a Git repository into a new folder inside the current folder.

- How to type it: `clone repo <address>`
- Examples: `clone repo https://github.com/microsoft/terminal.git`
- Also understood: `clone <url>`, `download repo <url>`, `download repository <url>`, `fetch repository <url>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git clone` with the address. The new folder is named after the repository.
- The line it runs (cmd): `git clone <url>`
- Needs `git` to be installed.

## Language packages

See and install the Python packages of pip and the global Node.js packages of npm.

### installed python packages

Lists the Python packages installed for the Python that pip belongs to, with their versions.

- How to type it: `installed python packages`
- Examples: `installed python packages`
- Also understood: `packages for python`, `packages of python`, `modules installed in python`, `installed pip packages`, `python packages`
- Safety: Safe. Runs straight away.
- In Windows: Runs `pip list`.
- The line it runs (cmd): `pip list`
- Needs `pip` to be installed.

### outdated python packages

Lists the installed Python packages for which a newer version is available.

- How to type it: `outdated python packages`
- Examples: `outdated python packages`
- Also understood: `outdated pip packages`, `old python packages`, `updates for python packages`, `which python packages are outdated`
- Safety: Safe. Runs straight away.
- In Windows: Runs `pip list --outdated`. It asks the package index on the internet, so it can take a little while. Nothing is installed.
- The line it runs (cmd): `pip list --outdated`
- Needs `pip` to be installed.

### python package info

Shows the version, summary, home page, install location and requirements of one installed Python package.

- How to type it: `info about python package <name>`
- Examples: `info about python package requests`
- Also understood: `info about python package <name>`, `details of python package <name>`, `about python package <name>`, `installed version of python package <name>`, `describe python package <name>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `pip show` with the package name.
- The line it runs (cmd): `pip show <name>`
- Needs `pip` to be installed.

### add python package

Downloads a Python package and the packages it requires from the Python Package Index and installs them.

- How to type it: `add python package <name>`
- Examples: `add python package requests`, `add python package requests==2.32.3`
- Also understood: `get python package <name>`, `download python package <name>`, `add pip package <name>`, `install python package <name>`
- Safety: **Caution.** Asks yes or no first. This downloads <name> and the packages it requires from the Python Package Index and installs them. Installing can run code from the package, so check the spelling of the name.
- In Windows: Runs `pip install` with the name. The package goes into the Python that pip belongs to, or into the virtual environment that is active. It can be removed with `pip uninstall`.
- The line it runs (cmd): `pip install <name>`
- Needs `pip` to be installed.

### global node packages

Lists the Node.js packages installed globally with npm, with their versions.

- How to type it: `global node packages`
- Examples: `global node packages`
- Also understood: `installed node packages`, `global npm packages`, `installed npm packages`, `packages for node`, `node packages`
- Safety: Safe. Runs straight away.
- In Windows: Runs `npm list -g --depth=0`.
- The line it runs (cmd): `npm list -g --depth=0`
- Needs `npm` to be installed.

### outdated node packages

Lists the globally installed Node.js packages for which a newer version is available.

- How to type it: `outdated node packages`
- Examples: `outdated node packages`
- Also understood: `outdated global node packages`, `outdated npm packages`, `old node packages`, `updates for node packages`, `which node packages are outdated`
- Safety: Safe. Runs straight away.
- In Windows: Runs `npm outdated -g`, which asks the npm registry on the internet. An empty answer means everything is current. Nothing is installed.
- The line it runs (cmd): `npm outdated -g`
- Needs `npm` to be installed.

### add global node package

Downloads a Node.js package from the npm registry and installs it globally, so its commands work in every folder.

- How to type it: `add global node package <name>`
- Examples: `add global node package typescript`, `add node package @angular/cli`
- Also understood: `add node package <name>`, `get node package <name>`, `add npm package <name>`, `download node package <name>`, `install node package <name>`
- Safety: **Caution.** Asks yes or no first. This downloads <name> from the npm registry and installs it for all your projects. Its install scripts and commands run with your rights, so check the spelling of the name.
- In Windows: Runs `npm install -g` with the name. The package can be removed again with `npm uninstall -g`.
- The line it runs (cmd): `npm install -g <name>`
- Needs `npm` to be installed.

## Environment

Inspect and tidy the saved PATH and the saved variables of your user account.

### saved path

Lists the folders saved in PATH and shows whether each belongs to the system or to your user account.

- How to type it: `saved path`
- Examples: `saved path`, `user path`
- Also understood: `user path`, `system path`, `user and system path`, `permanent path`, `scope of path entries`
- Safety: Safe. Runs straight away.
- In Windows: Reads the saved PATH of the system and of your user account with `[Environment]::GetEnvironmentVariable`. Nothing is changed.
- The line it runs (PowerShell): `$(foreach ($s in @('Machine','System'),@('User','User')) { [Environment]::GetEnvironmentVariable('Path', $s[0]) -split ';' | Where-Object { $_ } | ForEach-Object { [pscustomobject]@{ Scope = $s[1]; Folder = $_ } } }) | Format-Table -AutoSize`

### check path

Finds folders in the saved PATH that do not exist or are listed more than once.

- How to type it: `check path`
- Examples: `check path`
- Also understood: `problems in path`, `broken path entries`, `missing path folders`, `validate path`, `invalid path entries`
- Safety: Safe. Runs straight away.
- In Windows: Reads the saved PATH of the system and of your user account and tests every folder with `Test-Path`. Nothing is changed.
- The line it runs (PowerShell): `$seen = @{ }; $bad = @($(foreach ($s in @('Machine','System'),@('User','User')) { [Environment]::GetEnvironmentVariable('Path', $s[0]) -split ';' | Where-Object { $_ } | ForEach-Object { [pscustomobject]@{ Scope = $s[1]; Folder = $_ } } }) | ForEach-Object { $k = $_.Scope + '|' + $_.Folder.TrimEnd('\').ToLower(); $p = if (-not (Test-Path -LiteralPath $_.Folder)) { 'folder does not exist' } elseif ($seen[$k]) { 'listed more than once' } else { $null }; $seen[$k] = $true; if ($p) { [pscustomobject]@{ Scope = $_.Scope; Folder = $_.Folder; Problem = $p } } }); if ($bad.Count -gt 0) { $bad | Format-Table -AutoSize } else { 'No problems found: every folder in PATH exists and none is listed twice.' }`

### take out of path

Takes one folder out of the PATH of your user account. The folder itself is not deleted.

- How to type it: `take <folder> out of path`
- Examples: `take tools out of path`, `drop "C:\Old Tools\bin" from path`
- Also understood: `take <folder> out of path`, `take <folder> out of user path`, `drop <folder> from path`, `exclude <folder> from path`, `strip <folder> from path`
- Safety: **Caution.** Asks yes or no first. This takes <folder> out of the PATH of your user account, so programs in it can no longer be started by name in new windows. The folder and its files stay, and it can be added back.
- In Windows: Reads the user PATH, leaves out the entry for this folder and saves the rest with `[Environment]::SetEnvironmentVariable`. The system PATH is not touched.
- The line it runs (PowerShell): `$d = <folder>; $p = @([Environment]::GetEnvironmentVariable('Path', 'User') -split ';' | Where-Object { $_ }); $n = @($p | Where-Object { $_.TrimEnd('\') -ne $d.TrimEnd('\') }); if ($n.Count -eq $p.Count) { 'This folder is not in your user PATH. Nothing was changed.' } elseif ($n.Count -eq 0) { 'Refused: this is the only folder in your user PATH. Use the Environment Variables window to empty it.' } else { [Environment]::SetEnvironmentVariable('Path', ($n -join ';'), 'User'); 'Removed from your user PATH. Open a new window to see the change.' }`

### unset variable

Removes a saved environment variable from your user account.

- How to type it: `unset variable <name>`
- Examples: `unset variable JAVA_HOME`
- Also understood: `unset environment variable <name>`, `clear variable <name>`, `drop variable <name>`, `forget variable <name>`, `remove variable <name>`, `delete variable <name>`
- Safety: **Caution.** Asks yes or no first. This removes the saved variable <name> from your user account. Programs that read it will not find it the next time they start, and the old value is not kept anywhere.
- In Windows: Removes the variable with `[Environment]::SetEnvironmentVariable(name, $null, 'User')`, the same as Delete in the Environment Variables window. System variables are not touched, and Path is refused.
- The line it runs (PowerShell): `$n = <name>; if ($n -eq 'Path') { 'Refused: removing Path would delete your whole user PATH. To take one folder out, type: take <folder> out of path' } elseif ($null -eq [Environment]::GetEnvironmentVariable($n, 'User')) { 'Your user account has no variable named ' + $n + '. Nothing was changed.' } else { [Environment]::SetEnvironmentVariable($n, $null, 'User'); 'The user variable ' + $n + ' was removed. Open a new window to see the change.' }`

### edit variables

Opens the Windows Environment Variables window, where variables and PATH can be edited by hand.

- How to type it: `edit variables`
- Examples: `edit variables`
- Also understood: `edit environment variables`, `environment variables window`, `environment variables dialog`, `variables window`, `edit path`
- Safety: Safe. Runs straight away.
- In Windows: Opens the window with `rundll32 sysdm.cpl,EditEnvironmentVariables`. Opened this way it edits the variables of your user account; the system variables need the administrator route through System Properties.
- The line it runs (cmd): `rundll32.exe sysdm.cpl,EditEnvironmentVariables`

## Archives and hashing

Look inside archives, pack and unpack tar archives, and check SHA-256 values.

### archive contents

Lists the files inside a .zip, .tar, .tar.gz or .tgz archive without unpacking it.

- How to type it: `archive contents <archive>`
- Examples: `archive contents reports.zip`, `what is in archive backup.tar.gz`
- Also understood: `contents of archive <archive>`, `contents of zip <archive>`, `zip contents <archive>`, `what is in archive <archive>`, `what is in zip <archive>`, `look inside archive <archive>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `tar -tvf <archive>` with the tar program that is part of Windows. Nothing is written to the disk.
- The line it runs (cmd): `tar -tvf <archive>`
- Needs `tar` to be installed.

### unpack tar

Unpacks a .tar, .tar.gz or .tgz archive into the current folder. Files that already exist are kept as they are.

- How to type it: `unpack tar <archive>`
- Examples: `unpack tar backup.tar.gz`
- Also understood: `untar <archive>`, `extract tar <archive>`, `extract tar archive <archive>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `tar -x -k -f <archive>` in the current folder. The switch -k tells tar not to replace existing files.
- The line it runs (cmd): `tar -x -k -f <archive>`
- Needs `tar` to be installed.

### unpack tar to

Unpacks a .tar, .tar.gz or .tgz archive into the folder you name, creating that folder when needed. Files that already exist are kept as they are.

- How to type it: `unpack tar <archive> to <folder>`
- Examples: `unpack tar backup.tar.gz to Restored`
- Also understood: `unpack tar <archive> to <destination>`, `unpack tar <archive> into <destination>`, `untar <archive> to <destination>`, `untar <archive> into <destination>`, `extract tar <archive> to <destination>`, `extract tar <archive> into <destination>`
- Safety: Safe. Runs straight away.
- In Windows: Creates the folder when it is missing, then runs `tar -x -k -f <archive> -C <folder>`. The switch -k tells tar not to replace existing files.
- The line it runs (cmd): `(if not exist <destination> mkdir <destination>) & tar -x -k -f <archive> -C <destination>`
- Needs `tar` to be installed.

### create tar

Packs the contents of a folder into a gzip-compressed tar archive (.tar.gz). An existing archive is never replaced.

- How to type it: `create tar <archive.tar.gz> from <folder>`
- Examples: `create tar reports.tar.gz from Reports`
- Also understood: `new tar <archive> from <folder>`, `pack folder <folder> into tar <archive>`, `compress folder <folder> to tar <archive>`
- Safety: Safe. Runs straight away.
- In Windows: Checks that the archive does not exist yet, then runs `tar -czf <archive> -C <folder> .`. Save the archive outside the folder that is being packed.
- The line it runs (cmd): `if exist <archive> (echo That archive already exists. Nothing was packed.) else (tar -czf <archive> -C <folder> .)`
- Needs `tar` to be installed.

### check hash

Compares the SHA-256 value of a file with the value you expect, for example the one published on a download page, and prints MATCH or DIFFERENT.

- How to type it: `check hash of <file> against <expected value>`
- Examples: `check hash of setup.exe against 9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08`
- Also understood: `check <file> against hash <hash>`, `check sha256 of <file> against <hash>`, `does <file> match hash <hash>`, `confirm hash of <file> is <hash>`, `validate <file> against hash <hash>`
- Safety: Safe. Runs straight away.
- In Windows: Calculates the value with `Get-FileHash -Algorithm SHA256` and compares it with yours. Upper and lower case are treated the same.
- The line it runs (PowerShell): `$ErrorActionPreference = 'Stop'; $h = (Get-FileHash -Algorithm SHA256 -LiteralPath <file>).Hash; if ($h -eq <hash>) { 'MATCH - the file has the expected SHA-256 value.' } else { 'DIFFERENT - the SHA-256 value of the file is ' + $h }`

### hash text

Prints the SHA-256 value of a piece of text. Put the text in double quotes to keep its spacing exactly as typed.

- How to type it: `hash text <text>`
- Examples: `hash text hello`, `hash text "hello world"`
- Also understood: `hash of text <text>`, `sha256 of text <text>`, `sha256 text <text>`, `checksum of text <text>`
- Safety: Safe. Runs straight away.
- In Windows: Encodes the text as UTF-8 and hashes it with the SHA256 class of .NET, printing lower-case hexadecimal.
- The line it runs (PowerShell): `$s = [Security.Cryptography.SHA256]::Create(); -join ($s.ComputeHash([Text.Encoding]::UTF8.GetBytes(<text>)) | ForEach-Object { $_.ToString('x2') })`

### folder hashes

Shows the SHA-256 value of every file directly inside a folder as a short table. Subfolders are not included.

- How to type it: `folder hashes <folder>`
- Examples: `folder hashes Downloads`
- Also understood: `hashes of folder <folder>`, `hashes of files in <folder>`, `hash every file in <folder>`, `checksums of folder <folder>`, `hash folder <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Get-FileHash -Algorithm SHA256` on each file that `Get-ChildItem -File` finds in the folder.
- The line it runs (PowerShell): `Get-ChildItem -LiteralPath <folder> -File | Get-FileHash -Algorithm SHA256 | Select-Object Hash, @{ Name = 'File'; Expression = { Split-Path -Leaf $_.Path } } | Format-Table -AutoSize`

### same content

Tells whether two files have exactly the same content, whatever their names and dates are, and prints SAME or DIFFERENT.

- How to type it: `same content <first file> and <second file>`
- Examples: `same content report.docx and report-copy.docx`, `is setup.exe identical to setup-copy.exe`
- Also understood: `do <first> and <second> have the same content`, `are files <first> and <second> the same`, `is <first> the same as <second>`, `is <first> identical to <second>`
- Safety: Safe. Runs straight away.
- In Windows: Calculates the SHA-256 value of both files with `Get-FileHash` and compares the two values.
- The line it runs (PowerShell): `$ErrorActionPreference = 'Stop'; if ((Get-FileHash -Algorithm SHA256 -LiteralPath <first>).Hash -eq (Get-FileHash -Algorithm SHA256 -LiteralPath <second>).Hash) { 'SAME - both files have exactly the same content.' } else { 'DIFFERENT - the content of the two files is not the same.' }`

## Registry

Read registry keys and values, back them up, and change or remove them with care.

### registry key

Shows the values stored in one registry key, and the names of the keys directly under it.

- How to type it: `registry key <key path>`
- Examples: `registry key HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, `registry key "HKCU\Control Panel\Desktop"`
- Also understood: `registry values of <key>`, `registry values in <key>`, `values of registry key <key>`, `read registry key <key>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `reg query` on the key. Write the key with a short root such as HKCU or HKLM, and put it in double quotes when it contains spaces.
- The line it runs (cmd): `reg query <key>`

### registry value

Shows one named value of a registry key, with its type and data.

- How to type it: `registry value <value name> in <key path>`
- Examples: `registry value WallPaper in "HKCU\Control Panel\Desktop"`
- Also understood: `read registry value <name> in <key>`, `read registry value <name> from <key>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `reg query <key> /v <name>`, which prints the value name, its type and its data.
- The line it runs (cmd): `reg query <key> /v <name>`

### registry subkeys

Lists the keys that sit directly under a registry key, without their values.

- How to type it: `registry subkeys of <key path>`
- Examples: `registry subkeys of HKCU\Software\Microsoft`
- Also understood: `registry keys under <key>`, `subkeys of <key>`, `sub keys of <key>`, `keys under registry key <key>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the key through the PowerShell registry provider with `Get-ChildItem` and prints the full name of each sub-key.
- The line it runs (PowerShell): `Get-ChildItem -LiteralPath ('Registry::' + <key>) | ForEach-Object { $_.Name }`

### registry search

Searches a registry key and everything under it for a word in key names, value names and data. On a large key this can take several minutes.

- How to type it: `registry search <key path> for <word>`
- Examples: `registry search HKCU\Software for OneDrive`
- Also understood: `search registry <key> for <word>`, `search registry key <key> for <word>`, `look in registry <key> for <word>`, `look in registry key <key> for <word>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `reg query <key> /f <word> /s`. Press Ctrl+C to stop a search that takes too long.
- The line it runs (cmd): `reg query <key> /f <word> /s`

### export registry key

Saves a registry key, with everything under it, to a .reg file that can be imported again later. An existing file is never replaced.

- How to type it: `export registry key <key path> to <file.reg>`
- Examples: `export registry key HKCU\Software\Microsoft\Windows\CurrentVersion\Run to run-backup.reg`
- Also understood: `export registry <key> to <file>`, `back up registry key <key> to <file>`, `backup registry key <key> to <file>`, `save registry key <key> to <file>`
- Safety: Safe. Runs straight away.
- In Windows: Checks that the file does not exist yet, then runs `reg export <key> <file>`. Give the file a name that ends with .reg.
- The line it runs (cmd): `if exist <file> (echo That file already exists. Nothing was exported.) else (reg export <key> <file>)`

### change registry value

Writes a text value (REG_SZ) into a registry key, creating the key and the value when they do not exist.

- How to type it: `change registry value <value name> in <key path> to <text>`
- Examples: `change registry value Greeting in HKCU\Software\Contoso to "Good morning"`
- Also understood: `change registry text <name> in <key> to <value>`, `store registry value <name> in <key> as <value>`, `create registry value <name> in <key> with <value>`, `registry write <name> in <key> to <value>`
- Safety: **Caution.** Asks yes or no first. This writes the text value <name> into <key> and replaces the data it holds now. The old data is not kept, so export the key first; keys outside HKCU can affect every user.
- In Windows: Runs `reg add <key> /v <name> /t REG_SZ /d <text> /f`. Keys under HKLM are refused unless the shell runs as administrator.
- The line it runs (cmd): `reg add <key> /v <name> /t REG_SZ /d <value> /f`

### change registry number

Writes a whole-number value (REG_DWORD) into a registry key, creating the key and the value when they do not exist.

- How to type it: `change registry number <value name> in <key path> to <number>`
- Examples: `change registry number ShowSeconds in HKCU\Software\Contoso to 1`
- Also understood: `change registry dword <name> in <key> to <number>`, `store registry number <name> in <key> as <number>`, `create registry number <name> in <key> with <number>`, `registry write number <name> in <key> to <number>`
- Safety: **Caution.** Asks yes or no first. This writes the number <number> into the value <name> of <key> as a DWORD, replacing the number or text stored there now. Export the key first, because a wrong number can switch a Windows feature off.
- In Windows: Runs `reg add <key> /v <name> /t REG_DWORD /d <number> /f`. The number is read as a decimal number.
- The line it runs (cmd): `reg add <key> /v <name> /t REG_DWORD /d <number> /f`

### registry delete value

Removes one named value from a registry key. The key itself and its other values stay.

- How to type it: `registry delete value <value name> from <key path>`
- Examples: `registry delete value Greeting from HKCU\Software\Contoso`
- Also understood: `registry remove value <name> from <key>`, `registry erase value <name> from <key>`, `registry erase value <name> in <key>`
- Safety: **Critical.** You must type `DELETE` to continue. This removes the value <name> from <key> for good. The Registry has no Recycle Bin, so unless you exported the key first, the setting can only be typed in again by hand.
- In Windows: Runs `reg delete <key> /v <name> /f`.
- The line it runs (cmd): `reg delete <key> /v <name> /f`

### registry delete key

Removes a registry key together with every value and every key under it.

- How to type it: `registry delete key <key path>`
- Examples: `registry delete key HKCU\Software\Contoso`
- Also understood: `registry remove key <key>`, `registry erase key <key>`, `registry delete whole key <key>`
- Safety: **Critical.** You must type `DELETE` to continue. This removes <key> with all its values and every key below it, and it cannot be undone. A program that keeps its settings there may reset or stop starting, so export the key to a .reg file first.
- In Windows: Runs `reg delete <key> /f`, which removes the whole branch.
- The line it runs (cmd): `reg delete <key> /f`

### import registry file

Merges a .reg file into the Windows Registry.

- How to type it: `import registry file <file.reg>`
- Examples: `import registry file run-backup.reg`
- Also understood: `import registry <file>`, `registry import <file>`, `apply registry file <file>`, `merge registry file <file>`
- Safety: **Critical.** You must type `IMPORT` to continue. This merges every key and value written in <file> into the Registry, overwriting what is there, and nothing records the old state. Import only a file you made or have read line by line.
- In Windows: Runs `reg import <file>`. Entries for keys outside HKCU are refused unless the shell runs as administrator.
- The line it runs (cmd): `reg import <file>`

## Firewall

Check Windows Firewall, look through its rules, and allow or block ports and programs.

### firewall status

Shows whether Windows Firewall is on for the domain, private and public network profiles.

- How to type it: `firewall status`
- Examples: `firewall status`, `is firewall on`
- Also understood: `firewall state`, `firewall`, `is firewall on`, `is firewall enabled`, `check firewall`
- Safety: Safe. Runs straight away.
- In Windows: Runs `netsh advfirewall show allprofiles state`, the same state the Firewall page of Windows Security shows.
- The line it runs (cmd): `netsh advfirewall show allprofiles state`

### firewall rules

Lists the first 40 enabled inbound firewall rules by name, with their profile and action.

- How to type it: `firewall rules`
- Examples: `firewall rules`
- Also understood: `firewall rule list`, `inbound firewall rules`, `enabled firewall rules`, `active firewall rules`, `list firewall rules`
- Safety: Safe. Runs straight away.
- In Windows: Reads the enabled inbound rules with `Get-NetFirewallRule`, sorts them by name and prints the first 40. Use `firewall rule <name>` to search all rules.
- The line it runs (PowerShell): `Get-NetFirewallRule -Enabled True -Direction Inbound | Sort-Object DisplayName | Select-Object -First 40 DisplayName, Profile, Action | Format-Table -AutoSize`

### firewall rule

Finds firewall rules whose name contains the text you give, in both directions, enabled or not.

- How to type it: `firewall rule <name>`
- Examples: `firewall rule chrome`, `firewall rules for remote desktop`
- Also understood: `search firewall rules <name>`, `look up firewall rule <name>`
- Safety: Safe. Runs straight away.
- In Windows: Reads every rule with `Get-NetFirewallRule` and keeps those whose display name contains the text. Nothing is printed when no rule matches.
- The line it runs (PowerShell): `Get-NetFirewallRule | Where-Object { $_.DisplayName -like ('*' + <name> + '*') } | Sort-Object DisplayName | Select-Object DisplayName, Enabled, Direction, Action, Profile | Format-Table -AutoSize`

### allow port

Adds a firewall rule that allows incoming connections on one TCP port.

- How to type it: `allow port <port>`
- Examples: `allow port 8080`
- Also understood: `firewall allow port <port>`, `allow incoming port <port>`
- Safety: **Caution.** Asks yes or no first. This adds a firewall rule that lets other devices on the network connect to TCP port <port> on this PC. Allow only a port that a program you trust listens on; remove the rule to undo it.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Adds an inbound allow rule named Allow-TCP-<port> with `netsh advfirewall firewall add rule`. A block rule for the same port still wins over it.
- The line it runs (cmd): `netsh advfirewall firewall add rule name=Allow-TCP-<port> dir=in action=allow protocol=TCP localport=<port>`

### block port

Adds a firewall rule that blocks incoming connections on one TCP port.

- How to type it: `block port <port>`
- Examples: `block port 8080`
- Also understood: `firewall block port <port>`, `close port <port> in firewall`, `deny port <port>`, `block incoming port <port>`
- Safety: **Caution.** Asks yes or no first. This adds a firewall rule that blocks incoming connections on TCP port <port>. Any server or game on this PC that listens on that port will stop being reachable from other devices.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Adds an inbound block rule named Block-TCP-<port> with `netsh advfirewall firewall add rule`. Block rules win over allow rules for the same port.
- The line it runs (cmd): `netsh advfirewall firewall add rule name=Block-TCP-<port> dir=in action=block protocol=TCP localport=<port>`

### allow app

Adds a firewall rule that lets one program accept incoming connections.

- How to type it: `allow app <program file>`
- Examples: `allow app server.exe`
- Also understood: `allow program <program>`, `allow program <program> through firewall`, `allow <program> through firewall`, `firewall allow app <program>`
- Safety: **Caution.** Asks yes or no first. This adds a firewall rule that lets <program> accept incoming connections from other devices on every network profile. Allow only a program you trust; remove the rule to undo it.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Adds an inbound allow rule for the program file with `New-NetFirewallRule`. The rule is named Allow followed by the file name, for example `Allow server.exe`.
- The line it runs (PowerShell): `New-NetFirewallRule -DisplayName ('Allow ' + (Split-Path -Leaf <program>)) -Direction Inbound -Action Allow -Program <program> | Format-List DisplayName, Enabled, Direction, Action`

### block app

Adds a firewall rule that stops one program from making outgoing connections.

- How to type it: `block app <program file>`
- Examples: `block app game.exe`
- Also understood: `block program <program>`, `block program <program> from internet`, `block <program> from internet`, `block internet for <program>`, `firewall block app <program>`
- Safety: **Caution.** Asks yes or no first. This adds a firewall rule that stops <program> from making outgoing connections, so it can no longer reach the internet or the local network until the rule is removed.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Adds an outbound block rule for the program file with `New-NetFirewallRule`. The rule is named Block followed by the file name, for example `Block game.exe`.
- The line it runs (PowerShell): `New-NetFirewallRule -DisplayName ('Block ' + (Split-Path -Leaf <program>)) -Direction Outbound -Action Block -Program <program> | Format-List DisplayName, Enabled, Direction, Action`

### firewall remove rule

Deletes the firewall rules that have exactly the name you give.

- How to type it: `firewall remove rule <exact name>`
- Examples: `firewall remove rule Block-TCP-8080`
- Also understood: `firewall delete rule <name>`, `firewall rule remove <name>`, `firewall rule delete <name>`, `remove firewall rule <name>`, `delete firewall rule <name>`
- Safety: **Caution.** Asks yes or no first. This deletes every firewall rule named exactly <name>. A deleted rule cannot be restored; whatever it allowed or blocked goes back to the default behaviour of Windows Firewall.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Looks for rules whose display name equals the text (wildcards are not expanded, so `*` or `all` never removes everything) and deletes them with `Remove-NetFirewallRule`.
- The line it runs (PowerShell): `$r = @(Get-NetFirewallRule | Where-Object { $_.DisplayName -eq <name> }); if ($r.Count -eq 0) { Write-Output 'No firewall rule has exactly that name. Nothing was removed.' } else { $r | Remove-NetFirewallRule; Write-Output ('Removed ' + $r.Count + ' firewall rule(s).') }`

### firewall on

Turns Windows Firewall on for all network profiles.

- How to type it: `firewall on`
- Examples: `firewall on`
- Also understood: `firewall enable`, `turn on firewall`, `turn firewall on`, `enable firewall`, `switch on firewall`
- Safety: **Caution.** Asks yes or no first. This turns Windows Firewall on for the domain, private and public profiles. Programs without an allow rule stop accepting incoming connections, which can cut off sharing or local servers.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `netsh advfirewall set allprofiles state on` in an administrator window.
- The line it runs (cmd): `netsh advfirewall set allprofiles state on`

### firewall off

Turns Windows Firewall off for all network profiles.

- How to type it: `firewall off`
- Examples: `firewall off`
- Also understood: `firewall disable`, `turn off firewall`, `turn firewall off`, `disable firewall`, `switch off firewall`
- Safety: **Critical.** You must type `DISABLE` to continue. This turns Windows Firewall off for every network profile. Any device on the same network, including public Wi-Fi, can then reach every open port on this PC until you turn it on again.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `netsh advfirewall set allprofiles state off` in an administrator window. Turn it back on with `firewall on`.
- The line it runs (cmd): `netsh advfirewall set allprofiles state off`

### firewall reset

Restores Windows Firewall to its default rules and settings.

- How to type it: `firewall reset`
- Examples: `firewall reset`
- Also understood: `reset firewall`, `reset firewall rules`, `reset firewall to defaults`, `restore firewall defaults`, `firewall defaults`
- Safety: **Critical.** You must type `RESET` to continue. This deletes every firewall rule that you or your apps added and restores the Windows defaults. Apps may ask for network access again, and custom rules are lost unless you exported them first.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `netsh advfirewall reset` in an administrator window, the same as Restore defaults in the Windows Firewall control panel.
- The line it runs (cmd): `netsh advfirewall reset`

### firewall export

Saves the complete firewall policy, with all rules, to a file.

- How to type it: `firewall export <file>`
- Examples: `firewall export firewall-backup.wfw`
- Also understood: `export firewall rules to <file>`, `save firewall rules to <file>`, `back up firewall rules to <file>`, `backup firewall rules to <file>`, `firewall backup <file>`
- Safety: **Caution.** Asks yes or no first. This writes the complete firewall policy, with every rule and program path, to <file>. Keep that file private, and choose a new file name: the export may fail if the file already exists.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `netsh advfirewall export` in an administrator window. The usual file ending is .wfw; the file can be loaded again with `firewall import`.
- The line it runs (cmd): `netsh advfirewall export <file>`

### firewall import

Replaces the firewall policy with one that was saved to a file earlier.

- How to type it: `firewall import <file>`
- Examples: `firewall import firewall-backup.wfw`
- Also understood: `import firewall rules from <file>`, `restore firewall rules from <file>`, `load firewall rules from <file>`, `firewall restore <file>`
- Safety: **Critical.** You must type `REPLACE` to continue. This replaces the whole current firewall policy with the one stored in <file>. Every rule that exists now is deleted, so export the current rules first if you may want them back.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `netsh advfirewall import` in an administrator window with a file made by `firewall export`.
- The line it runs (cmd): `netsh advfirewall import <file>`

### firewall settings

Opens the Windows Firewall window of Control Panel.

- How to type it: `firewall settings`
- Examples: `firewall settings`
- Also understood: `firewall window`, `firewall control panel`, `windows firewall`, `windows firewall settings`, `open firewall settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Windows Defender Firewall page of Control Panel with `control /name Microsoft.WindowsFirewall`.
- The line it runs (cmd): `control /name Microsoft.WindowsFirewall`

### firewall advanced settings

Opens the advanced firewall console, where every inbound and outbound rule can be edited.

- How to type it: `firewall advanced settings`
- Examples: `firewall advanced settings`
- Also understood: `firewall advanced`, `advanced firewall`, `advanced firewall settings`, `firewall console`
- Safety: Safe. Runs straight away.
- In Windows: Opens Windows Defender Firewall with Advanced Security with `start wf.msc`. Windows may ask for administrator permission before it opens.
- The line it runs (cmd): `start wf.msc`

## Users

See the local accounts and groups of this PC, and add, disable or remove accounts.

### users

Lists the local user accounts of this PC and whether each one is enabled.

- How to type it: `users`
- Examples: `users`, `local users`
- Also understood: `local users`, `user accounts`, `user list`, `all users`, `accounts on this pc`, `who has an account`, `list users`
- Safety: Safe. Runs straight away.
- In Windows: Reads the local accounts with `Get-LocalUser`, the same accounts `net user` lists.
- The line it runs (PowerShell): `Get-LocalUser | Select-Object Name, Enabled, LastLogon, Description | Format-Table -AutoSize -Wrap`

### user info

Shows the details of one local account: full name, last sign-in, password dates and groups.

- How to type it: `user info <name>`
- Examples: `user info sara`
- Also understood: `user details <name>`, `account info <name>`, `account details <name>`, `details of user <name>`, `about user <name>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `net user <name>`, which only reads the account.
- The line it runs (cmd): `net user <name>`

### my groups

Lists the groups your signed-in account belongs to.

- How to type it: `my groups`
- Examples: `my groups`
- Also understood: `my group memberships`, `group memberships`, `groups of current user`, `which groups am i in`, `what groups am i in`
- Safety: Safe. Runs straight away.
- In Windows: Reads the groups of the current sign-in with `whoami /groups` and prints the group names and their type.
- The line it runs (PowerShell): `whoami /groups /fo csv /nh | ConvertFrom-Csv -Header Group, Type, SID, Attributes | Select-Object Group, Type | Format-Table -AutoSize`

### local groups

Lists the local groups of this PC with their descriptions.

- How to type it: `local groups`
- Examples: `local groups`
- Also understood: `groups`, `user groups`, `group list`, `all groups`, `groups on this pc`, `list groups`
- Safety: Safe. Runs straight away.
- In Windows: Reads the local groups with `Get-LocalGroup`, the same groups `net localgroup` lists.
- The line it runs (PowerShell): `Get-LocalGroup | Select-Object Name, Description | Format-Table -AutoSize -Wrap`

### group members

Lists the accounts that belong to one local group.

- How to type it: `group members <group>`
- Examples: `group members Users`, `members of Remote Desktop Users`
- Also understood: `members of group <group>`, `members of <group>`, `who is in group <group>`, `who is in <group>`, `users in group <group>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `net localgroup <group>`, which only reads the group.
- The line it runs (cmd): `net localgroup <group>`

### administrators

Lists the accounts that have administrator rights on this PC.

- How to type it: `administrators`
- Examples: `administrators`
- Also understood: `admins`, `local administrators`, `administrator accounts`, `who is administrator`, `who are administrators`, `who has admin rights`
- Safety: Safe. Runs straight away.
- In Windows: Finds the local name of the built-in Administrators group from its fixed identifier (S-1-5-32-544), so it works in every display language, and lists it with `net localgroup`.
- The line it runs (PowerShell): `$g = (New-Object Security.Principal.SecurityIdentifier 'S-1-5-32-544').Translate([Security.Principal.NTAccount]).Value.Split('\')[1]; net localgroup $g`

### signed in users

Lists the users who are signed in to this PC now, with their session state and sign-in time.

- How to type it: `signed in users`
- Examples: `signed in users`
- Also understood: `logged in users`, `logged on users`, `who is signed in`, `who is logged in`, `user sessions`, `sessions`
- Safety: Safe. Runs straight away.
- In Windows: Runs `query user`. This tool is part of Windows Pro, Enterprise and Education; Windows Home does not include it.
- The line it runs (cmd): `query user`
- Needs `query` to be installed.

### user add

Creates a new local standard account; you type its password in the administrator window.

- How to type it: `user add <name>`
- Examples: `user add sara`
- Also understood: `add user <name>`, `create user <name>`, `new user <name>`, `add local user <name>`, `create local user <name>`, `create account <name>`
- Safety: **Caution.** Asks yes or no first. This creates a new local standard account named <name> that can sign in to this PC. You type its password in the administrator window, where it is neither shown nor saved in any history.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `net user <name> * /add` in an administrator window. The `*` makes Windows ask for the password twice without showing it, so the password never appears in a command line.
- The line it runs (cmd): `net user <name> * /add`

### user password

Sets a new password for a local account; you type it in the administrator window.

- How to type it: `user password <name>`
- Examples: `user password sara`
- Also understood: `change password of <name>`, `change password for <name>`, `change password of user <name>`, `change user password <name>`, `reset password of <name>`, `reset password for <name>`
- Safety: **Caution.** Asks yes or no first. This sets a new password for <name> without asking for the old one. That account loses access to its encrypted files and to the passwords Windows saved for it.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `net user <name> *` in an administrator window. Windows asks for the new password twice without showing it. It works for local accounts, not for Microsoft accounts.
- The line it runs (cmd): `net user <name> *`

### user disable

Disables a local account so that nobody can sign in with it.

- How to type it: `user disable <name>`
- Examples: `user disable guest2`
- Also understood: `disable user <name>`, `disable account <name>`, `disable local user <name>`, `deactivate user <name>`, `deactivate account <name>`
- Safety: **Caution.** Asks yes or no first. This disables the local account <name>, so nobody can sign in with it until it is enabled again; its files and settings are kept. Do not disable the only administrator account.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `net user <name> /active:no` in an administrator window. Undo it with `user enable <name>`.
- The line it runs (cmd): `net user <name> /active:no`

### user enable

Enables a local account that was disabled.

- How to type it: `user enable <name>`
- Examples: `user enable guest2`
- Also understood: `enable user <name>`, `enable account <name>`, `enable local user <name>`, `activate user <name>`, `activate account <name>`
- Safety: **Caution.** Asks yes or no first. This enables the local account <name>, so it appears on the sign-in screen and works again with its existing password. Check first that this password is still a strong one.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `net user <name> /active:yes` in an administrator window.
- The line it runs (cmd): `net user <name> /active:yes`

### user grant admin

Adds an account to the Administrators group of this PC.

- How to type it: `user grant admin <name>`
- Examples: `user grant admin sara`, `add user sara to administrators`
- Also understood: `add user <name> to administrators`, `add <name> to administrators`, `user make admin <name>`, `give administrator rights to <name>`, `grant administrator rights to <name>`, `promote user <name>`
- Safety: **Caution.** Asks yes or no first. This adds <name> to the Administrators group. From the next sign-in that account can install software, change every setting, and read or delete the files of all users of this PC.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Add-LocalGroupMember` on the built-in Administrators group, addressed by its fixed identifier (S-1-5-32-544) so that it works in every display language.
- The line it runs (PowerShell): `Add-LocalGroupMember -SID 'S-1-5-32-544' -Member <name>; if ($?) { Write-Output 'The account is now a member of the Administrators group.' }`

### user revoke admin

Removes an account from the Administrators group of this PC.

- How to type it: `user revoke admin <name>`
- Examples: `user revoke admin sara`
- Also understood: `take administrator rights from <name>`, `revoke administrator rights from <name>`, `user make standard <name>`, `demote user <name>`
- Safety: **Caution.** Asks yes or no first. This removes <name> from the Administrators group from the next sign-in. Make sure another working administrator account remains, or nobody will be able to manage this PC.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Remove-LocalGroupMember` on the built-in Administrators group, addressed by its fixed identifier (S-1-5-32-544). The account stays in its other groups.
- The line it runs (PowerShell): `Remove-LocalGroupMember -SID 'S-1-5-32-544' -Member <name>; if ($?) { Write-Output 'The account is no longer a member of the Administrators group.' }`

### user delete

Deletes a local account from this PC.

- How to type it: `user delete <name>`
- Examples: `user delete guest2`
- Also understood: `user remove <name>`, `local user delete <name>`, `account delete <name>`, `delete user <name>`, `remove user <name>`
- Safety: **Critical.** You must type `DELETE` to continue. This deletes the local account <name> for good. It can never sign in again, creating the same name later does not bring its access back, and its folder under C:\Users stays on the disk.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `net user <name> /delete` in an administrator window. The profile folder of the account is not removed; delete it yourself if the files are no longer needed.
- The line it runs (cmd): `net user <name> /delete`

## Security

Check Microsoft Defender, scan for viruses, see encryption, Secure Boot, TPM and UAC.

### defender status

Shows whether Microsoft Defender is running, whether real-time protection is on, and the age of its definitions and last scans.

- How to type it: `defender status`
- Examples: `defender status`
- Also understood: `defender`, `antivirus status`, `virus protection status`, `protection status`, `is defender on`, `is antivirus on`
- Safety: Safe. Runs straight away.
- In Windows: Reads the key fields of `Get-MpComputerStatus`. When another antivirus product has replaced Microsoft Defender, Windows may report an error or show the fields as off.
- The line it runs (PowerShell): `Get-MpComputerStatus | Select-Object AMServiceEnabled, AntivirusEnabled, RealTimeProtectionEnabled, IsTamperProtected, AntivirusSignatureVersion, AntivirusSignatureLastUpdated, QuickScanEndTime, FullScanEndTime | Format-List`

### antivirus

Lists the antivirus products that are registered with Windows Security on this PC.

- How to type it: `antivirus`
- Examples: `antivirus`
- Also understood: `installed antivirus`, `which antivirus`, `which antivirus do i have`
- Safety: Safe. Runs straight away.
- In Windows: Reads the AntiVirusProduct entries of the Windows Security Center with `Get-CimInstance`, the list behind Windows Security > Virus & threat protection > Manage providers.
- The line it runs (PowerShell): `Get-CimInstance -Namespace 'root/SecurityCenter2' -ClassName AntiVirusProduct | Select-Object @{ n = 'Product'; e = { $_.displayName } }, @{ n = 'LastReported'; e = { $_.timestamp } } | Format-Table -AutoSize`

### quick scan

Runs a Microsoft Defender quick scan of the places where threats usually hide.

- How to type it: `quick scan`
- Examples: `quick scan`, `scan for viruses`
- Also understood: `quick virus scan`, `virus scan`, `scan for viruses`, `scan pc`, `scan this pc`, `scan pc for viruses`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Start-MpScan -ScanType QuickScan` and waits until the scan ends, which usually takes a few minutes.
- The line it runs (PowerShell): `Start-MpScan -ScanType QuickScan`

### full scan

Runs a Microsoft Defender full scan of every file on every drive.

- How to type it: `full scan`
- Examples: `full scan`
- Also understood: `full virus scan`, `complete virus scan`, `deep scan`, `scan whole pc`, `scan entire pc`, `scan everything`
- Safety: **Caution.** Asks yes or no first. A full scan checks every file on every drive. It can take an hour or more, slows the PC while it runs, and this window waits until the scan has ended.
- In Windows: Runs `Start-MpScan -ScanType FullScan` and waits until the scan ends.
- The line it runs (PowerShell): `Start-MpScan -ScanType FullScan`

### scan file

Scans one file or folder with Microsoft Defender.

- How to type it: `scan file <file or folder>`
- Examples: `scan file setup.exe`, `scan folder Downloads`
- Also understood: `scan folder <target>`, `virus scan <target>`, `scan <target> for viruses`, `check <target> for viruses`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Start-MpScan -ScanType CustomScan` on the file or folder and waits until the scan ends.
- The line it runs (PowerShell): `Start-MpScan -ScanType CustomScan -ScanPath <target>`

### defender update

Downloads the latest virus definitions for Microsoft Defender.

- How to type it: `defender update`
- Examples: `defender update`
- Also understood: `defender definitions update`, `antivirus update`, `virus definitions update`, `refresh virus definitions`, `get latest virus definitions`, `update defender`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Update-MpSignature`, the same as Check for updates under Virus & threat protection updates in Windows Security.
- The line it runs (PowerShell): `Update-MpSignature`

### threat history

Lists the last 20 threats Microsoft Defender detected, with the time and the affected item.

- How to type it: `threat history`
- Examples: `threat history`
- Also understood: `threats`, `threats found`, `detected threats`, `virus history`, `protection history`
- Safety: Safe. Runs straight away.
- In Windows: Reads the detections with `Get-MpThreatDetection` and adds the threat names from `Get-MpThreat`. Nothing on the PC is changed.
- The line it runs (PowerShell): `$n = @{ }; Get-MpThreat | ForEach-Object { $n[[string]$_.ThreatID] = $_.ThreatName }; $d = @(Get-MpThreatDetection | Sort-Object InitialDetectionTime -Descending | Select-Object -First 20); if ($d.Count -eq 0) { Write-Output 'No threat detections are recorded on this PC.' } else { $d | Select-Object @{ n = 'Detected'; e = { $_.InitialDetectionTime } }, @{ n = 'Threat'; e = { $n[[string]$_.ThreatID] } }, @{ n = 'Item'; e = { $_.Resources -join '; ' } } | Format-List }`

### bitlocker status

Shows for each drive whether BitLocker encryption is on, how far it is and whether protection is active.

- How to type it: `bitlocker status`
- Examples: `bitlocker status`
- Also understood: `bitlocker`, `encryption status`, `drive encryption status`, `is drive encrypted`, `are drives encrypted`
- Safety: **Caution.** Asks yes or no first. This only reads the BitLocker state of each drive and changes nothing. Windows protects these details, so it asks for administrator permission and shows the result in a separate window.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `manage-bde -status` in an administrator window. Windows does not give these details to a session without administrator rights.
- The line it runs (cmd): `manage-bde -status`

### secure boot

Shows whether Secure Boot is on for this PC.

- How to type it: `secure boot`
- Examples: `secure boot`
- Also understood: `secureboot`, `is secure boot on`, `is secure boot enabled`
- Safety: Safe. Runs straight away.
- In Windows: Reads the value UEFISecureBootEnabled under HKLM\SYSTEM\CurrentControlSet\Control\SecureBoot\State, which needs no administrator rights, unlike `Confirm-SecureBootUEFI`.
- The line it runs (PowerShell): `$v = (Get-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\SecureBoot\State' -ErrorAction SilentlyContinue).UEFISecureBootEnabled; if ($v -eq 1) { Write-Output 'Secure Boot is on.' } elseif ($v -eq 0) { Write-Output 'Secure Boot is off.' } else { Write-Output 'The Secure Boot state is not available. This PC probably starts in legacy BIOS mode.' }`

### tpm status

Shows whether this PC has a security chip (TPM), whether it is ready, and its specification version.

- How to type it: `tpm status`
- Examples: `tpm status`
- Also understood: `tpm`, `tpm version`, `security chip`, `is tpm enabled`, `does pc have tpm`
- Safety: **Caution.** Asks yes or no first. This only reads the state of the security chip (TPM) and changes nothing. Windows keeps these details for administrators, so a permission prompt and a separate window appear.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Get-Tpm` in an administrator window and adds the specification version from the Win32_Tpm class. Windows 11 expects version 2.0.
- The line it runs (PowerShell): `Get-Tpm | Format-List TpmPresent, TpmReady, TpmEnabled, TpmActivated, ManufacturerIdTxt, ManufacturerVersion; Write-Output ('Specification version: ' + (Get-CimInstance -Namespace 'root/cimv2/security/microsofttpm' -ClassName Win32_Tpm).SpecVersion)`

### uac level

Shows the User Account Control level: whether Windows asks before apps make changes to the PC.

- How to type it: `uac level`
- Examples: `uac level`
- Also understood: `uac`, `uac status`, `user account control`, `user account control level`, `is uac on`
- Safety: Safe. Runs straight away.
- In Windows: Reads EnableLUA, ConsentPromptBehaviorAdmin and PromptOnSecureDesktop under HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System and names the matching level of the User Account Control slider.
- The line it runs (PowerShell): `$p = Get-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System'; $l = if ($p.EnableLUA -eq 0) { 'Off (User Account Control is disabled)' } elseif ($p.ConsentPromptBehaviorAdmin -eq 2) { 'Always notify' } elseif ($p.ConsentPromptBehaviorAdmin -eq 5 -and $p.PromptOnSecureDesktop -eq 1) { 'Notify only when apps try to make changes (default)' } elseif ($p.ConsentPromptBehaviorAdmin -eq 5) { 'Notify only when apps try to make changes, without dimming the desktop' } elseif ($p.ConsentPromptBehaviorAdmin -eq 0) { 'Never notify' } else { 'Custom' }; [pscustomobject]@{ Level = $l; EnableLUA = $p.EnableLUA; ConsentPromptBehaviorAdmin = $p.ConsentPromptBehaviorAdmin; PromptOnSecureDesktop = $p.PromptOnSecureDesktop } | Format-List`

### windows security

Opens the Windows Security app.

- How to type it: `windows security`
- Examples: `windows security`
- Also understood: `windows defender`, `security center`, `security app`, `defender app`, `virus protection`, `open windows security`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Windows Security app with `start windowsdefender:`.
- The line it runs (cmd): `start windowsdefender:`

## Updates

Open Windows Update, check for updates, see installed updates and pending restarts.

### windows update

Opens the Windows Update page of Settings.

- How to type it: `windows update`
- Examples: `windows update`
- Also understood: `updates`, `open windows update`
- Safety: Safe. Runs straight away.
- In Windows: Opens Settings at Windows Update with `start ms-settings:windowsupdate`.
- The line it runs (cmd): `start ms-settings:windowsupdate`

### check for updates

Opens Windows Update and starts a check for new updates.

- How to type it: `check for updates`
- Examples: `check for updates`
- Also understood: `check updates`, `check for windows updates`, `check windows update`, `search for updates`, `look for updates`, `any updates`
- Safety: Safe. Runs straight away.
- In Windows: Opens Settings with `start ms-settings:windowsupdate-action`, which starts the same check as the Check for updates button. Windows may then download and install what it finds.
- The line it runs (cmd): `start ms-settings:windowsupdate-action`

### installed updates

Lists the 30 most recently installed Windows updates with their KB number, type and date.

- How to type it: `installed updates`
- Examples: `installed updates`
- Also understood: `updates installed`, `windows updates installed`, `windows update list`, `hotfixes`, `installed hotfixes`, `installed patches`
- Safety: Safe. Runs straight away.
- In Windows: Reads the installed updates with `Get-HotFix` and sorts them by date. Definition updates for Microsoft Defender, drivers and Store apps are not part of this list.
- The line it runs (PowerShell): `Get-HotFix | Sort-Object InstalledOn -Descending | Select-Object -First 30 HotFixID, Description, InstalledOn | Format-Table -AutoSize`

### last update

Shows the most recently installed Windows update and how many days ago it was installed.

- How to type it: `last update`
- Examples: `last update`
- Also understood: `last windows update`, `latest installed update`, `when was last update`, `when was windows last updated`
- Safety: Safe. Runs straight away.
- In Windows: Takes the newest entry of `Get-HotFix` and works out the days since its installation date.
- The line it runs (PowerShell): `$h = Get-HotFix | Where-Object { $_.InstalledOn } | Sort-Object InstalledOn -Descending | Select-Object -First 1; if ($h) { Write-Output ('Last update installed: ' + $h.HotFixID + ' (' + $h.Description + ') on ' + $h.InstalledOn.ToString('d MMMM yyyy') + ', ' + ((Get-Date) - $h.InstalledOn).Days + ' days ago.') } else { Write-Output 'Windows reports no installed updates with a date.' }`

### windows update history

Opens the Update history page of Settings.

- How to type it: `windows update history`
- Examples: `windows update history`
- Also understood: `updates history`, `past updates`, `previous updates`, `failed updates`, `update history`
- Safety: Safe. Runs straight away.
- In Windows: Opens Settings at Windows Update > Update history with `start ms-settings:windowsupdate-history`. That page also lists failed updates and has the Uninstall updates link.
- The line it runs (cmd): `start ms-settings:windowsupdate-history`

### updates pause

Opens the Settings page that holds the Pause updates control.

- How to type it: `updates pause`
- Examples: `updates pause`, `postpone updates`
- Also understood: `windows update pause`, `delay updates`, `postpone updates`, `hold updates`, `snooze updates`, `pause updates`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Windows Update page on Windows 11 and Advanced options on Windows 10, where the pause control is. You choose the pause length yourself; nothing is paused for you.
- The line it runs (PowerShell): `if ([Environment]::OSVersion.Version.Build -ge 22000) { Start-Process 'ms-settings:windowsupdate' } else { Start-Process 'ms-settings:windowsupdate-options' }`

### active hours

Opens the Settings page for active hours, the time of day when Windows does not restart for updates.

- How to type it: `active hours`
- Examples: `active hours`
- Also understood: `windows update active hours`, `change active hours`, `restart hours`
- Safety: Safe. Runs straight away.
- In Windows: Opens Settings with `start ms-settings:windowsupdate-activehours`.
- The line it runs (cmd): `start ms-settings:windowsupdate-activehours`

### optional updates

Opens the Settings page for optional updates, where driver and preview updates are offered.

- How to type it: `optional updates`
- Examples: `optional updates`
- Also understood: `optional windows updates`, `driver updates`, `preview updates`
- Safety: Safe. Runs straight away.
- In Windows: Opens Settings with `start ms-settings:windowsupdate-optionalupdates`.
- The line it runs (cmd): `start ms-settings:windowsupdate-optionalupdates`

### pending restart

Checks whether Windows is waiting for a restart to finish installing updates.

- How to type it: `pending restart`
- Examples: `pending restart`
- Also understood: `pending reboot`, `restart pending`, `restart required`, `is restart pending`, `is restart needed`, `is restart required`, `does pc need restart`
- Safety: Safe. Runs straight away.
- In Windows: Checks whether the registry keys RebootRequired (Windows Update) and RebootPending (Component Based Servicing) exist. It only reads; the PC is not restarted.
- The line it runs (PowerShell): `$k = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired', 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending'; $f = @($k | Where-Object { Test-Path -LiteralPath $_ }); if ($f.Count -gt 0) { Write-Output 'A restart is pending to finish installing updates.' } else { Write-Output 'No restart is pending for Windows updates.' }`

### uninstall update

Uninstalls one Windows update by its KB number.

- How to type it: `uninstall update <KB number>`
- Examples: `uninstall update KB5031356`, `uninstall update 5031356`
- Also understood: `uninstall windows update <kb>`, `uninstall kb <kb>`, `roll back update <kb>`, `rollback update <kb>`
- Safety: **Critical.** You must type `UNINSTALL` to continue. This removes Windows update <kb> from this PC. The security fixes of that update are lost until it is installed again, a restart is usually needed, and Windows Update may reinstall it later.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Takes the digits of the KB number and runs `wusa /uninstall /kb:<number>` in an administrator window. Windows shows its own confirmation and reports updates that cannot be removed.
- The line it runs (PowerShell): `$n = <kb> -replace '\D', ''; if ($n) { Start-Process wusa.exe -ArgumentList '/uninstall', ('/kb:' + $n) -Wait } else { Write-Output 'Type the KB number of the update, for example 5031356.' }`

## Scheduled tasks

See, run, switch on or off, create and delete scheduled tasks.

### scheduled tasks

Lists the scheduled tasks that do not belong to Windows itself, with their state, next run and last run.

- How to type it: `scheduled tasks`
- Examples: `scheduled tasks`
- Also understood: `my scheduled tasks`, `scheduled jobs`, `task scheduler tasks`, `which tasks are scheduled`, `list scheduled tasks`
- Safety: Safe. Runs straight away.
- In Windows: Reads the task list with `Get-ScheduledTask` and `Get-ScheduledTaskInfo` and leaves out the built-in tasks stored under \Microsoft\. Nothing is changed.
- The line it runs (PowerShell): `Get-ScheduledTask | Where-Object { $_.TaskPath -notlike '\Microsoft\*' } | ForEach-Object { $i = $_ | Get-ScheduledTaskInfo -ErrorAction SilentlyContinue; [pscustomobject]@{ Name = $_.TaskName; Folder = $_.TaskPath; State = $_.State; NextRun = $i.NextRunTime; LastRun = $(if ($i.LastRunTime -gt (Get-Date).AddYears(-20)) { $i.LastRunTime }) } } | Sort-Object Folder, Name | Format-Table -AutoSize`

### running scheduled tasks

Lists the scheduled tasks that are running at this moment.

- How to type it: `running scheduled tasks`
- Examples: `running scheduled tasks`
- Also understood: `scheduled tasks running now`, `active scheduled tasks`, `which scheduled tasks are running`
- Safety: Safe. Runs straight away.
- In Windows: Reads the task list with `Get-ScheduledTask` and keeps the tasks whose state is Running, the same list Task Scheduler shows under Display All Running Tasks.
- The line it runs (PowerShell): `$t = @(Get-ScheduledTask | Where-Object { $_.State -eq 'Running' }); if ($t.Count -eq 0) { 'No scheduled task is running at the moment.' } else { $t | Sort-Object TaskPath, TaskName | Format-Table TaskName, TaskPath -AutoSize }`

### failed tasks

Lists the scheduled tasks whose last run ended with an error code, newest first. Built-in Windows tasks are left out.

- How to type it: `failed tasks`
- Examples: `failed tasks`
- Also understood: `failed scheduled tasks`, `tasks that failed`, `scheduled tasks that failed`, `task failures`, `which tasks failed`
- Safety: Safe. Runs straight away.
- In Windows: Reads the last result of every task outside \Microsoft\ with `Get-ScheduledTaskInfo` and keeps those that ran and did not return 0. Tasks that are running or have never run are not counted.
- The line it runs (PowerShell): `$r = @(Get-ScheduledTask | Where-Object { $_.TaskPath -notlike '\Microsoft\*' } | Get-ScheduledTaskInfo -ErrorAction SilentlyContinue | Where-Object { $_.LastRunTime -gt (Get-Date).AddYears(-20) -and @(0, 267009, 267011) -notcontains $_.LastTaskResult }); if ($r.Count -eq 0) { 'No scheduled task reported an error on its last run.' } else { $r | Sort-Object LastRunTime -Descending | Select-Object TaskName, TaskPath, LastRunTime, @{ Name = 'Result'; Expression = { '0x' + $_.LastTaskResult.ToString('X') } } | Format-Table -AutoSize }`

### task details

Shows one scheduled task in detail: state, author, account, the program it runs, its triggers, last run, last result and next run.

- How to type it: `task details <name>`
- Examples: `task details GoogleUpdateTaskMachineCore`
- Also understood: `task info <name>`, `details of task <name>`, `info about task <name>`, `scheduled task <name>`, `about task <name>`
- Safety: Safe. Runs straight away.
- In Windows: Finds the task by its exact name (or its full path such as \Folder\Name) with `Get-ScheduledTask` and reads its run times with `Get-ScheduledTaskInfo`. A last result of 0 means success.
- The line it runs (PowerShell): `$n = <name>; $t = @(Get-ScheduledTask | Where-Object { $_.TaskName -eq $n -or ($_.TaskPath + $_.TaskName) -eq $n }); if ($t.Count -eq 0) { 'No scheduled task has the name ' + $n } else { $t | ForEach-Object { $i = $_ | Get-ScheduledTaskInfo -ErrorAction SilentlyContinue; [pscustomobject]@{ Name = $_.TaskName; Folder = $_.TaskPath; State = $_.State; Author = $_.Author; RunsAs = $_.Principal.UserId; Action = (($_.Actions | ForEach-Object { ([string]$_.Execute + ' ' + $_.Arguments).Trim() }) -join '; '); Triggers = (($_.Triggers | ForEach-Object { $_.CimClass.CimClassName -replace 'MSFT_Task|Trigger', '' }) -join ', '); LastRun = $i.LastRunTime; LastResult = $i.LastTaskResult; NextRun = $i.NextRunTime } } | Format-List }`

### task run

Starts a scheduled task immediately, without waiting for its schedule.

- How to type it: `task run <name>`
- Examples: `task run Nightly Backup`
- Also understood: `trigger task <name>`, `execute task <name>`, `launch task <name>`, `task start <name>`, `run task <name>`, `start task <name>`
- Safety: **Caution.** Asks yes or no first. This starts the scheduled task <name> immediately, outside its normal schedule. Whatever program the task launches will run now with the account and rights stored in the task.
- In Windows: Finds the task by its exact name or full path and starts it with `Start-ScheduledTask`, the same as Run in Task Scheduler. If two tasks share the name, nothing is started.
- The line it runs (PowerShell): `$n = <name>; $t = @(Get-ScheduledTask | Where-Object { $_.TaskName -eq $n -or ($_.TaskPath + $_.TaskName) -eq $n }); if ($t.Count -eq 1) { $t | Start-ScheduledTask; if ($?) { 'Started: ' + $t[0].TaskPath + $t[0].TaskName } } elseif ($t.Count -eq 0) { 'No scheduled task has the name ' + $n } else { 'More than one task has this name, so nothing was started. Type the folder and the name together, as listed here:'; $t | ForEach-Object { $_.TaskPath + $_.TaskName } }`

### task stop

Stops a scheduled task that is running now.

- How to type it: `task stop <name>`
- Examples: `task stop Nightly Backup`
- Also understood: `end scheduled task <name>`, `halt task <name>`, `cancel running task <name>`, `task end <name>`, `stop task <name>`
- Safety: **Caution.** Asks yes or no first. This ends the running instance of the scheduled task <name>. The program it started is closed at once, so work it had not finished, such as a backup or update, is left incomplete.
- In Windows: Finds the task by its exact name or full path and ends its running instances with `Stop-ScheduledTask`, the same as End in Task Scheduler. The task stays enabled and runs again at its next scheduled time.
- The line it runs (PowerShell): `$n = <name>; $t = @(Get-ScheduledTask | Where-Object { $_.TaskName -eq $n -or ($_.TaskPath + $_.TaskName) -eq $n }); if ($t.Count -eq 1) { $t | Stop-ScheduledTask; if ($?) { 'Stopped: ' + $t[0].TaskPath + $t[0].TaskName } } elseif ($t.Count -eq 0) { 'No scheduled task has the name ' + $n } else { 'More than one task has this name, so nothing was stopped. Type the folder and the name together, as listed here:'; $t | ForEach-Object { $_.TaskPath + $_.TaskName } }`

### enable task

Switches a disabled scheduled task back on.

- How to type it: `enable task <name>`
- Examples: `enable task Nightly Backup`
- Also understood: `enable scheduled task <name>`, `turn on task <name>`, `turn on scheduled task <name>`, `task enable <name>`
- Safety: **Caution.** Asks yes or no first. This switches the scheduled task <name> back on. From now on Windows starts its program automatically whenever the triggers of the task fire, without asking you again.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Finds the task by its exact name or full path and enables it with `Enable-ScheduledTask` in an administrator window, the same as Enable in Task Scheduler.
- The line it runs (PowerShell): `$n = <name>; $t = @(Get-ScheduledTask | Where-Object { $_.TaskName -eq $n -or ($_.TaskPath + $_.TaskName) -eq $n }); if ($t.Count -eq 1) { $t | Enable-ScheduledTask | Format-Table TaskPath, TaskName, State -AutoSize } elseif ($t.Count -eq 0) { 'No scheduled task has the name ' + $n } else { 'More than one task has this name, so nothing was changed. Type the folder and the name together, as listed here:'; $t | ForEach-Object { $_.TaskPath + $_.TaskName } }`

### disable task

Switches a scheduled task off without deleting it.

- How to type it: `disable task <name>`
- Examples: `disable task Nightly Backup`
- Also understood: `disable scheduled task <name>`, `turn off task <name>`, `turn off scheduled task <name>`, `task disable <name>`
- Safety: **Caution.** Asks yes or no first. This switches off the scheduled task <name>, so its program no longer starts on schedule. Updates or maintenance it performs will stop until the task is enabled again.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Finds the task by its exact name or full path and disables it with `Disable-ScheduledTask` in an administrator window, the same as Disable in Task Scheduler. The task and its settings are kept.
- The line it runs (PowerShell): `$n = <name>; $t = @(Get-ScheduledTask | Where-Object { $_.TaskName -eq $n -or ($_.TaskPath + $_.TaskName) -eq $n }); if ($t.Count -eq 1) { $t | Disable-ScheduledTask | Format-Table TaskPath, TaskName, State -AutoSize } elseif ($t.Count -eq 0) { 'No scheduled task has the name ' + $n } else { 'More than one task has this name, so nothing was changed. Type the folder and the name together, as listed here:'; $t | ForEach-Object { $_.TaskPath + $_.TaskName } }`

### task delete

Deletes a scheduled task permanently.

- How to type it: `task delete <name>`
- Examples: `task delete Nightly Backup`
- Also understood: `task remove <name>`, `unregister task <name>`, `unschedule task <name>`, `task unregister <name>`, `delete task <name>`, `remove task <name>`
- Safety: **Critical.** You must type `DELETE` to continue. This removes the scheduled task <name> from Task Scheduler for good, with its triggers and settings. It cannot be restored; the task would have to be created again by hand.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Finds the task by its exact name or full path and removes it with `Unregister-ScheduledTask` in an administrator window. Wildcards are not accepted, and if two tasks share the name nothing is deleted. The program the task ran is not removed.
- The line it runs (PowerShell): `$n = <name>; $t = @(Get-ScheduledTask | Where-Object { $_.TaskName -eq $n -or ($_.TaskPath + $_.TaskName) -eq $n }); if ($t.Count -eq 1) { $t | Unregister-ScheduledTask -Confirm:$false; if ($?) { 'Deleted: ' + $t[0].TaskPath + $t[0].TaskName } } elseif ($t.Count -eq 0) { 'No scheduled task has the name ' + $n } else { 'More than one task has this name, so nothing was deleted. Type the folder and the name together, as listed here:'; $t | ForEach-Object { $_.TaskPath + $_.TaskName } }`

### create daily task

Creates a scheduled task that starts one program every day at the time you give (24-hour HH:MM).

- How to type it: `create daily task <name> to run <program> at <HH:MM>`
- Examples: `create daily task Morning Notes to run notes.exe at 08:30`
- Also understood: `new daily task <name> to run <program> at <time>`, `create scheduled task <name> to run <program> daily at <time>`, `schedule daily task <name> to run <program> at <time>`, `daily task <name> to run <program> at <time>`
- Safety: **Caution.** Asks yes or no first. This creates the scheduled task <name>, which starts the program every day at <time> under your account while you are signed in. It keeps running daily until the task is disabled or deleted.
- In Windows: Checks that the time is a valid 24-hour HH:MM value, then registers the task with `New-ScheduledTaskAction`, `New-ScheduledTaskTrigger -Daily` and `Register-ScheduledTask`. An existing task with the same name is never replaced.
- The line it runs (PowerShell): `$h = <time>; if ($h -notmatch '\A([01]?[0-9]|2[0-3]):[0-5][0-9]\z') { 'The time must be written as HH:MM in 24-hour form, for example 18:30. Nothing was created.' } else { $a = New-ScheduledTaskAction -Execute <program>; $g = New-ScheduledTaskTrigger -Daily -At $h; Register-ScheduledTask -TaskName <name> -Action $a -Trigger $g | Format-Table TaskName, State -AutoSize }`

### task scheduler

Opens the Task Scheduler window of Windows.

- How to type it: `task scheduler`
- Examples: `task scheduler`
- Also understood: `launch task scheduler`, `windows task scheduler`, `scheduled tasks window`, `open task scheduler`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Task Scheduler console with `start taskschd.msc`.
- The line it runs (cmd): `start taskschd.msc`

## Event logs

Read recent errors, warnings, crashes and the start and shutdown history.

### recent errors

Shows the last 20 errors and critical events of the System log with time, source, event id and the start of the message.

- How to type it: `recent errors`
- Examples: `recent errors`
- Also understood: `system errors`, `latest errors`, `windows errors`, `error log`, `errors in system log`
- Safety: Safe. Runs straight away.
- In Windows: Reads the System log with `Get-WinEvent`, filtered to level 1 (critical) and level 2 (error), the entries Event Viewer marks in red. Only the first line of each message is shown.
- The line it runs (PowerShell): `$e = @(Get-WinEvent -FilterHashtable @{ LogName = 'System'; Level = 1, 2 } -MaxEvents 20 -ErrorAction SilentlyContinue); if ($e.Count -eq 0) { 'The System log holds no errors.' } else { $e | Select-Object TimeCreated, ProviderName, Id, @{ Name = 'Message'; Expression = { ([string]$_.Message -split '\r?\n')[0] } } | Format-Table -AutoSize }`

### recent warnings

Shows the last 20 warnings of the System log with time, source, event id and the start of the message.

- How to type it: `recent warnings`
- Examples: `recent warnings`
- Also understood: `system warnings`, `latest warnings`, `windows warnings`, `warning log`, `warnings in system log`
- Safety: Safe. Runs straight away.
- In Windows: Reads the System log with `Get-WinEvent`, filtered to level 3 (warning). Only the first line of each message is shown.
- The line it runs (PowerShell): `$e = @(Get-WinEvent -FilterHashtable @{ LogName = 'System'; Level = 3 } -MaxEvents 20 -ErrorAction SilentlyContinue); if ($e.Count -eq 0) { 'The System log holds no warnings.' } else { $e | Select-Object TimeCreated, ProviderName, Id, @{ Name = 'Message'; Expression = { ([string]$_.Message -split '\r?\n')[0] } } | Format-Table -AutoSize }`

### app crashes

Shows the last 15 application crashes and hangs recorded by Windows, with the time and the program concerned.

- How to type it: `app crashes`
- Examples: `app crashes`
- Also understood: `application crashes`, `recent crashes`, `program crashes`, `crash log`, `crash history`, `which apps crashed`
- Safety: Safe. Runs straight away.
- In Windows: Reads the Application log with `Get-WinEvent` for event 1000 (Application Error), 1002 (Application Hang) and 1026 (.NET Runtime), the records Reliability Monitor is built on.
- The line it runs (PowerShell): `$e = @(Get-WinEvent -FilterHashtable @{ LogName = 'Application'; Id = 1000, 1002, 1026 } -MaxEvents 100 -ErrorAction SilentlyContinue | Where-Object { @('Application Error', 'Application Hang', '.NET Runtime') -contains $_.ProviderName } | Select-Object -First 15); if ($e.Count -eq 0) { 'No application crash is recorded in the Application log.' } else { $e | Select-Object TimeCreated, ProviderName, @{ Name = 'Message'; Expression = { ([string]$_.Message -split '\r?\n')[0] } } | Format-Table -AutoSize }`

### startup history

Shows when Windows was last started and shut down, and which program or user asked for each shutdown or restart.

- How to type it: `startup history`
- Examples: `startup history`
- Also understood: `power history`, `boot history`, `restart history`, `startups and shutdowns`, `when was pc turned on`, `when was pc turned off`
- Safety: Safe. Runs straight away.
- In Windows: Reads events 6005 (event log service started), 6006 (stopped) and 1074 (shutdown or restart requested) from the System log with `Get-WinEvent`. With Fast Startup on, an ordinary shut down may not record 6005 and 6006.
- The line it runs (PowerShell): `$e = @(Get-WinEvent -FilterHashtable @{ LogName = 'System'; ProviderName = 'EventLog', 'User32'; Id = 6005, 6006, 1074 } -MaxEvents 20 -ErrorAction SilentlyContinue); if ($e.Count -eq 0) { 'No start or shutdown records were found in the System log.' } else { $e | Select-Object TimeCreated, Id, @{ Name = 'Event'; Expression = { switch ($_.Id) { 6005 { 'Windows started' } 6006 { 'Windows shut down' } 1074 { 'Shutdown or restart requested' } } } }, @{ Name = 'Message'; Expression = { ([string]$_.Message -split '\r?\n')[0] } } | Format-Table -AutoSize }`

### unexpected shutdowns

Shows the times the PC lost power, froze or was switched off without a proper shutdown.

- How to type it: `unexpected shutdowns`
- Examples: `unexpected shutdowns`
- Also understood: `improper shutdowns`, `sudden shutdowns`, `unclean shutdowns`, `power loss history`, `did pc shut down unexpectedly`
- Safety: Safe. Runs straight away.
- In Windows: Reads event 41 (Kernel-Power: restarted without a clean shutdown) and event 6008 (previous shutdown was unexpected) from the System log with `Get-WinEvent`.
- The line it runs (PowerShell): `$e = @(Get-WinEvent -FilterHashtable @{ LogName = 'System'; ProviderName = 'Microsoft-Windows-Kernel-Power', 'EventLog'; Id = 41, 6008 } -MaxEvents 15 -ErrorAction SilentlyContinue); if ($e.Count -eq 0) { 'No unexpected shutdown is recorded in the System log.' } else { $e | Select-Object TimeCreated, ProviderName, Id, @{ Name = 'Message'; Expression = { ([string]$_.Message -split '\r?\n')[0] } } | Format-Table -AutoSize }`

### event logs

Lists the 25 largest Windows event logs with their number of records, current size and size limit.

- How to type it: `event logs`
- Examples: `event logs`
- Also understood: `event log sizes`, `log sizes`, `windows logs`, `largest event logs`, `size of event logs`
- Safety: Safe. Runs straight away.
- In Windows: Reads the log list with `Get-WinEvent -ListLog *` and keeps the logs that hold records. Logs that your account may not read are skipped.
- The line it runs (PowerShell): `Get-WinEvent -ListLog * -ErrorAction SilentlyContinue | Where-Object { $_.RecordCount -gt 0 } | Sort-Object FileSize -Descending | Select-Object -First 25 LogName, RecordCount, @{ Name = 'SizeMB'; Expression = { [math]::Round($_.FileSize / 1MB, 1) } }, @{ Name = 'LimitMB'; Expression = { [math]::Round($_.MaximumSizeInBytes / 1MB, 1) } }, LogMode | Format-Table -AutoSize`

### events from

Shows the last 20 events written by one source, for example Disk, Service Control Manager or Microsoft-Windows-Kernel-Power.

- How to type it: `events from <source>`
- Examples: `events from Service Control Manager`
- Also understood: `events by <source>`, `recent events from <source>`, `event log for <source>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the newest events of that provider with `Get-WinEvent -ProviderName`. The name must be the source name Event Viewer shows; logs that your account may not read are skipped.
- The line it runs (PowerShell): `$e = @(Get-WinEvent -ProviderName <source> -MaxEvents 20 -ErrorAction SilentlyContinue); if ($e.Count -eq 0) { 'No events were found for that source. Use the source name exactly as Event Viewer shows it, for example Disk or Service Control Manager.' } else { $e | Select-Object TimeCreated, LevelDisplayName, Id, @{ Name = 'Message'; Expression = { ([string]$_.Message -split '\r?\n')[0] } } | Format-Table -AutoSize }`

### event id

Shows the last 20 events with one event id in the System and Application logs.

- How to type it: `event id <number>`
- Examples: `event id 7036`
- Also understood: `events with id <id>`, `event number <id>`, `search events for id <id>`, `look up event id <id>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the System and Application logs with `Get-WinEvent`, filtered to that event id. Only the first line of each message is shown.
- The line it runs (PowerShell): `$e = @(Get-WinEvent -FilterHashtable @{ LogName = 'System', 'Application'; Id = <id> } -MaxEvents 20 -ErrorAction SilentlyContinue); if ($e.Count -eq 0) { 'No event with that id was found in the System and Application logs.' } else { $e | Select-Object TimeCreated, LogName, ProviderName, @{ Name = 'Message'; Expression = { ([string]$_.Message -split '\r?\n')[0] } } | Format-Table -AutoSize }`

### clear event log

Erases all records of one Windows event log, for example Application or System.

- How to type it: `clear event log <log>`
- Examples: `clear event log Application`
- Also understood: `clear log <log>`, `empty event log <log>`, `purge event log <log>`, `wipe event log <log>`
- Safety: **Critical.** You must type `CLEAR` to continue. This erases every record in the <log> event log. The history needed to investigate past errors, crashes or sign-ins is gone permanently and Windows keeps no copy.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Clears the log with `wevtutil cl` in an administrator window, the same as Clear Log in Event Viewer but without saving a copy first.
- The line it runs (cmd): `wevtutil cl <log>`

### event viewer

Opens the Event Viewer window of Windows.

- How to type it: `event viewer`
- Examples: `event viewer`
- Also understood: `launch event viewer`, `event log viewer`, `windows event viewer`, `open event viewer`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Event Viewer console with `start eventvwr.msc`.
- The line it runs (cmd): `start eventvwr.msc`

## Devices and drivers

See devices and drivers, find devices with problems, switch a device on or off.

### device problems

Lists the connected devices that Windows reports as not working properly, with the problem code.

- How to type it: `device problems`
- Examples: `device problems`
- Also understood: `devices with problems`, `problem devices`, `faulty devices`, `hardware problems`, `device errors`, `devices not working`
- Safety: Safe. Runs straight away.
- In Windows: Reads the present devices with `Get-PnpDevice -PresentOnly` and keeps those whose status is not OK, the devices Device Manager marks with a yellow sign or a down arrow.
- The line it runs (PowerShell): `$d = @(Get-PnpDevice -PresentOnly | Where-Object { $_.Status -ne 'OK' }); if ($d.Count -eq 0) { 'All connected devices report that they are working.' } else { $d | Sort-Object Class, FriendlyName | Format-Table Status, Class, FriendlyName, Problem -AutoSize }`

### devices

Lists all devices that are connected to this PC now, sorted by device class.

- How to type it: `devices`
- Examples: `devices`
- Also understood: `all devices`, `connected devices`, `hardware devices`, `hardware list`, `device list`, `list devices`
- Safety: Safe. Runs straight away.
- In Windows: Reads the present devices with `Get-PnpDevice -PresentOnly`, the same devices Device Manager shows. Nothing is changed.
- The line it runs (PowerShell): `Get-PnpDevice -PresentOnly | Sort-Object Class, FriendlyName | Format-Table Status, Class, FriendlyName -AutoSize`

### device classes

Lists the device classes in use on this PC, such as Net, Display, USB or Bluetooth, with the number of devices in each.

- How to type it: `device classes`
- Examples: `device classes`
- Also understood: `device types`, `classes of devices`, `device class names`, `hardware classes`
- Safety: Safe. Runs straight away.
- In Windows: Groups the present devices from `Get-PnpDevice -PresentOnly` by their class name. These are the names the command `devices of class` accepts.
- The line it runs (PowerShell): `Get-PnpDevice -PresentOnly | Group-Object Class | Sort-Object Name | Format-Table Name, Count -AutoSize`

### devices of class

Lists the connected devices of one device class, for example Net, Display, USB, Bluetooth, Keyboard or Camera.

- How to type it: `devices of class <class>`
- Examples: `devices of class Net`
- Also understood: `devices in class <class>`, `devices of type <class>`, `device class <class>`, `connected devices of class <class>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the present devices of that class with `Get-PnpDevice -PresentOnly -Class`. The class names are listed by the command `device classes`.
- The line it runs (PowerShell): `$d = @(Get-PnpDevice -PresentOnly -Class <class> -ErrorAction SilentlyContinue); if ($d.Count -eq 0) { 'No connected device belongs to that class. The command device classes lists the class names.' } else { $d | Sort-Object FriendlyName | Format-Table Status, FriendlyName, InstanceId -AutoSize }`

### usb devices

Lists the devices that are connected through USB now, including hubs and built-in USB devices.

- How to type it: `usb devices`
- Examples: `usb devices`
- Also understood: `connected usb devices`, `usb list`, `what is connected to usb`, `usb hardware`
- Safety: Safe. Runs straight away.
- In Windows: Reads the present devices with `Get-PnpDevice -PresentOnly` and keeps those whose instance id begins with USB.
- The line it runs (PowerShell): `Get-PnpDevice -PresentOnly | Where-Object { $_.InstanceId -like 'USB\*' } | Sort-Object Class, FriendlyName | Format-Table Status, Class, FriendlyName -AutoSize`

### drivers

Lists the driver of every device with its version, date and provider.

- How to type it: `drivers`
- Examples: `drivers`
- Also understood: `installed drivers`, `device drivers`, `driver list`, `driver versions`, `all drivers`, `list drivers`
- Safety: Safe. Runs straight away.
- In Windows: Reads the device drivers with `Get-CimInstance Win32_PnPSignedDriver`, the facts the Driver tab of a device in Device Manager shows. The query can take several seconds.
- The line it runs (PowerShell): `Get-CimInstance Win32_PnPSignedDriver | Where-Object { $_.DeviceName } | Sort-Object DeviceClass, DeviceName | Format-Table DeviceName, DeviceClass, DriverVersion, @{ Name = 'Date'; Expression = { if ($_.DriverDate) { $_.DriverDate.ToString('yyyy-MM-dd') } } }, DriverProviderName -AutoSize`

### third party drivers

Lists the drivers in use that did not come with Windows, with their provider, version and package file.

- How to type it: `third party drivers`
- Examples: `third party drivers`
- Also understood: `third-party drivers`, `non microsoft drivers`, `oem drivers`, `added drivers`, `manufacturer drivers`
- Safety: Safe. Runs straight away.
- In Windows: Reads the device drivers with `Get-CimInstance Win32_PnPSignedDriver` and keeps those installed from an added driver package (oem*.inf), the packages `pnputil /enum-drivers` lists.
- The line it runs (PowerShell): `Get-CimInstance Win32_PnPSignedDriver | Where-Object { $_.InfName -like 'oem*.inf' } | Sort-Object DriverProviderName, DeviceName | Format-Table DeviceName, DriverProviderName, DriverVersion, InfName -AutoSize`

### graphics card

Shows the graphics adapters of this PC with their driver version, driver date and current resolution.

- How to type it: `graphics card`
- Examples: `graphics card`
- Also understood: `graphics driver`, `gpu`, `gpu info`, `video card`, `video adapter`
- Safety: Safe. Runs straight away.
- In Windows: Reads the display adapters with `Get-CimInstance Win32_VideoController`, the facts Device Manager shows under Display adapters.
- The line it runs (PowerShell): `Get-CimInstance Win32_VideoController | Select-Object Name, DriverVersion, @{ Name = 'DriverDate'; Expression = { if ($_.DriverDate) { $_.DriverDate.ToString('yyyy-MM-dd') } } }, @{ Name = 'Resolution'; Expression = { if ($_.CurrentHorizontalResolution) { [string]$_.CurrentHorizontalResolution + ' x ' + $_.CurrentVerticalResolution } } }, VideoProcessor | Format-List`

### disk health

Shows each physical disk or SSD with its type, size and the health status Windows reports.

- How to type it: `disk health`
- Examples: `disk health`
- Also understood: `drive health`, `ssd health`, `hard disk health`, `physical disks`, `health of disks`, `are disks healthy`
- Safety: Safe. Runs straight away.
- In Windows: Reads the physical disks with `Get-PhysicalDisk`. Healthy means the disk reports no failure; it is not a full surface test.
- The line it runs (PowerShell): `Get-PhysicalDisk | Sort-Object DeviceId | Format-Table DeviceId, FriendlyName, MediaType, BusType, @{ Name = 'SizeGB'; Expression = { [math]::Round($_.Size / 1GB) } }, HealthStatus, OperationalStatus -AutoSize`

### disable device

Switches one device off until it is enabled again. The device and its driver stay installed.

- How to type it: `disable device <name>`
- Examples: `disable device Integrated Webcam`
- Also understood: `turn off device <name>`, `switch off device <name>`, `deactivate device <name>`, `device disable <name>`
- Safety: **Caution.** Asks yes or no first. This turns off the device <name> until it is enabled again. If it is the keyboard, mouse, display, disk or network adapter in use, you can lose control of the PC or the connection.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Finds the connected device by its exact name (or its instance id) and disables it with `Disable-PnpDevice` in an administrator window, the same as Disable device in Device Manager. If several devices share the name, nothing is changed.
- The line it runs (PowerShell): `$n = <name>; $d = @(Get-PnpDevice -PresentOnly | Where-Object { $_.FriendlyName -eq $n -or $_.InstanceId -eq $n }); if ($d.Count -eq 1) { $d | Disable-PnpDevice -Confirm:$false; Get-PnpDevice -InstanceId $d[0].InstanceId | Format-Table Status, Class, FriendlyName -AutoSize } elseif ($d.Count -eq 0) { 'No connected device has the name ' + $n } else { 'More than one device has this name, so nothing was changed. Use the instance id of the right one instead of the name:'; $d | Format-Table Status, FriendlyName, InstanceId -AutoSize }`

### enable device

Switches a disabled device back on.

- How to type it: `enable device <name>`
- Examples: `enable device Integrated Webcam`
- Also understood: `turn on device <name>`, `switch on device <name>`, `activate device <name>`, `device enable <name>`
- Safety: **Caution.** Asks yes or no first. This turns the device <name> back on with administrator rights. Windows loads its driver again, and a device that was disabled because it was faulty may cause the same trouble again.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Finds the connected device by its exact name (or its instance id) and enables it with `Enable-PnpDevice` in an administrator window, the same as Enable device in Device Manager.
- The line it runs (PowerShell): `$n = <name>; $d = @(Get-PnpDevice -PresentOnly | Where-Object { $_.FriendlyName -eq $n -or $_.InstanceId -eq $n }); if ($d.Count -eq 1) { $d | Enable-PnpDevice -Confirm:$false; Get-PnpDevice -InstanceId $d[0].InstanceId | Format-Table Status, Class, FriendlyName -AutoSize } elseif ($d.Count -eq 0) { 'No connected device has the name ' + $n } else { 'More than one device has this name, so nothing was changed. Use the instance id of the right one instead of the name:'; $d | Format-Table Status, FriendlyName, InstanceId -AutoSize }`

### scan for hardware changes

Asks Windows to look for hardware that was added or removed, like Scan for hardware changes in Device Manager.

- How to type it: `scan for hardware changes`
- Examples: `scan for hardware changes`
- Also understood: `scan hardware`, `scan for new devices`, `detect new hardware`, `rescan devices`, `refresh devices`
- Safety: **Caution.** Asks yes or no first. This makes Windows look for newly attached or removed hardware and install drivers for anything new it finds. Devices may reconnect briefly while the scan runs.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `pnputil /scan-devices` in an administrator window. This switch exists in Windows 10 version 2004 and later and in Windows 11.
- The line it runs (cmd): `pnputil /scan-devices`

### device manager

Opens the Device Manager window of Windows.

- How to type it: `device manager`
- Examples: `device manager`
- Also understood: `launch device manager`, `windows device manager`, `open device manager`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Device Manager console with `start devmgmt.msc`.
- The line it runs (cmd): `start devmgmt.msc`

## Printers

See printers and waiting documents, choose the default printer, print a test page.

### printers

Lists the printers installed on this PC with their driver, port and status.

- How to type it: `printers`
- Examples: `printers`
- Also understood: `my printers`, `installed printers`, `printer list`, `all printers`, `which printers are installed`, `list printers`
- Safety: Safe. Runs straight away.
- In Windows: Reads the printer list with `Get-Printer`, the printers shown in Settings > Bluetooth & devices > Printers & scanners.
- The line it runs (PowerShell): `Get-Printer | Sort-Object Name | Format-Table Name, DriverName, PortName, PrinterStatus, Shared -AutoSize`

### default printer

Shows which printer is the default printer of your account.

- How to type it: `default printer`
- Examples: `default printer`
- Also understood: `current default printer`, `which printer is default`, `which is default printer`, `main printer`
- Safety: Safe. Runs straight away.
- In Windows: Reads the printers with `Get-CimInstance Win32_Printer` and shows the one marked as default.
- The line it runs (PowerShell): `$p = @(Get-CimInstance Win32_Printer | Where-Object { $_.Default }); if ($p.Count -eq 0) { 'No default printer is set for your account.' } else { $p | Format-List Name, DriverName, PortName, WorkOffline }`

### change default printer

Makes one installed printer the default printer of your account.

- How to type it: `change default printer to <name>`
- Examples: `change default printer to Microsoft Print to PDF`
- Also understood: `switch default printer to <name>`, `use <name> as default printer`, `choose <name> as default printer`, `default printer is <name>`, `set default printer to <name>`
- Safety: **Caution.** Asks yes or no first. This makes <name> the default printer for your account. Every app that prints without asking will send its pages there instead of the printer used until now.
- In Windows: Finds the printer by its exact name and calls the `SetDefaultPrinter` method of `Win32_Printer`, the same as Set as default in Settings. If Windows is set to manage the default printer, it may change it again later.
- The line it runs (PowerShell): `$n = <name>; $p = @(Get-CimInstance Win32_Printer | Where-Object { $_.Name -eq $n }); if ($p.Count -eq 1) { $r = $p | Invoke-CimMethod -MethodName SetDefaultPrinter; if ($r.ReturnValue -eq 0) { 'The default printer is now ' + $p[0].Name } else { 'Windows could not change the default printer. Error code: ' + $r.ReturnValue } } else { 'No printer has the name ' + $n + '. Installed printers:'; Get-Printer | Sort-Object Name | Format-Table Name -AutoSize }`

### printer queue

Lists the documents that are waiting to be printed on all printers.

- How to type it: `printer queue`
- Examples: `printer queue`
- Also understood: `printing queue`, `printer jobs`, `waiting print jobs`, `pending print jobs`, `documents waiting to print`, `print queue`
- Safety: Safe. Runs straight away.
- In Windows: Reads the waiting documents of every printer with `Get-PrintJob`, the list the print queue window of each printer shows.
- The line it runs (PowerShell): `$j = @(Get-Printer | ForEach-Object { Get-PrintJob -PrinterName $_.Name -ErrorAction SilentlyContinue }); if ($j.Count -eq 0) { 'No documents are waiting to be printed.' } else { $j | Format-Table PrinterName, Id, DocumentName, UserName, JobStatus, SubmittedTime -AutoSize }`

### clear printer queue

Cancels every waiting document on all printers, including documents that are stuck.

- How to type it: `clear printer queue`
- Examples: `clear printer queue`
- Also understood: `clear print queue`, `clear printing queue`, `cancel all print jobs`, `empty printer queue`, `fix stuck print jobs`
- Safety: **Caution.** Asks yes or no first. This stops the print service, deletes every waiting document for all printers and all users, then starts the service again. The cancelled documents must be printed again.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: In an administrator window: stops the Print Spooler service, deletes the files in the spool folder (System32\spool\PRINTERS), then starts the service and the services that depend on it again. The service is started again even if a step fails.
- The line it runs (PowerShell): `$s = @(Get-Service -Name Spooler -DependentServices | Where-Object { $_.Status -eq 'Running' }); Stop-Service -Name Spooler -Force; Remove-Item -Path (Join-Path $env:SystemRoot 'System32\spool\PRINTERS\*') -Force -ErrorAction SilentlyContinue; Start-Service -Name Spooler; $s | Start-Service; Get-Service -Name Spooler | Format-Table Name, Status -AutoSize`

### test page

Prints the Windows test page on one printer.

- How to type it: `test page on <name>`
- Examples: `test page on HP LaserJet Pro M404`
- Also understood: `test printer <name>`, `send test page to <name>`, `printer test page <name>`
- Safety: Safe. Runs straight away.
- In Windows: Finds the printer by its exact name and calls the `PrintTestPage` method of `Win32_Printer`, the same as Print a test page in the printer properties. One sheet of paper is used.
- The line it runs (PowerShell): `$n = <name>; $p = @(Get-CimInstance Win32_Printer | Where-Object { $_.Name -eq $n }); if ($p.Count -eq 1) { $r = $p | Invoke-CimMethod -MethodName PrintTestPage; if ($r.ReturnValue -eq 0) { 'A test page was sent to ' + $p[0].Name } else { 'Windows could not print the test page. Error code: ' + $r.ReturnValue } } else { 'No printer has the name ' + $n + '. Installed printers:'; Get-Printer | Sort-Object Name | Format-Table Name -AutoSize }`

### printer remove

Removes one printer from this PC.

- How to type it: `printer remove <name>`
- Examples: `printer remove HP LaserJet Pro M404`
- Also understood: `printer delete <name>`, `uninstall printer <name>`, `forget printer <name>`, `printer uninstall <name>`, `remove printer <name>`, `delete printer <name>`
- Safety: **Critical.** You must type `REMOVE` to continue. This removes the printer <name> from this PC, with its queue and its settings. To print to it again, the printer has to be added and set up from the beginning.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Finds the printer by its exact name and removes it with `Remove-Printer` in an administrator window, the same as Remove in Printers & scanners. Wildcards are not accepted. The printer driver stays installed.
- The line it runs (PowerShell): `$n = <name>; $p = @(Get-Printer | Where-Object { $_.Name -eq $n }); if ($p.Count -eq 1) { $p | Remove-Printer; if ($?) { 'Removed printer: ' + $p[0].Name } } else { 'No printer has the name ' + $n + ', so nothing was removed. Installed printers:'; Get-Printer | Sort-Object Name | Format-Table Name -AutoSize }`

### printer settings

Opens the Printers & scanners page of Windows Settings.

- How to type it: `printer settings`
- Examples: `printer settings`
- Also understood: `printers settings`, `printers and scanners`, `launch printer settings`, `add printer`, `open printer settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens the Settings page with `start ms-settings:printers`.
- The line it runs (cmd): `start ms-settings:printers`

## Backup and restore

Work with restore points, open File History and copy a folder into a dated backup.

### restore points

Lists the System Restore points saved on this PC with their date and description.

- How to type it: `restore points`
- Examples: `restore points`
- Also understood: `system restore points`, `saved restore points`, `restore point list`, `which restore points exist`
- Safety: **Caution.** Asks yes or no first. This only reads the list of restore points, but Windows allows that for administrators alone, so an administrator window opens. Nothing on the PC is changed.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Reads the restore points with `Get-ComputerRestorePoint` in an administrator window, the list the System Restore wizard shows.
- The line it runs (PowerShell): `$r = @(Get-ComputerRestorePoint); if ($r.Count -eq 0) { 'No restore point exists. System Protection may be switched off for the Windows drive.' } else { $r | Format-Table SequenceNumber, @{ Name = 'Created'; Expression = { $_.ConvertToDateTime($_.CreationTime) } }, Description -AutoSize }`

### create restore point

Saves a System Restore point of the Windows system files and settings as they are now.

- How to type it: `create restore point`
- Examples: `create restore point`
- Also understood: `new restore point`, `save restore point`, `add restore point`, `create system restore point`, `take restore point`
- Safety: **Caution.** Asks yes or no first. This saves a restore point of Windows system files and settings, which uses disk space on the system drive. It can replace the oldest restore point when the reserved space is full.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Checkpoint-Computer` in an administrator window and then lists the newest restore points. System Protection must be on for the Windows drive, and Windows creates at most one restore point this way in 24 hours; inside that time it only prints a notice.
- The line it runs (PowerShell): `Checkpoint-Computer -Description ('Manual restore point ' + (Get-Date -Format 'yyyy-MM-dd HH:mm')) -RestorePointType MODIFY_SETTINGS; Get-ComputerRestorePoint | Select-Object -Last 3 | Format-Table SequenceNumber, @{ Name = 'Created'; Expression = { $_.ConvertToDateTime($_.CreationTime) } }, Description -AutoSize`

### system restore

Opens the System Restore wizard of Windows, where the PC can be taken back to an earlier restore point.

- How to type it: `system restore`
- Examples: `system restore`
- Also understood: `launch system restore`, `restore windows to earlier point`, `roll back windows`, `open system restore`
- Safety: Safe. Runs straight away.
- In Windows: Opens the wizard with `start rstrui.exe`. Nothing is restored until you choose a restore point and confirm it in the wizard.
- The line it runs (cmd): `start rstrui.exe`

### system protection

Opens the System Protection settings, where System Restore is switched on or off for each drive.

- How to type it: `system protection`
- Examples: `system protection`
- Also understood: `restore point settings`, `system restore settings`, `turn on system protection`
- Safety: Safe. Runs straight away.
- In Windows: Opens the System Protection tab of System Properties with `start SystemPropertiesProtection.exe`.
- The line it runs (cmd): `start SystemPropertiesProtection.exe`

### file history

Opens File History, which shows whether the automatic backup of your personal files is on and which drive it uses.

- How to type it: `file history`
- Examples: `file history`
- Also understood: `launch file history`, `is file history on`, `open file history`
- Safety: Safe. Runs straight away.
- In Windows: Opens the File History page of Control Panel with `control /name Microsoft.FileHistory`.
- The line it runs (cmd): `control /name Microsoft.FileHistory`

### backup folder

Copies a folder with everything in it into a new folder named after it and today's date inside the destination.

- How to type it: `backup folder <source> to <destination>`
- Examples: `backup folder Photos to Backups`
- Also understood: `backup <source> to <destination>`, `back up folder <source> to <destination>`, `back up <source> to <destination>`, `dated backup of <source> to <destination>`
- Safety: **Caution.** Asks yes or no first. This copies <source> into a folder named with today's date inside <destination>. Files already in that dated folder are overwritten by the current versions; nothing is ever deleted.
- In Windows: Copies the folder with `robocopy /E` into <destination>\<folder name>-<yyyy-MM-dd>. The switches /MIR and /PURGE are never used, so no file is removed from the source or the destination. A destination inside the source is refused.
- The line it runs (PowerShell): `$s = (<source>).TrimEnd('\'); $d = Join-Path <destination> ((Split-Path $s -Leaf) + '-' + (Get-Date -Format 'yyyy-MM-dd')); if ($s -match ':$' -or -not (Test-Path -LiteralPath $s -PathType Container)) { 'The source must be a folder, not a single file or a whole drive. Nothing was copied.' } elseif (($d + '\').StartsWith($s + '\', [System.StringComparison]::OrdinalIgnoreCase)) { 'The destination is inside the source folder. Choose a destination outside it. Nothing was copied.' } else { robocopy $s $d /E /XJ /R:1 /W:1 /NP /NFL /NDL; if ($LASTEXITCODE -lt 8) { 'The backup is in ' + $d } else { 'Robocopy reported errors, code ' + $LASTEXITCODE + '. Some files may not have been copied.' } }`

## Remote access

Connect with SSH or Remote Desktop, look after SSH keys, control Remote Desktop.

### remote shell

Opens an SSH session on another computer, signing in with your Windows user name or the name set in your SSH configuration.

- How to type it: `remote shell to <host>`
- Examples: `remote shell to 192.168.1.20`, `connect to host build-server`
- Also understood: `secure shell to <host>`, `connect to host <host>`, `connect to server <host>`, `remote login to <host>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `ssh <host>`. On the first connection SSH shows the fingerprint of the other computer and asks whether to trust it. Type `exit` to end the session.
- The line it runs (cmd): `ssh <host>`
- Needs `ssh` to be installed.

### remote shell as user

Opens an SSH session on another computer and signs in with the user name you give.

- How to type it: `connect to <host> as <user>`
- Examples: `connect to 192.168.1.20 as admin`, `remote shell to build-server as deploy`
- Also understood: `connect to <host> as <user>`, `connect to host <host> as <user>`, `connect to server <host> as <user>`, `remote shell to <host> as <user>`, `secure shell to <host> as <user>`, `connect as <user> to <host>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `ssh <user>@<host>`. SSH asks for the password or uses your SSH key. Type `exit` to end the session.
- The line it runs (cmd): `ssh <user>@<host>`
- Needs `ssh` to be installed.

### remote desktop

Opens the Remote Desktop window and connects to another computer.

- How to type it: `remote desktop to <host>`
- Examples: `remote desktop to office-pc`, `rdp 10.0.0.15`
- Also understood: `rdp to <host>`, `rdp <host>`
- Safety: Safe. Runs straight away.
- In Windows: Starts Remote Desktop Connection with `mstsc /v:<host>`. The sign-in is typed in the Remote Desktop window, never in this shell.
- The line it runs (cmd): `start mstsc /v:<host>`

### my ssh keys

Lists the SSH keys kept in the .ssh folder of your user folder, by their public key files.

- How to type it: `my ssh keys`
- Examples: `my ssh keys`
- Also understood: `my keys for ssh`, `secure shell keys`, `which ssh keys do i have`, `keys in ssh folder`
- Safety: Safe. Runs straight away.
- In Windows: Looks for *.pub files in %USERPROFILE%\.ssh with `Get-ChildItem`. Each public key file belongs to one key pair.
- The line it runs (PowerShell): `$k = @(Get-ChildItem -LiteralPath (Join-Path $env:USERPROFILE '.ssh') -Filter '*.pub' -File -ErrorAction SilentlyContinue); if ($k.Count -gt 0) { $k | Select-Object Name, LastWriteTime | Format-Table -AutoSize } else { 'No SSH keys were found in the .ssh folder of your user folder.' }`

### my public key

Prints your public SSH key, the line you give to a server or a website such as GitHub. The private key is never shown.

- How to type it: `my public key`
- Examples: `my public key`
- Also understood: `my ssh public key`, `public key`, `public ssh key`, `my public ssh key`
- Safety: Safe. Runs straight away.
- In Windows: Prints %USERPROFILE%\.ssh\id_ed25519.pub with `Get-Content`, or id_rsa.pub when the first file does not exist.
- The line it runs (PowerShell): `$d = Join-Path $env:USERPROFILE '.ssh'; $f = @('id_ed25519.pub', 'id_rsa.pub') | ForEach-Object { Join-Path $d $_ } | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1; if ($f) { Get-Content -LiteralPath $f } else { 'No public key was found (id_ed25519.pub or id_rsa.pub in the .ssh folder of your user folder).' }`

### new ssh key

Creates a new SSH key pair of the Ed25519 type. The key program asks where to save it and for an optional passphrase.

- How to type it: `new ssh key`
- Examples: `new ssh key`
- Also understood: `create ssh key`, `create new ssh key`, `generate ssh key`
- Safety: **Caution.** Asks yes or no first. This starts the SSH key program, which asks where to save a new key. If it reports that the file already exists, answer n: replacing a key locks you out of every server that trusts the old one.
- In Windows: Runs `ssh-keygen -t ed25519`. The key program never replaces an existing key without asking first.
- The line it runs (cmd): `ssh-keygen -t ed25519`
- Needs `ssh-keygen` to be installed.

### known hosts

Lists the computers whose SSH identity this user account has saved, with the type of each saved key.

- How to type it: `known hosts`
- Examples: `known hosts`
- Also understood: `known ssh hosts`, `trusted ssh hosts`, `saved ssh hosts`, `hosts i have connected to`
- Safety: Safe. Runs straight away.
- In Windows: Reads %USERPROFILE%\.ssh\known_hosts and prints the host and key type of each line. Hosts stored in hashed form appear as a code that starts with |1|.
- The line it runs (PowerShell): `$f = Join-Path $env:USERPROFILE '.ssh\known_hosts'; if (Test-Path -LiteralPath $f) { Get-Content -LiteralPath $f | Where-Object { $_ -and -not $_.StartsWith('#') } | ForEach-Object { $p = $_ -split ' '; [pscustomobject]@{ Host = $p[0]; KeyType = $p[1] } } | Format-Table -AutoSize } else { 'No SSH hosts have been saved for this user account yet.' }`

### forget host

Removes the saved SSH identity of one computer, for example after that computer was reinstalled.

- How to type it: `forget host <host>`
- Examples: `forget host 192.168.1.20`
- Also understood: `forget ssh host <host>`, `forget known host <host>`, `clear host key of <host>`, `clear saved key of host <host>`
- Safety: **Caution.** Asks yes or no first. This removes the saved identity of <host> from your known hosts file. The next connection asks you to trust that computer again, so check its fingerprint; the old file is kept as known_hosts.old.
- In Windows: Runs `ssh-keygen -R <host>`, which rewrites the known_hosts file of your user account and keeps a copy of the previous one.
- The line it runs (cmd): `ssh-keygen -R <host>`
- Needs `ssh-keygen` to be installed.

### test port

Checks whether a TCP port on another computer accepts a connection. A port that does not answer can take about twenty seconds to report.

- How to type it: `test port <port> on <host>`
- Examples: `test port 22 on 192.168.1.20`, `is port 3389 open on office-pc`
- Also understood: `check port <port> on <host>`, `is port <port> open on <host>`, `port <port> on <host>`, `can i reach port <port> on <host>`, `does <host> answer on port <port>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Test-NetConnection -ComputerName <host> -Port <port>`. The line TcpTestSucceeded shows True when the port answered.
- The line it runs (PowerShell): `Test-NetConnection -ComputerName <host> -Port <port>`

### remote desktop status

Shows whether this PC is set to accept Remote Desktop connections.

- How to type it: `remote desktop status`
- Examples: `remote desktop status`
- Also understood: `remote desktop state`, `is remote desktop on`, `is remote desktop enabled`, `check remote desktop`, `does this pc accept remote desktop`
- Safety: Safe. Runs straight away.
- In Windows: Reads the value fDenyTSConnections under HKLM\SYSTEM\CurrentControlSet\Control\Terminal Server. Nothing is changed.
- The line it runs (PowerShell): `if ((Get-ItemProperty -LiteralPath 'HKLM:\SYSTEM\CurrentControlSet\Control\Terminal Server').fDenyTSConnections -eq 0) { 'Remote Desktop is ON: this PC accepts Remote Desktop connections.' } else { 'Remote Desktop is OFF: this PC refuses Remote Desktop connections.' }`

### enable remote desktop

Sets this PC to accept Remote Desktop connections and opens the Remote Desktop rules in Windows Firewall.

- How to type it: `enable remote desktop`
- Examples: `enable remote desktop`
- Also understood: `turn on remote desktop`, `allow remote desktop`, `remote desktop on`, `allow remote desktop connections to this pc`
- Safety: **Caution.** Asks yes or no first. This lets anyone who can reach this PC on the network try to sign in to it with Remote Desktop. Every account needs a strong password first; it can be reversed with the command disable remote desktop.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Sets fDenyTSConnections to 0 under HKLM\SYSTEM\CurrentControlSet\Control\Terminal Server and enables the Remote Desktop group of firewall rules.
- The line it runs (PowerShell): `$ErrorActionPreference = 'Stop'; Set-ItemProperty -LiteralPath 'HKLM:\SYSTEM\CurrentControlSet\Control\Terminal Server' -Name fDenyTSConnections -Value 0; Enable-NetFirewallRule -Group '@FirewallAPI.dll,-28752'; 'Remote Desktop is now enabled on this PC.'`

### disable remote desktop

Sets this PC to refuse Remote Desktop connections and closes the Remote Desktop rules in Windows Firewall.

- How to type it: `disable remote desktop`
- Examples: `disable remote desktop`
- Also understood: `turn off remote desktop`, `block remote desktop`, `remote desktop off`, `refuse remote desktop connections to this pc`
- Safety: **Caution.** Asks yes or no first. This stops this PC from accepting Remote Desktop connections. If you are working on it remotely right now, you may be cut off and will need to sit at the PC itself to switch it back on.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Sets fDenyTSConnections to 1 under HKLM\SYSTEM\CurrentControlSet\Control\Terminal Server and disables the Remote Desktop group of firewall rules.
- The line it runs (PowerShell): `$ErrorActionPreference = 'Stop'; Set-ItemProperty -LiteralPath 'HKLM:\SYSTEM\CurrentControlSet\Control\Terminal Server' -Name fDenyTSConnections -Value 1; Disable-NetFirewallRule -Group '@FirewallAPI.dll,-28752'; 'Remote Desktop is now disabled on this PC.'`

### send file

Copies one file to the home folder of a user on another computer over SSH.

- How to type it: `send file <file> to <host> as <user>`
- Examples: `send file report.pdf to 192.168.1.20 as admin`
- Also understood: `upload file <file> to <host> as <user>`, `transfer file <file> to <host> as <user>`, `secure copy <file> to <host> as <user>`, `send <file> to host <host> as <user>`
- Safety: **Caution.** Asks yes or no first. This sends a copy of <file> to the home folder of <user> on <host>. A file with the same name there is replaced without a question, and the copy cannot be recalled once it has been sent.
- In Windows: Runs `scp <file> <user>@<host>:`. SSH asks for the password or uses your SSH key.
- The line it runs (cmd): `scp <file> <user>@<host>:`
- Needs `scp` to be installed.

## Network shares

See, map and disconnect network drives, and look at shared folders.

### mapped drives

Lists the network drives and other network connections of your user account, with their status.

- How to type it: `mapped drives`
- Examples: `mapped drives`
- Also understood: `mapped network drives`, `network drives`, `my network drives`, `drive mappings`
- Safety: Safe. Runs straight away.
- In Windows: Runs `net use` without anything after it, which only lists the connections.
- The line it runs (cmd): `net use`

### shared folders

Lists the folders and printers that this PC shares on the network, including the hidden administrative shares whose names end with $.

- How to type it: `shared folders`
- Examples: `shared folders`
- Also understood: `my shared folders`, `shares on this pc`, `folders shared by this pc`, `what is this pc sharing`, `what am i sharing`
- Safety: Safe. Runs straight away.
- In Windows: Reads the Win32_Share list of Windows with `Get-CimInstance`. Nothing is changed.
- The line it runs (PowerShell): `Get-CimInstance -ClassName Win32_Share | Select-Object Name, Path, Description | Format-Table -AutoSize`

### shares on

Lists the folders and printers that another computer shares on the network.

- How to type it: `shares on <computer>`
- Examples: `shares on fileserver`
- Also understood: `shared folders on <host>`, `shares of <host>`, `what does <host> share`, `what is shared on <host>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `net view \\<computer>`. Windows may ask for a user name when the other computer requires a sign-in.
- The line it runs (cmd): `net view \\<host>`

### map drive

Connects a drive letter to a shared folder on another computer and keeps the connection for later sign-ins.

- How to type it: `map drive <letter> to <\\server\share>`
- Examples: `map drive Z to \\fileserver\projects`
- Also understood: `map network drive <drive> to <share>`, `map <share> as drive <drive>`, `map <share> to drive <drive>`, `connect drive <drive> to <share>`
- Safety: **Caution.** Asks yes or no first. This connects drive <drive> to <share> and Windows reconnects it at every sign-in until you disconnect it. If a password is needed, type it only at the Windows prompt, never on the command line.
- In Windows: Runs `net use <letter>: <share> /persistent:yes`. A drive letter that is already in use is refused, not replaced.
- The line it runs (cmd): `net use <drive> <share> /persistent:yes`

### disconnect drive

Removes the connection between a drive letter and its shared folder. The files on the other computer are not touched.

- How to type it: `disconnect drive <letter>`
- Examples: `disconnect drive Z`
- Also understood: `disconnect network drive <drive>`, `disconnect mapped drive <drive>`, `unmap drive <drive>`, `unmap network drive <drive>`
- Safety: **Caution.** Asks yes or no first. This removes the mapping of drive <drive>, so apps and shortcuts that use that letter stop finding their files. Save and close files opened from it first; the shared folder itself is not deleted.
- In Windows: Runs `net use <letter>: /delete`.
- The line it runs (cmd): `net use <drive> /delete`

### browse network path

Opens a network path such as \\server\share in File Explorer.

- How to type it: `browse network path <\\server\share>`
- Examples: `browse network path \\fileserver\projects`
- Also understood: `browse share <share>`, `browse network folder <share>`, `explore network path <share>`, `explore share <share>`, `network path <share>`
- Safety: Safe. Runs straight away.
- In Windows: Asks Windows to open the path with `start`, the same as typing it into the address bar of File Explorer.
- The line it runs (cmd): `start "" <share>`

### share sessions

Shows which computers and users are connected to the shared folders of this PC at the moment.

- How to type it: `share sessions`
- Examples: `share sessions`
- Also understood: `who is connected to my shares`, `who is connected to this pc`, `who is using my shared folders`, `users connected to my shares`
- Safety: **Caution.** Asks yes or no first. This only reads the list of computers and users connected to the shared folders of this PC and changes nothing. Windows asks for administrator permission because that list is protected.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `net session` in an administrator window.
- The line it runs (cmd): `net session`

## Sound

Open the sound panels, see the sound card, restart audio, mute and change the volume.

### volume mixer

Opens the Volume Mixer, where each running app has its own volume slider.

- How to type it: `volume mixer`
- Examples: `volume mixer`
- Also understood: `sound mixer`, `audio mixer`, `mixer`, `launch volume mixer`, `volume of each app`
- Safety: Safe. Runs straight away.
- In Windows: Starts `sndvol`, the classic Volume Mixer window. Nothing is changed until you move a slider there.
- The line it runs (cmd): `start sndvol`

### sound control panel

Opens the classic Sound window on the Playback tab, where the default speaker or headset is chosen.

- How to type it: `sound control panel`
- Examples: `sound control panel`
- Also understood: `sound panel`, `classic sound settings`, `playback devices panel`, `choose default speaker`, `default playback device`
- Safety: Safe. Runs straight away.
- In Windows: Runs `control mmsys.cpl`, the classic Sound window of Control Panel. Nothing is changed until you change it there.
- The line it runs (cmd): `control mmsys.cpl`

### recording panel

Opens the classic Sound window on the Recording tab, where microphones are chosen, tested and adjusted.

- How to type it: `recording panel`
- Examples: `recording panel`
- Also understood: `recording devices panel`, `microphone panel`, `choose default microphone`, `default recording device`, `microphone levels`
- Safety: Safe. Runs straight away.
- In Windows: Runs `control mmsys.cpl,,1`, which opens the classic Sound window on its second tab, Recording. The green bar beside a microphone moves when it hears sound.
- The line it runs (cmd): `control mmsys.cpl,,1`

### sound card

Lists the sound hardware of this PC with the maker and the version and date of each driver.

- How to type it: `sound card`
- Examples: `sound card`
- Also understood: `audio driver`, `audio drivers`, `sound driver`, `sound driver version`, `audio hardware`
- Safety: Safe. Runs straight away.
- In Windows: Reads the installed drivers of the device class MEDIA from `Win32_PnPSignedDriver`. Nothing is changed.
- The line it runs (PowerShell): `Get-CimInstance Win32_PnPSignedDriver | Where-Object { $_.DeviceClass -eq 'MEDIA' -and $_.DeviceName } | Sort-Object DeviceName | Format-Table DeviceName, Manufacturer, DriverVersion, @{ Name = 'Date'; Expression = { if ($_.DriverDate) { $_.DriverDate.ToString('yyyy-MM-dd') } } } -AutoSize`

### restart audio

Stops the Windows Audio service and starts it again, a common cure when sound has stopped working.

- How to type it: `restart audio`
- Examples: `restart audio`
- Also understood: `restart sound`, `restart sound service`, `restart windows audio`, `reset audio service`, `fix no sound`
- Safety: **Caution.** Asks yes or no first. This restarts the Windows Audio service. All sound stops for a few seconds, and music, videos or calls that are playing may stay silent until the app is restarted.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Restart-Service -Name Audiosrv -Force` in an administrator window and then shows the state of the two audio services. No setting is changed and the PC is not restarted.
- The line it runs (PowerShell): `Restart-Service -Name Audiosrv -Force; Get-Service -Name Audiosrv, AudioEndpointBuilder | Select-Object Name, DisplayName, Status | Format-Table -AutoSize`

### mute

Switches the sound of the PC off, or on again if it was already muted.

- How to type it: `mute`
- Examples: `mute`, `unmute`
- Also understood: `unmute`, `toggle mute`, `unmute sound`
- Safety: Safe. Runs straight away.
- In Windows: Sends the Volume Mute key to Windows, exactly like the mute key on a keyboard. It is a switch: the same command mutes and unmutes, so look at the speaker icon to see the result.
- The line it runs (PowerShell): `(New-Object -ComObject WScript.Shell).SendKeys([char]173); 'The mute key was sent. The speaker icon on the taskbar shows whether sound is now off or on.'`

### volume up

Raises the main volume of the PC by about ten percent.

- How to type it: `volume up`
- Examples: `volume up`
- Also understood: `louder`, `increase volume`, `raise volume`, `turn volume up`, `turn up volume`
- Safety: Safe. Runs straight away.
- In Windows: Sends the Volume Up key five times, exactly like pressing the volume key on a keyboard. Each press raises the volume by two.
- The line it runs (PowerShell): `$w = New-Object -ComObject WScript.Shell; 1..5 | ForEach-Object { $w.SendKeys([char]175) }; 'Volume raised by about 10 percent.'`

### volume down

Lowers the main volume of the PC by about ten percent.

- How to type it: `volume down`
- Examples: `volume down`
- Also understood: `quieter`, `decrease volume`, `lower volume`, `reduce volume`, `turn volume down`, `turn down volume`
- Safety: Safe. Runs straight away.
- In Windows: Sends the Volume Down key five times, exactly like pressing the volume key on a keyboard. Each press lowers the volume by two.
- The line it runs (PowerShell): `$w = New-Object -ComObject WScript.Shell; 1..5 | ForEach-Object { $w.SendKeys([char]174) }; 'Volume lowered by about 10 percent.'`

## Display

Switch between screens, read monitor details and calibrate colours.

### projection menu

Opens the Project panel of Windows, where you choose how a second screen or projector is used.

- How to type it: `projection menu`
- Examples: `projection menu`
- Also understood: `project menu`, `projection options`, `project screen`, `projector options`, `second screen options`, `screen mode menu`
- Safety: Safe. Runs straight away.
- In Windows: Starts `DisplaySwitch.exe` without a switch, which shows the same panel as the Windows + P keys. Nothing is changed until you choose a mode there.
- The line it runs (cmd): `DisplaySwitch.exe`

### duplicate screen

Shows the same picture on this screen and on the second screen or projector.

- How to type it: `duplicate screen`
- Examples: `duplicate screen`
- Also understood: `duplicate display`, `mirror screen`, `mirror display`, `clone screen`, `project duplicate`, `same picture on both screens`
- Safety: **Caution.** Asks yes or no first. This shows the same picture on every connected screen. Both screens switch to a resolution they share, so the picture may look less sharp, and open windows are rearranged.
- In Windows: Runs `DisplaySwitch.exe /clone`, the Duplicate choice of the Windows + P panel. Undo it with another projection command or with Windows + P.
- The line it runs (cmd): `DisplaySwitch.exe /clone`

### extend screen

Joins this screen and the second screen into one wide desktop.

- How to type it: `extend screen`
- Examples: `extend screen`
- Also understood: `extend display`, `extend desktop`, `extend to second screen`, `project extend`, `use both screens`
- Safety: **Caution.** Asks yes or no first. This spreads the desktop across all connected screens. Windows may move some open windows to the other screen, where you will not see them if that screen is switched off.
- In Windows: Runs `DisplaySwitch.exe /extend`, the Extend choice of the Windows + P panel. Undo it with another projection command or with Windows + P.
- The line it runs (cmd): `DisplaySwitch.exe /extend`

### pc screen only

Uses only the main screen of this PC and switches the second screen or projector off.

- How to type it: `pc screen only`
- Examples: `pc screen only`
- Also understood: `main screen only`, `first screen only`, `laptop screen only`, `project pc screen only`, `internal screen only`, `turn off second screen`
- Safety: **Caution.** Asks yes or no first. This switches the second screen or projector off and moves every window to the main screen. On a laptop with a closed lid or a broken built-in screen you will see nothing.
- In Windows: Runs `DisplaySwitch.exe /internal`, the PC screen only choice of the Windows + P panel. Undo it with another projection command or with Windows + P.
- The line it runs (cmd): `DisplaySwitch.exe /internal`

### second screen only

Uses only the second screen or projector and switches the main screen of this PC off.

- How to type it: `second screen only`
- Examples: `second screen only`
- Also understood: `external screen only`, `projector only`, `external monitor only`, `project second screen only`, `turn off laptop screen`
- Safety: **Caution.** Asks yes or no first. This switches the main screen of this PC off and shows everything on the second screen only. If that screen is off or on another input, press Windows + P and Enter to get back.
- In Windows: Runs `DisplaySwitch.exe /external`, the Second screen only choice of the Windows + P panel. Windows ignores it when no second screen is connected.
- The line it runs (cmd): `DisplaySwitch.exe /external`

### monitor details

Shows the physical size of each connected monitor in centimetres and inches and the kind of cable it is connected with.

- How to type it: `monitor details`
- Examples: `monitor size`
- Also understood: `monitor size`, `screen size`, `monitor size in inches`, `how big is screen`, `monitor connection`, `monitor cable type`, `how is monitor connected`
- Safety: Safe. Runs straight away.
- In Windows: Reads `WmiMonitorBasicDisplayParams` (size reported by the monitor) and `WmiMonitorConnectionParams` (HDMI, DisplayPort, DVI, VGA or built-in) from Windows. Nothing is changed. Some monitors and adapters report no size.
- The line it runs (PowerShell): `$c = @{ }; Get-CimInstance -Namespace root/wmi -ClassName WmiMonitorConnectionParams -ErrorAction SilentlyContinue | ForEach-Object { $c[$_.InstanceName] = [string]$_.VideoOutputTechnology }; $t = @{ '0' = 'VGA'; '4' = 'DVI'; '5' = 'HDMI'; '10' = 'DisplayPort'; '11' = 'Built-in screen'; '2147483648' = 'Built-in screen' }; Get-CimInstance -Namespace root/wmi -ClassName WmiMonitorBasicDisplayParams -ErrorAction SilentlyContinue | ForEach-Object { $w = $_.MaxHorizontalImageSize; $h = $_.MaxVerticalImageSize; $k = $c[$_.InstanceName]; [pscustomobject]@{ Monitor = ($_.InstanceName -split '\\')[1]; WidthCm = $w; HeightCm = $h; DiagonalInches = [Math]::Round([Math]::Sqrt($w * $w + $h * $h) / 2.54, 1); Connection = $(if ($k -and $t[$k]) { $t[$k] } elseif ($k) { 'Other (code ' + $k + ')' } else { 'Not reported' }) } } | Format-Table -AutoSize`

### colour calibration

Opens the Windows wizard that adjusts gamma, brightness, contrast and colour balance of the screen step by step.

- How to type it: `colour calibration`
- Examples: `calibrate screen`
- Also understood: `calibrate colours`, `calibrate colors`, `calibrate screen`, `calibrate display`, `calibrate monitor`, `screen colour calibration`, `launch colour calibration`
- Safety: Safe. Runs straight away.
- In Windows: Starts `dccw`, Display Colour Calibration. Nothing is changed until you finish the wizard and keep the new calibration.
- The line it runs (cmd): `start dccw`

## Bluetooth and wireless devices

Check and restart Bluetooth, see its driver, send files and list input devices.

### bluetooth services

Shows the Windows services that Bluetooth depends on and whether each one is running.

- How to type it: `bluetooth services`
- Examples: `bluetooth service status`
- Also understood: `bluetooth service`, `bluetooth service status`, `is bluetooth service running`, `bluetooth status`, `state of bluetooth services`
- Safety: Safe. Runs straight away.
- In Windows: Reads the Bluetooth Support Service (`bthserv`), the audio gateway and AVCTP services and the per-user Bluetooth service with `Get-Service`. Nothing is changed. A running service does not prove that the Bluetooth switch in Settings is on.
- The line it runs (PowerShell): `Get-Service -Name bthserv, BTAGService, BthAvctpSvc, BluetoothUserService* -ErrorAction SilentlyContinue | Select-Object Name, DisplayName, Status, StartType | Format-Table -AutoSize`

### restart bluetooth

Stops the Bluetooth Support Service and starts it again, a common cure when devices will not connect.

- How to type it: `restart bluetooth`
- Examples: `restart bluetooth`
- Also understood: `reset bluetooth service`, `fix bluetooth`, `bluetooth restart`
- Safety: **Caution.** Asks yes or no first. This restarts the Bluetooth Support Service. Every Bluetooth mouse, keyboard, headset and phone disconnects for a few seconds, and a call or music over Bluetooth is interrupted.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Restart-Service -Name bthserv -Force` in an administrator window and then shows the state of the service. Paired devices stay paired and no setting is changed.
- The line it runs (PowerShell): `Restart-Service -Name bthserv -Force; Get-Service -Name bthserv | Select-Object Name, DisplayName, Status | Format-Table -AutoSize`

### bluetooth driver

Shows the Bluetooth hardware of this PC with the maker and the version and date of each driver.

- How to type it: `bluetooth driver`
- Examples: `bluetooth driver`
- Also understood: `bluetooth hardware`, `bluetooth chip`, `bluetooth radio driver`
- Safety: Safe. Runs straight away.
- In Windows: Reads the installed drivers of the device class BLUETOOTH from `Win32_PnPSignedDriver`. Nothing is changed.
- The line it runs (PowerShell): `$d = @(Get-CimInstance Win32_PnPSignedDriver | Where-Object { $_.DeviceClass -eq 'BLUETOOTH' -and $_.DeviceName }); if ($d.Count -eq 0) { 'No Bluetooth driver is installed on this PC.' } else { $d | Sort-Object DeviceName | Format-Table DeviceName, Manufacturer, DriverVersion, @{ Name = 'Date'; Expression = { if ($_.DriverDate) { $_.DriverDate.ToString('yyyy-MM-dd') } } } -AutoSize }`

### bluetooth file transfer

Opens the Bluetooth File Transfer wizard to send a file to, or receive a file from, a paired phone or PC.

- How to type it: `bluetooth file transfer`
- Examples: `send file by bluetooth`
- Also understood: `send file by bluetooth`, `send file over bluetooth`, `send files via bluetooth`, `receive file by bluetooth`, `receive files over bluetooth`, `bluetooth send file`
- Safety: Safe. Runs straight away.
- In Windows: Starts `fsquirt`, the Bluetooth File Transfer wizard of Windows. Nothing is sent until you choose a device and a file there.
- The line it runs (cmd): `start fsquirt`

### input devices

Lists the keyboards, mice and other pointing devices that are connected now, wired or wireless.

- How to type it: `input devices`
- Examples: `input devices`
- Also understood: `keyboards and mice`, `keyboards`, `mice`, `connected keyboards`, `connected mice`, `pointing devices`, `keyboard and mouse devices`
- Safety: Safe. Runs straight away.
- In Windows: Reads the connected devices of the classes Keyboard and Mouse with `Get-PnpDevice`. One physical device often appears as several entries. Nothing is changed.
- The line it runs (PowerShell): `Get-PnpDevice -Class Keyboard, Mouse -PresentOnly -ErrorAction SilentlyContinue | Sort-Object Class, FriendlyName | Select-Object Class, FriendlyName, Status | Format-Table -AutoSize`

## Power plans and battery

See and switch power plans, make battery reports, set screen and sleep timeouts.

### power plans

Lists the power plans of this PC and marks the one in use.

- How to type it: `power plans`
- Examples: `power plans`
- Also understood: `power plan list`, `power schemes`, `available power plans`, `all power plans`
- Safety: Safe. Runs straight away.
- In Windows: Runs `powercfg /list`. The plan marked with a star is the active one.
- The line it runs (cmd): `powercfg /list`

### active power plan

Shows the power plan that Windows is using now.

- How to type it: `active power plan`
- Examples: `active power plan`
- Also understood: `current power plan`, `power plan`, `which power plan is active`, `power plan in use`, `active power scheme`
- Safety: Safe. Runs straight away.
- In Windows: Runs `powercfg /getactivescheme`.
- The line it runs (cmd): `powercfg /getactivescheme`

### switch power plan

Makes another power plan the active one, chosen by its name.

- How to type it: `switch power plan to <plan>`
- Examples: `switch power plan to balanced`
- Also understood: `change power plan to <plan>`, `use power plan <plan>`, `activate power plan <plan>`, `power plan to <plan>`
- Safety: **Caution.** Asks yes or no first. This makes the named power plan the active one. Processor speed, screen timeout and sleep behaviour follow that plan from now on, which can shorten battery life or slow the PC.
- In Windows: Finds the plan with that exact name in the output of `powercfg /list` and activates it with `powercfg /setactive <GUID>`. Nothing changes when no plan, or more than one plan, has that name.
- The line it runs (PowerShell): `$n = <plan>; $l = @(powercfg /list | Where-Object { $_ -like ('*(' + $n + ')*') }); if ($l.Count -ne 1) { 'No single power plan has that name. Type power plans to see the names.' } else { $g = @($l[0] -split '\s+' | Where-Object { $_.Length -eq 36 -and $_ -like '*-*-*-*-*' })[0]; powercfg /setactive $g; powercfg /getactivescheme }`

### battery report

Creates the Windows battery report, with design capacity, present capacity and recent use, and opens it.

- How to type it: `battery report`
- Examples: `battery report`
- Also understood: `battery health report`, `battery health`, `battery capacity report`, `battery wear`, `generate battery report`, `create battery report`
- Safety: Safe. Runs straight away.
- In Windows: Runs `powercfg /batteryreport` and saves the report as battery-report.html in your user folder, replacing an earlier report of that name, then opens it in the browser. A PC without a battery gives a report with no battery section.
- The line it runs (cmd): `powercfg /batteryreport /output "%USERPROFILE%\battery-report.html" && start "" "%USERPROFILE%\battery-report.html"`

### energy report

Watches the PC for 60 seconds and creates a report of settings and devices that waste power.

- How to type it: `energy report`
- Examples: `energy report`
- Also understood: `energy efficiency report`, `power efficiency report`, `generate energy report`, `power diagnostics report`
- Safety: **Caution.** Asks yes or no first. This observes the PC for 60 seconds in an administrator window and then writes energy-report.html to the user folder. Leave the PC idle meanwhile, or the report will blame your own activity.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `powercfg /energy` in an administrator window, saves the report as energy-report.html in the user folder of the account that approved the prompt, and opens it.
- The line it runs (cmd): `powercfg /energy /output "%USERPROFILE%\energy-report.html" & start "" "%USERPROFILE%\energy-report.html"`

### wake devices

Lists the devices that are allowed to wake the PC from sleep, such as a keyboard, mouse or network adapter.

- How to type it: `wake devices`
- Examples: `wake devices`
- Also understood: `what can wake pc`, `what can wake computer`, `devices that can wake pc`, `which devices can wake pc`, `wake armed devices`
- Safety: Safe. Runs straight away.
- In Windows: Runs `powercfg /devicequery wake_armed`.
- The line it runs (cmd): `powercfg /devicequery wake_armed`

### supported sleep states

Shows which sleep states this PC supports (sleep, hibernate, Modern Standby, fast startup) and why the others are unavailable.

- How to type it: `supported sleep states`
- Examples: `supported sleep states`
- Also understood: `available sleep states`, `standby states`, `power states`, `is hibernate available`, `is modern standby supported`
- Safety: Safe. Runs straight away.
- In Windows: Runs `powercfg /a`.
- The line it runs (cmd): `powercfg /a`

### enable hibernation

Switches the hibernate feature of Windows on.

- How to type it: `enable hibernation`
- Examples: `enable hibernation`
- Also understood: `turn on hibernation`, `switch on hibernation`, `hibernation on`, `allow hibernation`
- Safety: **Caution.** Asks yes or no first. This switches hibernation on. Windows creates the hidden file hiberfil.sys on the system drive, which can take several gigabytes, often 40 percent of the installed memory or more.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `powercfg /hibernate on` in an administrator window.
- The line it runs (cmd): `powercfg /hibernate on`

### disable hibernation

Switches the hibernate feature of Windows off and frees the disk space it used.

- How to type it: `disable hibernation`
- Examples: `disable hibernation`
- Also understood: `turn off hibernation`, `switch off hibernation`, `hibernation off`, `free hibernation file space`
- Safety: **Caution.** Asks yes or no first. This switches hibernation off and deletes hiberfil.sys. Hibernate disappears from the power menu and fast startup stops working until hibernation is switched on again.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `powercfg /hibernate off` in an administrator window.
- The line it runs (cmd): `powercfg /hibernate off`

### screen timeout when plugged in

Sets after how many idle minutes the screen switches off while the PC runs on mains power. 0 means never.

- How to type it: `screen timeout <minutes> when plugged in`
- Examples: `screen timeout 15 when plugged in`
- Also understood: `screen timeout <minutes> when plugged in`, `screen timeout <minutes> on mains`, `screen timeout <minutes> minutes when plugged in`, `screen timeout <minutes> minutes on mains`, `turn off screen after <minutes> minutes when plugged in`
- Safety: **Caution.** Asks yes or no first. This changes the active power plan: on mains power the screen switches off after <minutes> idle minutes. With 0 the screen never switches off, which uses more power and can wear the panel.
- In Windows: Runs `powercfg /change monitor-timeout-ac` with the number of minutes.
- The line it runs (cmd): `powercfg /change monitor-timeout-ac <minutes>`

### screen timeout on battery

Sets after how many idle minutes the screen switches off while the PC runs on battery. 0 means never.

- How to type it: `screen timeout <minutes> on battery`
- Examples: `screen timeout 5 on battery`
- Also understood: `screen timeout <minutes> on battery`, `screen timeout <minutes> minutes on battery`, `turn off screen after <minutes> minutes on battery`, `battery screen timeout <minutes>`
- Safety: **Caution.** Asks yes or no first. This changes the active power plan: on battery the screen switches off after <minutes> idle minutes. With 0 the screen stays lit until the battery is empty.
- In Windows: Runs `powercfg /change monitor-timeout-dc` with the number of minutes.
- The line it runs (cmd): `powercfg /change monitor-timeout-dc <minutes>`

### pc sleep timeout when plugged in

Sets after how many idle minutes the PC goes to sleep while it runs on mains power. 0 means never.

- How to type it: `pc sleep timeout <minutes> when plugged in`
- Examples: `pc sleep timeout 30 when plugged in`
- Also understood: `pc sleep timeout <minutes> when plugged in`, `pc sleep timeout <minutes> on mains`, `pc sleep timeout <minutes> minutes when plugged in`, `standby timeout <minutes> when plugged in`, `standby timeout <minutes> on mains`, `put pc to sleep after <minutes> minutes when plugged in`
- Safety: **Caution.** Asks yes or no first. This changes the active power plan: on mains power the PC goes to sleep after <minutes> idle minutes. Downloads and long tasks pause while it sleeps; 0 keeps the PC awake.
- In Windows: Runs `powercfg /change standby-timeout-ac` with the number of minutes.
- The line it runs (cmd): `powercfg /change standby-timeout-ac <minutes>`

### pc sleep timeout on battery

Sets after how many idle minutes the PC goes to sleep while it runs on battery. 0 means never.

- How to type it: `pc sleep timeout <minutes> on battery`
- Examples: `pc sleep timeout 10 on battery`
- Also understood: `pc sleep timeout <minutes> on battery`, `pc sleep timeout <minutes> minutes on battery`, `standby timeout <minutes> on battery`, `put pc to sleep after <minutes> minutes on battery`, `battery sleep timeout <minutes>`
- Safety: **Caution.** Asks yes or no first. This changes the active power plan: on battery the PC goes to sleep after <minutes> idle minutes. With 0 it never sleeps by itself and an unattended PC can run the battery flat.
- In Windows: Runs `powercfg /change standby-timeout-dc` with the number of minutes.
- The line it runs (cmd): `powercfg /change standby-timeout-dc <minutes>`

## Storage and volumes

See partitions and volumes, optimise a drive, change its label, mount a disk image.

### partitions

Lists the partitions of every disk with their number, drive letter, size and type.

- How to type it: `partitions`
- Examples: `partitions`
- Also understood: `partition list`, `disk partitions`, `all partitions`, `partition table`
- Safety: Safe. Runs straight away.
- In Windows: Reads the partitions with `Get-Partition`, the same list Disk Management shows, including recovery and system partitions that have no drive letter.
- The line it runs (PowerShell): `Get-Partition | Sort-Object DiskNumber, PartitionNumber | Format-Table DiskNumber, PartitionNumber, DriveLetter, @{ Name = 'SizeGB'; Expression = { [math]::Round($_.Size / 1GB, 1) } }, Type, IsBoot, IsSystem -AutoSize`

### volume details

Lists every volume, including those without a drive letter, with its label, file system, health, size and free space.

- How to type it: `volume details`
- Examples: `volume details`
- Also understood: `volume list`, `all volumes`, `file systems`, `volume health`, `volumes with file system`, `hidden volumes`
- Safety: Safe. Runs straight away.
- In Windows: Reads the volumes with `Get-Volume`. Unlike the drive list, this includes recovery and EFI volumes and the health Windows reports for each file system.
- The line it runs (PowerShell): `Get-Volume | Sort-Object DriveLetter | Format-Table DriveLetter, FileSystemLabel, FileSystem, DriveType, HealthStatus, @{ Name = 'SizeGB'; Expression = { [math]::Round($_.Size / 1GB, 1) } }, @{ Name = 'FreeGB'; Expression = { [math]::Round($_.SizeRemaining / 1GB, 1) } } -AutoSize`

### disk layout

Shows each disk with its number, partition style (GPT or MBR), connection type, size and whether Windows starts from it.

- How to type it: `disk layout`
- Examples: `disk layout`
- Also understood: `partition style`, `disk partition style`, `gpt or mbr`, `is disk gpt`, `disk numbers`
- Safety: Safe. Runs straight away.
- In Windows: Reads the disks with `Get-Disk`. The disk numbers are the ones Disk Management and diskpart use.
- The line it runs (PowerShell): `Get-Disk | Sort-Object Number | Format-Table Number, FriendlyName, PartitionStyle, BusType, @{ Name = 'SizeGB'; Expression = { [math]::Round($_.Size / 1GB) } }, IsBoot, IsSystem, OperationalStatus -AutoSize`

### trim status

Shows whether Windows sends TRIM commands to solid-state drives.

- How to type it: `trim status`
- Examples: `trim status`
- Also understood: `is trim on`, `is trim enabled`, `ssd trim`, `ssd trim status`, `check trim`
- Safety: Safe. Runs straight away.
- In Windows: Runs `fsutil behavior query DisableDeleteNotify`. The value 0 means TRIM is on; 1 means it is off.
- The line it runs (cmd): `fsutil behavior query DisableDeleteNotify`

### optimise drive

Optimises one drive in the way that suits it: TRIM for a solid-state drive, defragmentation for a hard disk.

- How to type it: `optimise drive <drive>`
- Examples: `optimise drive d`
- Also understood: `optimize drive <drive>`, `defragment drive <drive>`, `defragment <drive>`, `trim drive <drive>`
- Safety: **Caution.** Asks yes or no first. This optimises drive <drive> in an administrator window. On a hard disk the defragmentation can take hours and slows the PC meanwhile; closing the window stops it safely.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `defrag <drive> /O`, which lets Windows choose the proper optimisation for the media type, the same as the Optimise button in the Optimise Drives window.
- The line it runs (cmd): `defrag <drive> /O`

### disk cleanup

Opens the Windows Disk Clean-up tool, where you choose which kinds of unneeded files to delete.

- How to type it: `disk cleanup`
- Examples: `disk cleanup`
- Also understood: `disk clean-up`, `windows disk cleanup`, `launch disk cleanup`, `clean up disk`, `free up disk space`
- Safety: Safe. Runs straight away.
- In Windows: Starts `cleanmgr.exe`. Nothing is deleted until you tick the file types and press OK in that window.
- The line it runs (cmd): `start cleanmgr`

### change drive label

Changes the name (volume label) that File Explorer shows for a drive.

- How to type it: `change label of <drive> to <name>`
- Examples: `change label of e to Backup`
- Also understood: `change label of <drive> to <name>`, `change volume label <drive> to <name>`, `relabel drive <drive> to <name>`, `name drive <drive> as <name>`
- Safety: **Caution.** Asks yes or no first. This replaces the volume label of drive <drive>. Files are untouched, but backup jobs and scripts that find the drive by its old label will no longer find it.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Set-Volume -NewFileSystemLabel` for that drive letter in an administrator window, then shows the result. NTFS accepts up to 32 characters and FAT32 up to 11.
- The line it runs (PowerShell): `Set-Volume -DriveLetter (Write-Output <drive>).Substring(0, 1) -NewFileSystemLabel <name>; Get-Volume -DriveLetter (Write-Output <drive>).Substring(0, 1) | Format-Table DriveLetter, FileSystemLabel, FileSystem -AutoSize`

### mount image

Mounts an ISO disk image as a virtual drive and shows the drive letter it received.

- How to type it: `mount image <file>`
- Examples: `mount image ubuntu.iso`
- Also understood: `mount iso <file>`, `mount disk image <file>`, `attach image <file>`, `attach iso <file>`
- Safety: **Caution.** Asks yes or no first. This attaches the image file as a new virtual drive with its own letter. Programs on the image become runnable, so mount only images from a source you trust.
- In Windows: Runs `Mount-DiskImage -ImagePath` and reads the new volume with `Get-Volume`, the same as Mount in the right-click menu of File Explorer. An ISO is mounted read-only.
- The line it runs (PowerShell): `Mount-DiskImage -ImagePath <file> -PassThru | Get-Volume | Format-Table DriveLetter, FileSystemLabel, FileSystem, @{ Name = 'SizeGB'; Expression = { [math]::Round($_.Size / 1GB, 2) } } -AutoSize`

### dismount image

Detaches a mounted disk image so that its virtual drive disappears.

- How to type it: `dismount image <file>`
- Examples: `dismount image ubuntu.iso`
- Also understood: `dismount iso <file>`, `unmount image <file>`, `unmount iso <file>`, `detach image <file>`, `eject image <file>`
- Safety: **Caution.** Asks yes or no first. This detaches the image and removes its virtual drive at once. A program that is installing or copying from that drive fails, so finish such work first.
- In Windows: Runs `Dismount-DiskImage -ImagePath`, the same as Eject on the virtual drive in File Explorer. The image file itself is not changed.
- The line it runs (PowerShell): `Dismount-DiskImage -ImagePath <file> -ErrorAction Stop | Out-Null; 'The disk image was dismounted and its drive letter is free again.'`

## Performance and diagnostics

Open the performance tools, check and repair system files, test memory.

### performance monitor

Opens Performance Monitor, where live counters for processor, memory, disk and network can be charted.

- How to type it: `performance monitor`
- Examples: `performance monitor`
- Also understood: `windows performance monitor`, `launch performance monitor`, `performance counters`, `performance charts`
- Safety: Safe. Runs straight away.
- In Windows: Starts `perfmon.exe`. It only shows information.
- The line it runs (cmd): `start perfmon`

### reliability monitor

Opens Reliability Monitor, the day-by-day history of crashes, failed updates and installations with a stability score.

- How to type it: `reliability monitor`
- Examples: `reliability monitor`
- Also understood: `windows reliability monitor`, `launch reliability monitor`, `reliability history`, `stability history`, `stability index`
- Safety: Safe. Runs straight away.
- In Windows: Starts `perfmon /rel`. It only shows information.
- The line it runs (cmd): `start perfmon /rel`

### system file check

Checks all protected Windows system files and replaces damaged ones with good copies.

- How to type it: `system file check`
- Examples: `system file check`
- Also understood: `check system files`, `scan system files`, `repair system files`, `fix system files`
- Safety: **Caution.** Asks yes or no first. This scans every protected Windows file in an administrator window and replaces damaged ones. It often takes 10 to 30 minutes; do not close the window or switch off the PC before it finishes.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `sfc /scannow` in an administrator window. The details are written to the file CBS.log in the Windows folder.
- The line it runs (cmd): `sfc /scannow`

### image health check

Reports in a few seconds whether Windows has already marked its own component store as damaged.

- How to type it: `image health check`
- Examples: `image health check`
- Also understood: `quick image health check`, `check windows image`, `is windows image healthy`, `component store status`
- Safety: **Caution.** Asks yes or no first. This only reads the damage flag of the Windows component store and repairs nothing, but DISM works for administrators alone, so a permission prompt appears first.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `DISM /Online /Cleanup-Image /CheckHealth` in an administrator window.
- The line it runs (cmd): `DISM /Online /Cleanup-Image /CheckHealth`

### repair windows image

Repairs a damaged Windows component store with good files from Windows Update.

- How to type it: `repair windows image`
- Examples: `repair windows image`
- Also understood: `restore windows image`, `fix windows image`, `image health restore`, `repair component store`
- Safety: **Caution.** Asks yes or no first. This replaces damaged Windows component files with copies downloaded from Windows Update. It needs an internet connection, can take over half an hour, and must not be interrupted.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `DISM /Online /Cleanup-Image /RestoreHealth` in an administrator window. Run the system file check afterwards so that it can use the repaired store.
- The line it runs (cmd): `DISM /Online /Cleanup-Image /RestoreHealth`

### memory diagnostic

Opens Windows Memory Diagnostic, which tests the installed memory for faults during a restart.

- How to type it: `memory diagnostic`
- Examples: `memory diagnostic`
- Also understood: `windows memory diagnostic`, `memory test`, `test memory`, `test ram`, `ram test`, `check ram for errors`
- Safety: **Caution.** Asks yes or no first. This opens Windows Memory Diagnostic. If you choose Restart now there, every app closes at once and the test runs for many minutes before Windows returns, so save your work first.
- In Windows: Starts `mdsched.exe`. Windows asks for administrator permission, then offers to restart now or to run the test at the next start; nothing happens if you cancel.
- The line it runs (cmd): `start mdsched`

### top disk

Lists the 15 running processes that have read and written the most data since they started.

- How to type it: `top disk`
- Examples: `top disk`
- Also understood: `top io`, `busiest disk processes`, `processes by disk activity`, `which process uses disk`
- Safety: Safe. Runs straight away.
- In Windows: Reads `Win32_Process` and sorts by the bytes read plus written. The figures are totals since each process started and include network and device transfers, not only files; processes of other accounts may show nothing.
- The line it runs (PowerShell): `Get-CimInstance Win32_Process | Sort-Object { $_.ReadTransferCount + $_.WriteTransferCount } -Descending | Select-Object -First 15 ProcessId, Name, @{ Name = 'ReadMB'; Expression = { [math]::Round($_.ReadTransferCount / 1MB) } }, @{ Name = 'WrittenMB'; Expression = { [math]::Round($_.WriteTransferCount / 1MB) } } | Format-Table -AutoSize`

### page file

Shows where the page file is, its size, how much is in use, the peak use, and whether Windows manages the size.

- How to type it: `page file`
- Examples: `page file`
- Also understood: `pagefile`, `paging file`, `swap file`, `virtual memory`
- Safety: Safe. Runs straight away.
- In Windows: Reads `Win32_PageFileUsage` (sizes in megabytes) and the AutomaticManagedPagefile value of `Win32_ComputerSystem`.
- The line it runs (PowerShell): `$p = @(Get-CimInstance Win32_PageFileUsage); if ($p.Count -eq 0) { 'This PC has no page file.' } else { $p | Format-Table Name, @{ Name = 'SizeMB'; Expression = { $_.AllocatedBaseSize } }, @{ Name = 'InUseMB'; Expression = { $_.CurrentUsage } }, @{ Name = 'PeakMB'; Expression = { $_.PeakUsage } } -AutoSize }; if ((Get-CimInstance Win32_ComputerSystem).AutomaticManagedPagefile) { 'Windows manages the page file size automatically.' } else { 'The page file size is set by hand.' }`

## Startup and boot

See the boot mode and BIOS version, open the Startup folder, restart into recovery.

### boot mode

Shows whether this PC starts in UEFI mode or in legacy BIOS mode.

- How to type it: `boot mode`
- Examples: `boot mode`
- Also understood: `bios mode`, `firmware type`, `uefi or bios`, `uefi or legacy`, `is this pc uefi`
- Safety: Safe. Runs straight away.
- In Windows: Reads the value PEFirmwareType under HKLM\SYSTEM\CurrentControlSet\Control (1 is legacy BIOS, 2 is UEFI), the value System Information shows as BIOS Mode.
- The line it runs (PowerShell): `$t = (Get-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control' -ErrorAction SilentlyContinue).PEFirmwareType; if ($t -eq 2) { 'This PC starts in UEFI mode.' } elseif ($t -eq 1) { 'This PC starts in legacy BIOS mode.' } else { 'Windows does not report the firmware type on this PC.' }`

### bios version

Shows the maker, version and release date of the BIOS or UEFI firmware, and the serial number of the PC.

- How to type it: `bios version`
- Examples: `bios version`
- Also understood: `bios info`, `bios date`, `bios`, `firmware version`, `uefi version`, `pc serial number`
- Safety: Safe. Runs straight away.
- In Windows: Reads `Win32_BIOS`. Compare the version with the maker's support page to see whether a firmware update exists.
- The line it runs (PowerShell): `Get-CimInstance Win32_BIOS | Format-List Manufacturer, SMBIOSBIOSVersion, @{ Name = 'ReleaseDate'; Expression = { $_.ReleaseDate.ToString('yyyy-MM-dd') } }, SerialNumber`

### boot configuration

Lists the entries of the Windows boot menu and the boot manager settings, without changing them.

- How to type it: `boot configuration`
- Examples: `boot configuration`
- Also understood: `boot entries`, `boot menu entries`, `boot loader entries`
- Safety: **Caution.** Asks yes or no first. This only lists the boot entries and changes nothing, but Windows shows the boot configuration to administrators alone, so a permission prompt appears first.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `bcdedit /enum` in an administrator window.
- The line it runs (cmd): `bcdedit /enum`

### restart to advanced startup

Restarts the PC into the blue Advanced startup menu, from which safe mode, startup repair and recovery tools are reached.

- How to type it: `restart to advanced startup`
- Examples: `restart to advanced startup`
- Also understood: `restart into advanced startup`, `restart to recovery`, `restart into recovery`, `restart to safe mode`, `restart into safe mode`, `advanced startup`, `boot to recovery`
- Safety: **Caution.** Asks yes or no first. This restarts the PC at once into the Advanced startup menu. Every open app closes and unsaved work is lost; choose Continue in that menu to return to Windows normally.
- In Windows: Runs `shutdown /r /o /t 0`. For safe mode choose Troubleshoot > Advanced options > Startup Settings > Restart in the menu. A drive protected by BitLocker may ask for its recovery key.
- The line it runs (cmd): `shutdown /r /o /t 0`

### restart to bios

Restarts the PC straight into its BIOS or UEFI firmware settings.

- How to type it: `restart to bios`
- Examples: `restart to bios`
- Also understood: `restart into bios`, `restart to uefi`, `restart into uefi`, `restart to firmware settings`, `restart into firmware settings`, `boot to bios`, `enter bios`
- Safety: **Caution.** Asks yes or no first. This restarts the PC at once into the firmware settings screen. Every open app closes and unsaved work is lost; a wrong change in that screen can stop the PC from starting.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `shutdown /r /fw /t 0` in an administrator window. It works only on PCs that start in UEFI mode.
- The line it runs (cmd): `shutdown /r /fw /t 0`

### startup folder

Opens your own Startup folder; shortcuts placed in it start when you sign in.

- How to type it: `startup folder`
- Examples: `startup folder`
- Also understood: `user startup folder`, `personal startup folder`, `launch startup folder`, `startup shortcuts folder`
- Safety: Safe. Runs straight away.
- In Windows: Opens `shell:startup` in File Explorer.
- The line it runs (cmd): `start shell:startup`

## Connections

Network profile, proxy, DNS servers, routes, and switching an adapter on or off.

### network profile

Shows whether each connected network is treated as public or private.

- How to type it: `network profile`
- Examples: `network profile`
- Also understood: `network category`, `connection profile`, `is network public or private`, `is network private`, `is network public`
- Safety: Safe. Runs straight away.
- In Windows: Reads the profile of each connected network with `Get-NetConnectionProfile`. Nothing is changed.
- The line it runs (PowerShell): `Get-NetConnectionProfile | Select-Object Name, InterfaceAlias, NetworkCategory, IPv4Connectivity, IPv6Connectivity | Format-Table -AutoSize`

### mark connection private

Marks the network of one connection as private, for a home or office network you trust.

- How to type it: `mark connection <connection name> as private`
- Examples: `mark connection Wi-Fi as private`
- Also understood: `mark connection <adapter> as private`, `mark network <adapter> as private`, `change connection <adapter> to private`, `change network <adapter> to private`, `private network on <adapter>`
- Safety: **Caution.** Asks yes or no first. This marks the network on <adapter> as private. Other devices on that network can then find this PC and reach the folders and printers it shares, so use it only on a network you trust.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Set-NetConnectionProfile -NetworkCategory Private` for the connection and then shows its new profile. The firewall rules of the private profile apply from that moment.
- The line it runs (PowerShell): `Set-NetConnectionProfile -InterfaceAlias <adapter> -NetworkCategory Private; Get-NetConnectionProfile -InterfaceAlias <adapter> | Select-Object Name, InterfaceAlias, NetworkCategory | Format-Table -AutoSize`

### mark connection public

Marks the network of one connection as public, for cafes, airports and other shared networks.

- How to type it: `mark connection <connection name> as public`
- Examples: `mark connection Wi-Fi as public`
- Also understood: `mark connection <adapter> as public`, `mark network <adapter> as public`, `change connection <adapter> to public`, `change network <adapter> to public`, `public network on <adapter>`
- Safety: **Caution.** Asks yes or no first. This marks the network on <adapter> as public. This PC is hidden from other devices there, so shared folders, shared printers and screen casting to it stop working on that network.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Set-NetConnectionProfile -NetworkCategory Public` for the connection and then shows its new profile. The firewall rules of the public profile apply from that moment.
- The line it runs (PowerShell): `Set-NetConnectionProfile -InterfaceAlias <adapter> -NetworkCategory Public; Get-NetConnectionProfile -InterfaceAlias <adapter> | Select-Object Name, InterfaceAlias, NetworkCategory | Format-Table -AutoSize`

### proxy status

Shows the proxy that Windows services use and the proxy set for your own account.

- How to type it: `proxy status`
- Examples: `proxy status`
- Also understood: `proxy`, `current proxy`, `proxy in use`, `is proxy on`, `which proxy is used`
- Safety: Safe. Runs straight away.
- In Windows: Runs `netsh winhttp show proxy` for the system proxy and reads ProxyEnable, ProxyServer, ProxyOverride and AutoConfigURL from the Internet Settings key of your account in the Registry. Nothing is changed.
- The line it runs (PowerShell): `netsh winhttp show proxy; Write-Output 'Proxy of your account (ProxyEnable 1 = on, 0 = off):'; Get-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Internet Settings' | Select-Object ProxyEnable, ProxyServer, ProxyOverride, AutoConfigURL | Format-List`

### reset system proxy

Removes the system (WinHTTP) proxy so that Windows services connect directly.

- How to type it: `reset system proxy`
- Examples: `reset system proxy`
- Also understood: `reset winhttp proxy`, `clear system proxy`, `clear winhttp proxy`, `direct access for system proxy`
- Safety: **Caution.** Asks yes or no first. This removes the WinHTTP proxy that Windows Update and other services use, so they connect directly. On a network that only allows access through a proxy they lose their internet connection.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `netsh winhttp reset proxy` in an administrator window. The proxy of your own account in Settings is not touched.
- The line it runs (cmd): `netsh winhttp reset proxy`

### dns servers

Shows the DNS servers each network adapter uses.

- How to type it: `dns servers`
- Examples: `dns servers`
- Also understood: `dns server`, `dns settings`, `name servers`, `which dns`, `which dns server is used`
- Safety: Safe. Runs straight away.
- In Windows: Reads the DNS server addresses of every adapter that has any with `Get-DnsClientServerAddress`. Nothing is changed.
- The line it runs (PowerShell): `Get-DnsClientServerAddress | Where-Object { $_.ServerAddresses } | Select-Object InterfaceAlias, @{ n = 'Family'; e = { if ($_.AddressFamily -eq 2) { 'IPv4' } else { 'IPv6' } } }, @{ n = 'Servers'; e = { $_.ServerAddresses -join ', ' } } | Format-Table -AutoSize`

### change dns

Sets the first and second DNS server of one network adapter to the addresses you give.

- How to type it: `change dns of <adapter> to <first address> and <second address>`
- Examples: `change dns of Wi-Fi to 1.1.1.1 and 1.0.0.1`
- Also understood: `use dns <primary> and <secondary> on <adapter>`
- Safety: **Caution.** Asks yes or no first. This replaces the DNS servers of <adapter> with <primary> and <secondary>. If those addresses are wrong or unreachable, websites stop opening by name until DNS is set back to automatic.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Set-DnsClientServerAddress -ServerAddresses` for the adapter and then shows the servers it now uses. The addresses the router hands out are ignored from then on.
- The line it runs (PowerShell): `Set-DnsClientServerAddress -InterfaceAlias <adapter> -ServerAddresses <primary>,<secondary>; Get-DnsClientServerAddress -InterfaceAlias <adapter> | Where-Object { $_.ServerAddresses } | ForEach-Object { $_.InterfaceAlias + ': ' + ($_.ServerAddresses -join ' and ') }`

### automatic dns

Returns one network adapter to the DNS servers that the router or network hands out.

- How to type it: `automatic dns on <adapter>`
- Examples: `automatic dns on Wi-Fi`
- Also understood: `dns automatic on <adapter>`, `reset dns servers of <adapter>`, `obtain dns automatically on <adapter>`
- Safety: **Caution.** Asks yes or no first. This deletes the DNS servers entered by hand for <adapter> and uses the ones the network hands out. A custom filter or private DNS service you had set there stops being used.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Set-DnsClientServerAddress -ResetServerAddresses` for the adapter and then shows the servers it now uses.
- The line it runs (PowerShell): `Set-DnsClientServerAddress -InterfaceAlias <adapter> -ResetServerAddresses; Get-DnsClientServerAddress -InterfaceAlias <adapter> | Select-Object InterfaceAlias, @{ n = 'Servers'; e = { $_.ServerAddresses -join ', ' } } | Format-Table -AutoSize`

### routing table

Shows the routes this PC uses to decide where network traffic is sent.

- How to type it: `routing table`
- Examples: `routing table`
- Also understood: `routes`, `network routes`, `ip routes`, `routing`
- Safety: Safe. Runs straight away.
- In Windows: Runs `route print`, which lists the interfaces and the IPv4 and IPv6 route tables. Nothing is changed.
- The line it runs (cmd): `route print`

### enable adapter

Switches a disabled network adapter back on.

- How to type it: `enable adapter <adapter name>`
- Examples: `enable adapter Ethernet`
- Also understood: `enable network adapter <adapter>`, `enable connection <adapter>`, `turn on adapter <adapter>`, `switch on adapter <adapter>`
- Safety: **Caution.** Asks yes or no first. This switches the network adapter <adapter> back on. The PC may join a network through it straight away, including a network you had deliberately disconnected from.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Finds the adapter by its exact name, runs `Enable-NetAdapter` for it and then shows its state and link speed.
- The line it runs (PowerShell): `$n = <adapter>; $a = @(Get-NetAdapter | Where-Object { $_.Name -eq $n }); if ($a.Count -ne 1) { Write-Output 'No network adapter has exactly that name. Nothing was changed.' } else { $a | Enable-NetAdapter -Confirm:$false; Get-NetAdapter | Where-Object { $_.Name -eq $n } | Select-Object Name, Status, LinkSpeed | Format-Table -AutoSize }`

### disable adapter

Switches a network adapter off until it is enabled again.

- How to type it: `disable adapter <adapter name>`
- Examples: `disable adapter Ethernet`
- Also understood: `disable network adapter <adapter>`, `disable connection <adapter>`, `turn off adapter <adapter>`, `switch off adapter <adapter>`
- Safety: **Caution.** Asks yes or no first. This switches the network adapter <adapter> off. Every connection through it drops at once, downloads and calls included, and it stays off after a restart until you enable it again.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Finds the adapter by its exact name, runs `Disable-NetAdapter` for it and then shows its state. The adapter and its settings are kept; `enable adapter` switches it on again.
- The line it runs (PowerShell): `$n = <adapter>; $a = @(Get-NetAdapter | Where-Object { $_.Name -eq $n }); if ($a.Count -ne 1) { Write-Output 'No network adapter has exactly that name. Nothing was changed.' } else { $a | Disable-NetAdapter -Confirm:$false; Get-NetAdapter | Where-Object { $_.Name -eq $n } | Select-Object Name, Status | Format-Table -AutoSize }`

## Certificates

Look at certificates of your account, this PC or a website, without changing any.

### personal certificates

Lists the certificates in the personal store of your account with their expiry date.

- How to type it: `personal certificates`
- Examples: `personal certificates`
- Also understood: `user certificates`, `certificates`, `certificates of this user`, `certificates of this account`
- Safety: Safe. Runs straight away.
- In Windows: Reads the store `Cert:\CurrentUser\My`, the Personal folder of the certificate manager. Nothing is changed and no private key is read.
- The line it runs (PowerShell): `$c = @(Get-ChildItem -Path Cert:\CurrentUser\My); if ($c.Count -eq 0) { Write-Output 'Your account has no personal certificates.' } else { $c | Sort-Object NotAfter | Select-Object Subject, NotAfter, HasPrivateKey, Thumbprint | Format-Table -AutoSize }`

### computer certificates

Lists the certificates in the personal store of this computer with their expiry date.

- How to type it: `computer certificates`
- Examples: `computer certificates`
- Also understood: `machine certificates`, `local machine certificates`, `certificates of this computer`, `certificates of this pc`
- Safety: Safe. Runs straight away.
- In Windows: Reads the store `Cert:\LocalMachine\My`, the Personal folder of the computer certificate manager. Nothing is changed and no private key is read.
- The line it runs (PowerShell): `$c = @(Get-ChildItem -Path Cert:\LocalMachine\My); if ($c.Count -eq 0) { Write-Output 'This computer has no certificates in its personal store.' } else { $c | Sort-Object NotAfter | Select-Object Subject, NotAfter, HasPrivateKey, Thumbprint | Format-Table -AutoSize }`

### expiring certificates

Lists the personal certificates of your account and of this computer that expire within a number of days or have already expired.

- How to type it: `certificates expiring in <days> days`
- Examples: `certificates expiring in 30 days`
- Also understood: `certificates expiring in <days> days`, `certificates expiring within <days> days`, `certificates that expire in <days> days`, `certificates that expire within <days> days`
- Safety: Safe. Runs straight away.
- In Windows: Reads `Cert:\CurrentUser\My` and `Cert:\LocalMachine\My` and keeps the certificates whose end date is before today plus the number of days. Nothing is changed.
- The line it runs (PowerShell): `$d = (Get-Date).AddDays(<days>); $c = @(Get-ChildItem -Path Cert:\CurrentUser\My, Cert:\LocalMachine\My | Where-Object { $_.NotAfter -le $d }); if ($c.Count -eq 0) { Write-Output 'No personal certificate expires in that period.' } else { $c | Sort-Object NotAfter | Select-Object @{ n = 'Store'; e = { $_.PSParentPath -replace '^.*::', '' } }, Subject, NotAfter, Thumbprint | Format-Table -AutoSize }`

### certificate details

Shows the subject, issuer, validity dates and purposes of one certificate, found by its thumbprint.

- How to type it: `certificate details <thumbprint>`
- Examples: `certificate details 8F43288AD272F3103B6FB1428485EA3014C0BCFE`
- Also understood: `certificate info <thumb>`, `details of certificate <thumb>`, `certificate with thumbprint <thumb>`, `certificate thumbprint <thumb>`
- Safety: Safe. Runs straight away.
- In Windows: Searches every certificate store of your account and of this computer for the thumbprint and prints the first match and the stores that hold it. Spaces in the thumbprint are ignored. Nothing is changed.
- The line it runs (PowerShell): `$t = (<thumb> -replace '[^0-9A-Fa-f]', '').ToUpper(); $c = @(Get-ChildItem -Path Cert:\ -Recurse | Where-Object { $_.Thumbprint -eq $t }); if ($c.Count -eq 0) { Write-Output 'No certificate with that thumbprint was found in the stores of your account or of this computer.' } else { $c | Select-Object -First 1 | Format-List Subject, Issuer, NotBefore, NotAfter, SerialNumber, Thumbprint, HasPrivateKey, @{ n = 'Purposes'; e = { $_.EnhancedKeyUsageList.FriendlyName -join ', ' } }; Write-Output ('Found in: ' + (($c | ForEach-Object { $_.PSParentPath -replace '^.*::', '' }) -join ', ')) }`

### certificate manager

Opens the certificate manager for your own account.

- How to type it: `certificate manager`
- Examples: `certificate manager`
- Also understood: `user certificate manager`, `manage certificates`, `manage user certificates`, `certificates window`
- Safety: Safe. Runs straight away.
- In Windows: Opens the `certmgr.msc` console. A certificate changes only when you act on it in that window.
- The line it runs (cmd): `start certmgr.msc`

### website certificate

Shows who issued the certificate of a website, the names it covers and when it expires.

- How to type it: `website certificate <website name>`
- Examples: `website certificate github.com`, `certificate of microsoft.com`
- Also understood: `site certificate <host>`, `certificate of <host>`, `certificate of website <host>`, `tls certificate of <host>`, `ssl certificate of <host>`, `when does certificate of <host> expire`
- Safety: Safe. Runs straight away.
- In Windows: Opens one TLS 1.2 connection to port 443 of the website, reads the certificate the server presents and closes the connection. No page is requested and nothing is stored. The certificate is shown even when it is expired or not trusted.
- The line it runs (PowerShell): `$h = [string](Write-Output <host>); $t = New-Object System.Net.Sockets.TcpClient; try { $t.Connect($h, 443); $s = New-Object System.Net.Security.SslStream($t.GetStream(), $false, ({ $true } -as [System.Net.Security.RemoteCertificateValidationCallback])); $s.AuthenticateAsClient($h, $null, [System.Security.Authentication.SslProtocols]::Tls12, $false); $c = New-Object System.Security.Cryptography.X509Certificates.X509Certificate2($s.RemoteCertificate); $c | Format-List Subject, Issuer, NotBefore, NotAfter, Thumbprint, @{ n = 'Names'; e = { $_.DnsNameList -join ', ' } }; Write-Output ('Days until it expires: ' + [int]($c.NotAfter - (Get-Date)).TotalDays); $s.Dispose() } catch { Write-Output ('The certificate could not be read: ' + $_.Exception.Message) } finally { $t.Close() }`

## Features

See and switch optional Windows features, and list Store apps and .NET versions.

### enabled features

Lists the optional Windows features that are switched on.

- How to type it: `enabled features`
- Examples: `enabled features`
- Also understood: `enabled windows features`, `windows features enabled`, `optional features enabled`, `features turned on`, `which windows features are on`
- Safety: Safe. Runs straight away.
- In Windows: Reads the optional features from Windows management (`Win32_OptionalFeature`) and keeps those whose state is enabled. Nothing is changed; the list can take a few seconds.
- The line it runs (PowerShell): `Get-CimInstance -ClassName Win32_OptionalFeature | Where-Object { $_.InstallState -eq 1 } | Sort-Object Name | Select-Object Name, Caption | Format-Table -AutoSize`

### feature status

Shows whether the optional Windows features whose name contains a word are enabled.

- How to type it: `feature status <name>`
- Examples: `feature status hyper-v`, `is feature telnet enabled`
- Also understood: `is feature <name> enabled`, `is feature <name> on`, `is windows feature <name> enabled`, `search features <name>`, `search windows features <name>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the optional features from Windows management (`Win32_OptionalFeature`) and shows those whose name or description contains the word. Nothing is changed.
- The line it runs (PowerShell): `$f = @(Get-CimInstance -ClassName Win32_OptionalFeature | Where-Object { $_.Name -like ('*' + <name> + '*') -or $_.Caption -like ('*' + <name> + '*') }); if ($f.Count -eq 0) { Write-Output 'No optional Windows feature has that word in its name.' } else { $f | Sort-Object Name | Select-Object Name, @{ n = 'State'; e = { switch ($_.InstallState) { 1 { 'Enabled' } 2 { 'Disabled' } 3 { 'Absent' } default { 'Unknown' } } } }, Caption | Format-Table -AutoSize }`

### enable feature

Switches on one optional Windows feature, given by its exact feature name.

- How to type it: `enable feature <feature name>`
- Examples: `enable feature TelnetClient`
- Also understood: `enable windows feature <name>`, `turn on feature <name>`, `turn on windows feature <name>`, `add windows feature <name>`
- Safety: **Caution.** Asks yes or no first. This switches on the Windows feature <name> together with every feature it depends on. Windows may download files for it, and many features only start working after a restart.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Enable-WindowsOptionalFeature -Online -All -NoRestart` in an administrator window. The PC is not restarted by this command. Use `feature status` to find the exact feature name.
- The line it runs (PowerShell): `Enable-WindowsOptionalFeature -Online -FeatureName <name> -All -NoRestart | Format-List`

### disable feature

Switches off one optional Windows feature, given by its exact feature name.

- How to type it: `disable feature <feature name>`
- Examples: `disable feature TelnetClient`
- Also understood: `disable windows feature <name>`, `turn off feature <name>`, `turn off windows feature <name>`
- Safety: **Caution.** Asks yes or no first. This switches off the Windows feature <name>. Programs and settings that rely on it stop working, and the change may only be complete after a restart.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Disable-WindowsOptionalFeature -Online -NoRestart` in an administrator window. The PC is not restarted by this command and the feature can be enabled again later.
- The line it runs (PowerShell): `Disable-WindowsOptionalFeature -Online -FeatureName <name> -NoRestart | Format-List`

### windows features window

Opens the classic window "Turn Windows features on or off".

- How to type it: `windows features`
- Examples: `windows features`
- Also understood: `windows features`, `windows features dialog`, `optional features window`, `turn windows features on or off`
- Safety: Safe. Runs straight away.
- In Windows: Starts `optionalfeatures`, the Windows Features window; Windows may ask for administrator permission first. A feature changes only when you tick or clear it there and press OK.
- The line it runs (cmd): `start optionalfeatures`

### store apps

Lists the Microsoft Store (Appx) apps installed for your account with their versions.

- How to type it: `store apps`
- Examples: `store apps`
- Also understood: `installed store apps`, `microsoft store apps`, `appx apps`, `appx packages`, `modern apps`
- Safety: Safe. Runs straight away.
- In Windows: Reads the packages of your account with `Get-AppxPackage` and leaves out shared framework packages. Nothing is changed.
- The line it runs (PowerShell): `Get-AppxPackage | Where-Object { -not $_.IsFramework } | Sort-Object Name | Select-Object Name, Version | Format-Table -AutoSize`

### installed .net versions

Shows the .NET Framework versions of Windows and the modern .NET runtimes, if any are installed.

- How to type it: `.net versions`
- Examples: `.net versions`
- Also understood: `.net versions`, `.net version`, `.net framework version`, `installed dotnet versions`, `which .net is installed`, `framework versions`
- Safety: Safe. Runs straight away.
- In Windows: Reads the .NET Framework entries under `HKLM\SOFTWARE\Microsoft\NET Framework Setup\NDP` in the Registry and, when the `dotnet` program exists, runs `dotnet --list-runtimes`. Nothing is changed.
- The line it runs (PowerShell): `Get-ChildItem -Path 'HKLM:\SOFTWARE\Microsoft\NET Framework Setup\NDP' -Recurse | Where-Object { $_.PSChildName -match '^(v|Full$|Client$)' } | Get-ItemProperty | Where-Object { $_.Version } | Select-Object @{ n = 'Framework'; e = { $_.PSPath -replace '^.*\\NDP\\', '' } }, Version, Release | Format-Table -AutoSize; if (Get-Command dotnet -CommandType Application -ErrorAction SilentlyContinue) { Write-Output 'Modern .NET runtimes:'; dotnet --list-runtimes } else { Write-Output 'No modern .NET runtime (the dotnet program) is installed.' }`

## Services in depth

Inspect one service, find services that did not start, change how a service starts.

### service details

Shows the program path, account, start type, state and description of one service.

- How to type it: `service details <service name>`
- Examples: `service details Spooler`
- Also understood: `service info <name>`, `service path <name>`, `details of service <name>`, `about service <name>`, `which account runs service <name>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the service from Windows management (`Win32_Service`) by its service name or its display name, the information `sc qc` and `sc queryex` show. Nothing is changed.
- The line it runs (PowerShell): `$n = <name>; $s = @(Get-CimInstance -ClassName Win32_Service | Where-Object { $_.Name -eq $n -or $_.DisplayName -eq $n }); if ($s.Count -eq 0) { Write-Output 'No service has exactly that name or display name.' } else { $s | Format-List Name, DisplayName, State, StartMode, DelayedAutoStart, StartName, PathName, ProcessId, Description }`

### stopped automatic services

Lists the services that are set to start with Windows but are not running now.

- How to type it: `stopped automatic services`
- Examples: `stopped automatic services`
- Also understood: `automatic services not running`, `failed services`, `which services failed to start`, `which automatic services are stopped`
- Safety: Safe. Runs straight away.
- In Windows: Reads the services from Windows management (`Win32_Service`) and keeps those with start type Auto whose state is not Running, with their last exit code. Some services stop by design once their work is done, so an entry is not always a fault.
- The line it runs (PowerShell): `$s = @(Get-CimInstance -ClassName Win32_Service | Where-Object { $_.StartMode -eq 'Auto' -and $_.State -ne 'Running' }); if ($s.Count -eq 0) { Write-Output 'Every automatic service is running.' } else { $s | Sort-Object Name | Select-Object Name, DisplayName, State, ExitCode | Format-Table -AutoSize }`

### service automatic start

Sets one service to start by itself every time Windows starts.

- How to type it: `change service <service name> to automatic`
- Examples: `change service Spooler to automatic`
- Also understood: `change service <name> to automatic`, `switch service <name> to automatic`, `change start type of service <name> to automatic`, `automatic start for service <name>`, `service <name> start automatically`
- Safety: **Caution.** Asks yes or no first. This makes the <name> service start by itself every time Windows starts. It then uses memory and processor time in every session until its start type is changed back.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Finds the service by its exact service name or display name and runs `Set-Service -StartupType Automatic`, the same as `sc config <name> start= auto`, and then shows the service. The service is not started now; only its start type changes.
- The line it runs (PowerShell): `$n = <name>; $s = @(Get-Service | Where-Object { $_.Name -eq $n -or $_.DisplayName -eq $n }); if ($s.Count -ne 1) { Write-Output 'No single service has exactly that name or display name. Nothing was changed.' } else { Set-Service -Name $s[0].Name -StartupType Automatic; Get-Service -Name $s[0].Name | Select-Object Name, DisplayName, Status, StartType | Format-Table -AutoSize }`

### service manual start

Sets one service to start only when Windows, a program or a person asks for it.

- How to type it: `change service <service name> to manual`
- Examples: `change service Spooler to manual`
- Also understood: `change service <name> to manual`, `switch service <name> to manual`, `change start type of service <name> to manual`, `manual start for service <name>`, `service <name> start manually`
- Safety: **Caution.** Asks yes or no first. This sets the <name> service to start only on request instead of with Windows. Anything that expects it to be running straight after sign-in may fail until the service is started.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Finds the service by its exact service name or display name and runs `Set-Service -StartupType Manual`, the same as `sc config <name> start= demand`, and then shows the service. A running service keeps running; only its start type changes.
- The line it runs (PowerShell): `$n = <name>; $s = @(Get-Service | Where-Object { $_.Name -eq $n -or $_.DisplayName -eq $n }); if ($s.Count -ne 1) { Write-Output 'No single service has exactly that name or display name. Nothing was changed.' } else { Set-Service -Name $s[0].Name -StartupType Manual; Get-Service -Name $s[0].Name | Select-Object Name, DisplayName, Status, StartType | Format-Table -AutoSize }`

### disable service

Sets one service to disabled so that nothing can start it.

- How to type it: `disable service <service name>`
- Examples: `disable service Fax`
- Also understood: `change service <name> to disabled`, `switch service <name> to disabled`, `change start type of service <name> to disabled`, `prevent service <name> from starting`
- Safety: **Caution.** Asks yes or no first. This blocks the <name> service from being started by Windows or by any program. Features that depend on it fail until the start type is set back; a copy that is running now is not stopped.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Finds the service by its exact service name or display name and runs `Set-Service -StartupType Disabled`, the same as `sc config <name> start= disabled`, and then shows the service. It is undone with `change service <name> to manual` or `change service <name> to automatic`.
- The line it runs (PowerShell): `$n = <name>; $s = @(Get-Service | Where-Object { $_.Name -eq $n -or $_.DisplayName -eq $n }); if ($s.Count -ne 1) { Write-Output 'No single service has exactly that name or display name. Nothing was changed.' } else { Set-Service -Name $s[0].Name -StartupType Disabled; Get-Service -Name $s[0].Name | Select-Object Name, DisplayName, Status, StartType | Format-Table -AutoSize }`

### service dependencies

Shows which services one service needs and which services need it.

- How to type it: `service dependencies <service name>`
- Examples: `service dependencies Spooler`
- Also understood: `dependencies of service <name>`, `what does service <name> need`, `what depends on service <name>`, `what needs service <name>`
- Safety: Safe. Runs straight away.
- In Windows: Finds the service by its service name or display name with `Get-Service` and prints its ServicesDependedOn and DependentServices lists, the information on the Dependencies tab of the Services console. Nothing is changed.
- The line it runs (PowerShell): `$n = <name>; $s = Get-Service | Where-Object { $_.Name -eq $n -or $_.DisplayName -eq $n } | Select-Object -First 1; if (-not $s) { Write-Output 'No service has exactly that name or display name.'; exit 1 }; Write-Output ('The ' + $s.Name + ' service needs these services:'); $s.ServicesDependedOn | Select-Object Name, DisplayName, Status | Format-Table -AutoSize; Write-Output ('These services need the ' + $s.Name + ' service:'); $s.DependentServices | Select-Object Name, DisplayName, Status | Format-Table -AutoSize`

## File tools

Compare folders, inspect links, permissions and signatures, change file marks.

### compare folders

Compares two folders, including their subfolders, by file name and size and lists the files that are missing or have a different size on one side.

- How to type it: `compare folders <first> and <second>`
- Examples: `compare folders Reports and Backup`
- Also understood: `compare folder <first> with <second>`, `compare folder <first> and <second>`, `folder differences <first> and <second>`, `differences between folders <first> and <second>`
- Safety: Safe. Runs straight away.
- In Windows: Lists the files of both folders with `Get-ChildItem -Recurse` and compares relative names and sizes with `Compare-Object`. File content is not read, so two files of equal size count as the same here.
- The line it runs (PowerShell): `$p = (Resolve-Path -LiteralPath <first>).Path.TrimEnd('\'); $q = (Resolve-Path -LiteralPath <second>).Path.TrimEnd('\'); $a = @(Get-ChildItem -LiteralPath $p -File -Recurse -Force -ErrorAction SilentlyContinue | ForEach-Object { [pscustomobject]@{ File = $_.FullName.Substring($p.Length + 1); Size = $_.Length } }); $b = @(Get-ChildItem -LiteralPath $q -File -Recurse -Force -ErrorAction SilentlyContinue | ForEach-Object { [pscustomobject]@{ File = $_.FullName.Substring($q.Length + 1); Size = $_.Length } }); if ($a.Count -eq 0 -or $b.Count -eq 0) { 'Files in the first folder: ' + $a.Count; 'Files in the second folder: ' + $b.Count; 'At least one folder holds no files, so there is nothing to compare line by line.' } else { $d = @(Compare-Object -ReferenceObject $a -DifferenceObject $b -Property File, Size | Sort-Object File | Select-Object File, Size, @{ n = 'Found in'; e = { if ($_.SideIndicator -eq '<=') { 'first folder' } else { 'second folder' } } }); if ($d.Count -eq 0) { 'Both folders hold the same ' + $a.Count + ' files with the same sizes.' } else { $d | Format-Table -AutoSize } }`

### file details

Shows the attributes, size and the created, modified and last-opened times of a file or folder.

- How to type it: `file details <file or folder>`
- Examples: `file details report.docx`
- Also understood: `details of <file>`, `attributes of <file>`, `file attributes <file>`, `properties of <file>`, `file dates <file>`, `dates of <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the item with `Get-Item -Force`, so hidden and system items are shown as well. Attributes include ReadOnly, Hidden, System, Archive and ReparsePoint (a link).
- The line it runs (PowerShell): `Get-Item -LiteralPath <file> -Force | Format-List FullName, Attributes, Length, CreationTime, LastWriteTime, LastAccessTime`

### mark read-only

Marks a file as read-only so that programs do not overwrite it by accident.

- How to type it: `mark <file> as read-only`
- Examples: `mark contract.docx as read-only`
- Also understood: `mark <file> as read-only`, `mark <file> as read only`, `mark file <file> as read-only`, `mark file <file> as read only`, `protect <file> from changes`, `read-only on <file>`, `turn on read-only for <file>`
- Safety: **Caution.** Asks yes or no first. This marks <file> as read-only. Programs will refuse to save changes to it or will ask for another name until the mark is cleared again; the content itself is not changed.
- In Windows: Runs `attrib +R` on the file. The mark is a convenience, not a security measure: anyone who may change the file may also clear the mark.
- The line it runs (cmd): `attrib +R <file>`

### clear read-only

Clears the read-only mark of a file so that it can be changed and saved again.

- How to type it: `clear read-only on <file>`
- Examples: `clear read-only on contract.docx`
- Also understood: `clear read only on <file>`, `mark <file> as writable`, `unprotect <file>`, `allow changes to <file>`, `read-only off <file>`, `turn off read-only for <file>`
- Safety: **Caution.** Asks yes or no first. This clears the read-only mark of <file>, so any program can overwrite or change it from now on. Clear it only when the file was protected by mistake or must be edited.
- In Windows: Runs `attrib -R` on the file.
- The line it runs (cmd): `attrib -R <file>`

### hide file

Hides a file or folder from File Explorer and from ordinary listings.

- How to type it: `hide file <file or folder>`
- Examples: `hide file notes.txt`
- Also understood: `hide folder <file>`, `hide <file>`, `mark <file> as hidden`
- Safety: **Caution.** Asks yes or no first. This hides <file> from File Explorer and from ordinary listings. It is not deleted and not protected: anyone who turns on hidden items can still see and open it.
- In Windows: Runs `attrib +H` on the item. It stays where it is and opens normally when its name is typed.
- The line it runs (cmd): `attrib +H <file>`

### unhide file

Makes a hidden file or folder visible again.

- How to type it: `unhide file <file or folder>`
- Examples: `unhide file notes.txt`
- Also understood: `unhide folder <file>`, `unhide <file>`, `mark <file> as visible`, `reveal <file>`
- Safety: **Caution.** Asks yes or no first. This makes <file> visible again in File Explorer and ordinary listings. Items that Windows itself keeps hidden are usually hidden for a reason and are best left alone.
- In Windows: Runs `attrib -H` on the item. Windows refuses when the item also carries the System mark.
- The line it runs (cmd): `attrib -H <file>`

### create link

Creates a symbolic link: a second name that leads to an existing file or folder without copying it. Windows asks for administrator permission.

- How to type it: `create link <new link> to <existing file or folder>`
- Examples: `create link current to release-2.4`
- Also understood: `create symbolic link <link> to <target>`, `symbolic link <link> to <target>`, `symlink <link> to <target>`, `new link <link> pointing to <target>`
- Safety: **Caution.** Asks yes or no first. This creates a symbolic link at <link> that points to <target>. Programs that follow the link change the real item, and the link breaks if <target> is moved or renamed.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `New-Item -ItemType SymbolicLink` in an administrator window; it is the same kind of link that `mklink` and `mklink /D` create. Windows allows symbolic links only to administrators, or to everyone when Developer Mode is switched on. An existing item is never replaced.
- The line it runs (PowerShell): `New-Item -ItemType SymbolicLink -Path <link> -Target <target> | Format-List FullName, LinkType, Target`

### link target

Shows whether a file or folder is a symbolic link or junction and where it points.

- How to type it: `link target of <file or folder>`
- Examples: `link target of current`
- Also understood: `target of link <file>`, `what does <file> point to`, `what does link <file> point to`, `is <file> a link`
- Safety: Safe. Runs straight away.
- In Windows: Reads the `LinkType` and `Target` of the item with `Get-Item -Force`. Shortcut files (.lnk) are ordinary files and are not followed.
- The line it runs (PowerShell): `$i = Get-Item -LiteralPath <file> -Force; if ($i.LinkType) { $i | Format-List FullName, LinkType, Target } else { $i.FullName + ' is an ordinary item, not a symbolic link or junction.' }`

### permissions of

Shows the owner of a file or folder and who is allowed or denied which kind of access to it.

- How to type it: `permissions of <file or folder>`
- Examples: `permissions of payroll.xlsx`
- Also understood: `permissions on <target>`, `permissions for <target>`, `file permissions <target>`, `access rights of <target>`, `owner of <target>`, `who owns <target>`, `who can access <target>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the access control list with `Get-Acl`, the same information that `icacls` prints. Nothing is changed.
- The line it runs (PowerShell): `$a = Get-Acl -LiteralPath <target>; 'Owner: ' + $a.Owner; $a.Access | Select-Object IdentityReference, AccessControlType, FileSystemRights, IsInherited | Format-Table -AutoSize`

### newest files

Lists the 20 most recently changed files in a folder and its subfolders. Type a dot for the current folder.

- How to type it: `newest files in <folder>`
- Examples: `newest files in Downloads`
- Also understood: `latest files in <folder>`, `recent files in <folder>`, `recently changed files in <folder>`, `last modified files in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Lists the files with `Get-ChildItem -Recurse` and sorts them by their last-modified time, newest first.
- The line it runs (PowerShell): `Get-ChildItem -LiteralPath <folder> -File -Recurse -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 20 LastWriteTime, Length, FullName | Format-Table -AutoSize`

### duplicate files

Finds files with exactly the same content in a folder and its subfolders and lists them in sets. Nothing is deleted.

- How to type it: `duplicate files in <folder>`
- Examples: `duplicate files in Pictures`
- Also understood: `duplicates in <folder>`, `identical files in <folder>`, `repeated files in <folder>`, `files with same content in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Groups the files by size first, then compares the SHA-256 value from `Get-FileHash` of files that share a size. Empty files are left out. Large folders take time because the files must be read.
- The line it runs (PowerShell): `$g = @(Get-ChildItem -LiteralPath <folder> -File -Recurse -ErrorAction SilentlyContinue | Where-Object { $_.Length -gt 0 } | Group-Object Length | Where-Object { $_.Count -gt 1 } | ForEach-Object { $_.Group } | Get-FileHash -Algorithm SHA256 -ErrorAction SilentlyContinue | Group-Object Hash | Where-Object { $_.Count -gt 1 }); if ($g.Count -eq 0) { 'No files with the same content were found.' } else { $n = 0; $g | ForEach-Object { $n++; $s = $n; $_.Group | ForEach-Object { [pscustomobject]@{ Set = $s; File = $_.Path } } } | Format-Table -AutoSize }`

### preview rename

Shows what replacing a piece of text in the file names of a folder would do. It is a preview only: no file is renamed.

- How to type it: `preview rename <old text> to <new text> in <folder>`
- Examples: `preview rename IMG to Holiday in Pictures`
- Also understood: `preview renaming <old> to <new> in <folder>`, `test rename <old> to <new> in <folder>`, `what would renaming <old> to <new> do in <folder>`, `bulk rename preview <old> to <new> in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Lists the files directly inside the folder whose names contain the old text, with the name each one would get. Upper and lower case must match. Subfolders are not included.
- The line it runs (PowerShell): `$o = <old>; $n = <new>; $m = @(Get-ChildItem -LiteralPath <folder> -File | Where-Object { $_.Name.Contains($o) }); if ($m.Count -eq 0) { 'No file name in this folder contains that text.' } else { $m | Select-Object @{ n = 'Current name'; e = { $_.Name } }, @{ n = 'Name after renaming'; e = { $_.Name.Replace($o, $n) } } | Format-Table -AutoSize; 'Preview only. Nothing was renamed.' }`

### signature of

Shows whether a program or script file carries a valid digital signature and who signed it.

- How to type it: `signature of <file>`
- Examples: `signature of setup.exe`
- Also understood: `digital signature of <file>`, `check signature of <file>`, `is <file> signed`, `who signed <file>`, `publisher of <file>`
- Safety: Safe. Runs straight away.
- In Windows: Checks the Authenticode signature with `Get-AuthenticodeSignature`. Status Valid means the file is unchanged since the named publisher signed it; NotSigned means it carries no signature.
- The line it runs (PowerShell): `$s = Get-AuthenticodeSignature -LiteralPath <file>; [pscustomobject]@{ Status = $s.Status; Detail = $s.StatusMessage; 'Signed by' = $s.SignerCertificate.Subject; 'Certificate valid until' = $s.SignerCertificate.NotAfter } | Format-List`

### unblock file

Removes the mark Windows puts on a file that was downloaded from the internet, so it opens without the security warning.

- How to type it: `unblock file <file>`
- Examples: `unblock file tool.zip`
- Also understood: `unblock download <file>`, `unblock downloaded file <file>`, `trust downloaded file <file>`, `clear download mark of <file>`
- Safety: **Caution.** Asks yes or no first. This removes the downloaded-from-the-internet mark from <file>, so Windows stops warning before it is opened or run. Do it only for a file whose source you trust.
- In Windows: Runs `Unblock-File`, the same as ticking Unblock in the Properties window of the file. Unblock a .zip before unpacking it, otherwise every unpacked file carries the mark.
- The line it runs (PowerShell): `Unblock-File -LiteralPath <file>`

## CSV, JSON and XML data

Sort, filter and total CSV files, read JSON, check XML and find a file's encoding.

### csv sorted by

Shows a CSV file as a table with its rows sorted by one column. The file itself is not changed.

- How to type it: `csv <file> sorted by <column>`
- Examples: `csv sales.csv sorted by Region`
- Also understood: `csv <file> sorted by <column>`, `csv <file> ordered by <column>`, `csv table <file> sorted by <column>`, `csv sort <file> by <column>`, `order csv <file> by <column>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file with `Import-Csv` and sorts with `Sort-Object`. Values are compared as text, so 10 comes before 9; for totals of a numeric column use `csv total of`.
- The line it runs (PowerShell): `Import-Csv -LiteralPath <file> | Sort-Object -Property <column> | Format-Table -AutoSize`

### csv rows where

Shows only the rows of a CSV file in which one column has exactly the value you name. Upper and lower case are treated the same.

- How to type it: `csv rows of <file> where <column> is <value>`
- Examples: `csv rows of sales.csv where Region is North`
- Also understood: `csv rows of <file> where <column> is <value>`, `csv rows in <file> where <column> is <value>`, `csv rows of <file> where <column> equals <value>`, `csv <file> where <column> is <value>`, `csv <file> where <column> equals <value>`, `csv filter <file> where <column> is <value>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file with `Import-Csv` and keeps the matching rows with `Where-Object`. The file itself is not changed.
- The line it runs (PowerShell): `$c = <column>; $v = <value>; $r = @(Import-Csv -LiteralPath <file> | Where-Object { $_.$c -eq $v }); if ($r.Count -eq 0) { 'No row has that value in that column.' } else { $r | Format-Table -AutoSize; 'Rows: ' + $r.Count }`

### csv total of

Adds up one numeric column of a CSV file and also shows its average, smallest and largest value.

- How to type it: `csv total of <column> in <file>`
- Examples: `csv total of Amount in sales.csv`
- Also understood: `csv sum of <column> in <file>`, `csv average of <column> in <file>`, `csv statistics of <column> in <file>`, `csv minimum and maximum of <column> in <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file with `Import-Csv` and measures the column with `Measure-Object -Sum -Average -Minimum -Maximum`. Windows reports an error when a value in the column is not a number.
- The line it runs (PowerShell): `$c = <column>; Import-Csv -LiteralPath <file> | Measure-Object -Property $c -Sum -Average -Minimum -Maximum | Format-List Count, Sum, Average, Minimum, Maximum`

### json to csv

Prints a JSON file that holds a list of records as CSV text. No file is written.

- How to type it: `json to csv <file>`
- Examples: `json to csv customers.json`
- Also understood: `json <file> to csv`, `json <file> as csv`, `csv from json <file>`, `csv of json <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file with `ConvertFrom-Json` and prints the records with `ConvertTo-Csv`. The columns come from the first record; nested objects appear only as a type name.
- The line it runs (PowerShell): `Get-Content -Raw -Encoding UTF8 -LiteralPath <file> | ConvertFrom-Json | ForEach-Object { $_ } | ConvertTo-Csv -NoTypeInformation`

### json value

Reads one property from a JSON file. Use dots for a property inside another one, for example database.port.

- How to type it: `json value <property> in <file>`
- Examples: `json value version in package.json`
- Also understood: `json property <property> of <file>`, `json property <property> in <file>`, `json field <property> of <file>`, `json read <property> from <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file with `ConvertFrom-Json` and follows the property names one after another. A value that is itself an object or a list is printed as JSON.
- The line it runs (PowerShell): `$o = Get-Content -Raw -Encoding UTF8 -LiteralPath <file> | ConvertFrom-Json; foreach ($k in (<property>).Split('.')) { if ($null -ne $o) { $o = $o.$k } }; if ($null -eq $o) { 'That property was not found or it is empty.' } elseif ($o -is [string] -or $o -is [valuetype]) { $o } else { ConvertTo-Json -InputObject $o -Depth 100 }`

### check xml

Checks whether a file is well-formed XML and reports the first problem with its line number if it is not.

- How to type it: `check xml <file>`
- Examples: `check xml config.xml`
- Also understood: `validate xml <file>`, `is <file> valid xml`, `xml check <file>`, `test xml <file>`
- Safety: Safe. Runs straight away.
- In Windows: Loads the file into a .NET `XmlDocument`. External references inside the file are not fetched. The check covers the XML rules only, not a schema.
- The line it runs (PowerShell): `try { $x = New-Object System.Xml.XmlDocument; $x.XmlResolver = $null; $x.Load(<file>); 'Well-formed XML. Root element: ' + $x.DocumentElement.Name } catch { 'Not well-formed XML: ' + $_.Exception.Message }`

### encoding of

Shows which text encoding a file uses, judged by its byte-order mark and by whether its bytes are valid UTF-8.

- How to type it: `encoding of <file>`
- Examples: `encoding of notes.txt`
- Also understood: `file encoding <file>`, `file encoding of <file>`, `text encoding of <file>`, `byte order mark of <file>`, `bom of <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file and looks at its first bytes for a byte-order mark; without one it tests whether the content is valid UTF-8. A file without a mark that is not UTF-8 is reported as probably ANSI, which is a judgement, not a certainty.
- The line it runs (PowerShell): `$b = [IO.File]::ReadAllBytes(<file>); $h = (($b | Select-Object -First 4 | ForEach-Object { $_.ToString('X2') }) -join ' '); if ($b.Length -eq 0) { 'The file is empty.' } elseif ($h.StartsWith('EF BB BF')) { 'UTF-8 with a byte-order mark.' } elseif ($h.StartsWith('FF FE 00 00')) { 'UTF-32, little-endian, with a byte-order mark.' } elseif ($h.StartsWith('00 00 FE FF')) { 'UTF-32, big-endian, with a byte-order mark.' } elseif ($h.StartsWith('FF FE')) { 'UTF-16, little-endian, with a byte-order mark (called Unicode in Windows).' } elseif ($h.StartsWith('FE FF')) { 'UTF-16, big-endian, with a byte-order mark.' } else { try { $s = (New-Object System.Text.UTF8Encoding($false, $true)).GetString($b); if ($s.Length -ne $b.Length) { 'UTF-8 without a byte-order mark.' } else { 'Plain ASCII text without a byte-order mark (valid as UTF-8 and as ANSI).' } } catch { 'No byte-order mark and not valid UTF-8: probably ANSI (a Windows code page) or a binary file.' } }`

### lines matching

Shows the lines of one file that match a regular expression, each with its line number.

- How to type it: `lines matching <pattern> in <file>`
- Examples: `lines matching error|failed in server.log`
- Also understood: `lines that match <pattern> in <file>`, `regex <pattern> in <file>`, `regex search <pattern> in <file>`, `grep <pattern> in <file>`
- Safety: Safe. Runs straight away.
- In Windows: Searches the file with `Select-String`, which reads the pattern as a regular expression and ignores upper and lower case. For a plain word or sentence in many files use `find text`.
- The line it runs (PowerShell): `$m = @(Select-String -LiteralPath <file> -Pattern <pattern>); if ($m.Count -eq 0) { 'No line matches.' } else { $m | ForEach-Object { ([string]$_.LineNumber).PadLeft(5) + '  ' + $_.Line }; 'Matching lines: ' + $m.Count }`

## Calculators and converters

Percentage change, units, number bases, URL encoding, passwords and Unix time.

### percentage change

Works out by how many percent a number rose or fell, for example from 80 to 100 is a rise of 25 percent.

- How to type it: `percentage change from <old> to <new>`
- Examples: `percentage change from 80 to 100`
- Also understood: `percent change from <old> to <new>`, `change in percent from <old> to <new>`, `growth from <old> to <new>`, `how many percent from <old> to <new>`
- Safety: Safe. Runs straight away.
- In Windows: Calculates (new - old) / old * 100 and rounds to two decimal places. A negative result is a fall.
- The line it runs (PowerShell): `[string][math]::Round(((<new>) - (<old>)) / (<old>) * 100, 2) + ' percent'`

### convert units

Converts a measurement between units of length, weight, volume or data size, for example 10 km to miles or 500 mb to gb.

- How to type it: `convert <number and unit> to <unit>`
- Examples: `convert 10 km to miles`, `convert 500 mb to gb`
- Also understood: `convert <amount> to <unit>`, `convert <amount> into <unit>`, `unit conversion <amount> to <unit>`, `units <amount> to <unit>`, `how many <unit> is <amount>`, `how many <unit> are <amount>`
- Safety: Safe. Runs straight away.
- In Windows: Multiplies by fixed conversion factors. Known units: mm, cm, m, km, inch, ft, yd, mile; g, kg, tonnes, oz, lb; ml, l, gallons (US), ukgallons; bytes, kb, mb, gb, tb (steps of 1024). Temperatures have their own commands.
- The line it runs (PowerShell): `$a = (<amount>).Trim(); $t = (<unit>).Trim(); $m = [regex]::Match($a, '^([0-9]+(\.[0-9]+)?) *([a-zA-Z]+)$'); $u = @{ mm = 'length', 0.001; cm = 'length', 0.01; m = 'length', 1; km = 'length', 1000; inch = 'length', 0.0254; inches = 'length', 0.0254; ft = 'length', 0.3048; foot = 'length', 0.3048; feet = 'length', 0.3048; yd = 'length', 0.9144; yards = 'length', 0.9144; mile = 'length', 1609.344; miles = 'length', 1609.344; g = 'weight', 0.001; kg = 'weight', 1; tonnes = 'weight', 1000; oz = 'weight', 0.028349523125; ounces = 'weight', 0.028349523125; lb = 'weight', 0.45359237; lbs = 'weight', 0.45359237; pounds = 'weight', 0.45359237; ml = 'volume', 0.001; l = 'volume', 1; litres = 'volume', 1; liters = 'volume', 1; gallons = 'volume', 3.785411784; usgallons = 'volume', 3.785411784; ukgallons = 'volume', 4.54609; bytes = 'data', 1; kb = 'data', 1024; mb = 'data', 1048576; gb = 'data', 1073741824; tb = 'data', 1099511627776 }; if (-not $m.Success) { 'Type a number followed by a unit, for example: convert 10 km to miles' } else { $f = $u[$m.Groups[3].Value]; $g = $u[$t]; if ($null -eq $f -or $null -eq $g) { 'Unknown unit. Known units: ' + (($u.Keys | Sort-Object) -join ', ') } elseif ($f[0] -ne $g[0]) { 'These units measure different things (' + $f[0] + ' and ' + $g[0] + '), so one cannot be converted into the other.' } else { $m.Groups[1].Value + ' ' + $m.Groups[3].Value + ' = ' + [math]::Round([double]$m.Groups[1].Value * $f[1] / $g[1], 4) + ' ' + $t } }`

### number bases

Shows a whole number in binary, hexadecimal and octal.

- How to type it: `number bases of <number>`
- Examples: `binary of 255`, `decimal 4096 to hex`
- Also understood: `binary of <value>`, `hex of <value>`, `hexadecimal of <value>`, `octal of <value>`, `decimal <value> to binary`, `decimal <value> to hex`, `decimal <value> to hexadecimal`
- Safety: Safe. Runs straight away.
- In Windows: Converts the number with `[Convert]::ToString` to base 2, 16 and 8. Whole numbers of up to nine digits are accepted.
- The line it runs (PowerShell): `[pscustomobject]@{ Decimal = <value>; Binary = [Convert]::ToString(<value>, 2); Hexadecimal = [Convert]::ToString(<value>, 16).ToUpper(); Octal = [Convert]::ToString(<value>, 8) } | Format-List`

### url encode

Converts text so that it can be placed safely inside a web address, for example a space becomes %20.

- How to type it: `url encode <text>`
- Examples: `url encode monthly report`
- Also understood: `encode url <text>`, `encode <text> for url`, `percent encode <text>`, `url escape <text>`
- Safety: Safe. Runs straight away.
- In Windows: Uses `[uri]::EscapeDataString`, which encodes every character that has a special meaning in a web address, including / ? & and =.
- The line it runs (PowerShell): `[uri]::EscapeDataString(<text>)`

### url decode

Converts URL-encoded text back to readable text, for example %20 becomes a space.

- How to type it: `url decode <text>`
- Examples: `url decode monthly%20report`
- Also understood: `decode url <text>`, `decode <text> from url`, `percent decode <text>`, `url unescape <text>`
- Safety: Safe. Runs straight away.
- In Windows: Uses `[uri]::UnescapeDataString`. A plus sign is left as it is.
- The line it runs (PowerShell): `[uri]::UnescapeDataString(<text>)`

### random password

Prints a new random password of the length you choose, from 8 to 128 characters. It is shown once and stored nowhere.

- How to type it: `random password <length>`
- Examples: `random password 16`
- Also understood: `new password of <length> characters`, `generate password <length>`, `generate password of <length> characters`, `strong password <length>`
- Safety: Safe. Runs straight away.
- In Windows: Draws characters with the Windows cryptographic random generator from letters, digits and signs, leaving out look-alikes such as 0 and O or 1 and l. The password stays visible on the screen until it scrolls away or the screen is cleared.
- The line it runs (PowerShell): `$n = <length>; if ($n -lt 8 -or $n -gt 128) { 'Choose a length from 8 to 128 characters.' } else { $c = 'ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789#$*+-=?@'; $b = New-Object byte[] $n; $r = [Security.Cryptography.RandomNumberGenerator]::Create(); $r.GetBytes($b); -join ($b | ForEach-Object { $c[$_ % $c.Length] }) }`

### unix time to date

Converts a Unix timestamp in seconds to the date and time of this PC and to UTC.

- How to type it: `unix time <seconds>`
- Examples: `unix time 1765432800`
- Also understood: `unix time <seconds>`, `unix timestamp <seconds>`, `unix time <seconds> to date`, `unix timestamp <seconds> to date`, `when is unix time <seconds>`, `epoch <seconds> to date`
- Safety: Safe. Runs straight away.
- In Windows: Uses `[DateTimeOffset]::FromUnixTimeSeconds`. A timestamp in milliseconds (13 digits) must be divided by 1000 first.
- The line it runs (PowerShell): `$d = [DateTimeOffset]::FromUnixTimeSeconds(<seconds>); [pscustomobject]@{ 'Local time' = $d.LocalDateTime.ToString('dddd, d MMMM yyyy, HH:mm:ss'); 'UTC' = $d.UtcDateTime.ToString('dddd, d MMMM yyyy, HH:mm:ss') } | Format-List`

## System reports

Save reports about this PC to Documents and show activation and install date.

### system report

Saves the full Windows system summary (hardware, Windows version, memory, network cards, installed fixes) to a dated text file in Documents.

- How to type it: `system report`
- Examples: `system report`
- Also understood: `save system report`, `system summary report`, `system summary to file`, `complete system report`, `pc report`
- Safety: Safe. Runs straight away.
- In Windows: Runs `systeminfo`, which takes a few seconds to collect its data. The result is written with `Out-File` to a new file whose name carries the date and time; if that name is already taken, nothing is written.
- The line it runs (PowerShell): `$f = Join-Path ([Environment]::GetFolderPath('MyDocuments')) ('pc-report-system-' + (Get-Date -Format 'yyyy-MM-dd-HHmmss') + '.txt'); if (Test-Path -LiteralPath $f) { 'Not saved: ' + $f + ' already exists. Wait a second and try again.' } else { systeminfo | Out-File -LiteralPath $f -Encoding utf8 -Width 300; 'Saved: ' + $f }`

### installed programs report

Saves the list of installed desktop programs with version and publisher to a dated text file in Documents.

- How to type it: `installed programs report`
- Examples: `installed programs report`
- Also understood: `save installed programs`, `installed programs to file`, `programs report`, `software report`, `installed software report`
- Safety: Safe. Runs straight away.
- In Windows: Reads the Uninstall entries of the Registry for all users and for your account, the same entries that Programs and Features shows. Apps from the Microsoft Store are not part of this list. The result is written with `Out-File` to a new file whose name carries the date and time; if that name is already taken, nothing is written.
- The line it runs (PowerShell): `$f = Join-Path ([Environment]::GetFolderPath('MyDocuments')) ('pc-report-programs-' + (Get-Date -Format 'yyyy-MM-dd-HHmmss') + '.txt'); if (Test-Path -LiteralPath $f) { 'Not saved: ' + $f + ' already exists. Wait a second and try again.' } else { Get-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName } | Sort-Object DisplayName -Unique | Select-Object DisplayName, DisplayVersion, Publisher | Format-Table -AutoSize | Out-File -LiteralPath $f -Encoding utf8 -Width 300; 'Saved: ' + $f }`

### network report

Saves the full network configuration (addresses, DNS servers, gateways and network adapters) to a dated text file in Documents.

- How to type it: `network report`
- Examples: `network report`
- Also understood: `save network report`, `network configuration report`, `network configuration to file`, `ip configuration report`
- Safety: Safe. Runs straight away.
- In Windows: Runs `ipconfig /all` and adds the adapter list from `Get-NetAdapter`. The file contains the MAC addresses and IP addresses of this PC. The result is written with `Out-File` to a new file whose name carries the date and time; if that name is already taken, nothing is written.
- The line it runs (PowerShell): `$f = Join-Path ([Environment]::GetFolderPath('MyDocuments')) ('pc-report-network-' + (Get-Date -Format 'yyyy-MM-dd-HHmmss') + '.txt'); if (Test-Path -LiteralPath $f) { 'Not saved: ' + $f + ' already exists. Wait a second and try again.' } else { $(ipconfig /all; Get-NetAdapter | Sort-Object Name | Format-Table -AutoSize Name, InterfaceDescription, Status, LinkSpeed, MacAddress) | Out-File -LiteralPath $f -Encoding utf8 -Width 300; 'Saved: ' + $f }`

### wifi report

Asks Windows to build its Wi-Fi history report for the last three days: connections, disconnections and errors, as a web page.

- How to type it: `wifi report`
- Examples: `wifi report`
- Also understood: `wi-fi report`, `wireless report`, `wlan report`, `wifi history report`, `wifi connection report`
- Safety: **Caution.** Asks yes or no first. This asks Windows for a Wi-Fi history report of the last three days. It replaces the previous wlan-report-latest.html, and the report names the networks this PC used and when.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `netsh wlan show wlanreport` in an administrator window. Windows writes the report to C:\ProgramData\Microsoft\Windows\WlanReport\wlan-report-latest.html and prints that path.
- The line it runs (cmd): `netsh wlan show wlanreport`

### activation status

Shows the Windows licence: edition, licence channel, part of the product key and whether Windows is activated permanently.

- How to type it: `activation status`
- Examples: `activation status`
- Also understood: `windows activation`, `windows activation status`, `is windows activated`, `windows licence`, `windows license`, `licence status`, `license status`
- Safety: Safe. Runs straight away.
- In Windows: Runs the Windows licensing script twice through `cscript`: `slmgr.vbs /dli` for the licence details and `slmgr.vbs /xpr` for the activation state. Only the last five characters of the product key are shown. Nothing is changed.
- The line it runs (cmd): `cscript //nologo %SystemRoot%\System32\slmgr.vbs /dli & cscript //nologo %SystemRoot%\System32\slmgr.vbs /xpr`

### windows install date

Shows when this copy of Windows was installed, with its edition, version and build, and how many days ago that was.

- How to type it: `windows install date`
- Examples: `windows install date`
- Also understood: `windows installation date`, `when was windows installed`, `installation date of windows`, `windows age`, `how old is this windows`
- Safety: Safe. Runs straight away.
- In Windows: Reads `Win32_OperatingSystem` with `Get-CimInstance`. After a large feature update Windows records the date of that update as the installation date.
- The line it runs (PowerShell): `$o = Get-CimInstance Win32_OperatingSystem; [pscustomobject]@{ Edition = $o.Caption; Version = $o.Version; Build = $o.BuildNumber; 'Installed on' = $o.InstallDate.ToString('dddd, d MMMM yyyy, HH:mm'); 'Days since installation' = ((Get-Date) - $o.InstallDate).Days } | Format-List`

## Docker containers

See containers and images, read logs, start, stop and remove containers.

### running containers

Lists the Docker containers that are running now, with their image, uptime and published ports.

- How to type it: `running containers`
- Examples: `running containers`
- Also understood: `containers running`, `active containers`, `containers`, `container list`, `which containers are running`
- Safety: Safe. Runs straight away.
- In Windows: Runs `docker ps`.
- The line it runs (cmd): `docker ps`
- Needs `docker` to be installed.

### all containers

Lists every Docker container on this PC, including the stopped ones, with its state.

- How to type it: `all containers`
- Examples: `all containers`
- Also understood: `every container`, `containers including stopped`, `running and stopped containers`, `stopped containers`
- Safety: Safe. Runs straight away.
- In Windows: Runs `docker ps --all`. Stopped containers show the state Exited.
- The line it runs (cmd): `docker ps --all`
- Needs `docker` to be installed.

### container images

Lists the Docker images stored on this PC with their tag, age and size.

- How to type it: `container images`
- Examples: `container images`
- Also understood: `images of docker`, `images in docker`, `local container images`, `downloaded container images`, `image list`
- Safety: Safe. Runs straight away.
- In Windows: Runs `docker images`.
- The line it runs (cmd): `docker images`
- Needs `docker` to be installed.

### container logs

Shows the last 50 lines that one container has written to its log.

- How to type it: `logs of container <container>`
- Examples: `logs of container web`
- Also understood: `logs of container <container>`, `log of container <container>`, `output of container <container>`, `recent logs of container <container>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `docker logs --tail 50` for the container. The name or the ID of the container can be given.
- The line it runs (cmd): `docker logs --tail 50 <container>`
- Needs `docker` to be installed.

### container resource use

Shows one snapshot of the processor, memory, network and disk use of every running container.

- How to type it: `container resource use`
- Examples: `container resource use`
- Also understood: `container resource usage`, `container usage`, `container stats`, `container cpu and memory`, `resource use of containers`
- Safety: Safe. Runs straight away.
- In Windows: Runs `docker stats --no-stream`, which prints the figures once and returns instead of refreshing forever.
- The line it runs (cmd): `docker stats --no-stream`
- Needs `docker` to be installed.

### container start

Starts a stopped container again with the settings it was created with.

- How to type it: `container start <container>`
- Examples: `container start web`
- Also understood: `launch container <container>`, `bring up container <container>`, `resume container <container>`, `wake container <container>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `docker start` for the container. Its files, ports and settings are the ones it had when it stopped.
- The line it runs (cmd): `docker start <container>`
- Needs `docker` to be installed.

### container stop

Stops one running container; the container and its files are kept.

- How to type it: `container stop <container>`
- Examples: `container stop web`
- Also understood: `halt container <container>`, `shut down container <container>`, `end container <container>`, `turn off container <container>`
- Safety: **Caution.** Asks yes or no first. This stops the container <container>. Whatever it serves, such as a website or a database, goes offline at once, and work it holds only in memory is lost.
- In Windows: Runs `docker stop`. Docker asks the program inside to finish and ends it after ten seconds if it has not.
- The line it runs (cmd): `docker stop <container>`
- Needs `docker` to be installed.

### container remove

Deletes one stopped container.

- How to type it: `container remove <container>`
- Examples: `container remove old-web`
- Also understood: `container delete <container>`, `drop container <container>`, `get rid of container <container>`, `discard container <container>`
- Safety: **Caution.** Asks yes or no first. This deletes the container <container> and every file written inside it that is not stored in a volume, and it cannot be undone. Docker refuses if the container is still running.
- In Windows: Runs `docker rm` without force. The image and any named volumes stay; a new container can be created from the image.
- The line it runs (cmd): `docker rm <container>`
- Needs `docker` to be installed.

### prune containers

Deletes all stopped containers, unused networks, untagged images and the build cache to free disk space.

- How to type it: `prune containers`
- Examples: `prune containers`
- Also understood: `prune docker`, `prune unused docker data`, `clean up docker`, `clear unused docker data`, `free docker disk space`
- Safety: **Critical.** You must type `PRUNE` to continue. This deletes every stopped container with the files inside it, all unused networks, untagged images and the build cache, and nothing can be restored. Tagged images and volumes are kept.
- In Windows: Runs `docker system prune --force`. Force only skips Docker's own yes/no question, because you have already confirmed here. Running containers are not touched.
- The line it runs (cmd): `docker system prune --force`
- Needs `docker` to be installed.

## Linux on Windows

Windows Subsystem for Linux: distributions, status, install, export and removal.

### linux distributions

Lists the installed Linux distributions with their state and WSL version, and marks the default one.

- How to type it: `linux distributions`
- Examples: `linux distributions`
- Also understood: `installed linux distributions`, `linux distros`, `distributions of wsl`, `distributions in wsl`, `linux systems on this pc`
- Safety: Safe. Runs straight away.
- In Windows: Runs `wsl --list --verbose`. The default distribution is marked with a star.
- The line it runs (cmd): `wsl --list --verbose`
- Needs `wsl` to be installed.

### linux subsystem status

Shows the default Linux distribution and the default WSL version for new distributions.

- How to type it: `linux subsystem status`
- Examples: `linux subsystem status`, `default linux distribution`
- Also understood: `status of wsl`, `status of linux subsystem`, `default linux distribution`, `default linux distro`, `which linux distribution is default`
- Safety: Safe. Runs straight away.
- In Windows: Runs `wsl --status`.
- The line it runs (cmd): `wsl --status`
- Needs `wsl` to be installed.

### default linux distribution to

Makes one installed distribution the default that opens when `wsl` is typed without a name.

- How to type it: `default linux distribution to <name>`
- Examples: `default linux distribution to Ubuntu`
- Also understood: `change default linux distribution to <name>`, `change default linux distro to <name>`, `use <name> as default linux distribution`, `default linux distro to <name>`
- Safety: **Caution.** Asks yes or no first. This makes <name> the distribution that opens whenever wsl is run without a name. Scripts and tools that relied on the previous default will run in <name> from now on.
- In Windows: Runs `wsl --set-default`. No files are changed; the previous default stays installed.
- The line it runs (cmd): `wsl --set-default <name>`
- Needs `wsl` to be installed.

### shut down linux

Stops every running Linux distribution and the WSL virtual machine.

- How to type it: `shut down linux`
- Examples: `shut down linux`
- Also understood: `shut down wsl`, `turn off wsl`, `linux shutdown`, `halt wsl`
- Safety: **Caution.** Asks yes or no first. This ends every Linux session at once, in all distributions. Programs running in Linux are closed without saving, and Docker Desktop loses its engine until WSL is started again.
- In Windows: Runs `wsl --shutdown`. Files are kept; the distributions start again the next time they are opened.
- The line it runs (cmd): `wsl --shutdown`
- Needs `wsl` to be installed.

### add linux distribution

Downloads and installs one Linux distribution from Microsoft's list.

- How to type it: `add linux distribution <name>`
- Examples: `add linux distribution Ubuntu`
- Also understood: `add linux distro <name>`, `get linux distribution <name>`, `download linux distribution <name>`, `linux install <name>`
- Safety: **Caution.** Asks yes or no first. This downloads and installs the distribution <name>, often more than a gigabyte. If WSL itself is not yet switched on, Windows asks for administrator permission and needs a restart.
- In Windows: Runs `wsl --install -d` with the name. When the download ends, the distribution opens and asks for a new Linux user name and password.
- The line it runs (cmd): `wsl --install -d <name>`
- Needs `wsl` to be installed.

### export linux distribution

Saves one whole Linux distribution, with all of its files, into a single archive file.

- How to type it: `export linux distribution <name> to <file>`
- Examples: `export linux distribution Ubuntu to ubuntu-backup.tar`
- Also understood: `export linux distro <name> to <file>`, `back up linux distribution <name> to <file>`, `save linux distribution <name> to <file>`, `archive linux distribution <name> to <file>`
- Safety: **Caution.** Asks yes or no first. This writes the whole distribution <name> into one file that can be many gigabytes, and an existing file of that name is replaced. The distribution is stopped while it is exported.
- In Windows: Runs `wsl --export`. The file is a tar archive that `wsl --import` can turn back into a distribution.
- The line it runs (cmd): `wsl --export <name> <file>`
- Needs `wsl` to be installed.

### unregister linux distribution

Removes one Linux distribution from this PC together with every file stored in it.

- How to type it: `unregister linux distribution <name>`
- Examples: `unregister linux distribution Ubuntu`
- Also understood: `unregister linux distro <name>`, `wipe linux distribution <name>`, `uninstall linux distribution <name>`, `linux remove <name>`
- Safety: **Critical.** You must type `UNREGISTER` to continue. This erases the distribution <name> with everything in it: your Linux home folder, installed programs and settings. Nothing goes to the Recycle Bin and it cannot be undone, so export it first.
- In Windows: Runs `wsl --unregister`, which deletes the virtual disk of the distribution.
- The line it runs (cmd): `wsl --unregister <name>`
- Needs `wsl` to be installed.

## Node.js and Python

Node.js and Python helpers: versions, project packages and virtual environments.

### setup of node

Shows the Node.js and npm versions, the folder for global packages and the package registry in use.

- How to type it: `setup of node`
- Examples: `setup of node`
- Also understood: `version of node and npm`, `versions of node and npm`, `configuration of npm`, `global packages folder of npm`
- Safety: Safe. Runs straight away.
- In Windows: Runs `node --version`, `npm --version`, `npm config get prefix` and `npm config get registry`, each under a label.
- The line it runs (cmd): `echo Node.js version: & node --version & echo npm version: & npm --version & echo Folder for global packages: & npm config get prefix & echo Package registry: & npm config get registry`
- Needs `node` to be installed.

### project packages

Lists the packages installed for the Node.js project in the current folder, without their sub-packages.

- How to type it: `project packages`
- Examples: `project packages`
- Also understood: `packages in project`, `packages of this project`, `project dependencies`, `dependencies of this project`, `installed project packages`
- Safety: Safe. Runs straight away.
- In Windows: Runs `npm list --depth=0` in the current folder. It reads package.json and the node_modules folder.
- The line it runs (cmd): `npm list --depth=0`
- Needs `npm` to be installed.

### outdated project packages

Lists the packages of the Node.js project in the current folder that have a newer version available.

- How to type it: `outdated project packages`
- Examples: `outdated project packages`
- Also understood: `outdated packages in project`, `outdated project dependencies`, `outdated dependencies`, `updates for project packages`, `which project packages are outdated`
- Safety: Safe. Runs straight away.
- In Windows: Runs `npm outdated` in the current folder. An empty result means everything is up to date. Nothing is installed or changed.
- The line it runs (cmd): `npm outdated`
- Needs `npm` to be installed.

### project scripts

Lists the scripts that the package.json file in the current folder defines, with the command each one runs.

- How to type it: `project scripts`
- Examples: `project scripts`
- Also understood: `scripts in project`, `scripts in package.json`, `scripts of this project`, `available project scripts`, `package scripts`
- Safety: Safe. Runs straight away.
- In Windows: Runs `npm run` without a script name, which only prints the list and starts nothing.
- The line it runs (cmd): `npm run`
- Needs `npm` to be installed.

### restore project packages

Downloads and installs every package that the package.json file in the current folder asks for.

- How to type it: `restore project packages`
- Examples: `restore project packages`
- Also understood: `restore project dependencies`, `get project dependencies`, `download project dependencies`, `project install`, `dependencies install`
- Safety: **Caution.** Asks yes or no first. This downloads the project's packages from the internet into node_modules and may rewrite package-lock.json. Packages can run their own install scripts on this PC, so use it only on a project you trust.
- In Windows: Runs `npm install` in the current folder.
- The line it runs (cmd): `npm install`
- Needs `npm` to be installed.

### create virtual environment

Creates a Python virtual environment in a new .venv folder inside the current folder.

- How to type it: `create virtual environment`
- Examples: `create virtual environment`
- Also understood: `new virtual environment`, `prepare virtual environment`, `create venv`, `new venv`, `virtual environment here`
- Safety: **Caution.** Asks yes or no first. This creates a folder named .venv in the current folder holding a private copy of Python and pip, a few dozen megabytes. Files of an existing .venv folder can be overwritten.
- In Windows: Runs `python -m venv .venv`. Packages installed with the Python inside .venv stay separate from the rest of the PC.
- The line it runs (cmd): `python -m venv .venv`
- Needs `python` to be installed.

### check python packages

Checks whether the installed Python packages have missing or conflicting requirements.

- How to type it: `check python packages`
- Examples: `check python packages`
- Also understood: `check pip packages`, `conflicts in python packages`, `broken python packages`, `requirements check of python packages`
- Safety: Safe. Runs straight away.
- In Windows: Runs `pip check`. It only reports; nothing is installed or removed.
- The line it runs (cmd): `pip check`
- Needs `pip` to be installed.

## Git in depth

More Git: merged branches, last commit, authors, blame, message search and tags.

### merged branches

Lists the local branches whose commits are all contained in the current branch.

- How to type it: `merged branches`
- Examples: `merged branches`
- Also understood: `branches merged`, `branches already merged`, `which branches are merged`, `branches safe to delete`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git branch --merged` without the pager. The current branch itself is in the list, marked with a star.
- The line it runs (cmd): `git --no-pager branch --merged`
- Needs `git` to be installed.

### last commit

Shows the last commit in full: author, committer, dates, message and the files it changed with line counts.

- How to type it: `last commit`
- Examples: `last commit`, `files changed in last commit`
- Also understood: `latest commit`, `details of last commit`, `files changed in last commit`, `files in last commit`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git show --stat --format=fuller HEAD` without the pager.
- The line it runs (cmd): `git --no-pager show --stat --format=fuller HEAD`
- Needs `git` to be installed.

### commits by author

Counts the commits of the current branch for each author, with the most active author first.

- How to type it: `commits by author`
- Examples: `commits by author`
- Also understood: `commit count by author`, `commits per author`, `repo authors`, `repo contributors`, `who committed how much`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git shortlog --summary --numbered --email HEAD` without the pager.
- The line it runs (cmd): `git --no-pager shortlog --summary --numbered --email HEAD`
- Needs `git` to be installed.

### who changed

Shows, for every line of one file, the commit, author and date that last changed it.

- How to type it: `who changed <file>`
- Examples: `who changed index.html`
- Also understood: `who wrote <file>`, `blame <file>`, `line authors of <file>`, `annotate <file>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git blame --date=short` on the file without the pager. A long file prints many lines.
- The line it runs (cmd): `git --no-pager blame --date=short -- <file>`
- Needs `git` to be installed.

### search commit messages

Lists the commits of the current branch whose message contains your text, ignoring upper and lower case.

- How to type it: `search commit messages for <text>`
- Examples: `search commit messages for login`
- Also understood: `search commits for <text>`, `commits mentioning <text>`, `commit messages containing <text>`, `commits with message <text>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git log --oneline --regexp-ignore-case --grep` with your text, without the pager. The text is read as a simple pattern.
- The line it runs (cmd): `git --no-pager log --oneline --regexp-ignore-case --grep=<text>`
- Needs `git` to be installed.

### tags

Lists the tags of the repository, newest first, each with the first line of its message.

- How to type it: `tags`
- Examples: `tags`
- Also understood: `repo tags`, `all tags`, `version tags`, `release tags`, `tag list`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git tag --list -n1 --sort=-creatordate` without the pager.
- The line it runs (cmd): `git --no-pager tag --list -n1 --sort=-creatordate`
- Needs `git` to be installed.

### create tag

Puts a tag with your name on the current commit, for example to mark a release.

- How to type it: `create tag <name>`
- Examples: `create tag v1.2.0`
- Also understood: `new tag <name>`, `add tag <name>`, `tag this commit as <name>`, `tag current commit as <name>`, `mark release <name>`
- Safety: **Caution.** Asks yes or no first. This puts the tag <name> on the current commit, on this PC only; it reaches the remote when you run git push origin <name>. A tag that others have fetched should not be moved or renamed.
- In Windows: Runs `git tag` with the name, which creates a lightweight tag. Git refuses when a tag of that name already exists.
- The line it runs (cmd): `git tag <name>`
- Needs `git` to be installed.

### untracked files preview

Lists the untracked files and folders that a Git clean would delete, without deleting anything.

- How to type it: `untracked files preview`
- Examples: `untracked files preview`
- Also understood: `untracked files`, `preview clean`, `preview repo clean`, `what would clean delete`, `files not tracked by repo`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git clean --dry-run -d`. This is a dry run only: no file is removed. Files ignored by .gitignore are not listed.
- The line it runs (cmd): `git clean --dry-run -d`
- Needs `git` to be installed.

## Windows commands that are stopped first

Normal Windows commands run inside arkShell unchanged: `cmd` commands and programs through `cmd`, PowerShell commands through PowerShell. The raw commands below are stopped first, with their own warning, because they can destroy data, cut the network connection, stop Windows services or turn the PC off. This check reads the typed line only; it cannot see inside scripts or batch files.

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
| netcfg with `-d` or `/d` | Critical, type `RESET` | netcfg -d removes every network adapter and its settings from Windows. Saved networks and VPN connections have to be set up again after a restart. |
| netsh with `reset` | Caution | A netsh reset returns part of the Windows network setup to factory values. Custom addresses, proxies or firewall rules in that part are lost. |
| netsh with `delete` | Caution | A netsh delete removes a saved network item such as a Wi-Fi profile. With name=* it removes all of them at once and their passwords are gone. |
| ipconfig with `/release` or `/release6` | Caution | ipconfig /release gives up the address of this PC, so the network connection stops at once. It stays offline until you run ipconfig /renew. |
| shutdown with `/s` or `-s` or `/p` | Caution | This shutdown line turns the PC off or hibernates it, at once or after the time given with /t. Apps are closed without waiting for unsaved work. |
| shutdown with `/r` or `-r` or `/g` | Caution | This shutdown line restarts the PC, at once or after the time given with /t. Open apps are closed and running downloads or copies are cut off. |
| shutdown with `/l` or `-l` | Caution | shutdown /l signs you out immediately and gives no countdown. Every app in your session is closed, saved or not. |
| stop-computer | Caution | Stop-Computer turns this PC off without a countdown. Documents that are open and not saved are lost when their apps are closed. |
| restart-computer | Caution | Restart-Computer restarts this PC without a countdown. Anything not saved is lost and remote sessions to this PC are disconnected. |
| sc with `stop` or `pause` | Caution | sc stop halts a Windows service without checking what depends on it. Printing, networking, audio or updates can stop working until it is started again. |
| sc with `delete` | Critical, type `DELETE` | sc delete removes a service from Windows permanently. If Windows or an app needs that service, it stays broken until the software is repaired or installed again. |
| net / net1 with `stop` | Caution | net stop halts the named service and every service that depends on it. Features built on them stay unavailable until the services are started again. |
| stop-service / spsv | Caution | Stop-Service halts a Windows service, and with -Force also the services that rely on it. The features they provide are unavailable until they run again. |
| winget with `uninstall` or `remove` or `rm` | Caution | winget uninstall removes the named app from this PC. If several apps match the name, check the exact id first, because data kept inside the app can go with it. |
| git with `--hard` | Critical, type `DISCARD` | With --hard, git reset returns every tracked file to the chosen commit. Edits you have not committed are lost for good; Git keeps no copy of them. |
| git with `-f` or `-fd` or `-df` | Critical, type `CLEAN` | git clean deletes files that Git does not track, such as new files and, with -x, ignored ones like .env. They skip the Recycle Bin and cannot be restored. |
| git with `--force` or `-f` or `--force-with-lease` | Caution | A forced push replaces the history on the remote with yours. Commits other people pushed there can disappear for everyone who uses the repository. |
| git with `drop` or `clear` | Caution | This deletes stashed changes. Work that exists only in the stash is lost and Git offers no simple way to get it back. |
| setx | Caution | setx saves at most 1024 characters. A longer PATH is cut off without an error, and programs listed after the cut can no longer be found. |
| pip / pip3 with `uninstall` | Caution | This removes Python packages from this Python. Scripts and tools that import them stop working until the packages are installed again. |
| npm with `uninstall` or `rm` or `remove` | Caution | This removes a globally installed Node.js package. Its commands stop working in every folder until it is installed again. |
| docker with `prune` | Caution | Docker prune deletes stopped containers, unused images and, with --volumes, the data volumes. Data stored only in those volumes cannot be recovered. |
| netsh | Critical, type `DISABLE` | This netsh line turns Windows Firewall off. Other devices on the network can then reach every open port of this PC until the firewall is turned on again. |
| netsh | Critical, type `RESET` | netsh advfirewall reset deletes all firewall rules that you or your apps created and restores the defaults. Export the rules first if you may need them again. |
| netsh | Critical, type `REPLACE` | netsh advfirewall import replaces the complete firewall policy with the contents of the file. Every rule that exists now is removed first. |
| set-netfirewallprofile with `false` or `$false` or `0` | Critical, type `DISABLE` | Set-NetFirewallProfile -Enabled False turns Windows Firewall off for the named profiles, which leaves the open ports of this PC reachable from the network. |
| remove-netfirewallrule | Caution | Remove-NetFirewallRule deletes firewall rules permanently. Without a name, or with a wildcard, it deletes every rule that matches, including the Windows defaults. |
| net / net1 with `/delete` or `/del` | Critical, type `DELETE` | net user /delete removes the account for good. It cannot sign in again and a new account with the same name does not get its access back. |
| net / net1 | Caution | net localgroup /add puts an account into a group. In the Administrators group that account gains full control of this PC and of every user's files. |
| net / net1 with `/delete` or `/del` | Caution | net localgroup /delete removes a member from a group or deletes the whole group. Removing the last working administrator leaves this PC unmanageable. |
| remove-localuser | Critical, type `DELETE` | Remove-LocalUser deletes a local account without asking. The account's identity is gone for good, so access granted to it cannot be recovered. |
| add-localgroupmember | Caution | Add-LocalGroupMember gives an account all rights of the group. Adding it to Administrators hands over full control of this PC. |
| set-mppreference with `-disablerealtimemonitoring` or `-disableioavprotection` or `-disablebehaviormonitoring` | Caution | This switches off a live protection layer of Microsoft Defender. Files are no longer checked when they are opened or downloaded until it is switched back on. |
| add-mppreference / set-mppreference with `-exclusionpath` or `-exclusionprocess` or `-exclusionextension` | Caution | This tells Microsoft Defender to stop checking the named folder, program or file type. Malware placed there is never scanned, so exclude only what you fully trust. |
| wusa with `/uninstall` | Caution | wusa /uninstall removes an installed Windows update. Its security fixes are gone until the update is installed again, and a restart is usually required. |
| manage-bde with `-off` | Critical, type `DECRYPT` | manage-bde -off decrypts the whole drive and removes BitLocker protection. Anyone who gets hold of the disk can then read every file on it. |
| manage-bde | Critical, type `DELETE` | This deletes BitLocker key protectors. If the recovery key is removed and no other protector remains, the encrypted drive can become impossible to unlock. |
| disable-bitlocker | Critical, type `DECRYPT` | Disable-BitLocker decrypts the volume and ends its protection. The data stays readable by anyone with physical access to the disk. |
| clear-tpm | Critical, type `CLEAR` | Clear-Tpm resets the security chip and destroys the keys it holds. BitLocker asks for the recovery key and Windows Hello sign-in must be set up again. |
| reg | Caution | Changing EnableLUA switches User Account Control off after a restart. Every program then runs with full administrator rights without asking. |
| schtasks with `/delete` or `-delete` | Critical, type `DELETE` | schtasks /delete removes scheduled tasks for good, and with /tn * it removes every task on this PC. With /f it does not ask first, and deleted tasks cannot be restored. |
| schtasks with `/change` or `/end` or `/create` | Caution | This schtasks line creates, alters or ends a scheduled task. A task changed here can start programs unattended, or stop a backup or update that was running. |
| unregister-scheduledtask | Critical, type `DELETE` | Unregister-ScheduledTask deletes scheduled tasks permanently, and a wildcard in -TaskName deletes every task that matches. The tasks have to be rebuilt by hand. |
| wevtutil with `cl` or `clear-log` | Critical, type `CLEAR` | wevtutil cl erases every record of the named event log. Unless /bu: saves a copy first, the history of errors and sign-ins in that log is lost for good. |
| clear-eventlog | Critical, type `CLEAR` | Clear-EventLog empties the named classic event logs without saving them. Evidence of earlier errors, crashes and security events cannot be brought back. |
| pnputil with `/delete-driver` | Caution | pnputil /delete-driver removes a driver package from Windows, and with /uninstall also from devices using it. That hardware stops working until a driver is installed again. |
| pnputil with `/remove-device` or `/disable-device` | Caution | This pnputil line removes or disables a device. If it is the disk controller, display, keyboard or network adapter in use, the PC can become unusable until it restarts. |
| remove-printer | Caution | Remove-Printer deletes the named printers with their queues and settings, and a wildcard in -Name removes all that match. Each printer must be added and set up again. |
| remove-printjob | Caution | Remove-PrintJob cancels documents waiting in a print queue, including those of other users of this PC. Cancelled documents have to be sent to the printer again. |
| robocopy with `/mir` or `/purge` | Critical, type `MIRROR` | With /MIR or /PURGE, robocopy deletes every file in the destination that is not in the source. A wrong or swapped folder name wipes that folder, bypassing the Recycle Bin. |
| robocopy with `/mov` or `/move` | Caution | With /MOV or /MOVE, robocopy deletes the source files after copying them. If the destination later proves incomplete or faulty, the originals are already gone. |
| disable-computerrestore | Caution | Disable-ComputerRestore switches System Protection off for the drive, and Windows then deletes the restore points stored on it. They cannot be recovered. |
| convert with `/fs` | Caution | Convert changes the file system of the whole drive to NTFS. It cannot be changed back to FAT32 without formatting the drive and losing its files. |
| tzutil with `/s` | Caution | With /s, tzutil changes the time zone of this PC for every user. Clocks, calendar reminders and scheduled tasks shift to the new zone at once. |
| w32tm with `/unregister` or `/config` | Caution | This changes or removes the Windows Time service settings. The PC clock may stop being corrected and drift until the service is set up again. |
| set-date | Caution | Set-Date changes the PC clock by hand. A wrong date breaks secure websites, sign-ins and file timestamps until the clock is corrected. |
| set-timezone | Caution | Set-TimeZone changes the time zone of this PC for every user. Displayed times, reminders and scheduled tasks move to the new zone immediately. |
| reg with `add` | Caution | reg add writes straight into the Windows Registry and, with /f, replaces an existing value without asking. The old data is not saved anywhere, so export the key first. |
| reg with `import` | Caution | reg import merges every entry of the .reg file into the Registry and overwrites matching values. Nothing records the earlier state, so read the file before you import it. |
| reg with `restore` or `unload` or `copy` | Caution | This reg operation replaces or detaches a whole registry branch at once. Settings stored in that branch are overwritten or become unavailable, with no built-in way back. |
| remove-itemproperty / rp | Caution | Remove-ItemProperty deletes a value, and on a registry path that setting is gone at once with no Recycle Bin. Export the key first if a program depends on it. |
| net / net1 with `/delete` or `/del` | Caution | net use * /delete disconnects every mapped network drive and connection at once. Files open from them can lose unsaved changes, and each drive has to be mapped again. |
| net / net1 with `/delete` or `/del` | Caution | net share with /delete stops sharing that folder immediately. Other people lose access in the middle of their work, although the folder and its files stay on this PC. |
| regedit | Caution | Registry Editor changes the Windows registry directly. Edits apply at once without an undo, and a wrong one can stop programs or Windows from starting. |
| regedit with `/s` | Caution | With /s, regedit imports the .reg file into the registry without asking. Existing values are overwritten and there is no undo unless you exported them first. |
| gpedit.msc / gpedit | Caution | Local Group Policy Editor sets policies for every user of this PC. A wrong policy can lock settings or disable features until it is reverted by hand. |
| displayswitch with `/external` or `4` | Caution | DisplaySwitch /external switches the main screen of this PC off. If no working second screen shows the picture, press Windows + P and then Enter to return. |
| powercfg with `/delete` or `-delete` or `/d` | Caution | This deletes a power plan for good. Its timeouts and processor settings are lost, and a deleted built-in plan returns only when all plans are reset. |
| powercfg with `/restoredefaultschemes` or `-restoredefaultschemes` | Caution | This resets every power plan to the Windows defaults and removes the plans you or the PC maker added. All customised timeouts and plan settings are lost. |
| chkdsk with `/f` or `/r` or `/x` | Caution | With these switches chkdsk repairs the file system and may dismount the drive, closing files that are open on it. On the Windows drive it runs at the next restart and can take hours. |
| dism | Caution | This removes the superseded versions of every Windows component. Disk space is freed, but installed updates can no longer be uninstalled. |
| dism with `/remove-package` or `/disable-feature` or `/remove-provisionedappxpackage` | Caution | This removes a Windows package, feature or built-in app from the running system. Parts of Windows that depend on it can stop working until it is installed again. |
| bcdboot | Caution | bcdboot rewrites the boot files on the system partition. Pointing it at the wrong Windows folder or partition can leave the PC unable to start. |
| bootrec / bootsect | Caution | This rewrites the boot record of a disk. Used on the wrong disk it removes the boot loader of another system, and that system no longer starts. |
| reagentc with `/disable` | Caution | This switches the Windows Recovery Environment off. Startup repair, Reset this PC and the advanced startup menu are unavailable until it is enabled again. |
| mountvol with `/d` or `/p` or `/r` | Caution | This removes a drive letter or mount point from a volume. The data stays, but programs and shortcuts that use that letter stop working. |
| initialize-disk | Caution | Initialize-Disk writes a new partition table to the disk. If the disk already holds data, its partitions can no longer be found without recovery tools. |
| resize-partition | Caution | Resize-Partition changes the size of a partition. Choosing the wrong partition, or losing power meanwhile, can damage the file system and the data on it. |
| set-partition | Caution | Set-Partition changes the drive letter or the flags of a partition. Programs installed on that letter stop working, and a wrong active flag can stop the PC from starting. |
| icacls with `/reset` or `/grant` or `/grant:r` | Caution | icacls changes who may open or change these files. With /t it applies to every file below the folder, and a wrong rule can lock you or Windows out of them. |
| takeown with `/r` | Caution | takeown /r makes you the owner of the folder and of everything inside it. The previous owners are not recorded, so the change cannot simply be reversed. |
| attrib with `/s` | Caution | With /s, attrib changes the marks of every matching file in this folder and all folders below it. Files can vanish from view or lose their write protection at once. |
| slmgr / slmgr.vbs with `/upk` or `/cpky` or `/rearm` | Caution | This slmgr switch changes the Windows licence. After /upk the product key is removed and Windows stays unactivated until a valid key is entered again. |
| set-acl | Caution | Set-Acl replaces the whole permission list of the item. A wrong list can remove your own access, and the old permissions are not saved anywhere. |
| clear-content / clc | Caution | Clear-Content empties the file but leaves it in place. The text is gone at once, it does not go to the Recycle Bin and there is no undo. |
| wsl with `--unregister` | Critical, type `UNREGISTER` | wsl --unregister erases the whole Linux distribution with its home folder, programs and settings. Nothing goes to the Recycle Bin and it cannot be undone. |
| wsl with `--shutdown` | Caution | wsl --shutdown ends every Linux session in all distributions at once. Unsaved work in Linux programs is lost and Docker Desktop loses its engine. |
| docker with `-f` or `--force` or `-v` | Caution | With force, docker rm kills a running container and deletes it with every file written inside it; with -v its volumes go too. Data that exists only there is gone for good. |
| docker with `-v` or `--volumes` | Caution | With -v, docker compose down also deletes the volumes of these containers. Saved data such as database contents is erased and cannot be restored. |
| route with `delete` or `-f` or `/f` | Caution | This deletes network routes, and with -f all of them. The PC can lose its network and internet connection until the routes return or it is restarted. |
| certutil with `-delstore` or `/delstore` | Caution | This deletes a certificate from a store. If it is the only copy with its private key, encrypted mail, files or sign-ins that depend on it can no longer be opened. |
| certutil with `-addstore` or `/addstore` | Caution | Adding a certificate to a trusted store makes this PC trust whoever holds it. A wrong root certificate lets them imitate any secure website or signed program without a warning. |
| disable-netadapter | Caution | Disable-NetAdapter switches a network adapter off. Every connection through it drops at once, and it stays off after a restart until it is enabled again. |
| set-dnsclientserveraddress | Caution | This replaces the DNS servers of an adapter. With a wrong or unreachable address, websites stop opening by name until DNS is set back to automatic. |
| remove-appxpackage | Caution | Remove-AppxPackage uninstalls Store apps for your account. Fed by a wide name pattern it can remove built-in apps such as Store, Photos or Calculator in one step. |
| disable-windowsoptionalfeature | Caution | This switches a Windows feature off. Programs and virtual machines that depend on it stop working, and the change may complete only after a restart. |
| remove-windowscapability | Caution | Remove-WindowsCapability removes an optional part of Windows. Its tools disappear and must be downloaded again from Windows Update before they can be used. |
| netsh with `set` | Caution | This changes the proxy that Windows services use for the internet. A wrong address stops Windows Update and sign-in services from connecting until it is corrected. |

## What contacts the internet

`public ip` is the only command of arkShell that asks an internet service for information by itself: it sends one request to api.ipify.org and shows the address that comes back. `internet check` sends two test messages (ping) to your router and to the public address 1.1.1.1 and looks up one website name, and reads nothing else. `ping`, `trace route`, `dns lookup`, `test port`, `remote shell`, `remote desktop`, `send file`, `shares on`, `map drive` and `browse network path` contact only the computer you name. `search apps`, `app info`, `install app`, `update app` and `update all apps` let the Windows package manager (winget) contact its catalogue. `clone repo`, `pull` and `push` let Git contact the repository's server; the Python and Node.js package commands let pip and npm contact their package indexes. `defender update` lets Microsoft Defender download its definitions, `check for updates` opens Windows Update, and `sync clock` asks the Windows time service to contact its time server. `website certificate` contacts only the website you name. `repair windows image` and `enable feature` let Windows fetch missing parts from Windows Update, `add linux distribution` lets WSL download the distribution, and `restore project packages` lets npm contact its package index. No other command uses the network, and arkShell itself sends nothing about you or this PC anywhere.

519 commands in this version.
