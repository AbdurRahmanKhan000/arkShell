# arkShell command reference

Every command of arkShell 0.7.0, grouped as in `help`. This file is checked against the command lists in `commands/` by the tests, so it cannot drift from the program.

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

### audio service

Shows whether the two Windows services that sound depends on are running.

- How to type it: `audio service`
- Examples: `audio service`
- Also understood: `sound service`, `sound service status`, `is audio service running`, `windows audio status`
- Safety: Safe. Runs straight away.
- In Windows: Reads the services Windows Audio (`Audiosrv`) and Windows Audio Endpoint Builder (`AudioEndpointBuilder`) with `Get-Service`. Nothing is changed.
- The line it runs (PowerShell): `Get-Service -Name Audiosrv, AudioEndpointBuilder | Select-Object Name, DisplayName, Status, StartType | Format-Table -AutoSize`

### set volume

Sets the main volume of the PC to a percentage from 0 to 100, in steps of two.

- How to type it: `volume <percent>`
- Examples: `volume 40`
- Also understood: `volume <level>`, `volume <level> percent`, `volume to <level>`, `volume to <level> percent`, `change volume to <level>`, `change volume to <level> percent`, `sound volume <level>`, `adjust volume to <level>`, `adjust volume to <level> percent`
- Safety: Safe. Runs straight away.
- In Windows: Sends the Volume Down key fifty times to reach zero and then the Volume Up key until the level is reached. Each key press moves the volume by two, so an odd number is rounded down. A value above 100 is treated as 100.
- The line it runs (PowerShell): `$w = New-Object -ComObject WScript.Shell; $v = [Math]::Min(100, <level> ); 1..50 | ForEach-Object { $w.SendKeys([char]174) }; $n = [int][Math]::Floor($v / 2); if ($n -gt 0) { 1..$n | ForEach-Object { $w.SendKeys([char]175) } }; 'Volume set to about ' + ($n * 2) + ' percent.'`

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

### scaling

Shows the text and app scaling of the main screen as a percentage, for example 125 percent.

- How to type it: `scaling`
- Examples: `scaling`
- Also understood: `screen scaling`, `scale factor`, `dpi`, `dpi scaling`, `current scaling`, `text size scaling`
- Safety: Safe. Runs straight away.
- In Windows: Reads the value `AppliedDPI` under `HKCU\Control Panel\Desktop\WindowMetrics` and divides it by 96. Windows writes this value when you sign in, so a change made since then appears after the next sign-in. Nothing is changed.
- The line it runs (PowerShell): `$d = (Get-ItemProperty -Path 'HKCU:\Control Panel\Desktop\WindowMetrics' -Name AppliedDPI -ErrorAction SilentlyContinue).AppliedDPI; if ($d) { 'Scaling of the main screen: ' + [int][Math]::Round($d / 96 * 100) + ' percent (' + $d + ' DPI), as it was when you signed in.' } else { 'Windows did not report the scaling value. The Display page of Settings shows it.' }`

### cleartype tuner

Opens the ClearType Text Tuner, which makes text on the screen sharper by letting you pick the samples that look best.

- How to type it: `cleartype tuner`
- Examples: `cleartype tuner`
- Also understood: `cleartype`, `cleartype text tuner`, `tune cleartype`, `sharper text`, `adjust cleartype text`
- Safety: Safe. Runs straight away.
- In Windows: Starts `cttune`, the ClearType Text Tuner of Windows. Nothing is changed until you finish the wizard.
- The line it runs (cmd): `start cttune`

### colour management

Opens Colour Management, where colour profiles are assigned to monitors and printers.

- How to type it: `colour management`
- Examples: `colour management`
- Also understood: `colour profiles`, `monitor colour profile`, `icc profiles`, `screen colour profile`, `launch colour management`
- Safety: Safe. Runs straight away.
- In Windows: Starts `colorcpl`, the Colour Management window of Windows. Nothing is changed until you change it there.
- The line it runs (cmd): `start colorcpl`

### directx diagnostic tool

Opens the DirectX Diagnostic Tool, which reports the DirectX version, graphics memory, display driver and sound driver details.

- How to type it: `directx diagnostic tool`
- Examples: `directx diagnostic tool`
- Also understood: `directx diagnostics`, `directx version`, `directx info`, `graphics diagnostic tool`, `launch directx diagnostic tool`
- Safety: Safe. Runs straight away.
- In Windows: Starts `dxdiag`. The tool only reads information; the first time, it may ask whether to check that drivers are digitally signed.
- The line it runs (cmd): `start dxdiag`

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

### game controllers

Opens the Game Controllers window, which lists connected gamepads and joysticks and lets you test their buttons.

- How to type it: `game controllers`
- Examples: `game controllers`
- Also understood: `game controller settings`, `gamepads`, `joysticks`, `test game controller`, `test gamepad`, `controller test`
- Safety: Safe. Runs straight away.
- In Windows: Starts `joy.cpl`, the classic Game Controllers window. Nothing is changed until you change it there.
- The line it runs (cmd): `start joy.cpl`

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

### sleep study report

Creates the Windows sleep study report, which shows what drained the battery while the PC was asleep.

- How to type it: `generate sleep study`
- Examples: `generate sleep study`
- Also understood: `generate sleep study`, `create sleep study`, `standby report`, `modern standby report`, `battery drain during sleep`
- Safety: **Caution.** Asks yes or no first. This writes sleep-study.html to the user folder from an administrator window. The report is detailed only on PCs with Modern Standby; other PCs give a short report or an error.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `powercfg /sleepstudy` in an administrator window, saves the report as sleep-study.html in the user folder of the account that approved the prompt, and opens it.
- The line it runs (cmd): `powercfg /sleepstudy /output "%USERPROFILE%\sleep-study.html" && start "" "%USERPROFILE%\sleep-study.html"`

### last wake

Shows what woke the PC from sleep the last time.

- How to type it: `last wake`
- Examples: `last wake`
- Also understood: `wake source`, `what woke pc`, `what woke computer`, `why did pc wake`, `why did pc wake up`
- Safety: Safe. Runs straight away.
- In Windows: Runs `powercfg /lastwake`. Windows does not always record a source; the count is then 0.
- The line it runs (cmd): `powercfg /lastwake`

### fast startup

Shows whether fast startup is switched on in Windows.

- How to type it: `fast startup`
- Examples: `fast startup`
- Also understood: `is fast startup on`, `is fast startup enabled`, `fast boot status`, `hybrid shutdown status`
- Safety: Safe. Runs straight away.
- In Windows: Reads the value HiberbootEnabled under HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power. Fast startup takes effect only while hibernation is switched on.
- The line it runs (PowerShell): `$v = (Get-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Power' -ErrorAction SilentlyContinue).HiberbootEnabled; if ($v -eq 1) { 'Fast startup is switched on. It takes effect only while hibernation is on.' } elseif ($v -eq 0) { 'Fast startup is switched off.' } else { 'This PC does not report a fast startup setting.' }`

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

### disk reliability

Shows the reliability data each disk reports: temperature, wear, hours in use and read and write errors.

- How to type it: `disk reliability`
- Examples: `disk reliability`
- Also understood: `drive reliability`, `smart data`, `smart status`, `disk smart`, `disk temperature`, `disk wear`, `power on hours`
- Safety: **Caution.** Asks yes or no first. This only reads the reliability counters of the disks, but Windows releases them to administrators alone, so a permission prompt appears. Empty columns mean the disk does not report that value.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Get-PhysicalDisk | Get-StorageReliabilityCounter` in an administrator window. Nothing on a disk is changed. Disks behind some USB adapters and RAID controllers report little or nothing.
- The line it runs (PowerShell): `Get-PhysicalDisk | ForEach-Object { $d = $_; $r = $d | Get-StorageReliabilityCounter; [pscustomobject]@{ Disk = $d.FriendlyName; TemperatureC = $r.Temperature; WearPercent = $r.Wear; PowerOnHours = $r.PowerOnHours; ReadErrors = $r.ReadErrorsTotal; WriteErrors = $r.WriteErrorsTotal } } | Format-Table -AutoSize`

### analyse drive

Measures how fragmented one drive is, without changing it.

- How to type it: `analyse drive <drive>`
- Examples: `analyse drive c`
- Also understood: `analyze drive <drive>`, `fragmentation of <drive>`, `check fragmentation of <drive>`, `how fragmented is <drive>`
- Safety: **Caution.** Asks yes or no first. This only measures the fragmentation of drive <drive> and moves no data, but the Windows tool runs for administrators alone, so a permission prompt appears first.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `defrag <drive> /A` in an administrator window. The report says whether the drive needs optimising.
- The line it runs (cmd): `defrag <drive> /A`

### drive optimisation

Opens the Optimise Drives window, which shows when each drive was last optimised and the weekly schedule.

- How to type it: `drive optimisation`
- Examples: `drive optimisation`
- Also understood: `drive optimization`, `optimise drives window`, `optimize drives window`, `optimisation schedule`, `optimization schedule`, `launch optimise drives`
- Safety: Safe. Runs straight away.
- In Windows: Starts `dfrgui.exe`. Nothing changes unless you press a button in that window.
- The line it runs (cmd): `start dfrgui`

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

### image health scan

Scans the Windows component store thoroughly for damage, without repairing it.

- How to type it: `image health scan`
- Examples: `image health scan`
- Also understood: `deep image health scan`, `scan windows image`, `scan component store`, `full image health scan`
- Safety: **Caution.** Asks yes or no first. This scans the whole Windows component store in an administrator window, which can take 5 to 15 minutes and keeps the disk busy. It repairs nothing; it only records what it finds.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `DISM /Online /Cleanup-Image /ScanHealth` in an administrator window.
- The line it runs (cmd): `DISM /Online /Cleanup-Image /ScanHealth`

### performance report

Collects data for 60 seconds and builds the Windows system diagnostics report with warnings and resource figures.

- How to type it: `performance report`
- Examples: `performance report`
- Also understood: `system performance report`, `system diagnostics report`, `generate performance report`, `system health report`
- Safety: **Caution.** Asks yes or no first. This starts a 60-second data collection with administrator rights and then opens the diagnostics report. Use the PC as you normally would meanwhile so the figures mean something.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `perfmon /report` in an administrator window. The report opens in Performance Monitor and is kept under Reports > System > System Diagnostics.
- The line it runs (cmd): `perfmon /report`

### top handles

Lists the 15 running processes that hold the most handles, a common sign of a resource leak.

- How to type it: `top handles`
- Examples: `top handles`
- Also understood: `top handle count`, `processes by handles`, `handle count`, `which process has most handles`, `handle leaks`
- Safety: Safe. Runs straight away.
- In Windows: Reads the processes with `Get-Process` and sorts by handle count, with the number of threads beside it.
- The line it runs (PowerShell): `Get-Process | Sort-Object Handles -Descending | Select-Object -First 15 Id, ProcessName, Handles, @{ Name = 'Threads'; Expression = { $_.Threads.Count } } | Format-Table -AutoSize`

### performance options

Opens the Performance Options window, where visual effects and the page file size (virtual memory) are set.

- How to type it: `performance options`
- Examples: `performance options`
- Also understood: `page file settings`, `virtual memory settings`, `change page file size`, `visual effects settings`, `launch performance options`
- Safety: Safe. Runs straight away.
- In Windows: Starts `SystemPropertiesPerformance.exe`. Nothing changes until you press OK or Apply there; the page file is under Advanced > Virtual memory > Change.
- The line it runs (cmd): `start SystemPropertiesPerformance`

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

### motherboard

Shows the maker, model and version of the motherboard.

- How to type it: `motherboard`
- Examples: `motherboard`
- Also understood: `mainboard`, `baseboard`, `which motherboard do i have`
- Safety: Safe. Runs straight away.
- In Windows: Reads `Win32_BaseBoard`. Laptops and brand-name PCs often report only an internal board code here.
- The line it runs (PowerShell): `Get-CimInstance Win32_BaseBoard | Format-List Manufacturer, Product, Version`

### boot duration

Shows how many seconds each of the last five Windows starts took, as measured by Windows itself.

- How to type it: `boot duration`
- Examples: `boot duration`
- Also understood: `last boot duration`, `startup duration`, `how long did boot take`, `how long did startup take`, `seconds taken to boot`
- Safety: **Caution.** Asks yes or no first. This only reads the boot performance records and changes nothing, but that event log is open to administrators alone, so a permission prompt appears first.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Reads event 100 from the log Microsoft-Windows-Diagnostics-Performance/Operational with `Get-WinEvent` in an administrator window and shows its BootTime value in seconds. A start from fast startup or hibernation is not a full boot.
- The line it runs (PowerShell): `$e = @(Get-WinEvent -FilterHashtable @{ LogName = 'Microsoft-Windows-Diagnostics-Performance/Operational'; Id = 100 } -MaxEvents 5 -ErrorAction SilentlyContinue); if ($e.Count -eq 0) { 'Windows has no boot performance record on this PC.' } else { $e | Select-Object TimeCreated, @{ Name = 'BootSeconds'; Expression = { [math]::Round([double](([xml]$_.ToXml()).Event.EventData.Data | Where-Object { $_.Name -eq 'BootTime' }).'#text' / 1000, 1) } } | Format-Table -AutoSize }`

### common startup folder

Opens the Startup folder shared by all users; shortcuts placed in it start for everyone who signs in.

- How to type it: `common startup folder`
- Examples: `common startup folder`
- Also understood: `startup folder for all users`, `all users startup folder`, `shared startup folder`, `startup folder for everyone`
- Safety: Safe. Runs straight away.
- In Windows: Opens `shell:common startup` in File Explorer. Adding or removing shortcuts there needs administrator permission.
- The line it runs (cmd): `start "" "shell:common startup"`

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

### dns cache

Lists the website names and addresses that Windows currently remembers.

- How to type it: `dns cache`
- Examples: `dns cache`
- Also understood: `cached dns names`, `cached website addresses`, `remembered website addresses`
- Safety: Safe. Runs straight away.
- In Windows: Reads the first 60 entries of the DNS client cache with `Get-DnsClientCache`, the information `ipconfig /displaydns` shows. Nothing is cleared.
- The line it runs (PowerShell): `$c = @(Get-DnsClientCache); if ($c.Count -eq 0) { Write-Output 'The DNS cache is empty.' } else { $c | Sort-Object Entry | Select-Object -First 60 Entry, TimeToLive, Data | Format-Table -AutoSize }`

### network neighbours

Lists the devices on the local network that this PC has recently talked to, with their hardware addresses.

- How to type it: `network neighbours`
- Examples: `network neighbours`
- Also understood: `network neighbors`, `neighbour table`, `neighbor table`, `address resolution table`, `devices on network`, `devices on local network`
- Safety: Safe. Runs straight away.
- In Windows: Runs `arp -a`, which prints the address resolution (ARP) table of each adapter. It only shows devices this PC has exchanged traffic with; it does not scan the network.
- The line it runs (cmd): `arp -a`

### link speed

Shows the speed each network adapter has agreed with the router or switch.

- How to type it: `link speed`
- Examples: `link speed`
- Also understood: `adapter speed`, `connection link speed`, `negotiated speed`, `wifi link speed`, `ethernet link speed`
- Safety: Safe. Runs straight away.
- In Windows: Reads the state and link speed of every adapter with `Get-NetAdapter`. This is the speed of the link to the router or switch, not the speed of your internet plan.
- The line it runs (PowerShell): `Get-NetAdapter | Sort-Object Name | Select-Object Name, InterfaceDescription, Status, LinkSpeed | Format-Table -AutoSize`

### ipv6 status

Shows for each network adapter whether IPv6 is switched on.

- How to type it: `ipv6 status`
- Examples: `ipv6 status`
- Also understood: `ipv6`, `ipv6 state`, `is ipv6 on`, `is ipv6 enabled`
- Safety: Safe. Runs straight away.
- In Windows: Reads the IPv6 binding (component ms_tcpip6) of each adapter with `Get-NetAdapterBinding`. Nothing is changed.
- The line it runs (PowerShell): `Get-NetAdapterBinding -ComponentID ms_tcpip6 | Sort-Object Name | Select-Object Name, DisplayName, Enabled | Format-Table -AutoSize`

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

### trusted root authorities

Counts and lists the root certificate authorities this computer trusts.

- How to type it: `trusted root authorities`
- Examples: `trusted root authorities`
- Also understood: `trusted root certificates`, `trusted roots`, `root certificates`, `root authorities`, `trusted certificate authorities`
- Safety: Safe. Runs straight away.
- In Windows: Reads the store `Cert:\LocalMachine\Root` (Trusted Root Certification Authorities) and prints the number of entries and each name with its end date. Nothing is changed.
- The line it runs (PowerShell): `$r = @(Get-ChildItem -Path Cert:\LocalMachine\Root); Write-Output ('Trusted root authorities on this computer: ' + $r.Count); $r | Select-Object @{ n = 'Name'; e = { $_.GetNameInfo('SimpleName', $false) } }, NotAfter | Sort-Object Name | Format-Table -AutoSize`

### computer certificate manager

Opens the certificate manager for this computer.

- How to type it: `computer certificate manager`
- Examples: `computer certificate manager`
- Also understood: `machine certificate manager`, `local machine certificate manager`, `manage computer certificates`
- Safety: Safe. Runs straight away.
- In Windows: Opens the `certlm.msc` console; Windows may ask for administrator permission first. A certificate changes only when you act on it in that window.
- The line it runs (cmd): `start certlm.msc`

### check certificate file

Prints the contents of a certificate file: subject, issuer, validity dates and extensions.

- How to type it: `check certificate file <file>`
- Examples: `check certificate file server.cer`
- Also understood: `certificate file <file>`, `read certificate file <file>`, `inspect certificate file <file>`, `dump certificate file <file>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `certutil -dump <file>`, which only reads the file and prints what it contains. Nothing is installed into any certificate store.
- The line it runs (cmd): `certutil -dump <file>`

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

### all windows features

Lists every optional Windows feature and whether it is enabled, disabled or not present.

- How to type it: `all windows features`
- Examples: `all windows features`
- Also understood: `all optional features`, `optional features`, `windows features list`, `available windows features`
- Safety: Safe. Runs straight away.
- In Windows: Reads every optional feature from Windows management (`Win32_OptionalFeature`) with its state. Nothing is changed; the list can take a few seconds.
- The line it runs (PowerShell): `Get-CimInstance -ClassName Win32_OptionalFeature | Sort-Object Name | Select-Object Name, @{ n = 'State'; e = { switch ($_.InstallState) { 1 { 'Enabled' } 2 { 'Disabled' } 3 { 'Absent' } default { 'Unknown' } } } }, Caption | Format-Table -AutoSize`

### installed capabilities

Lists the Windows capabilities (features on demand) that are installed.

- How to type it: `installed capabilities`
- Examples: `installed capabilities`
- Also understood: `capabilities installed`, `windows capabilities`, `features on demand`, `installed features on demand`
- Safety: **Caution.** Asks yes or no first. This only reads the list and changes nothing, but Windows allows it only with administrator rights, so a separate administrator window opens and the list can take a minute to appear.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Get-WindowsCapability -Online` in an administrator window and keeps the entries whose state is Installed. The names shown are the exact names `add capability` and `uninstall capability` expect.
- The line it runs (PowerShell): `Get-WindowsCapability -Online | Where-Object { $_.State -eq 'Installed' } | Sort-Object Name | Select-Object Name, State | Format-Table -AutoSize`

### add capability

Downloads and installs one Windows capability, given by its exact name.

- How to type it: `add capability <capability name>`
- Examples: `add capability OpenSSH.Client~~~~0.0.1.0`
- Also understood: `add windows capability <name>`, `add feature on demand <name>`, `get capability <name>`
- Safety: **Caution.** Asks yes or no first. This downloads the capability <name> from Windows Update and installs it. It needs an internet connection, can take several minutes, and some capabilities ask for a restart afterwards.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Add-WindowsCapability -Online` in an administrator window. The name must be the full capability name, for example `OpenSSH.Client~~~~0.0.1.0`.
- The line it runs (PowerShell): `Add-WindowsCapability -Online -Name <name> | Format-List`

### uninstall capability

Removes one installed Windows capability, given by its exact name.

- How to type it: `uninstall capability <capability name>`
- Examples: `uninstall capability OpenSSH.Client~~~~0.0.1.0`
- Also understood: `uninstall windows capability <name>`, `uninstall feature on demand <name>`, `drop capability <name>`
- Safety: **Caution.** Asks yes or no first. This removes the capability <name> from Windows. The tools that belong to it, for example an SSH client or a handwriting pack, are gone until the capability is downloaded and added again.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Remove-WindowsCapability -Online` in an administrator window. The name must be the full capability name as `installed capabilities` shows it.
- The line it runs (PowerShell): `Remove-WindowsCapability -Online -Name <name> | Format-List`

### store app details

Shows the publisher, version and install folder of the Store apps whose name contains a word.

- How to type it: `store app details <name>`
- Examples: `store app details calculator`
- Also understood: `store app info <name>`, `store app <name>`, `details of store app <name>`, `appx package <name>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the matching packages of your account with `Get-AppxPackage -Name *<word>*`. Nothing is changed.
- The line it runs (PowerShell): `$p = @(Get-AppxPackage -Name ('*' + <name> + '*')); if ($p.Count -eq 0) { Write-Output 'No Store app of your account has that word in its package name.' } else { $p | Format-List Name, Publisher, Version, Architecture, InstallLocation, PackageFullName }`

### installed languages

Shows the display languages installed in Windows, the one in use and the languages of your account.

- How to type it: `installed languages`
- Examples: `installed languages`
- Also understood: `installed language packs`, `language packs`, `ui languages`, `windows languages`
- Safety: Safe. Runs straight away.
- In Windows: Reads the installed display languages from `Win32_OperatingSystem` (MUILanguages), the current one with `Get-UICulture` and the language list of your account with `Get-WinUserLanguageList`. Nothing is changed.
- The line it runs (PowerShell): `Write-Output ('Installed display languages: ' + ((Get-CimInstance -ClassName Win32_OperatingSystem).MUILanguages -join ', ')); Write-Output ('Display language in use: ' + (Get-UICulture).Name); Get-WinUserLanguageList | Select-Object LanguageTag, LocalizedName, Autonym | Format-Table -AutoSize`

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

### services by start type

Lists the services that have one start type: automatic, manual or disabled.

- How to type it: `which services are <automatic | manual | disabled>`
- Examples: `which services are disabled`
- Also understood: `which services are <type>`, `which services are set to <type>`, `which services start as <type>`, `service list with start type <type>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the service list with `Get-Service` and keeps the services whose start type equals the word you gave. Nothing is changed.
- The line it runs (PowerShell): `$t = [string](Write-Output <type>); $s = @(Get-Service | Where-Object { [string]$_.StartType -eq $t }); if ($s.Count -eq 0) { Write-Output 'No service has that start type. Use automatic, manual or disabled.' } else { $s | Sort-Object Name | Select-Object Name, DisplayName, Status, StartType | Format-Table -AutoSize }`

### service processes

Lists the running services with the process number each one runs in.

- How to type it: `service processes`
- Examples: `service processes`
- Also understood: `service process ids`, `running services with process id`, `running services with process number`, `which process runs each service`
- Safety: Safe. Runs straight away.
- In Windows: Reads the running services from Windows management (`Win32_Service`) with their process number, the information `tasklist /svc` and `sc queryex` show. Several services often share one process.
- The line it runs (PowerShell): `Get-CimInstance -ClassName Win32_Service | Where-Object { $_.State -eq 'Running' } | Sort-Object ProcessId, Name | Select-Object ProcessId, Name, DisplayName | Format-Table -AutoSize`

### running drivers

Lists the kernel and file-system drivers that are loaded and running as services.

- How to type it: `running drivers`
- Examples: `running drivers`
- Also understood: `loaded drivers`, `driver services`, `kernel drivers`, `drivers running as services`
- Safety: Safe. Runs straight away.
- In Windows: Reads the driver services from Windows management (`Win32_SystemDriver`) and keeps those whose state is Running, the information `sc query type= driver` shows. Nothing is changed.
- The line it runs (PowerShell): `Get-CimInstance -ClassName Win32_SystemDriver | Where-Object { $_.State -eq 'Running' } | Sort-Object Name | Select-Object Name, DisplayName, StartMode, ServiceType | Format-Table -AutoSize`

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

### byte differences

Compares two files byte by byte and shows the first positions at which they differ, at most 30 lines.

- How to type it: `byte differences <first> and <second>`
- Examples: `byte differences setup.exe and setup-copy.exe`
- Also understood: `binary compare <first> and <second>`, `binary compare <first> with <second>`, `at which byte do <first> and <second> differ`, `first difference between <first> and <second>`
- Safety: Safe. Runs straight away.
- In Windows: Runs the Windows file-compare tool `fc /b`, which prints the offset and the two byte values of every difference, and keeps only the first 30 lines of its output.
- The line it runs (PowerShell): `fc.exe /b <first> <second> | Select-Object -First 30`

### create junction

Creates a folder junction: a second folder name on a local drive that leads to an existing folder. No administrator permission is needed.

- How to type it: `create junction <new folder name> to <existing folder>`
- Examples: `create junction Projects to D:\Work\Projects`
- Also understood: `junction <link> to <target>`, `folder link <link> to <target>`, `create folder link <link> to <target>`, `new junction <link> pointing to <target>`
- Safety: **Caution.** Asks yes or no first. This creates a folder junction at <link> that leads to <target>. Whatever a program deletes or changes through the junction is deleted or changed in the real folder.
- In Windows: Runs `New-Item -ItemType Junction`, the same kind of link that `mklink /J` creates. A junction works for folders on local drives only, not for files or network paths. An existing item is never replaced.
- The line it runs (PowerShell): `New-Item -ItemType Junction -Path <link> -Target <target> | Format-List FullName, LinkType, Target`

### oldest files

Lists the 20 files in a folder and its subfolders that have gone longest without a change. Type a dot for the current folder.

- How to type it: `oldest files in <folder>`
- Examples: `oldest files in Downloads`
- Also understood: `least recent files in <folder>`, `old files in <folder>`, `longest unchanged files in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Lists the files with `Get-ChildItem -Recurse` and sorts them by their last-modified time, oldest first.
- The line it runs (PowerShell): `Get-ChildItem -LiteralPath <folder> -File -Recurse -ErrorAction SilentlyContinue | Sort-Object LastWriteTime | Select-Object -First 20 LastWriteTime, Length, FullName | Format-Table -AutoSize`

### empty folders

Lists the folders below a folder that contain no files and no folders at all.

- How to type it: `empty folders in <folder>`
- Examples: `empty folders in Projects`
- Also understood: `blank folders in <folder>`, `folders with nothing inside in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Walks the folder tree with `Get-ChildItem -Directory -Recurse` and keeps the folders that have no entries, hidden ones included. Nothing is deleted.
- The line it runs (PowerShell): `$e = @(Get-ChildItem -LiteralPath <folder> -Directory -Recurse -Force -ErrorAction SilentlyContinue | Where-Object { @(Get-ChildItem -LiteralPath $_.FullName -Force -ErrorAction SilentlyContinue).Count -eq 0 }); if ($e.Count -eq 0) { 'No empty folders were found.' } else { $e | Select-Object FullName | Format-Table -AutoSize }`

### file types

Counts the files in a folder and its subfolders by extension and shows the space each type uses.

- How to type it: `file types in <folder>`
- Examples: `file types in Documents`
- Also understood: `count files by type in <folder>`, `count files by extension in <folder>`, `files by extension in <folder>`, `extensions in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Lists the files with `Get-ChildItem -Recurse`, groups them with `Group-Object Extension` and adds up their sizes.
- The line it runs (PowerShell): `Get-ChildItem -LiteralPath <folder> -File -Recurse -ErrorAction SilentlyContinue | Group-Object Extension | Sort-Object Count -Descending | Select-Object Count, @{ n = 'Extension'; e = { if ($_.Name) { $_.Name } else { '(none)' } } }, @{ n = 'Size MB'; e = { [math]::Round(($_.Group | Measure-Object Length -Sum).Sum / 1MB, 2) } } | Format-Table -AutoSize`

### file version

Shows the product name, version, company and description stored inside a program file (.exe or .dll).

- How to type it: `file version of <file>`
- Examples: `file version of setup.exe`
- Also understood: `version of file <file>`, `version of program <file>`, `program version <file>`, `exe version <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the version resource of the file through `(Get-Item).VersionInfo`. Files without a version resource show empty fields.
- The line it runs (PowerShell): `(Get-Item -LiteralPath <file>).VersionInfo | Format-List ProductName, FileDescription, FileVersion, ProductVersion, CompanyName, LegalCopyright, OriginalFilename`

### touch file

Sets the last-modified time of an existing file to the present moment without changing its content.

- How to type it: `touch file <file>`
- Examples: `touch file build.txt`
- Also understood: `touch <file>`, `renew modified time of <file>`, `refresh modified time of <file>`, `change modified time of <file> to the present`
- Safety: **Caution.** Asks yes or no first. This sets the last-modified time of <file> to the present and the earlier time is not kept. Backup, sync and build tools will treat the file as changed although its content is the same.
- In Windows: Sets the `LastWriteTime` of the file to the current time and shows the new value.
- The line it runs (PowerShell): `$i = Get-Item -LiteralPath <file> -Force; $i.LastWriteTime = Get-Date; $i | Format-List FullName, LastWriteTime`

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

### csv values of

Lists the different values found in one column of a CSV file and how many rows carry each of them.

- How to type it: `csv values of <column> in <file>`
- Examples: `csv values of Region in sales.csv`
- Also understood: `csv distinct values of <column> in <file>`, `csv unique values of <column> in <file>`, `csv count by <column> in <file>`, `csv group <file> by <column>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file with `Import-Csv` and groups the rows with `Group-Object`, most frequent value first.
- The line it runs (PowerShell): `$c = <column>; Import-Csv -LiteralPath <file> | Group-Object -Property $c | Sort-Object Count -Descending | Select-Object Count, @{ n = 'Value'; e = { $_.Name } } | Format-Table -AutoSize`

### json keys

Lists the top-level property names of a JSON file with the kind of value each one holds.

- How to type it: `json keys of <file>`
- Examples: `json keys of package.json`
- Also understood: `json properties of <file>`, `json fields of <file>`, `json structure of <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file with `ConvertFrom-Json` and lists the properties of the result. When the file holds a list, the properties of its first item are shown.
- The line it runs (PowerShell): `$o = Get-Content -Raw -Encoding UTF8 -LiteralPath <file> | ConvertFrom-Json; if ($o -is [array]) { 'The file holds a list of ' + $o.Count + ' items. Properties of the first item:'; $o = $o[0] }; $o.PSObject.Properties | Select-Object Name, @{ n = 'Kind'; e = { if ($null -eq $_.Value) { 'null' } else { $_.Value.GetType().Name } } } | Format-Table -AutoSize`

### pretty print xml

Prints an XML file with line breaks and indentation so it is easy to read. The file is not changed.

- How to type it: `pretty print xml <file>`
- Examples: `pretty print xml config.xml`
- Also understood: `pretty xml <file>`, `tidy xml <file>`, `beautify xml <file>`, `xml format <file>`
- Safety: Safe. Runs straight away.
- In Windows: Loads the file into a .NET `XmlDocument` and writes it out again with an indenting `XmlTextWriter`. External references inside the file are not fetched.
- The line it runs (PowerShell): `$x = New-Object System.Xml.XmlDocument; $x.XmlResolver = $null; $x.Load(<file>); $w = New-Object System.IO.StringWriter; $t = New-Object System.Xml.XmlTextWriter($w); $t.Formatting = 'Indented'; $x.WriteTo($t); $t.Flush(); $w.ToString()`

### first bytes

Shows the first bytes of a file in hexadecimal, 16 per line, with the readable characters beside them.

- How to type it: `first <number> bytes of <file>`
- Examples: `first 64 bytes of photo.jpg`
- Also understood: `first <count> bytes of <file>`, `first <count> bytes in <file>`, `hex of first <count> bytes of <file>`, `hex view of first <count> bytes of <file>`, `hex dump <count> bytes of <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads only the requested bytes with `Get-Content -Encoding Byte -TotalCount` and prints offset, byte values and text. Bytes that are not plain characters are shown as a dot.
- The line it runs (PowerShell): `$b = [byte[]]@(Get-Content -LiteralPath <file> -Encoding Byte -TotalCount <count>); if ($b.Length -eq 0) { 'The file is empty.' }; for ($i = 0; $i -lt $b.Length; $i += 16) { $r = $b[$i..([math]::Min($i + 15, $b.Length - 1))]; $i.ToString('X8') + '  ' + (($r | ForEach-Object { $_.ToString('X2') }) -join ' ').PadRight(49) + (-join ($r | ForEach-Object { if ($_ -ge 32 -and $_ -le 126) { [char]$_ } else { '.' } })) }`

### line endings of

Shows whether a text file ends its lines the Windows way (CRLF), the Unix way (LF) or with a mixture.

- How to type it: `line endings of <file>`
- Examples: `line endings of script.sh`
- Also understood: `line endings in <file>`, `line ending type of <file>`, `newlines of <file>`, `is <file> crlf or lf`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file and counts the line breaks of each kind: CRLF (carriage return and line feed), LF alone and CR alone.
- The line it runs (PowerShell): `$t = [IO.File]::ReadAllText(<file>); $w = [regex]::Matches($t, '\r\n').Count; $u = [regex]::Matches($t, '(?<!\r)\n').Count; $m = [regex]::Matches($t, '\r(?!\n)').Count; [pscustomobject]@{ 'Windows (CRLF)' = $w; 'Unix (LF)' = $u; 'Old Mac (CR)' = $m; Verdict = if ($w + $u + $m -eq 0) { 'No line breaks' } elseif ($u + $m -eq 0) { 'Windows line endings' } elseif ($w + $m -eq 0) { 'Unix line endings' } elseif ($w + $u -eq 0) { 'Old Mac line endings' } else { 'Mixed line endings' } } | Format-List`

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

### percent up and down

Adds a percentage to a number and takes it off, for example a price with 17 percent tax and with a 17 percent discount.

- How to type it: `add <percent> percent to <value>`
- Examples: `add 17 percent to 2400`, `take 20 percent off 1500`
- Also understood: `add <percent> percent to <value>`, `take <percent> percent off <value>`, `increase <value> by <percent> percent`, `decrease <value> by <percent> percent`, `reduce <value> by <percent> percent`, `discount of <percent> percent on <value>`, `plus and minus <percent> percent of <value>`
- Safety: Safe. Runs straight away.
- In Windows: Calculates the percentage amount, the increased value and the reduced value in one go and rounds each to two decimal places.
- The line it runs (PowerShell): `$v = (<value>); $p = (<percent>); [pscustomobject]@{ 'Starting value' = $v; 'Percentage amount' = [math]::Round($v * $p / 100, 2); 'Increased value' = [math]::Round($v * (100 + $p) / 100, 2); 'Reduced value' = [math]::Round($v * (100 - $p) / 100, 2) } | Format-List`

### binary to decimal

Converts a binary number, written with the digits 0 and 1, to an ordinary decimal number.

- How to type it: `binary <digits> to decimal`
- Examples: `binary 101101 to decimal`
- Also understood: `binary <value> to decimal`, `decimal of binary <value>`, `binary <value> as number`
- Safety: Safe. Runs straight away.
- In Windows: Reads the digits with `[Convert]::ToInt64` in base 2. Up to 62 binary digits are accepted.
- The line it runs (PowerShell): `$v = (<value>).Trim(); if ($v -match '^[01]+$' -and $v.Length -le 62) { [Convert]::ToInt64($v, 2) } else { 'A binary number has only the digits 0 and 1, at most 62 of them.' }`

### hex to decimal

Converts a hexadecimal number, with or without 0x in front, to an ordinary decimal number.

- How to type it: `hex <digits> to decimal`
- Examples: `hex 1F4 to decimal`
- Also understood: `hex <value> to decimal`, `hexadecimal <value> to decimal`, `decimal of hex <value>`, `hex <value> as number`
- Safety: Safe. Runs straight away.
- In Windows: Reads the digits with `[Convert]::ToInt64` in base 16. Up to 15 hexadecimal digits are accepted.
- The line it runs (PowerShell): `$v = (<value>).Trim() -replace '^0[xX]', ''; if ($v -match '^[0-9a-fA-F]+$' -and $v.Length -le 15) { [Convert]::ToInt64($v, 16) } else { 'A hexadecimal number has only the digits 0 to 9 and the letters A to F, at most 15 of them.' }`

### html encode

Converts text so that it can be shown inside a web page as written, for example < becomes &lt;.

- How to type it: `html encode <text>`
- Examples: `html encode <b>Total</b>`
- Also understood: `encode html <text>`, `encode <text> for html`, `html escape <text>`, `escape html <text>`
- Safety: Safe. Runs straight away.
- In Windows: Uses `[System.Net.WebUtility]::HtmlEncode`, which replaces < > & and quotation marks with their HTML entities.
- The line it runs (PowerShell): `[System.Net.WebUtility]::HtmlEncode(<text>)`

### html decode

Converts HTML entities back to ordinary characters, for example &amp; becomes &.

- How to type it: `html decode <text>`
- Examples: `html decode &lt;b&gt;Total&lt;/b&gt;`
- Also understood: `decode html <text>`, `decode <text> from html`, `html unescape <text>`, `unescape html <text>`
- Safety: Safe. Runs straight away.
- In Windows: Uses `[System.Net.WebUtility]::HtmlDecode`.
- The line it runs (PowerShell): `[System.Net.WebUtility]::HtmlDecode(<text>)`

### uppercase

Prints a piece of text in capital letters.

- How to type it: `uppercase <text>`
- Examples: `uppercase quarterly report`
- Also understood: `upper case <text>`, `capitals <text>`, `text <text> in capitals`, `text <text> in upper case`, `capitalise <text>`, `capitalize <text>`
- Safety: Safe. Runs straight away.
- In Windows: Uses the `ToUpper` method of the text.
- The line it runs (PowerShell): `(<text>).ToUpper()`

### lowercase

Prints a piece of text in small letters.

- How to type it: `lowercase <text>`
- Examples: `lowercase QUARTERLY REPORT`
- Also understood: `lower case <text>`, `small letters <text>`, `text <text> in small letters`, `text <text> in lower case`
- Safety: Safe. Runs straight away.
- In Windows: Uses the `ToLower` method of the text.
- The line it runs (PowerShell): `(<text>).ToLower()`

### text length

Counts the characters and words of a piece of text you type. Put the text in double quotes to keep its spacing exactly as typed.

- How to type it: `text length <text>`
- Examples: `text length The quick brown fox`
- Also understood: `length of text <text>`, `count characters in text <text>`, `how long is text <text>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the `Length` of the text and counts its words by splitting at spaces.
- The line it runs (PowerShell): `$t = <text>; [pscustomobject]@{ Characters = $t.Length; Words = @($t -split ' +' | Where-Object { $_ }).Count } | Format-List`

### unix time now

Shows the present moment as a Unix timestamp, the number of seconds since 1 January 1970 UTC.

- How to type it: `unix time now`
- Examples: `unix time now`
- Also understood: `unix timestamp now`, `current unix time`, `current unix timestamp`, `epoch time now`
- Safety: Safe. Runs straight away.
- In Windows: Reads `[DateTimeOffset]::UtcNow.ToUnixTimeSeconds()`.
- The line it runs (PowerShell): `[DateTimeOffset]::UtcNow.ToUnixTimeSeconds()`

### date to unix time

Converts a date, with or without a time of day, to a Unix timestamp in seconds. The date is read as the local time of this PC.

- How to type it: `unix time of <date>`
- Examples: `unix time of 2026-12-25`
- Also understood: `unix time of <date>`, `unix timestamp of <date>`, `timestamp of date <date>`, `convert date <date> to unix time`, `epoch of <date>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the date with `[datetime]::Parse`, which follows the date format of Windows, so the form 2026-12-25 or 2026-12-25 14:30 is the safest.
- The line it runs (PowerShell): `([DateTimeOffset][datetime]::Parse(<date>)).ToUnixTimeSeconds()`

### colour to rgb

Converts a six-digit colour code such as 03371B, with or without # in front, to its red, green and blue values.

- How to type it: `colour <code> to rgb`
- Examples: `colour 03371B to rgb`
- Also understood: `colour <hex> to rgb`, `colour code <hex> to rgb`, `rgb of colour <hex>`, `rgb of color <hex>`, `hex colour <hex> to rgb`, `hex color <hex> to rgb`
- Safety: Safe. Runs straight away.
- In Windows: Splits the code into three pairs of hexadecimal digits and converts each pair to a number from 0 to 255.
- The line it runs (PowerShell): `$h = (<hex>).Trim().TrimStart('#'); if ($h -match '^[0-9a-fA-F]+$' -and $h.Length -eq 6) { 'rgb(' + [Convert]::ToInt32($h.Substring(0, 2), 16) + ', ' + [Convert]::ToInt32($h.Substring(2, 2), 16) + ', ' + [Convert]::ToInt32($h.Substring(4, 2), 16) + ')' } else { 'Type a six-digit colour code, for example: colour 03371B to rgb' }`

### rgb to colour

Converts red, green and blue values from 0 to 255 to a six-digit colour code.

- How to type it: `rgb <red> <green> <blue> to hex`
- Examples: `rgb 3 55 27 to hex`
- Also understood: `rgb <values> to hex`, `rgb <values> to colour`, `rgb <values> to color`, `hex of rgb <values>`, `colour code of rgb <values>`
- Safety: Safe. Runs straight away.
- In Windows: Takes three whole numbers separated by spaces or commas and writes each one as two hexadecimal digits.
- The line it runs (PowerShell): `$p = @((<values>) -split '[ ,]+' | Where-Object { $_ }); if ($p.Count -eq 3 -and -not ($p | Where-Object { $_ -notmatch '^[0-9]+$' -or $_.Length -gt 3 -or [int]$_ -gt 255 })) { '#' + (($p | ForEach-Object { ([int]$_).ToString('X2') }) -join '') } else { 'Type three numbers from 0 to 255, for example: rgb 3 55 27 to hex' }`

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

### drivers report

Saves the list of installed device drivers with type, state and file details to a dated text file in Documents.

- How to type it: `drivers report`
- Examples: `drivers report`
- Also understood: `save driver list`, `driver list to file`, `driver report`, `save drivers report`
- Safety: Safe. Runs straight away.
- In Windows: Runs `driverquery /v /fo list`. The result is written with `Out-File` to a new file whose name carries the date and time; if that name is already taken, nothing is written.
- The line it runs (PowerShell): `$f = Join-Path ([Environment]::GetFolderPath('MyDocuments')) ('pc-report-drivers-' + (Get-Date -Format 'yyyy-MM-dd-HHmmss') + '.txt'); if (Test-Path -LiteralPath $f) { 'Not saved: ' + $f + ' already exists. Wait a second and try again.' } else { driverquery /v /fo list | Out-File -LiteralPath $f -Encoding utf8 -Width 300; 'Saved: ' + $f }`

### updates report

Saves the complete list of installed Windows updates with KB number, type, date and installer to a dated text file in Documents.

- How to type it: `updates report`
- Examples: `updates report`
- Also understood: `save update list`, `hotfix report`, `hotfix list to file`, `installed updates report`, `installed updates to file`
- Safety: Safe. Runs straight away.
- In Windows: Reads all installed updates with `Get-HotFix`, newest first. The result is written with `Out-File` to a new file whose name carries the date and time; if that name is already taken, nothing is written.
- The line it runs (PowerShell): `$f = Join-Path ([Environment]::GetFolderPath('MyDocuments')) ('pc-report-updates-' + (Get-Date -Format 'yyyy-MM-dd-HHmmss') + '.txt'); if (Test-Path -LiteralPath $f) { 'Not saved: ' + $f + ' already exists. Wait a second and try again.' } else { Get-HotFix | Sort-Object InstalledOn -Descending | Select-Object HotFixID, Description, InstalledOn, InstalledBy | Format-Table -AutoSize | Out-File -LiteralPath $f -Encoding utf8 -Width 300; 'Saved: ' + $f }`

### saved reports

Lists the report files that were saved to your Documents folder, newest first.

- How to type it: `saved reports`
- Examples: `saved reports`
- Also understood: `my reports`, `pc reports`, `report files`, `reports in documents`
- Safety: Safe. Runs straight away.
- In Windows: Lists the files named pc-report-* in the Documents folder with `Get-ChildItem`.
- The line it runs (PowerShell): `$d = [Environment]::GetFolderPath('MyDocuments'); $r = @(Get-ChildItem -LiteralPath $d -Filter 'pc-report-*' -File | Sort-Object LastWriteTime -Descending); if ($r.Count -eq 0) { 'No saved reports were found in ' + $d } else { 'Folder: ' + $d; $r | Select-Object LastWriteTime, @{ n = 'Size KB'; e = { [math]::Round($_.Length / 1KB, 1) } }, Name | Format-Table -AutoSize }`

### hardware inventory

Shows the hardware of this PC in one overview: mainboard and BIOS, processor, each memory module, disks and graphics adapters.

- How to type it: `hardware inventory`
- Examples: `hardware inventory`
- Also understood: `hardware overview`, `hardware summary`, `hardware report`, `pc hardware`, `memory modules`, `ram modules`
- Safety: Safe. Runs straight away.
- In Windows: Reads `Win32_BaseBoard`, `Win32_BIOS`, `Win32_Processor`, `Win32_PhysicalMemory`, `Win32_DiskDrive` and `Win32_VideoController` with `Get-CimInstance`. Nothing is written to a file.
- The line it runs (PowerShell): `'Mainboard and BIOS'; Get-CimInstance Win32_BaseBoard | Format-List Manufacturer, Product; Get-CimInstance Win32_BIOS | Format-List Manufacturer, SMBIOSBIOSVersion, ReleaseDate; 'Processor'; Get-CimInstance Win32_Processor | Format-List Name, NumberOfCores, NumberOfLogicalProcessors, MaxClockSpeed; 'Memory modules'; Get-CimInstance Win32_PhysicalMemory | Select-Object DeviceLocator, Manufacturer, PartNumber, Speed, @{ n = 'GB'; e = { [math]::Round($_.Capacity / 1GB, 1) } } | Format-Table -AutoSize; 'Disks'; Get-CimInstance Win32_DiskDrive | Select-Object Model, InterfaceType, MediaType, @{ n = 'GB'; e = { [math]::Round($_.Size / 1GB, 1) } } | Format-Table -AutoSize; 'Graphics'; Get-CimInstance Win32_VideoController | Format-List Name, DriverVersion, VideoModeDescription`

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

### container restart

Stops one container and starts it again.

- How to type it: `restart container <container>`
- Examples: `restart container web`
- Also understood: `restart container <container>`, `reboot container <container>`, `bounce container <container>`, `reload container <container>`
- Safety: **Caution.** Asks yes or no first. This stops and restarts the container <container>. Its service is unavailable for a few seconds, open connections to it are cut and anything it kept only in memory is gone.
- In Windows: Runs `docker restart` for the container.
- The line it runs (cmd): `docker restart <container>`
- Needs `docker` to be installed.

### image remove

Deletes one Docker image from this PC.

- How to type it: `image remove <image>`
- Examples: `image remove nginx:latest`
- Also understood: `image delete <image>`, `drop image <image>`, `container image remove <image>`, `get rid of image <image>`
- Safety: **Caution.** Asks yes or no first. This deletes the image <image> from this PC. To use it again it must be downloaded or built again, which fails for an image that exists nowhere else, and Docker refuses while a container uses it.
- In Windows: Runs `docker rmi` without force. The name with its tag, or the image ID, can be given.
- The line it runs (cmd): `docker rmi <image>`
- Needs `docker` to be installed.

### container disk use

Shows how much disk space Docker uses for images, containers, volumes and build cache, and how much can be freed.

- How to type it: `container disk use`
- Examples: `container disk use`
- Also understood: `container disk usage`, `disk space used by docker`, `disk use of docker`, `space used by docker`, `how much space does docker use`
- Safety: Safe. Runs straight away.
- In Windows: Runs `docker system df`.
- The line it runs (cmd): `docker system df`
- Needs `docker` to be installed.

### container networks

Lists the Docker networks on this PC with their driver.

- How to type it: `container networks`
- Examples: `container networks`
- Also understood: `networks of docker`, `networks in docker`, `container network list`
- Safety: Safe. Runs straight away.
- In Windows: Runs `docker network ls`.
- The line it runs (cmd): `docker network ls`
- Needs `docker` to be installed.

### container volumes

Lists the Docker volumes, the storage that outlives containers, on this PC.

- How to type it: `container volumes`
- Examples: `container volumes`
- Also understood: `volumes of docker`, `volumes in docker`, `container volume list`, `container storage volumes`
- Safety: Safe. Runs straight away.
- In Windows: Runs `docker volume ls`.
- The line it runs (cmd): `docker volume ls`
- Needs `docker` to be installed.

### container engine info

Shows whether the Docker engine is running, its version and how many containers and images it holds.

- How to type it: `container engine info`
- Examples: `container engine info`, `is docker running`
- Also understood: `container engine status`, `info about docker`, `status of docker`, `version of docker`, `is docker running`
- Safety: Safe. Runs straight away.
- In Windows: Runs `docker info`, which reports the client and, when Docker Desktop is running, the engine.
- The line it runs (cmd): `docker info`
- Needs `docker` to be installed.

### compose up

Starts the services of the Compose project in the current folder in the background.

- How to type it: `compose up`
- Examples: `compose up`
- Also understood: `compose project up`, `bring up compose project`, `launch compose project`, `compose start services`
- Safety: **Caution.** Asks yes or no first. This starts every service in this folder's Compose file. Missing images are downloaded or built, which can take time and disk space, and the ports named in the file are opened on this PC.
- In Windows: Runs `docker compose up --detach` (Compose version 2). It needs a compose.yaml or docker-compose.yml file in the current folder.
- The line it runs (cmd): `docker compose up --detach`
- Needs `docker` to be installed.

### compose down

Stops the services of the Compose project in the current folder and removes their containers and networks.

- How to type it: `compose down`
- Examples: `compose down`
- Also understood: `compose project down`, `bring down compose project`, `tear down compose project`, `take down compose project`
- Safety: **Caution.** Asks yes or no first. This stops this folder's Compose services and deletes their containers and networks, so files written inside those containers are lost. Named volumes and images are kept.
- In Windows: Runs `docker compose down` (Compose version 2) without the volumes option.
- The line it runs (cmd): `docker compose down`
- Needs `docker` to be installed.

### shell in container

Opens a command line inside a running container.

- How to type it: `shell in container <container>`
- Examples: `shell in container web`
- Also understood: `container shell <container>`, `enter container <container>`, `terminal in container <container>`, `step into container <container>`, `command line in container <container>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `docker exec -it` with the program `sh`, which nearly every Linux image contains. Type `exit` to come back. Commands typed there act inside the container.
- The line it runs (cmd): `docker exec -it <container> sh`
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

### running linux distributions

Lists the Linux distributions that are running at the moment.

- How to type it: `running linux distributions`
- Examples: `running linux distributions`
- Also understood: `running linux distros`, `active linux distributions`, `which linux distributions are running`, `is linux running`
- Safety: Safe. Runs straight away.
- In Windows: Runs `wsl --list --running`.
- The line it runs (cmd): `wsl --list --running`
- Needs `wsl` to be installed.

### linux subsystem version

Shows the version of WSL, its Linux kernel and its graphics components.

- How to type it: `linux subsystem version`
- Examples: `linux subsystem version`
- Also understood: `version of wsl`, `version of linux subsystem`, `linux kernel version`, `kernel version of wsl`
- Safety: Safe. Runs straight away.
- In Windows: Runs `wsl --version`. Only the WSL from the Microsoft Store knows this option; the older built-in WSL prints its help text instead.
- The line it runs (cmd): `wsl --version`
- Needs `wsl` to be installed.

### terminate linux distribution

Stops one running Linux distribution and leaves the others running.

- How to type it: `terminate linux distribution <name>`
- Examples: `terminate linux distribution Ubuntu`
- Also understood: `terminate linux distro <name>`, `halt linux distribution <name>`, `shut down linux distribution <name>`, `linux stop <name>`
- Safety: **Caution.** Asks yes or no first. This ends the distribution <name> immediately. Every program and terminal open in it is closed and unsaved work there is lost, although its files stay and it starts again when opened.
- In Windows: Runs `wsl --terminate` for the distribution.
- The line it runs (cmd): `wsl --terminate <name>`
- Needs `wsl` to be installed.

### upgrade linux subsystem

Downloads and installs the newest version of WSL and its Linux kernel.

- How to type it: `upgrade linux subsystem`
- Examples: `upgrade linux subsystem`
- Also understood: `upgrade wsl`, `linux subsystem update`, `newest version of wsl`, `bring wsl up to date`
- Safety: **Caution.** Asks yes or no first. This downloads and installs a newer WSL from Microsoft. Windows may ask for administrator permission, and the new version takes effect only after Linux is shut down, which closes open sessions.
- In Windows: Runs `wsl --update`. An internet connection is needed. The distributions and their files are not changed.
- The line it runs (cmd): `wsl --update`
- Needs `wsl` to be installed.

### available linux distributions

Lists the Linux distributions that Microsoft offers for installation, with the names to use.

- How to type it: `available linux distributions`
- Examples: `available linux distributions`
- Also understood: `available linux distros`, `linux distributions to install`, `linux distributions online`, `which linux distributions can be installed`
- Safety: Safe. Runs straight away.
- In Windows: Runs `wsl --list --online`. An internet connection is needed. Use a name from the NAME column with `add linux distribution`.
- The line it runs (cmd): `wsl --list --online`
- Needs `wsl` to be installed.

### linux home folder

Opens the home folder of the default Linux distribution in File Explorer.

- How to type it: `linux home folder`
- Examples: `linux home folder`
- Also understood: `linux home in explorer`, `browse linux home`, `explore linux home`, `linux files in explorer`, `linux home`
- Safety: Safe. Runs straight away.
- In Windows: Runs `wsl --cd ~ -e explorer.exe .`, which starts the default distribution if needed and asks Explorer to open its home folder.
- The line it runs (cmd): `wsl --cd ~ -e explorer.exe .`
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

### project security audit

Checks the packages of the Node.js project in the current folder against the list of known security problems.

- How to type it: `project security audit`
- Examples: `project security audit`
- Also understood: `audit project packages`, `audit project dependencies`, `security problems in project packages`, `vulnerable project packages`, `vulnerabilities in project`
- Safety: Safe. Runs straight away.
- In Windows: Runs `npm audit`, which sends the package names and versions from the lock file to the package registry and prints the report. Nothing is changed.
- The line it runs (cmd): `npm audit`
- Needs `npm` to be installed.

### package cache of node

Shows where npm keeps its download cache and how much disk space the cache uses.

- How to type it: `package cache of node`
- Examples: `package cache of node`
- Also understood: `cache of npm`, `size of npm cache`, `cache size of npm`, `how big is npm cache`, `cache size of node packages`
- Safety: Safe. Runs straight away.
- In Windows: Asks npm for its cache folder with `npm config get cache` and adds up the size of the files in it. Nothing is deleted. A large cache can take a minute to measure.
- The line it runs (PowerShell): `$c = npm.cmd config get cache; $m = Get-ChildItem -LiteralPath $c -Recurse -File -Force -ErrorAction SilentlyContinue | Measure-Object -Property Length -Sum; [pscustomobject]@{ Folder = $c; Files = $m.Count; SizeMB = [math]::Round($m.Sum / 1MB, 1) } | Format-List`
- Needs `npm` to be installed.

### installed pythons

Shows the Python version in use and every Python program found on this PC, in the order Windows searches them.

- How to type it: `installed pythons`
- Examples: `installed pythons`
- Also understood: `installed python versions`, `installations of python`, `version and location of python`, `location of python`, `all python versions`
- Safety: Safe. Runs straight away.
- In Windows: Runs `python --version`, lists every python, python3 and py program in PATH with its folder, and asks the Python launcher (`py -0p`) for the versions it knows when the launcher is installed.
- The line it runs (PowerShell): `python --version; Get-Command python, python3, py -CommandType Application -All -ErrorAction SilentlyContinue | Select-Object Name, Version, Source | Format-Table -AutoSize; if (Get-Command py -CommandType Application -ErrorAction SilentlyContinue) { 'Versions known to the Python launcher:'; py -0p }`
- Needs `python` to be installed.

### package cache of python

Shows where pip keeps its download cache, how many files it holds and how much disk space it uses.

- How to type it: `package cache of python`
- Examples: `package cache of python`
- Also understood: `cache of pip`, `size of pip cache`, `cache size of pip`, `how big is pip cache`, `cache size of python packages`
- Safety: Safe. Runs straight away.
- In Windows: Runs `pip cache info` (pip 20.1 or newer). Nothing is deleted.
- The line it runs (cmd): `pip cache info`
- Needs `pip` to be installed.

### serve folder on port

Starts a simple web server that offers the files of the current folder on the port you choose.

- How to type it: `serve folder on port <port>`
- Examples: `serve folder on port 8000`
- Also understood: `serve this folder on port <port>`, `web server on port <port>`, `local web server on port <port>`, `host this folder on port <port>`, `share folder over http on port <port>`
- Safety: **Caution.** Asks yes or no first. This offers every file in the current folder, unencrypted and without a password, on port <port> to this PC and to other devices on your network if the firewall allows it. Press Ctrl+C to stop it.
- In Windows: Runs `python -m http.server` with the port. The address on this PC is http://localhost:<port>. Windows Firewall may ask whether to allow Python.
- The line it runs (cmd): `python -m http.server <port>`
- Needs `python` to be installed.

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

### unmerged branches

Lists the local branches that hold commits the current branch does not have yet.

- How to type it: `unmerged branches`
- Examples: `unmerged branches`
- Also understood: `branches not merged`, `branches not yet merged`, `which branches are not merged`, `branches with unmerged work`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git branch --no-merged` without the pager.
- The line it runs (cmd): `git --no-pager branch --no-merged`
- Needs `git` to be installed.

### search code history

Lists the commits that added or removed your text anywhere in the files of the repository.

- How to type it: `search code history for <text>`
- Examples: `search code history for apiKey`
- Also understood: `search history for <text>`, `commits that added or removed <text>`, `commits that changed text <text>`, `when was <text> added`, `when was <text> removed`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git log --oneline -S` with your text, without the pager. Upper and lower case must match. A large history can take a while.
- The line it runs (cmd): `git --no-pager log --oneline -S <text>`
- Needs `git` to be installed.

### stash list

Lists the sets of changes that were put aside with stash, newest first.

- How to type it: `stash list`
- Examples: `stash list`
- Also understood: `stashes`, `stashed changes`, `saved stashes`, `what is in stash`, `contents of stash`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git stash list` without the pager. An empty result means nothing is stashed.
- The line it runs (cmd): `git --no-pager stash list`
- Needs `git` to be installed.

### change remote address

Changes the address that the remote named origin points to.

- How to type it: `change remote address to <address>`
- Examples: `change remote address to https://github.com/example/project.git`
- Also understood: `change origin address to <url>`, `change remote url to <url>`, `point origin to <url>`, `point remote to <url>`, `remote address is now <url>`
- Safety: **Caution.** Asks yes or no first. This changes where pull, push and fetch connect for the remote named origin. A wrong address makes them fail or sends your commits to another repository, and the old address is not kept.
- In Windows: Runs `git remote set-url origin` with the address. No commits or files are changed. Check the result with `remotes`.
- The line it runs (cmd): `git remote set-url origin <url>`
- Needs `git` to be installed.

### fetch all

Downloads the new commits and branches of every remote without changing your own branches or files.

- How to type it: `fetch all`
- Examples: `fetch all`
- Also understood: `fetch from all remotes`, `fetch latest`, `download remote changes without merging`, `refresh remote branches`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git fetch --all`. Only the remote-tracking branches are updated; use `pull` to bring the commits into your branch.
- The line it runs (cmd): `git fetch --all`
- Needs `git` to be installed.

### repository size

Shows how many objects the repository stores and how much disk space its history uses.

- How to type it: `repository size`
- Examples: `repository size`
- Also understood: `repo size`, `size of repo`, `size of repository`, `object count of repo`, `how big is this repo`
- Safety: Safe. Runs straight away.
- In Windows: Runs `git count-objects -v -H`. The line size-pack is the compressed history; the working files are not counted.
- The line it runs (cmd): `git count-objects -v -H`
- Needs `git` to be installed.

## Cloud accounts

GitHub, Azure, AWS and Google Cloud account and project detail.

### github account

Prints the GitHub account you are signed in as, with its name, page address, public repository count and follower counts.

- How to type it: `github account`
- Examples: `github account`
- Also understood: `github profile`, `which github account`, `signed in github account`
- Safety: Safe. Runs straight away.
- In Windows: Runs `gh api user` and prints the account fields as a short list. No token or password is shown.
- The line it runs (PowerShell): `gh api user | ConvertFrom-Json | Format-List login, name, html_url, public_repos, followers, following`
- Needs `gh` to be installed.

### github sign in status

Shows whether the GitHub CLI is signed in, to which account and host, and which permissions the sign-in holds.

- How to type it: `github sign in status`
- Examples: `github sign in status`
- Also understood: `github login status`, `github authentication status`, `am i signed in to github`, `github connection status`
- Safety: Safe. Runs straight away.
- In Windows: Runs `gh auth status`. The token itself is never printed, only its type and permissions.
- The line it runs (cmd): `gh auth status`
- Needs `gh` to be installed.

### github repos

Lists up to 30 repositories owned by the GitHub account you are signed in as, with visibility and last update.

- How to type it: `github repos`
- Examples: `github repos`
- Also understood: `repos on github`, `repositories on github`, `github repo list`
- Safety: Safe. Runs straight away.
- In Windows: Runs `gh repo list --limit 30`, which lists repositories of the signed-in account. Repositories you only collaborate on are not included.
- The line it runs (cmd): `gh repo list --limit 30`
- Needs `gh` to be installed.

### github notifications count

Prints how many unread GitHub notifications are waiting, checking at most the first 100.

- How to type it: `github notifications count`
- Examples: `github notifications count`
- Also understood: `github notifications`, `unread github notifications`, `how many github notifications`, `github notification count`
- Safety: Safe. Runs straight away.
- In Windows: Runs `gh api notifications` with a page size of 100 and prints only the count, so a result of 100 can mean 100 or more. Nothing is marked as read.
- The line it runs (cmd): `gh api notifications?per_page=100 --jq length`
- Needs `gh` to be installed.

### azure account

Prints the Azure subscription currently in use, with its name, tenant and state.

- How to type it: `azure account`
- Examples: `azure account`
- Also understood: `current azure subscription`, `which azure subscription`, `active azure account`
- Safety: Safe. Runs straight away.
- In Windows: Runs `az account show`. Later Azure commands act on this subscription until it is switched.
- The line it runs (cmd): `az account show`
- Needs `az` to be installed.

### azure subscriptions

Lists every Azure subscription your sign-in can reach, with its state and which one is current.

- How to type it: `azure subscriptions`
- Examples: `azure subscriptions`
- Also understood: `azure subscription list`, `subscriptions in azure`, `available azure subscriptions`, `azure accounts list`
- Safety: Safe. Runs straight away.
- In Windows: Runs `az account list --output table`. The current subscription is marked in the IsDefault column.
- The line it runs (cmd): `az account list --output table`
- Needs `az` to be installed.

### azure resource groups

Lists the resource groups in the current Azure subscription, with their region.

- How to type it: `azure resource groups`
- Examples: `azure resource groups`
- Also understood: `resource groups in azure`, `azure groups list`, `resource groups`, `azure resource group list`
- Safety: Safe. Runs straight away.
- In Windows: Runs `az group list --output table` against the current subscription only.
- The line it runs (cmd): `az group list --output table`
- Needs `az` to be installed.

### switch azure subscription

Makes one Azure subscription, given by its ID or a name without spaces, the current one for later commands.

- How to type it: `switch azure subscription <subscription>`
- Examples: `switch azure subscription 00000000-1111-2222-3333-444444444444`
- Also understood: `use azure subscription <subscription>`, `change azure subscription to <subscription>`, `azure subscription <subscription>`, `switch to azure subscription <subscription>`
- Safety: **Caution.** Asks yes or no first. This makes <subscription> the default Azure subscription on this PC. Anything you then create, change or delete in Azure acts there until you switch back, so check the subscription carefully first.
- In Windows: Runs `az account set --subscription`. The choice is saved by the Azure CLI and stays until it is switched again.
- The line it runs (cmd): `az account set --subscription <subscription>`
- Needs `az` to be installed.

### identity on aws

Prints the AWS account and identity your current credentials act as, with the account number and identity address.

- How to type it: `identity on aws`
- Examples: `identity on aws`
- Also understood: `which aws account`, `caller identity on aws`, `signed in aws account`, `amazon identity`
- Safety: Safe. Runs straight away.
- In Windows: Runs `aws sts get-caller-identity`, which asks AWS who the configured credentials belong to. No secret key is shown.
- The line it runs (cmd): `aws sts get-caller-identity`
- Needs `aws` to be installed.

### profiles on aws

Lists the named AWS profiles set up on this PC, one per line.

- How to type it: `profiles on aws`
- Examples: `profiles on aws`
- Also understood: `profile list on aws`, `profiles in aws`, `available aws profiles`, `configured aws profiles`
- Safety: Safe. Runs straight away.
- In Windows: Runs `aws configure list-profiles`, which reads the profile names from the AWS configuration files. No keys are shown.
- The line it runs (cmd): `aws configure list-profiles`
- Needs `aws` to be installed.

### region on aws

Prints the default AWS region set for the default profile on this PC, such as eu-west-1.

- How to type it: `region on aws`
- Examples: `region on aws`
- Also understood: `default aws region`, `configured aws region`, `which aws region`, `region for aws`
- Safety: Safe. Runs straight away.
- In Windows: Runs `aws configure get region`, which reads the default profile only. A region set by an environment variable or another profile is not shown.
- The line it runs (cmd): `aws configure get region`
- Needs `aws` to be installed.

### google cloud account

Lists the Google Cloud accounts signed in on this PC, with the active one marked.

- How to type it: `google cloud account`
- Examples: `google cloud account`
- Also understood: `gcp account`, `google cloud sign in status`, `which google cloud account`, `active google cloud account`
- Safety: Safe. Runs straight away.
- In Windows: Runs `gcloud auth list`. The active account is the one marked with a star.
- The line it runs (cmd): `gcloud auth list`
- Needs `gcloud` to be installed.

### google cloud projects

Lists the Google Cloud projects the active account can reach, with each project ID, name and number.

- How to type it: `google cloud projects`
- Examples: `google cloud projects`
- Also understood: `gcp projects`, `projects in google cloud`, `google cloud project list`, `available google cloud projects`
- Safety: Safe. Runs straight away.
- In Windows: Runs `gcloud projects list` for the active account. A long list can take a few seconds to arrive.
- The line it runs (cmd): `gcloud projects list`
- Needs `gcloud` to be installed.

## Kubernetes

Kubernetes contexts, namespaces, pods, services, deployments and nodes through kubectl.

### cluster current context

Prints the name of the Kubernetes context kubectl is using now, which decides which cluster later commands act on.

- How to type it: `cluster current context`
- Examples: `cluster current context`
- Also understood: `current cluster context`, `current kubernetes context`, `which cluster am i using`, `active cluster context`
- Safety: Safe. Runs straight away.
- In Windows: Runs `kubectl config current-context`. Nothing is changed.
- The line it runs (cmd): `kubectl config current-context`
- Needs `kubectl` to be installed.

### cluster contexts

Lists every Kubernetes context in the configuration file, with its cluster, user and namespace; the current one is marked.

- How to type it: `cluster contexts`
- Examples: `cluster contexts`
- Also understood: `kubernetes contexts`, `contexts of cluster`, `available cluster contexts`, `cluster context list`
- Safety: Safe. Runs straight away.
- In Windows: Runs `kubectl config get-contexts`. Nothing is changed.
- The line it runs (cmd): `kubectl config get-contexts`
- Needs `kubectl` to be installed.

### switch cluster context

Makes one named Kubernetes context the current one, so later commands act on that cluster and namespace.

- How to type it: `switch cluster context <context>`
- Examples: `switch cluster context minikube`
- Also understood: `use cluster context <context>`, `change cluster context to <context>`, `switch kubernetes context <context>`, `cluster context <context>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `kubectl config use-context`. The choice is saved in the configuration file and stays until it is switched again.
- The line it runs (cmd): `kubectl config use-context <context>`
- Needs `kubectl` to be installed.

### cluster namespaces

Lists the namespaces in the current cluster, with their state and age.

- How to type it: `cluster namespaces`
- Examples: `cluster namespaces`
- Also understood: `kubernetes namespaces`, `namespaces in cluster`, `namespaces`, `cluster namespace list`
- Safety: Safe. Runs straight away.
- In Windows: Runs `kubectl get namespaces` against the current context.
- The line it runs (cmd): `kubectl get namespaces`
- Needs `kubectl` to be installed.

### cluster pods

Lists the pods in the current namespace, with whether each is ready, its state, restarts and age.

- How to type it: `cluster pods`
- Examples: `cluster pods`
- Also understood: `kubernetes pods`, `pods`, `pods in current namespace`, `running pods in cluster`
- Safety: Safe. Runs straight away.
- In Windows: Runs `kubectl get pods` in the namespace of the current context.
- The line it runs (cmd): `kubectl get pods`
- Needs `kubectl` to be installed.

### pods in namespace

Lists the pods in one named namespace, with whether each is ready, its state, restarts and age.

- How to type it: `pods in namespace <namespace>`
- Examples: `pods in namespace kube-system`
- Also understood: `cluster pods in <namespace>`, `pods of namespace <namespace>`, `kubernetes pods in <namespace>`, `namespace <namespace> pods`
- Safety: Safe. Runs straight away.
- In Windows: Runs `kubectl get pods --namespace` for the named namespace, whatever namespace the current context uses.
- The line it runs (cmd): `kubectl get pods --namespace <namespace>`
- Needs `kubectl` to be installed.

### namespace services

Lists the Kubernetes services in one named namespace, with their type, addresses and ports.

- How to type it: `namespace services <namespace>`
- Examples: `namespace services default`
- Also understood: `cluster services in <namespace>`, `kubernetes services in <namespace>`, `namespace <namespace> services`, `service list in namespace <namespace>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `kubectl get services --namespace` for the named namespace. These are cluster services, not Windows services.
- The line it runs (cmd): `kubectl get services --namespace <namespace>`
- Needs `kubectl` to be installed.

### cluster deployments

Lists the deployments in the current namespace, with how many replicas are ready and up to date.

- How to type it: `cluster deployments`
- Examples: `cluster deployments`
- Also understood: `kubernetes deployments`, `deployments`, `deployments in current namespace`, `cluster deployment list`
- Safety: Safe. Runs straight away.
- In Windows: Runs `kubectl get deployments` in the namespace of the current context.
- The line it runs (cmd): `kubectl get deployments`
- Needs `kubectl` to be installed.

### cluster nodes

Lists the machines that make up the current cluster, with each node's state, roles and Kubernetes version.

- How to type it: `cluster nodes`
- Examples: `cluster nodes`
- Also understood: `kubernetes nodes`, `nodes in cluster`, `cluster machines`, `cluster node list`
- Safety: Safe. Runs straight away.
- In Windows: Runs `kubectl get nodes` against the current context.
- The line it runs (cmd): `kubectl get nodes`
- Needs `kubectl` to be installed.

### pod logs

Shows the last 50 log lines written by one pod in the current namespace.

- How to type it: `pod logs <pod>`
- Examples: `pod logs web-7d9f4c6b5-x2abc`
- Also understood: `logs of pod <pod>`, `pod log <pod>`, `recent logs of pod <pod>`, `output of pod <pod>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `kubectl logs --tail 50` for the pod. If the pod has several containers, kubectl asks for a container name and reports an error instead.
- The line it runs (cmd): `kubectl logs <pod> --tail 50`
- Needs `kubectl` to be installed.

### describe pod

Shows the full detail of one pod in the current namespace: its containers, addresses, state and recent events.

- How to type it: `describe pod <pod>`
- Examples: `describe pod web-7d9f4c6b5-x2abc`
- Also understood: `pod details <pod>`, `details of pod <pod>`, `pod information <pod>`, `inspect pod <pod>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `kubectl describe pod`. The events at the end usually explain a pod that will not start.
- The line it runs (cmd): `kubectl describe pod <pod>`
- Needs `kubectl` to be installed.

### pod delete

Deletes one pod in the current namespace at once.

- How to type it: `pod delete <pod>`
- Examples: `pod delete web-7d9f4c6b5-x2abc`
- Also understood: `cluster delete pod <pod>`, `kubernetes delete pod <pod>`, `pod removal <pod>`, `named pod delete <pod>`
- Safety: **Caution.** Asks yes or no first. This deletes pod <pod> in the current namespace at once. Connections to it drop and anything it holds only in memory is lost; a controller may start a replacement, but a standalone pod is gone for good.
- In Windows: Runs `kubectl delete pod`. A pod owned by a deployment is normally replaced by a fresh one; a standalone pod is not.
- The line it runs (cmd): `kubectl delete pod <pod>`
- Needs `kubectl` to be installed.

### scale deployment

Sets how many replicas of one deployment run in the current namespace.

- How to type it: `scale deployment <deployment> to <count>`
- Examples: `scale deployment web to 3`
- Also understood: `deployment <deployment> replicas <count>`, `change deployment <deployment> replicas to <count>`, `cluster scale <deployment> to <count>`
- Safety: **Caution.** Asks yes or no first. This sets deployment <deployment> to <count> replica(s) in the current namespace. Scaling down ends the extra pods and their connections; scaling to 0 takes it offline until it is scaled back up.
- In Windows: Runs `kubectl scale deployment --replicas`. The new count stays in place until it is changed again or the deployment is updated.
- The line it runs (cmd): `kubectl scale deployment <deployment> --replicas=<count>`
- Needs `kubectl` to be installed.

### cluster version

Prints the kubectl version on this PC and the Kubernetes version of the current cluster.

- How to type it: `cluster version`
- Examples: `cluster version`
- Also understood: `kubernetes version`, `version of cluster`, `version information of cluster`, `cluster and kubectl versions`
- Safety: Safe. Runs straight away.
- In Windows: Runs `kubectl version`, which asks the current cluster for its server version as well as printing the client version.
- The line it runs (cmd): `kubectl version`
- Needs `kubectl` to be installed.

### cluster config path

Prints the path of the Kubernetes configuration file kubectl reads, without printing anything inside it.

- How to type it: `cluster config path`
- Examples: `cluster config path`
- Also understood: `kubernetes config path`, `kubeconfig path`, `location of cluster config`, `cluster configuration file path`
- Safety: Safe. Runs straight away.
- In Windows: Prints the KUBECONFIG environment variable when it is set, and otherwise the default path in your user folder. The file itself is not read, so no credentials in it are shown.
- The line it runs (PowerShell): `if ($env:KUBECONFIG) { $env:KUBECONFIG } else { Join-Path $HOME '.kube\config' }`
- Needs `kubectl` to be installed.

## Classic Windows tools

Folder trees, substituted drives, NTFS compression and encryption, cabinets.

### folder tree

Draws the folder tree of a folder, including the files in every subfolder.

- How to type it: `folder tree <folder>`
- Examples: `folder tree Projects`
- Also understood: `directory tree <folder>`, `folder structure tree <folder>`, `structure of folder <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `tree` with `/F`, which lists the files as well as the folders. A large folder produces a long list.
- The line it runs (cmd): `tree <folder> /F`

### folders tree

Draws the folder tree of a folder, showing folders only and no files.

- How to type it: `folders tree <folder>`
- Examples: `folders tree Projects`
- Also understood: `folder tree folders only <folder>`, `subfolders tree <folder>`, `directory structure <folder>`, `folders under <folder> as tree`
- Safety: Safe. Runs straight away.
- In Windows: Runs `tree` without `/F`, so only folders are drawn.
- The line it runs (cmd): `tree <folder>`

### substituted drives

Lists the drive letters that currently point at folders.

- How to type it: `substituted drives`
- Examples: `substituted drives`
- Also understood: `virtual drive letters`, `mapped folder drives`, `folder drive letters`, `drive letter substitutions`
- Safety: Safe. Runs straight away.
- In Windows: Runs `subst` with no arguments, which lists each substituted drive letter and the folder it points at. Nothing is listed when there are none.
- The line it runs (cmd): `subst`

### map folder to drive

Gives a folder its own drive letter until you sign out or restart.

- How to type it: `map folder <folder> to drive <drive>`
- Examples: `map folder Projects to drive X`
- Also understood: `map folder <folder> to drive <drive>`, `assign drive <drive> to folder <folder>`, `folder <folder> as drive <drive>`, `drive letter <drive> for folder <folder>`
- Safety: **Caution.** Asks yes or no first. This makes drive <drive> point at that folder until you sign out or restart. The letter must be free, and no files are moved or copied.
- In Windows: Runs `subst` to associate the drive letter with the folder. The folder itself stays where it is, and the mapping does not survive signing out or restarting.
- The line it runs (cmd): `subst <drive> <folder>`

### unmap substituted drive

Removes a substituted drive letter, leaving the folder and its files untouched.

- How to type it: `unmap substituted drive <drive>`
- Examples: `unmap substituted drive X`
- Also understood: `disconnect folder drive <drive>`, `substituted drive remove <drive>`, `take away drive letter <drive>`
- Safety: **Caution.** Asks yes or no first. This removes drive <drive> at once, so anything using that letter loses its path. The folder and its files stay exactly where they are.
- In Windows: Runs `subst` with `/D`, which deletes the substituted drive letter only.
- The line it runs (cmd): `subst <drive> /D`

### folder compression status

Shows a summary of NTFS compression for a folder and its subfolders.

- How to type it: `folder compression status <folder>`
- Examples: `folder compression status Projects`
- Also understood: `compression status of folder <folder>`, `is folder <folder> compressed`, `ntfs compression of <folder>`, `compressed size summary <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Changes into the folder and runs `compact /Q /S`, which reports summary totals for the folder and its subfolders rather than every file. NTFS drives only.
- The line it runs (cmd): `cd /d <folder> && compact /Q /S`

### compress folder

Compresses a folder, its subfolders and their files with NTFS compression.

- How to type it: `compress folder <folder>`
- Examples: `compress folder Projects`
- Also understood: `ntfs compress <folder>`, `folder compression on <folder>`, `compress contents of <folder>`
- Safety: **Caution.** Asks yes or no first. This rewrites every file in that folder with NTFS compression, which can take a while on a large folder. It works on NTFS drives only and can be undone.
- In Windows: Changes into the folder and runs `compact /C /S /I`, so the folder, its subfolders and the files already in them are compressed, and files added later are compressed too. Errors on single files are passed over.
- The line it runs (cmd): `cd /d <folder> && compact /C /S /I`

### uncompress folder

Removes NTFS compression from a folder, its subfolders and their files.

- How to type it: `uncompress folder <folder>`
- Examples: `uncompress folder Projects`
- Also understood: `ntfs uncompress <folder>`, `folder compression off <folder>`, `decompress folder <folder>`
- Safety: **Caution.** Asks yes or no first. This rewrites every compressed file in that folder back to full size, so the folder will need more disk space. Make sure the drive has room first.
- In Windows: Changes into the folder and runs `compact /U /S /I`, so the folder, its subfolders and their files are uncompressed, and files added later are not compressed. Errors on single files are passed over.
- The line it runs (cmd): `cd /d <folder> && compact /U /S /I`

### folder encryption status

Shows which items in the top level of a folder are encrypted, marked E, and which are not, marked U.

- How to type it: `folder encryption status <folder>`
- Examples: `folder encryption status Projects`
- Also understood: `encryption status of folder <folder>`, `is folder <folder> encrypted`, `efs status of <folder>`, `encrypted items in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Changes into the folder and runs `cipher` with no switches, which reports the encryption state of that folder and the files directly in it. Subfolders are listed but their contents are not.
- The line it runs (cmd): `cd /d <folder> && cipher`

### encrypt folder

Encrypts a folder, its subfolders and their files with the Windows Encrypting File System.

- How to type it: `encrypt folder <folder>`
- Examples: `encrypt folder Projects`
- Also understood: `efs encrypt <folder>`, `folder encryption on <folder>`, `encrypt contents of <folder>`
- Safety: **Caution.** Asks yes or no first. Only your Windows account will be able to open these files. Back up your encryption certificate and key, or a reinstall or password reset can lock you out for good.
- In Windows: Runs `cipher /E /A /S:` for the folder, so existing files are encrypted as well as the folders, and files added later are encrypted too. It needs an NTFS drive and a Windows edition that supports EFS, and a file cannot be both compressed and encrypted.
- The line it runs (cmd): `cipher /E /A /S:<folder>`

### decrypt folder

Removes Encrypting File System encryption from a folder, its subfolders and their files.

- How to type it: `decrypt folder <folder>`
- Examples: `decrypt folder Projects`
- Also understood: `efs decrypt <folder>`, `folder encryption off <folder>`, `decrypt contents of <folder>`
- Safety: **Caution.** Asks yes or no first. This removes the encryption from every file in that folder, so other accounts on this PC will be able to open them. The files themselves are not deleted.
- In Windows: Runs `cipher /D /A /S:` for the folder, so the folders and the files in them are decrypted, and files added later are not encrypted.
- The line it runs (cmd): `cipher /D /A /S:<folder>`

### cabinet contents

Lists the files inside a cabinet (.cab) file without extracting them.

- How to type it: `cabinet contents <file>`
- Examples: `cabinet contents drivers.cab`
- Also understood: `contents of cabinet <file>`, `cab file contents <file>`, `files inside cabinet <file>`, `cabinet file list <file>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `expand -D`, which displays the list of files in the cabinet file and extracts nothing.
- The line it runs (cmd): `expand -D <file>`

### cabinet extract

Extracts every file from a cabinet (.cab) file into an existing folder.

- How to type it: `extract cabinet <file> into <folder>`
- Examples: `extract cabinet drivers.cab into Drivers`
- Also understood: `extract cabinet <file> into <folder>`, `extract cabinet <file> to <folder>`, `unpack cabinet <file> into <folder>`, `cabinet <file> extract to <folder>`
- Safety: **Caution.** Asks yes or no first. This extracts every file in that cabinet into the folder you named. Files already there with the same names may be overwritten.
- In Windows: Runs `expand` with `-F:*`, which selects every file in the cabinet. The destination folder must already exist.
- The line it runs (cmd): `expand <file> -F:* <folder>`

### cabinet from file

Packs one file into a new cabinet (.cab) file, refusing to overwrite an existing file.

- How to type it: `pack file <file> into cabinet <cabinet>`
- Examples: `pack file report.txt into cabinet backup.cab`
- Also understood: `pack file <file> into cabinet <cabinet>`, `cabinet <cabinet> from <file>`, `create cab <cabinet> from file <file>`, `cabinet file <cabinet> from <file>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `makecab` with the source file and the new cabinet name. If the cabinet name is already taken, nothing is written. One file only; packing a whole folder needs a directive file, which this does not do.
- The line it runs (cmd): `if exist <cabinet> (echo Not created: <cabinet> already exists. Choose another name.) else (makecab <file> <cabinet>)`

## PowerShell helpers

PowerShell commands, modules and aliases, exports, paths and settings.

### commands matching

Lists PowerShell commands whose names contain a word, with their type and source.

- How to type it: `commands matching <word> in powershell`
- Examples: `commands matching service in powershell`
- Also understood: `search powershell commands for <word>`, `command search in powershell <word>`, `matching commands for <word>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Get-Command` with the word wrapped in wildcards, so any command name containing it is listed.
- The line it runs (PowerShell): `Get-Command -Name ('*' + <word> + '*') | Select-Object Name, CommandType, Source | Sort-Object Name | Format-Table -AutoSize`

### command help summary

Shows the name, category and one-line summary of a PowerShell command.

- How to type it: `command help summary <name>`
- Examples: `command help summary Get-Service`
- Also understood: `summary help for command <name>`, `command help for <name>`, `summary of command <name>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Get-Help -Name` and shows only the name, category and synopsis. When the full help files are not installed on the PC, Windows may show a generated synopsis instead.
- The line it runs (PowerShell): `Get-Help -Name <name> | Select-Object Name, Category, Synopsis | Format-List`

### installed modules

Lists the PowerShell modules installed on this PC, one line per version found.

- How to type it: `installed powershell modules`
- Examples: `installed powershell modules`
- Also understood: `installed powershell modules`, `modules installed for powershell`, `module list for powershell`, `available powershell modules`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Get-Module -ListAvailable`, which reads the module folders on disk. A module installed in several versions appears once per version.
- The line it runs (PowerShell): `Get-Module -ListAvailable | Select-Object Name, Version, ModuleType | Sort-Object Name, Version | Format-Table -AutoSize`

### module details

Shows the version, author, description and folder of an installed PowerShell module.

- How to type it: `module details <module>`
- Examples: `module details Microsoft.PowerShell.Management`
- Also understood: `module in powershell <module>`, `details of module <module>`, `module information <module>`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Get-Module -ListAvailable -Name` for that module. If several versions are installed, each one is shown.
- The line it runs (PowerShell): `Get-Module -ListAvailable -Name <module> | Select-Object Name, Version, Author, Description, Path | Format-List`

### alias list

Lists the built-in PowerShell aliases and the command each one stands for.

- How to type it: `alias list`
- Examples: `alias list`
- Also understood: `built in aliases`, `command aliases`, `aliases in powershell`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Get-Alias` in a fresh PowerShell process with no profile loaded, so aliases defined in your profile are not shown.
- The line it runs (PowerShell): `Get-Alias | Select-Object Name, Definition | Sort-Object Name | Format-Table -AutoSize`

### alias meaning

Shows which command a PowerShell alias stands for.

- How to type it: `alias meaning <alias>`
- Examples: `alias meaning ls`
- Also understood: `meaning of alias <alias>`, `alias in powershell <alias>`, `alias <alias> stands for`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Get-Alias -Name` for that alias in a fresh PowerShell process with no profile loaded, so an alias from your profile is not found.
- The line it runs (PowerShell): `Get-Alias -Name <alias> | Select-Object Name, Definition, Options | Format-List`

### version and profile

Shows the PowerShell version and edition, and where your profile file belongs.

- How to type it: `version of powershell`
- Examples: `version of powershell`
- Also understood: `version of powershell`, `profile path for powershell`, `profile file path`
- Safety: Safe. Runs straight away.
- In Windows: Reads `$PSVersionTable` and `$PROFILE`. The profile path is reported whether or not the file exists, and the profile itself is not loaded for this command.
- The line it runs (PowerShell): `[pscustomobject]@{ Version = $PSVersionTable.PSVersion.ToString(); Edition = $PSVersionTable.PSEdition; Profile = $PROFILE; ProfileExists = Test-Path -LiteralPath $PROFILE } | Format-List`

### culture settings

Shows the Windows culture and user interface culture that PowerShell is using.

- How to type it: `culture settings`
- Examples: `culture settings`
- Also understood: `region settings for powershell`, `culture of powershell`, `current culture`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Get-Culture` and `Get-UICulture`. The culture governs number and date formats; the user interface culture governs the language of messages.
- The line it runs (PowerShell): `@([pscustomobject]@{ Kind = 'Culture'; Name = (Get-Culture).Name; DisplayName = (Get-Culture).DisplayName }, [pscustomobject]@{ Kind = 'UI culture'; Name = (Get-UICulture).Name; DisplayName = (Get-UICulture).DisplayName }) | Format-Table -AutoSize`

### export running apps to csv

Saves the running apps and processes, with processor time and memory, to a new CSV file.

- How to type it: `export running apps to csv <file>`
- Examples: `export running apps to csv apps.csv`
- Also understood: `running apps to csv <file>`, `save running apps as csv <file>`, `processes to csv file <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the processes with `Get-Process` and writes them with `Export-Csv` in UTF-8. If the file name is already taken, nothing is written.
- The line it runs (PowerShell): `$f = <file>; if (Test-Path -LiteralPath $f) { 'Not saved: ' + $f + ' already exists. Choose another name.' } else { Get-Process | Select-Object Id, ProcessName, CPU, @{ n = 'MemoryMB'; e = { [math]::Round($_.WorkingSet64 / 1MB, 1) } } | Sort-Object ProcessName, Id | Export-Csv -LiteralPath $f -NoTypeInformation -Encoding UTF8; 'Saved: ' + $f }`

### export services to csv

Saves every Windows service, with its state and start type, to a new CSV file.

- How to type it: `export services to csv <file>`
- Examples: `export services to csv services.csv`
- Also understood: `all services to csv <file>`, `save services as csv <file>`, `service list to csv <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the services with `Get-Service`, writing the state and start type as words rather than numbers, and saves them with `Export-Csv` in UTF-8. If the file name is already taken, nothing is written.
- The line it runs (PowerShell): `$f = <file>; if (Test-Path -LiteralPath $f) { 'Not saved: ' + $f + ' already exists. Choose another name.' } else { Get-Service | Select-Object Name, DisplayName, @{ n = 'Status'; e = { $_.Status.ToString() } }, @{ n = 'StartType'; e = { $_.StartType.ToString() } } | Sort-Object DisplayName | Export-Csv -LiteralPath $f -NoTypeInformation -Encoding UTF8; 'Saved: ' + $f }`

### export services to json

Saves every Windows service, with its state and start type, to a new JSON file.

- How to type it: `export services to json <file>`
- Examples: `export services to json services.json`
- Also understood: `all services to json <file>`, `save services as json <file>`, `service list to json <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the services with `Get-Service`, writing the state and start type as words rather than numbers, and saves them with `ConvertTo-Json` in UTF-8. If the file name is already taken, nothing is written.
- The line it runs (PowerShell): `$f = <file>; if (Test-Path -LiteralPath $f) { 'Not saved: ' + $f + ' already exists. Choose another name.' } else { Get-Service | Select-Object Name, DisplayName, @{ n = 'Status'; e = { $_.Status.ToString() } }, @{ n = 'StartType'; e = { $_.StartType.ToString() } } | Sort-Object DisplayName | ConvertTo-Json | Set-Content -LiteralPath $f -Encoding UTF8; 'Saved: ' + $f }`

### check path exists

Says whether a file or folder path exists on this PC.

- How to type it: `check path exists <path>`
- Examples: `check path exists report.txt`
- Also understood: `exists check for path <target>`, `does path <target> exist`, `is path <target> there`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Test-Path -LiteralPath` and prints the answer with the full path that was checked.
- The line it runs (PowerShell): `$p = <target>; if (Test-Path -LiteralPath $p) { 'Exists: ' + $p } else { 'Does not exist: ' + $p }`

### parts of path

Breaks a path into its full path, folder, file name, name without extension and extension.

- How to type it: `parts of path <path>`
- Examples: `parts of path report.txt`
- Also understood: `breakdown of path <target>`, `full path and parts of <target>`, `name and extension of <target>`, `parent folder and name of <target>`
- Safety: Safe. Runs straight away.
- In Windows: Uses the .NET path methods to split the path as typed, resolving it against the current folder. Nothing needs to exist at that path, and no file is touched.
- The line it runs (PowerShell): `$p = [IO.Path]::GetFullPath(<target>); [pscustomobject]@{ FullPath = $p; Folder = [IO.Path]::GetDirectoryName($p); Name = [IO.Path]::GetFileName($p); NameWithoutExtension = [IO.Path]::GetFileNameWithoutExtension($p); Extension = [IO.Path]::GetExtension($p) } | Format-List`

### random item from

Picks one item at random from a list separated by commas.

- How to type it: `random item from <items>`
- Examples: `random item from red, green, blue`
- Also understood: `pick random item from <items>`, `choose one of <items>`, `random choice from <items>`
- Safety: Safe. Runs straight away.
- In Windows: Splits the typed list on commas, trims each item, and picks one with `Get-Random`.
- The line it runs (PowerShell): `$i = @(<items> -split ',' | ForEach-Object { $_.Trim() } | Where-Object { $_ }); if ($i.Count -eq 0) { 'Type at least one item, separated by commas.' } else { Get-Random -InputObject $i }`

### approved verbs

Lists the approved PowerShell verbs, grouped by kind, for naming your own commands.

- How to type it: `approved verbs`
- Examples: `approved verbs`
- Also understood: `approved powershell verbs`, `verb list for powershell`, `verbs for powershell commands`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Get-Verb`, which lists the verbs Microsoft approves for command names, such as Get, Set and Export.
- The line it runs (PowerShell): `Get-Verb | Select-Object Verb, Group | Sort-Object Group, Verb | Format-Table -AutoSize`

## File operations

Copy, mirror, move, rename, split and inspect files and folders safely.

### copy folder contents

Copies everything inside one folder into another folder, including subfolders, without deleting anything at the destination.

- How to type it: `folder contents copy <source> into <destination>`
- Examples: `folder contents copy Photos into Backup`
- Also understood: `folder contents copy <source> into <destination>`, `duplicate folder contents <source> into <destination>`, `whole folder copy <source> to <destination>`, `folder tree copy <source> to <destination>`, `entire folder copy <source> into <destination>`
- Safety: **Caution.** Asks yes or no first. This copies the whole contents of <source> into <destination> and replaces destination files that have the same name and differ. Files that exist only at the destination are kept.
- In Windows: Runs `robocopy` with `/E` and `/XJ`, so subfolders are included and junction points are not followed. The switches `/MIR` and `/PURGE` are never used, so nothing is deleted at the destination. A destination inside the source is refused.
- The line it runs (PowerShell): `$s = <source>; $d = <destination>; if ($s.Length -gt 3) { $s = $s.TrimEnd('\') }; if ($d.Length -gt 3) { $d = $d.TrimEnd('\') }; if (-not (Test-Path -LiteralPath $s -PathType Container) -or $s.Length -le 3) { 'The source must be an existing folder, not a whole drive. Nothing was copied.' } elseif ($s -ieq $d -or (($d.TrimEnd('\') + '\').StartsWith($s.TrimEnd('\') + '\', [System.StringComparison]::OrdinalIgnoreCase))) { 'The destination is the source folder or inside it. Choose a destination outside the source. Nothing was copied.' } else { robocopy $s $d /E /XJ /COPY:DAT /DCOPY:DAT /R:2 /W:1 /NP; if ($LASTEXITCODE -lt 8) { 'Finished. Robocopy exit code ' + $LASTEXITCODE + ' means the copy completed; codes below 8 are not errors.' } else { 'Robocopy reported errors, code ' + $LASTEXITCODE + '. Some files may not have been copied; check the lines above.' } }`

### mirror folder

Makes the destination folder an exact copy of the source folder, deleting destination files that are not in the source.

- How to type it: `mirror folder <source> to <destination>`
- Examples: `mirror folder Photos to Backup`
- Also understood: `mirror <source> onto <destination>`, `exact copy of folder <source> in <destination>`, `synchronise folder <source> to <destination>`, `sync folder <source> to <destination>`
- Safety: **Critical.** You must type `MIRROR` to continue. Mirroring deletes every file and folder in <destination> that is not in <source>, bypassing the Recycle Bin. If the two folders are swapped or wrong, the destination contents are wiped.
- In Windows: Runs `robocopy` with `/MIR` and `/XJ`, which copies the source tree and purges anything extra at the destination. Whole drives, the same folder twice, and one folder inside the other are refused.
- The line it runs (PowerShell): `$s = <source>; $d = <destination>; if ($s.Length -gt 3) { $s = $s.TrimEnd('\') }; if ($d.Length -gt 3) { $d = $d.TrimEnd('\') }; if (-not (Test-Path -LiteralPath $s -PathType Container)) { 'The source must be an existing folder. Nothing was changed.' } elseif ($s.Length -le 3 -or $d.Length -le 3) { 'A whole drive cannot be mirrored. Name a folder on each side. Nothing was changed.' } elseif ($s -ieq $d -or (($d + '\').StartsWith($s + '\', [System.StringComparison]::OrdinalIgnoreCase)) -or (($s + '\').StartsWith($d + '\', [System.StringComparison]::OrdinalIgnoreCase))) { 'One folder is the other, or inside the other. Choose two separate folders. Nothing was changed.' } else { robocopy $s $d /MIR /XJ /COPY:DAT /DCOPY:DAT /R:2 /W:1 /NP; if ($LASTEXITCODE -lt 8) { 'Finished. Robocopy exit code ' + $LASTEXITCODE + ' means the copy completed; codes below 8 are not errors.' } else { 'Robocopy reported errors, code ' + $LASTEXITCODE + '. Some files may not have been copied; check the lines above.' } }`

### copy newer files

Copies new files and files that are newer than the copy already at the destination, leaving newer destination files untouched.

- How to type it: `newer files copy from <source> to <destination>`
- Examples: `newer files copy from Photos to Backup`
- Also understood: `newer files copy from <source> to <destination>`, `updated files copy from <source> to <destination>`, `folder update <source> into <destination>`, `refresh folder <destination> from <source>`, `bring folder <destination> up to date from <source>`
- Safety: **Caution.** Asks yes or no first. This replaces older files in <destination> with the newer versions from <source>. An older destination version that you still need is overwritten and cannot be brought back.
- In Windows: Runs `robocopy` with `/E`, `/XO` and `/XC`, so new and newer source files are copied while files that are older than, or the same age as, the destination copy are skipped. Nothing is deleted.
- The line it runs (PowerShell): `$s = <source>; $d = <destination>; if ($s.Length -gt 3) { $s = $s.TrimEnd('\') }; if ($d.Length -gt 3) { $d = $d.TrimEnd('\') }; if (-not (Test-Path -LiteralPath $s -PathType Container) -or $s.Length -le 3) { 'The source must be an existing folder, not a whole drive. Nothing was copied.' } elseif ($s -ieq $d -or (($d.TrimEnd('\') + '\').StartsWith($s.TrimEnd('\') + '\', [System.StringComparison]::OrdinalIgnoreCase))) { 'The destination is the source folder or inside it. Choose a destination outside the source. Nothing was copied.' } else { robocopy $s $d /E /XO /XC /XJ /COPY:DAT /DCOPY:DAT /R:2 /W:1 /NP; if ($LASTEXITCODE -lt 8) { 'Finished. Robocopy exit code ' + $LASTEXITCODE + ' means the copy completed; codes below 8 are not errors.' } else { 'Robocopy reported errors, code ' + $LASTEXITCODE + '. Some files may not have been copied; check the lines above.' } }`

### move old files

Moves files last changed more than the given number of days ago from one folder to another, keeping the subfolder layout.

- How to type it: `archive old files from <source> to <destination> older than <days> days`
- Examples: `archive old files from Downloads to Archive older than 90 days`
- Also understood: `archive old files from <source> to <destination> older than <days> days`, `old files move from <source> to <destination> older than <days> days`, `files older than <days> days move from <source> to <destination>`, `archive files from <source> to <destination> untouched for <days> days`
- Safety: **Caution.** Asks yes or no first. This moves every file in <source> last changed over <days> days ago into <destination>, keeping the subfolder layout. Programs that expect those files in the source will no longer find them there.
- In Windows: Lists files under the source with `Get-ChildItem`, selects those whose modified time is older than the given number of days, and moves each with `Move-Item` to the same relative place at the destination. A file is skipped, never replaced, when the destination already has one with that name.
- The line it runs (PowerShell): `$s = <source>; $d = <destination>; if ($s.Length -gt 3) { $s = $s.TrimEnd('\') }; if ($d.Length -gt 3) { $d = $d.TrimEnd('\') }; if (-not (Test-Path -LiteralPath $s -PathType Container)) { 'The source must be an existing folder. Nothing was moved.' } elseif ($s -ieq $d -or (($d + '\').StartsWith($s + '\', [System.StringComparison]::OrdinalIgnoreCase))) { 'The destination is the source folder or inside it. Choose a destination outside the source. Nothing was moved.' } else { $cut = (Get-Date).AddDays(-<days>); $moved = 0; $skipped = 0; Get-ChildItem -LiteralPath $s -Recurse -File -Force -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -lt $cut } | ForEach-Object { $rel = $_.FullName.Substring($s.Length).TrimStart('\'); $target = Join-Path $d $rel; if (Test-Path -LiteralPath $target) { $skipped++ } else { $parent = Split-Path $target -Parent; if (-not (Test-Path -LiteralPath $parent)) { New-Item -ItemType Directory -Path $parent -Force | Out-Null }; Move-Item -LiteralPath $_.FullName -Destination $target; $moved++ } }; 'Moved ' + $moved + ' file(s) older than <days> days to ' + $d + '. Skipped ' + $skipped + ' because the destination already had that name.' }`

### rename files in folder

Renames every file in a folder whose name contains the given text, replacing that text with the new text.

- How to type it: `bulk rename apply <old> to <new> in <folder>`
- Examples: `bulk rename apply IMG to Photo in Pictures`
- Also understood: `bulk rename apply <old> to <new> in <folder>`, `files rename replacing <old> with <new> in <folder>`, `apply rename <old> to <new> in <folder>`, `batch rename <old> to <new> in <folder>`, `every file rename <old> to <new> in <folder>`
- Safety: **Caution.** Asks yes or no first. This renames every file in <folder> whose name contains the old text, replacing it with the new text. Shortcuts, projects and documents that refer to the old names will stop finding those files.
- In Windows: Uses `Get-ChildItem` on the top level of the folder and `Rename-Item` for each matching file, replacing the old text literally, exactly as the preview rename command shows. A file is skipped when the new name is already taken.
- The line it runs (PowerShell): `$o = <old>; $n = <new>; if ($n.IndexOfAny([IO.Path]::GetInvalidFileNameChars()) -ge 0) { 'The new text contains a character that cannot be used in a file name. Nothing was renamed.' } else { $done = 0; $skipped = 0; Get-ChildItem -LiteralPath <folder> -File | Where-Object { $_.Name.Contains($o) } | ForEach-Object { $newName = $_.Name.Replace($o, $n); if (Test-Path -LiteralPath (Join-Path $_.DirectoryName $newName)) { $skipped++ } else { Rename-Item -LiteralPath $_.FullName -NewName $newName; $done++ } }; 'Renamed ' + $done + ' file(s). Skipped ' + $skipped + ' because the new name was already taken.' }`

### flatten folder preview

Shows which files in the subfolders of a folder would move to its top level if the folder were flattened, and which names would clash.

- How to type it: `flatten folder preview <folder>`
- Examples: `flatten folder preview Downloads`
- Also understood: `preview flattening <folder>`, `flatten preview of <folder>`, `files below top level of <folder>`, `subfolder files in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Lists files below the top level with `Get-ChildItem -Recurse` and checks each name against the top level and against the other subfolder files. Nothing is moved; this is a preview only.
- The line it runs (PowerShell): `$s = <folder>; if ($s.Length -gt 3) { $s = $s.TrimEnd('\') }; $files = @(Get-ChildItem -LiteralPath $s -Recurse -File -Force -ErrorAction SilentlyContinue | Where-Object { $_.DirectoryName -ine $s }); if ($files.Count -eq 0) { 'No files sit in subfolders of this folder, so flattening would move nothing.' } else { $dupes = $files | Group-Object Name | Where-Object { $_.Count -gt 1 } | ForEach-Object { $_.Name }; $files | Sort-Object Name | Select-Object Name, @{ n = 'In subfolder'; e = { $_.DirectoryName.Substring($s.Length).TrimStart('\') } }, @{ n = 'Name clash'; e = { if (Test-Path -LiteralPath (Join-Path $s $_.Name)) { 'Already at the top level' } elseif ($dupes -contains $_.Name) { 'Same name in another subfolder' } else { 'None' } } } | Format-Table -AutoSize; 'Preview only. Nothing was moved.' }`

### shortcut on desktop

Creates a shortcut to a file or folder on your desktop, without replacing a shortcut that is already there.

- How to type it: `desktop shortcut to <target>`
- Examples: `desktop shortcut to report.pdf`
- Also understood: `desktop shortcut to <target>`, `put shortcut to <target> on desktop`, `add desktop shortcut for <target>`, `create desktop shortcut to <target>`
- Safety: Safe. Runs straight away.
- In Windows: Creates a `.lnk` file on the desktop with the `WScript.Shell` shortcut object, pointing at the full path of the target. If a shortcut with that name already exists, nothing is changed.
- The line it runs (PowerShell): `$item = Get-Item -LiteralPath <target> -Force; $name = if ($item.PSIsContainer) { $item.Name } else { $item.BaseName }; $link = Join-Path ([Environment]::GetFolderPath('Desktop')) ($name + '.lnk'); if (Test-Path -LiteralPath $link) { 'A shortcut or file named ' + $name + '.lnk already exists on the desktop. Nothing was changed.' } else { $shell = New-Object -ComObject WScript.Shell; $sc = $shell.CreateShortcut($link); $sc.TargetPath = $item.FullName; $sc.WorkingDirectory = if ($item.PSIsContainer) { $item.FullName } else { $item.DirectoryName }; $sc.Save(); 'Created ' + $link + ' pointing to ' + $item.FullName }`

### shortcut in folder

Creates a shortcut to a file or folder inside another folder, without replacing anything already there.

- How to type it: `shortcut to <target> in folder <folder>`
- Examples: `shortcut to report.pdf in folder Documents`
- Also understood: `shortcut to <target> in folder <folder>`, `put shortcut to <target> in <folder>`, `add shortcut for <target> to folder <folder>`, `create shortcut to <target> inside <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Creates a `.lnk` file in the chosen folder with the `WScript.Shell` shortcut object, pointing at the full path of the target. If a file with that shortcut name already exists there, nothing is changed.
- The line it runs (PowerShell): `$item = Get-Item -LiteralPath <target> -Force; if (-not (Test-Path -LiteralPath <folder> -PathType Container)) { 'The destination must be an existing folder. Nothing was created.' } else { $name = if ($item.PSIsContainer) { $item.Name } else { $item.BaseName }; $link = Join-Path <folder> ($name + '.lnk'); if (Test-Path -LiteralPath $link) { 'A shortcut or file named ' + $name + '.lnk already exists in that folder. Nothing was changed.' } else { $shell = New-Object -ComObject WScript.Shell; $sc = $shell.CreateShortcut($link); $sc.TargetPath = $item.FullName; $sc.WorkingDirectory = if ($item.PSIsContainer) { $item.FullName } else { $item.DirectoryName }; $sc.Save(); 'Created ' + $link + ' pointing to ' + $item.FullName } }`

### shortcut target

Shows where a shortcut points, together with its arguments and working folder.

- How to type it: `shortcut target of <file>`
- Examples: `shortcut target of Report.lnk`
- Also understood: `target of shortcut <file>`, `shortcut <file> points where`, `shortcut details of <file>`, `destination of shortcut <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the `.lnk` file with the `WScript.Shell` shortcut object and prints its target path, arguments, working folder and description. Nothing is opened or changed.
- The line it runs (PowerShell): `$item = Get-Item -LiteralPath <file> -Force; if ($item.Extension -ine '.lnk') { 'That is not a shortcut file. Shortcuts end in .lnk.' } else { $shell = New-Object -ComObject WScript.Shell; $sc = $shell.CreateShortcut($item.FullName); [PSCustomObject]@{ Shortcut = $item.FullName; Target = $sc.TargetPath; Arguments = $sc.Arguments; 'Working folder' = $sc.WorkingDirectory; Description = $sc.Description; 'Target exists' = [bool]($sc.TargetPath -and (Test-Path -LiteralPath $sc.TargetPath)) } | Format-List }`

### split file into parts

Splits a large file into numbered part files of the given size in megabytes, keeping the original file.

- How to type it: `split file <file> into <size> mb parts`
- Examples: `split file archive.zip into 100 mb parts`
- Also understood: `split file <file> into <size> mb parts`, `split <file> into parts of <size> mb`, `divide file <file> into <size> mb pieces`, `cut file <file> into <size> mb parts`
- Safety: **Caution.** Asks yes or no first. This writes numbered part files beside <file>, together as large as the original, so the drive needs that much free space again. The original file itself is kept unchanged.
- In Windows: Reads the file as a stream and writes chunks named with `.part001`, `.part002` and so on beside it. It refuses to start when part files for that name already exist, so earlier parts are never overwritten.
- The line it runs (PowerShell): `$item = Get-Item -LiteralPath <file> -Force; if ($item.PSIsContainer) { 'That is a folder, not a file. Nothing was split.' } elseif (Get-ChildItem -LiteralPath $item.DirectoryName -Filter ($item.Name + '.part*') -File -ErrorAction SilentlyContinue) { 'Part files for this name already exist beside it. Nothing was split, so they are not overwritten.' } else { $chunk = [int64]<size> * 1MB; $buffer = New-Object byte[] 1MB; $input = [IO.File]::OpenRead($item.FullName); $part = 0; try { while ($input.Position -lt $input.Length) { $part++; $outPath = $item.FullName + ('.part{0:D3}' -f $part); $output = [IO.File]::Create($outPath); try { $left = $chunk; while ($left -gt 0) { $read = $input.Read($buffer, 0, [int][Math]::Min($buffer.Length, $left)); if ($read -le 0) { break }; $output.Write($buffer, 0, $read); $left -= $read } } finally { $output.Dispose() } } } finally { $input.Dispose() }; 'Split into ' + $part + ' part file(s) beside ' + $item.Name + '. Keep all parts together and join them from the first part.' }`

### join file parts

Joins numbered part files back into the original file, starting from the first part you name.

- How to type it: `join parts starting at <file>`
- Examples: `join parts starting at archive.zip.part001`
- Also understood: `join parts starting at <file>`, `reassemble file from <file>`, `combine parts starting with <file>`, `merge file parts from <file>`
- Safety: **Caution.** Asks yes or no first. This writes the rejoined file beside <file>, as large as all the parts together. Joining stops at the first missing part number, so a missing middle part gives a shortened file.
- In Windows: Takes the first part name, removes the `.part001` ending to find the original name, and copies each numbered part in order into that file as a stream. It refuses when the original file already exists, and the part files are kept.
- The line it runs (PowerShell): `$item = Get-Item -LiteralPath <file> -Force; if ($item.Name -notmatch '\.part\d{3}$') { 'Name the first part file, ending in .part001. Nothing was joined.' } else { $base = $item.FullName -replace '\.part\d{3}$', ''; if (Test-Path -LiteralPath $base) { 'The rejoined file already exists: ' + $base + '. Nothing was joined, so it is not overwritten.' } else { $parts = @(); $n = 1; while (Test-Path -LiteralPath ($base + ('.part{0:D3}' -f $n))) { $parts += $base + ('.part{0:D3}' -f $n); $n++ }; if ($parts.Count -lt 2) { 'Only one part file was found, so there is nothing to join. Nothing was written.' } else { $output = [IO.File]::Create($base); try { foreach ($p in $parts) { $input = [IO.File]::OpenRead($p); try { $input.CopyTo($output) } finally { $input.Dispose() } } } finally { $output.Dispose() }; 'Joined ' + $parts.Count + ' part file(s) into ' + $base + '. The part files were kept.' } } }`

### empty files

Lists files of zero bytes in a folder and its subfolders.

- How to type it: `empty files in <folder>`
- Examples: `empty files in Downloads`
- Also understood: `zero byte files in <folder>`, `blank files in <folder>`, `files with no content in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Lists files under the folder with `Get-ChildItem -Recurse` and keeps those whose length is zero bytes. Nothing is deleted; some programs keep empty marker files on purpose.
- The line it runs (PowerShell): `$files = @(Get-ChildItem -LiteralPath <folder> -Recurse -File -Force -ErrorAction SilentlyContinue | Where-Object { $_.Length -eq 0 }); if ($files.Count -eq 0) { 'No empty files were found in that folder.' } else { $files | Sort-Object FullName | Select-Object FullName, LastWriteTime | Format-Table -AutoSize; $files.Count.ToString() + ' empty file(s) found. Nothing was deleted.' }`

### files changed today

Lists files in a folder and its subfolders that were last changed today, newest first.

- How to type it: `files changed today in <folder>`
- Examples: `files changed today in Documents`
- Also understood: `files modified today in <folder>`, `today files in <folder>`, `files touched today in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Lists files under the folder with `Get-ChildItem -Recurse` and keeps those whose modified time falls on today's date, newest first. Nothing is changed.
- The line it runs (PowerShell): `$start = (Get-Date).Date; $files = @(Get-ChildItem -LiteralPath <folder> -Recurse -File -Force -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -ge $start }); if ($files.Count -eq 0) { 'No files in that folder were changed today.' } else { $files | Sort-Object LastWriteTime -Descending | Select-Object FullName, LastWriteTime, Length | Format-Table -AutoSize }`

### files changed this week

Lists files in a folder and its subfolders that were last changed in the last seven days, newest first.

- How to type it: `files changed this week in <folder>`
- Examples: `files changed this week in Documents`
- Also understood: `files modified this week in <folder>`, `files changed in last seven days in <folder>`, `week files in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Lists files under the folder with `Get-ChildItem -Recurse` and keeps those modified within the last seven days, newest first. Nothing is changed.
- The line it runs (PowerShell): `$start = (Get-Date).AddDays(-7); $files = @(Get-ChildItem -LiteralPath <folder> -Recurse -File -Force -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -ge $start }); if ($files.Count -eq 0) { 'No files in that folder were changed in the last seven days.' } else { $files | Sort-Object LastWriteTime -Descending | Select-Object FullName, LastWriteTime, Length | Format-Table -AutoSize }`

### verify checksum

Checks a file against a hash value you were given and reports plainly whether they match.

- How to type it: `checksum verify <file> against <expected>`
- Examples: `checksum verify setup.exe against e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`
- Also understood: `checksum verify <file> against <expected>`, `check file <file> against hash <expected>`, `hash check <file> equals <expected>`, `does hash of <file> match <expected>`, `checksum check <file> equals <expected>`
- Safety: Safe. Runs straight away.
- In Windows: Chooses the hash method from the length of the value you give (MD5, SHA1, SHA256 or SHA512), hashes the file with `Get-FileHash`, and compares the two values without regard to letter case.
- The line it runs (PowerShell): `$e = (<expected>).Trim().ToLowerInvariant(); $algo = switch ($e.Length) { 32 { 'MD5' } 40 { 'SHA1' } 64 { 'SHA256' } 128 { 'SHA512' } default { $null } }; if (-not $algo -or $e -notmatch '^[0-9a-f]+$') { 'That hash value is not a recognised MD5, SHA1, SHA256 or SHA512 value in hexadecimal. Nothing was checked.' } else { $actual = (Get-FileHash -Algorithm $algo -LiteralPath <file>).Hash.ToLowerInvariant(); 'Method: ' + $algo; 'Expected: ' + $e; 'Actual:   ' + $actual; if ($actual -eq $e) { 'MATCH. The file agrees with the hash value.' } else { 'NO MATCH. The file differs from the hash value; do not trust it until you know why.' } }`

### set file date

Sets the modified date of a file to the date you give, written as year-month-day.

- How to type it: `file date set <file> to <date>`
- Examples: `file date set report.pdf to 2026-01-15`
- Also understood: `file date set <file> to <date>`, `change modified date of <file> to <date>`, `modified date of <file> set to <date>`, `backdate file <file> to <date>`, `file timestamp set <file> to <date>`
- Safety: **Caution.** Asks yes or no first. This sets the modified date of <file> to <date>. Backup, sync and sorting tools that rely on that date will treat the file as changed at the new time, and the old date is not recorded.
- In Windows: Reads the date strictly as `yyyy-MM-dd` and sets the file's `LastWriteTime` to midnight at the start of that day. The contents, name and creation date are not touched.
- The line it runs (PowerShell): `$dt = [datetime]::MinValue; $ok = [datetime]::TryParseExact(<date>, 'yyyy-MM-dd', [Globalization.CultureInfo]::InvariantCulture, [Globalization.DateTimeStyles]::None, [ref]$dt); if (-not $ok) { 'Write the date as year-month-day, for example 2026-01-15. Nothing was changed.' } else { $item = Get-Item -LiteralPath <file> -Force; if ($item.PSIsContainer) { 'That is a folder, not a file. Nothing was changed.' } else { $item.LastWriteTime = $dt; $item | Format-List FullName, LastWriteTime } }`

## File types

Which program opens each file type and protocol, and where to change it.

### what opens extension

Shows which program Windows uses to open files with the given extension, for your account.

- How to type it: `what opens <extension> files`
- Examples: `what opens pdf files`
- Also understood: `what opens <extension> files`, `program for <extension> files`, `default program for extension <extension>`, `which program opens <extension>`, `association for extension <extension>`
- Safety: Safe. Runs straight away.
- In Windows: Reads your chosen program for the extension from the `UserChoice` registry key, falling back to the machine-wide association, then reads that program's open command. This is the same information `assoc` and `ftype` show, resolved for your account. Nothing is changed.
- The line it runs (PowerShell): `function Get-ProgId { param($e) $uc = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.' + $e + '\UserChoice'; try { $p = (Get-Item -LiteralPath $uc -ErrorAction Stop).GetValue('ProgId'); if ($p) { return $p } } catch { }; try { return (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\.' + $e) -ErrorAction Stop).GetValue('') } catch { return $null } }; function Get-AssocInfo { param($e) $progId = Get-ProgId $e; $friendly = $null; $command = $null; $icon = $null; if ($progId) { try { $k = Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $progId) -ErrorAction Stop; $friendly = $k.GetValue('FriendlyTypeName'); if (-not $friendly) { $friendly = $k.GetValue('') } } catch { }; try { $command = (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $progId + '\shell\open\command') -ErrorAction Stop).GetValue('') } catch { }; try { $icon = (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $progId + '\DefaultIcon') -ErrorAction Stop).GetValue('') } catch { } }; [PSCustomObject]@{ Extension = '.' + $e; 'File type' = $friendly; ProgId = $progId; 'Opens with' = $command; Icon = $icon } }; $e = (<extension>).Trim().TrimStart('.').ToLowerInvariant(); if ($e -notmatch '^[a-z0-9][a-z0-9+_-]*$') { 'Write one extension such as pdf or .pdf. Nothing was looked up.' } else { $info = Get-AssocInfo $e; if (-not $info.ProgId) { 'No program is registered for .' + $e + ' files on this PC.' } else { $info | Format-List; if (-not $info.'Opens with') { 'Windows names the program above but stores no plain open command for it, as happens with some Store apps.' } } }`

### default program for file

Shows which program Windows uses to open the given file, based on its extension.

- How to type it: `default program for file <file>`
- Examples: `default program for file report.pdf`
- Also understood: `program that opens <file>`, `which program opens file <file>`, `opens with what <file>`, `handler for file <file>`
- Safety: Safe. Runs straight away.
- In Windows: Takes the extension of the file and reads your chosen program for it from the `UserChoice` registry key, falling back to the machine-wide association. Nothing is opened or changed.
- The line it runs (PowerShell): `function Get-ProgId { param($e) $uc = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.' + $e + '\UserChoice'; try { $p = (Get-Item -LiteralPath $uc -ErrorAction Stop).GetValue('ProgId'); if ($p) { return $p } } catch { }; try { return (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\.' + $e) -ErrorAction Stop).GetValue('') } catch { return $null } }; function Get-AssocInfo { param($e) $progId = Get-ProgId $e; $friendly = $null; $command = $null; $icon = $null; if ($progId) { try { $k = Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $progId) -ErrorAction Stop; $friendly = $k.GetValue('FriendlyTypeName'); if (-not $friendly) { $friendly = $k.GetValue('') } } catch { }; try { $command = (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $progId + '\shell\open\command') -ErrorAction Stop).GetValue('') } catch { }; try { $icon = (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $progId + '\DefaultIcon') -ErrorAction Stop).GetValue('') } catch { } }; [PSCustomObject]@{ Extension = '.' + $e; 'File type' = $friendly; ProgId = $progId; 'Opens with' = $command; Icon = $icon } }; $item = Get-Item -LiteralPath <file> -Force; $e = $item.Extension.TrimStart('.').ToLowerInvariant(); if (-not $e) { 'That file has no extension, so Windows has no default program for it by type.' } else { $info = Get-AssocInfo $e; if (-not $info.ProgId) { 'No program is registered for .' + $e + ' files on this PC.' } else { $info | Format-List } }`

### common file associations

Lists the program registered for each of the common file extensions, for your account.

- How to type it: `common file associations`
- Examples: `common file associations`
- Also understood: `file associations list`, `associations for common files`, `default programs list`, `registered file types`
- Safety: Safe. Runs straight away.
- In Windows: Looks up a fixed list of common extensions in your `UserChoice` registry keys and the machine-wide associations, and prints the file type and open command for each. Nothing is changed.
- The line it runs (PowerShell): `function Get-ProgId { param($e) $uc = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.' + $e + '\UserChoice'; try { $p = (Get-Item -LiteralPath $uc -ErrorAction Stop).GetValue('ProgId'); if ($p) { return $p } } catch { }; try { return (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\.' + $e) -ErrorAction Stop).GetValue('') } catch { return $null } }; function Get-AssocInfo { param($e) $progId = Get-ProgId $e; $friendly = $null; $command = $null; $icon = $null; if ($progId) { try { $k = Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $progId) -ErrorAction Stop; $friendly = $k.GetValue('FriendlyTypeName'); if (-not $friendly) { $friendly = $k.GetValue('') } } catch { }; try { $command = (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $progId + '\shell\open\command') -ErrorAction Stop).GetValue('') } catch { }; try { $icon = (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $progId + '\DefaultIcon') -ErrorAction Stop).GetValue('') } catch { } }; [PSCustomObject]@{ Extension = '.' + $e; 'File type' = $friendly; ProgId = $progId; 'Opens with' = $command; Icon = $icon } }; 'pdf','docx','xlsx','pptx','txt','md','csv','json','jpg','png','gif','mp3','mp4','zip','html' | ForEach-Object { Get-AssocInfo $_ } | Select-Object Extension, 'File type', ProgId | Format-Table -AutoSize`

### change default for extension

Opens the Windows Default apps settings page, where you choose which program opens the given extension.

- How to type it: `change default app for <extension> files`
- Examples: `change default app for pdf files`
- Also understood: `change default app for <extension> files`, `change program for <extension> files`, `choose program for <extension> files`, `default program choice for extension <extension>`, `default app for extension <extension> settings`
- Safety: Safe. Runs straight away.
- In Windows: Opens Settings, Apps, Default apps with `start ms-settings:defaultapps`. Windows deliberately lets only you, in Settings, change a default program, so arkShell cannot set it directly and changes nothing itself.
- The line it runs (cmd): `start ms-settings:defaultapps`

### extension of file

Shows the extension and the name without the extension for a file.

- How to type it: `extension of file <file>`
- Examples: `extension of file report.pdf`
- Also understood: `file extension of <file>`, `suffix of file <file>`, `base name and extension of <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file with `Get-Item` and prints its name, its name without the extension, and the extension itself. Nothing is changed.
- The line it runs (PowerShell): `$item = Get-Item -LiteralPath <file> -Force; [PSCustomObject]@{ Name = $item.Name; 'Name without extension' = $item.BaseName; Extension = if ($item.Extension) { $item.Extension } else { '(none)' } } | Format-List`

### mime type of extension

Shows the MIME content type registered in Windows for the given extension, when one is registered.

- How to type it: `mime type of extension <extension>`
- Examples: `mime type of extension pdf`
- Also understood: `content type of extension <extension>`, `mime type for <extension> files`, `registered content type for <extension>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the `Content Type` value registered for the extension under `HKEY_CLASSES_ROOT`. This is the registered type only; the contents of any file are not inspected, so a renamed file still reports its extension's type.
- The line it runs (PowerShell): `$e = (<extension>).Trim().TrimStart('.').ToLowerInvariant(); if ($e -notmatch '^[a-z0-9][a-z0-9+_-]*$') { 'Write one extension such as pdf or .pdf. Nothing was looked up.' } else { $mime = $null; try { $mime = (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\.' + $e) -ErrorAction Stop).GetValue('Content Type') } catch { }; if ($mime) { '.' + $e + ' is registered as ' + $mime } else { 'No MIME content type is registered in Windows for .' + $e + ' files.' } }`

### registered protocols

Lists the link protocols registered on this PC, such as https and mailto, with the program that handles each.

- How to type it: `registered protocols`
- Examples: `registered protocols`
- Also understood: `protocol handlers list`, `link protocols on this pc`, `url protocols registered`, `handlers for links`
- Safety: Safe. Runs straight away.
- In Windows: Scans `HKEY_CLASSES_ROOT` for keys marked as a `URL Protocol` and prints each protocol with its open command. Nothing is changed. Reading every key can take a few seconds.
- The line it runs (PowerShell): `Get-ChildItem -LiteralPath 'Registry::HKEY_CLASSES_ROOT' -ErrorAction SilentlyContinue | Where-Object { try { $null -ne $_.GetValue('URL Protocol') } catch { $false } } | Sort-Object PSChildName | ForEach-Object { $cmd = $null; try { $cmd = (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $_.PSChildName + '\shell\open\command') -ErrorAction Stop).GetValue('') } catch { }; [PSCustomObject]@{ Protocol = $_.PSChildName; Handler = $cmd } } | Format-Table -AutoSize`

### protocol handler

Shows which program Windows uses for links of the given protocol, such as https or mailto.

- How to type it: `handler for protocol <protocol>`
- Examples: `handler for protocol mailto`
- Also understood: `handler for protocol <protocol>`, `program for <protocol> links`, `which program handles <protocol> links`, `default program for protocol <protocol>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the protocol key under `HKEY_CLASSES_ROOT`, checks that it is marked as a `URL Protocol`, and prints its open command. Nothing is changed.
- The line it runs (PowerShell): `$p = (<protocol>).Trim().TrimEnd(':').ToLowerInvariant(); if ($p -notmatch '^[a-z][a-z0-9+.-]*$') { 'Write one protocol name such as https or mailto. Nothing was looked up.' } else { $key = $null; try { $key = Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $p) -ErrorAction Stop } catch { }; if (-not $key -or $null -eq $key.GetValue('URL Protocol')) { 'No handler is registered for ' + $p + ' links on this PC.' } else { $cmd = $null; try { $cmd = (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $p + '\shell\open\command') -ErrorAction Stop).GetValue('') } catch { }; [PSCustomObject]@{ Protocol = $p; Name = $key.GetValue(''); Handler = $cmd } | Format-List } }`

### file type description

Shows the friendly description Windows gives files with the given extension, such as Portable Document Format.

- How to type it: `file type description for <extension>`
- Examples: `file type description for pdf`
- Also understood: `description of <extension> files`, `friendly name of <extension> files`, `registered type name for extension <extension>`
- Safety: Safe. Runs straight away.
- In Windows: Resolves the extension to its registered program type and reads the friendly type name stored for it in the registry. Nothing is changed.
- The line it runs (PowerShell): `function Get-ProgId { param($e) $uc = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.' + $e + '\UserChoice'; try { $p = (Get-Item -LiteralPath $uc -ErrorAction Stop).GetValue('ProgId'); if ($p) { return $p } } catch { }; try { return (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\.' + $e) -ErrorAction Stop).GetValue('') } catch { return $null } }; function Get-AssocInfo { param($e) $progId = Get-ProgId $e; $friendly = $null; $command = $null; $icon = $null; if ($progId) { try { $k = Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $progId) -ErrorAction Stop; $friendly = $k.GetValue('FriendlyTypeName'); if (-not $friendly) { $friendly = $k.GetValue('') } } catch { }; try { $command = (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $progId + '\shell\open\command') -ErrorAction Stop).GetValue('') } catch { }; try { $icon = (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $progId + '\DefaultIcon') -ErrorAction Stop).GetValue('') } catch { } }; [PSCustomObject]@{ Extension = '.' + $e; 'File type' = $friendly; ProgId = $progId; 'Opens with' = $command; Icon = $icon } }; $e = (<extension>).Trim().TrimStart('.').ToLowerInvariant(); if ($e -notmatch '^[a-z0-9][a-z0-9+_-]*$') { 'Write one extension such as pdf or .pdf. Nothing was looked up.' } else { $info = Get-AssocInfo $e; if (-not $info.ProgId) { 'No file type is registered for .' + $e + ' files on this PC.' } elseif ($info.'File type') { '.' + $e + ' files are described as: ' + $info.'File type' } else { 'Windows registers .' + $e + ' files under ' + $info.ProgId + ' but stores no friendly description for them.' } }`

### icon for extension

Shows where the icon for files with the given extension is stored, as a file path and icon number.

- How to type it: `icon for extension <extension>`
- Examples: `icon for extension pdf`
- Also understood: `file icon for <extension> files`, `registered icon of <extension> files`, `icon location for extension <extension>`
- Safety: Safe. Runs straight away.
- In Windows: Resolves the extension to its registered program type and reads its `DefaultIcon` registry value, which names the file holding the icon and the icon number inside it. The icon itself is not drawn or changed.
- The line it runs (PowerShell): `function Get-ProgId { param($e) $uc = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.' + $e + '\UserChoice'; try { $p = (Get-Item -LiteralPath $uc -ErrorAction Stop).GetValue('ProgId'); if ($p) { return $p } } catch { }; try { return (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\.' + $e) -ErrorAction Stop).GetValue('') } catch { return $null } }; function Get-AssocInfo { param($e) $progId = Get-ProgId $e; $friendly = $null; $command = $null; $icon = $null; if ($progId) { try { $k = Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $progId) -ErrorAction Stop; $friendly = $k.GetValue('FriendlyTypeName'); if (-not $friendly) { $friendly = $k.GetValue('') } } catch { }; try { $command = (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $progId + '\shell\open\command') -ErrorAction Stop).GetValue('') } catch { }; try { $icon = (Get-Item -LiteralPath ('Registry::HKEY_CLASSES_ROOT\' + $progId + '\DefaultIcon') -ErrorAction Stop).GetValue('') } catch { } }; [PSCustomObject]@{ Extension = '.' + $e; 'File type' = $friendly; ProgId = $progId; 'Opens with' = $command; Icon = $icon } }; $e = (<extension>).Trim().TrimStart('.').ToLowerInvariant(); if ($e -notmatch '^[a-z0-9][a-z0-9+_-]*$') { 'Write one extension such as pdf or .pdf. Nothing was looked up.' } else { $info = Get-AssocInfo $e; if (-not $info.ProgId) { 'No file type is registered for .' + $e + ' files on this PC.' } elseif ($info.Icon) { 'The icon for .' + $e + ' files is stored at: ' + $info.Icon } else { 'Windows stores no separate icon location for .' + $e + ' files; the opening program supplies the icon.' } }`

## Everyday folders

Open Downloads, Documents, Desktop and other everyday folders; recent files.

### downloads folder

Opens your Downloads folder in File Explorer.

- How to type it: `downloads folder`
- Examples: `downloads folder`
- Also understood: `browse downloads`, `downloads in explorer`, `folder of downloads`, `downloads`
- Safety: Safe. Runs straight away.
- In Windows: Opens `shell:Downloads` in File Explorer, so Windows itself finds the folder even when it has been moved or redirected, for example to OneDrive. Nothing is changed.
- The line it runs (cmd): `explorer.exe shell:Downloads`

### documents folder

Opens your Documents folder in File Explorer.

- How to type it: `documents folder`
- Examples: `documents folder`
- Also understood: `browse documents`, `documents in explorer`, `folder of documents`, `documents`
- Safety: Safe. Runs straight away.
- In Windows: Opens `shell:Personal` in File Explorer, so Windows itself finds the folder even when it has been moved or redirected, for example to OneDrive. Nothing is changed.
- The line it runs (cmd): `explorer.exe shell:Personal`

### desktop folder

Opens your Desktop folder in File Explorer.

- How to type it: `desktop folder`
- Examples: `desktop folder`
- Also understood: `browse desktop`, `desktop in explorer`, `folder of desktop`, `desktop`
- Safety: Safe. Runs straight away.
- In Windows: Opens `shell:Desktop` in File Explorer, so Windows itself finds the folder even when it has been moved or redirected, for example to OneDrive. This is the folder behind the desktop icons, not the desktop itself.
- The line it runs (cmd): `explorer.exe shell:Desktop`

### pictures folder

Opens your Pictures folder in File Explorer.

- How to type it: `pictures folder`
- Examples: `pictures folder`
- Also understood: `browse pictures`, `pictures in explorer`, `folder of pictures`, `pictures`, `photos folder`
- Safety: Safe. Runs straight away.
- In Windows: Opens `shell:My Pictures` in File Explorer, so Windows itself finds the folder even when it has been moved or redirected, for example to OneDrive. Nothing is changed.
- The line it runs (cmd): `explorer.exe "shell:My Pictures"`

### music folder

Opens your Music folder in File Explorer.

- How to type it: `music folder`
- Examples: `music folder`
- Also understood: `browse music`, `music in explorer`, `folder of music`, `music`
- Safety: Safe. Runs straight away.
- In Windows: Opens `shell:My Music` in File Explorer, so Windows itself finds the folder even when it has been moved or redirected, for example to OneDrive. Nothing is changed.
- The line it runs (cmd): `explorer.exe "shell:My Music"`

### videos folder

Opens your Videos folder in File Explorer.

- How to type it: `videos folder`
- Examples: `videos folder`
- Also understood: `browse videos`, `videos in explorer`, `folder of videos`, `videos`
- Safety: Safe. Runs straight away.
- In Windows: Opens `shell:My Video` in File Explorer, so Windows itself finds the folder even when it has been moved or redirected, for example to OneDrive. Nothing is changed.
- The line it runs (cmd): `explorer.exe "shell:My Video"`

### recent files folder

Opens your Recent files folder in File Explorer.

- How to type it: `recent files folder`
- Examples: `recent files folder`
- Also understood: `browse recent files`, `recent files in explorer`, `recent folder`, `recent items folder`, `folder of recent files`
- Safety: Safe. Runs straight away.
- In Windows: Opens `shell:Recent` in File Explorer, so Windows itself finds the folder even when it has been moved or redirected, for example to OneDrive. The folder holds shortcuts to recently opened files and folders; deleting a shortcut there does not delete the file itself.
- The line it runs (cmd): `explorer.exe shell:Recent`

### home folder

Opens your home folder in File Explorer.

- How to type it: `home folder`
- Examples: `home folder`
- Also understood: `browse home`, `home in explorer`, `user folder`, `profile folder`, `folder of user profile`
- Safety: Safe. Runs straight away.
- In Windows: Opens `shell:Profile` in File Explorer, so Windows itself finds the folder even when it has been moved or redirected, for example to OneDrive. This is your own user profile folder, which holds Documents, Desktop and the other personal folders.
- The line it runs (cmd): `explorer.exe shell:Profile`

### temp folder

Opens the temporary folder of your user account in File Explorer.

- How to type it: `temp folder`
- Examples: `temp folder`
- Also understood: `temporary folder`, `browse temp folder`, `temp in explorer`, `folder of temporary files`
- Safety: Safe. Runs straight away.
- In Windows: Opens the folder named by the TEMP setting of your account in File Explorer. Programs keep working files there; this command only opens the folder and deletes nothing.
- The line it runs (cmd): `explorer.exe "%TEMP%"`

### appdata folder

Opens your AppData folder in File Explorer.

- How to type it: `appdata folder`
- Examples: `appdata folder`
- Also understood: `browse appdata`, `appdata in explorer`, `roaming appdata folder`, `application data folder`
- Safety: Safe. Runs straight away.
- In Windows: Opens `shell:AppData` in File Explorer, so Windows itself finds the folder even when it has been moved or redirected, for example to OneDrive. This is the roaming part of AppData, where many programs keep your settings; changing files there can break a program's settings.
- The line it runs (cmd): `explorer.exe shell:AppData`

### program files folder

Opens your Program Files folder in File Explorer.

- How to type it: `program files folder`
- Examples: `program files folder`
- Also understood: `browse program files`, `program files in explorer`, `installed programs folder`, `program files location`
- Safety: Safe. Runs straight away.
- In Windows: Opens `shell:ProgramFiles` in File Explorer, so Windows itself finds the folder even when it has been moved or redirected, for example to OneDrive. Most installed programs live there; Windows asks for administrator permission before anything in it can be changed.
- The line it runs (cmd): `explorer.exe shell:ProgramFiles`

### windows folder

Opens your Windows folder in File Explorer.

- How to type it: `windows folder`
- Examples: `windows folder`
- Also understood: `browse windows`, `windows in explorer`, `system folder`, `browse windows folder`
- Safety: Safe. Runs straight away.
- In Windows: Opens `shell:Windows` in File Explorer, so Windows itself finds the folder even when it has been moved or redirected, for example to OneDrive. Windows itself lives there; this command only opens the folder and changes nothing.
- The line it runs (cmd): `explorer.exe shell:Windows`

### recent files

Lists the twenty most recently opened files and folders that Windows recorded, newest first, with the real location of each.

- How to type it: `recent files`
- Examples: `recent files`
- Also understood: `recent documents`, `recently opened files`, `last opened files`
- Safety: Safe. Runs straight away.
- In Windows: Reads the shortcuts in the Recent folder of your account with `Get-ChildItem`, follows each shortcut to its target with `WScript.Shell`, and prints the name, the time it was last opened and the target path. Nothing is opened or changed.
- The line it runs (PowerShell): `$d = Join-Path $env:APPDATA 'Microsoft\Windows\Recent'; if (Test-Path -LiteralPath $d) { $shell = New-Object -ComObject WScript.Shell; Get-ChildItem -LiteralPath $d -Filter '*.lnk' -File | Sort-Object LastWriteTime -Descending | Select-Object -First 20 | ForEach-Object { $target = ''; try { $target = $shell.CreateShortcut($_.FullName).TargetPath } catch { }; [PSCustomObject]@{ Name = $_.BaseName; 'Last opened' = $_.LastWriteTime; Target = $target } } | Format-Table -AutoSize } else { 'Windows has not recorded any recent files for this account yet.' }`

### folder paths

Shows the real path of each everyday folder of your account, so a folder moved to OneDrive or another drive is easy to find.

- How to type it: `folder paths`
- Examples: `folder paths`
- Also understood: `paths of folders`, `folder locations`, `known folder paths`, `personal folder paths`
- Safety: Safe. Runs straight away.
- In Windows: Asks Windows for each known folder with `[Environment]::GetFolderPath`, which follows folders that were moved or redirected, and reads the Downloads folder through the Windows shell. Nothing is changed.
- The line it runs (PowerShell): `$dl = $null; try { $dl = (New-Object -ComObject Shell.Application).NameSpace('shell:Downloads').Self.Path } catch { }; if (-not $dl) { $dl = Join-Path ([Environment]::GetFolderPath('UserProfile')) 'Downloads' }; $items = [ordered]@{ 'Downloads' = $dl; 'Documents' = [Environment]::GetFolderPath('MyDocuments'); 'Desktop' = [Environment]::GetFolderPath('Desktop'); 'Pictures' = [Environment]::GetFolderPath('MyPictures'); 'Music' = [Environment]::GetFolderPath('MyMusic'); 'Videos' = [Environment]::GetFolderPath('MyVideos'); 'Home' = [Environment]::GetFolderPath('UserProfile'); 'AppData (roaming)' = [Environment]::GetFolderPath('ApplicationData'); 'Program Files' = [Environment]::GetFolderPath('ProgramFiles'); 'Windows' = [Environment]::GetFolderPath('Windows'); 'Temp' = [IO.Path]::GetTempPath() }; $items.GetEnumerator() | ForEach-Object { [PSCustomObject]@{ Folder = $_.Key; Path = $_.Value } } | Format-Table -AutoSize`

## Web

Check a website, read its title, headers, links and text, download files.

### website status

Checks whether a website answers and shows its status code, such as 200 for working or 404 for not found.

- How to type it: `website status <website address>`
- Examples: `website status github.com`, `is example.com down`
- Also understood: `check website <url>`, `status of website <url>`, `is website <url> up`, `does website <url> answer`, `is <url> down`
- Safety: Safe. Runs straight away.
- In Windows: Sends one HEAD request to the address with .NET `HttpWebRequest`, following redirects, and prints the status code and the final address; a server that refuses HEAD is asked again with GET. An address typed without https:// is given https://. Nothing is stored.
- The line it runs (PowerShell): `$u = <url>; if ($u -notmatch '^https?://') { if ($u -match '^[a-z][a-z0-9+.-]*://') { 'Only http and https addresses are supported: ' + $u; return }; $u = 'https://' + $u }; $uri = $null; if (-not [Uri]::TryCreate($u, [UriKind]::Absolute, [ref]$uri) -or -not $uri.Host) { 'That does not look like a website address: ' + $u; return }; [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12; function Get-Response($address, $method) { $q = [Net.HttpWebRequest]::Create($address); $q.Method = $method; $q.Timeout = 15000; $q.UserAgent = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)'; $q.AllowAutoRedirect = $true; $q.MaximumAutomaticRedirections = 10; try { return $q.GetResponse() } catch [Net.WebException] { if ($_.Exception.Response) { return $_.Exception.Response }; throw } }; try { $r = Get-Response $u 'HEAD'; if ([int]$r.StatusCode -eq 405 -or [int]$r.StatusCode -eq 501) { $r.Close(); $r = Get-Response $u 'GET' }; Write-Output (([int]$r.StatusCode).ToString() + ' ' + $r.StatusDescription); Write-Output ('Final address: ' + $r.ResponseUri.AbsoluteUri); $r.Close() } catch { 'Could not reach ' + $u + ': ' + $_.Exception.Message }`

### website response time

Measures how long a website takes to answer, in milliseconds, and shows the status code it answered with.

- How to type it: `website response time <website address>`
- Examples: `website response time github.com`
- Also understood: `response time of <url>`, `how fast is website <url>`, `how fast does <url> answer`, `website speed <url>`
- Safety: Safe. Runs straight away.
- In Windows: Times one HEAD request to the address with a .NET stopwatch, following redirects; a server that refuses HEAD is asked again with GET, so that case includes both requests. The time covers connecting and the first answer, not downloading a whole page.
- The line it runs (PowerShell): `$u = <url>; if ($u -notmatch '^https?://') { if ($u -match '^[a-z][a-z0-9+.-]*://') { 'Only http and https addresses are supported: ' + $u; return }; $u = 'https://' + $u }; $uri = $null; if (-not [Uri]::TryCreate($u, [UriKind]::Absolute, [ref]$uri) -or -not $uri.Host) { 'That does not look like a website address: ' + $u; return }; [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12; function Get-Response($address, $method) { $q = [Net.HttpWebRequest]::Create($address); $q.Method = $method; $q.Timeout = 15000; $q.UserAgent = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)'; $q.AllowAutoRedirect = $true; $q.MaximumAutomaticRedirections = 10; try { return $q.GetResponse() } catch [Net.WebException] { if ($_.Exception.Response) { return $_.Exception.Response }; throw } }; $sw = [Diagnostics.Stopwatch]::StartNew(); try { $r = Get-Response $u 'HEAD'; if ([int]$r.StatusCode -eq 405 -or [int]$r.StatusCode -eq 501) { $r.Close(); $r = Get-Response $u 'GET' }; $sw.Stop(); Write-Output ($sw.ElapsedMilliseconds.ToString() + ' ms, status ' + [int]$r.StatusCode + ' ' + $r.StatusDescription); $r.Close() } catch { 'Could not reach ' + $u + ': ' + $_.Exception.Message }`

### page title

Shows the title of a web page, the text a browser puts on its tab.

- How to type it: `page title <website address>`
- Examples: `page title example.com`
- Also understood: `website title <url>`, `website title of <url>`
- Safety: Safe. Runs straight away.
- In Windows: Downloads the page with `Invoke-WebRequest -UseBasicParsing` (20 second limit, TLS 1.2 allowed) and prints the text of its title element with HTML entities decoded. Pages built entirely by scripts may show no title.
- The line it runs (PowerShell): `$u = <url>; if ($u -notmatch '^https?://') { if ($u -match '^[a-z][a-z0-9+.-]*://') { 'Only http and https addresses are supported: ' + $u; return }; $u = 'https://' + $u }; $uri = $null; if (-not [Uri]::TryCreate($u, [UriKind]::Absolute, [ref]$uri) -or -not $uri.Host) { 'That does not look like a website address: ' + $u; return }; [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12; try { $r = Invoke-WebRequest -Uri $u -UseBasicParsing -TimeoutSec 20 -MaximumRedirection 10 -UserAgent 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)'; $html = $r.Content; $m = [regex]::Match($html, '(?is)<title[^>]*>(.*?)</title>'); if ($m.Success) { [Net.WebUtility]::HtmlDecode(($m.Groups[1].Value -replace '\s+', ' ').Trim()) } else { 'No page title was found at ' + $r.BaseResponse.ResponseUri.AbsoluteUri } } catch { if ($_.Exception.Response) { 'The server answered ' + [int]$_.Exception.Response.StatusCode + ' ' + $_.Exception.Response.StatusDescription + ' for ' + $u } else { 'Could not reach ' + $u + ': ' + $_.Exception.Message } }`

### website headers

Shows the response headers a website sends, such as its server, content type and caching rules.

- How to type it: `website headers <website address>`
- Examples: `website headers example.com`
- Also understood: `headers of website <url>`, `response headers of <url>`, `headers from <url>`
- Safety: Safe. Runs straight away.
- In Windows: Sends one HEAD request with .NET `HttpWebRequest`, following redirects, and prints the status line and every response header in name order; a server that refuses HEAD is asked again with GET.
- The line it runs (PowerShell): `$u = <url>; if ($u -notmatch '^https?://') { if ($u -match '^[a-z][a-z0-9+.-]*://') { 'Only http and https addresses are supported: ' + $u; return }; $u = 'https://' + $u }; $uri = $null; if (-not [Uri]::TryCreate($u, [UriKind]::Absolute, [ref]$uri) -or -not $uri.Host) { 'That does not look like a website address: ' + $u; return }; [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12; function Get-Response($address, $method) { $q = [Net.HttpWebRequest]::Create($address); $q.Method = $method; $q.Timeout = 15000; $q.UserAgent = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)'; $q.AllowAutoRedirect = $true; $q.MaximumAutomaticRedirections = 10; try { return $q.GetResponse() } catch [Net.WebException] { if ($_.Exception.Response) { return $_.Exception.Response }; throw } }; try { $r = Get-Response $u 'HEAD'; if ([int]$r.StatusCode -eq 405 -or [int]$r.StatusCode -eq 501) { $r.Close(); $r = Get-Response $u 'GET' }; Write-Output (([int]$r.StatusCode).ToString() + ' ' + $r.StatusDescription + '  ' + $r.ResponseUri.AbsoluteUri); $r.Headers.AllKeys | Sort-Object | ForEach-Object { $_ + ': ' + $r.Headers[$_] }; $r.Close() } catch { 'Could not reach ' + $u + ': ' + $_.Exception.Message }`

### website redirects

Shows each redirect a website address goes through, step by step, until the final page.

- How to type it: `website redirects <website address>`
- Examples: `website redirects http://github.com`
- Also understood: `redirect chain of <url>`, `redirects of website <url>`, `redirect destination of <url>`, `redirect chain for <url>`
- Safety: Safe. Runs straight away.
- In Windows: Asks for the address with .NET `HttpWebRequest` without following redirects automatically, prints the status code and address of each step, then follows the Location header itself, up to ten steps. Relative redirect addresses are resolved against the current address.
- The line it runs (PowerShell): `$u = <url>; if ($u -notmatch '^https?://') { if ($u -match '^[a-z][a-z0-9+.-]*://') { 'Only http and https addresses are supported: ' + $u; return }; $u = 'https://' + $u }; $uri = $null; if (-not [Uri]::TryCreate($u, [UriKind]::Absolute, [ref]$uri) -or -not $uri.Host) { 'That does not look like a website address: ' + $u; return }; [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12; try { $address = $u; $method = 'HEAD'; for ($i = 0; $i -lt 10; $i++) { $q = [Net.HttpWebRequest]::Create($address); $q.Method = $method; $q.Timeout = 15000; $q.UserAgent = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)'; $q.AllowAutoRedirect = $false; try { $r = $q.GetResponse() } catch [Net.WebException] { if (-not $_.Exception.Response) { throw }; $r = $_.Exception.Response }; $code = [int]$r.StatusCode; if (($code -eq 405 -or $code -eq 501) -and $method -eq 'HEAD') { $r.Close(); $method = 'GET'; $i--; continue }; $loc = $r.Headers['Location']; Write-Output ($code.ToString() + '  ' + $address); $r.Close(); if ($loc -and $code -ge 300 -and $code -lt 400) { $address = (New-Object Uri((New-Object Uri($address)), $loc)).AbsoluteUri; $method = 'HEAD' } else { break } } } catch { 'Could not reach ' + $u + ': ' + $_.Exception.Message }`

### download size

Shows how large the file or page at a website address is, when the server reports a size, before anything is downloaded.

- How to type it: `download size of <website address>`
- Examples: `download size of https://example.com/report.pdf`
- Also understood: `size of file at <url>`, `file size at <url>`, `how big is download at <url>`, `content length of <url>`
- Safety: Safe. Runs straight away.
- In Windows: Sends one HEAD request with .NET `HttpWebRequest`, following redirects, and prints the reported content length and content type; a server that refuses HEAD is asked again with GET. Some servers do not report a size in advance.
- The line it runs (PowerShell): `$u = <url>; if ($u -notmatch '^https?://') { if ($u -match '^[a-z][a-z0-9+.-]*://') { 'Only http and https addresses are supported: ' + $u; return }; $u = 'https://' + $u }; $uri = $null; if (-not [Uri]::TryCreate($u, [UriKind]::Absolute, [ref]$uri) -or -not $uri.Host) { 'That does not look like a website address: ' + $u; return }; [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12; function Get-Response($address, $method) { $q = [Net.HttpWebRequest]::Create($address); $q.Method = $method; $q.Timeout = 15000; $q.UserAgent = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)'; $q.AllowAutoRedirect = $true; $q.MaximumAutomaticRedirections = 10; try { return $q.GetResponse() } catch [Net.WebException] { if ($_.Exception.Response) { return $_.Exception.Response }; throw } }; try { $r = Get-Response $u 'HEAD'; if ([int]$r.StatusCode -eq 405 -or [int]$r.StatusCode -eq 501) { $r.Close(); $r = Get-Response $u 'GET' }; if ($r.ContentLength -ge 0) { Write-Output ('Size: ' + $r.ContentLength + ' bytes (' + [math]::Round($r.ContentLength / 1MB, 2) + ' MB)') } else { Write-Output 'The server did not report a size in advance.' }; Write-Output ('Type: ' + $r.ContentType); $r.Close() } catch { 'Could not reach ' + $u + ': ' + $_.Exception.Message }`

### download file

Downloads a file from a website address into the current folder, keeping the file name from the address.

- How to type it: `download file from <website address>`
- Examples: `download file from https://example.com/report.pdf`
- Also understood: `download from <url>`, `fetch file from <url>`, `download <url>`
- Safety: **Caution.** Asks yes or no first. This downloads a file from <url> into the current folder. The size is not known in advance, and a downloaded program or document should be opened only if you trust its source.
- In Windows: Downloads the address with `Invoke-WebRequest -OutFile` into the current folder. The file name is the last part of the address, cleaned to a plain file name; when a file of that name already exists, nothing is downloaded and a message says so. Redirects are followed and TLS 1.2 is allowed.
- The line it runs (PowerShell): `$u = <url>; if ($u -notmatch '^https?://') { if ($u -match '^[a-z][a-z0-9+.-]*://') { 'Only http and https addresses are supported: ' + $u; return }; $u = 'https://' + $u }; $uri = $null; if (-not [Uri]::TryCreate($u, [UriKind]::Absolute, [ref]$uri) -or -not $uri.Host) { 'That does not look like a website address: ' + $u; return }; [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12; $name = [IO.Path]::GetFileName([Uri]::UnescapeDataString($uri.Segments[-1])); if (-not $name) { 'The address does not end with a file name. Use the download file as command to choose a name.'; return }; if (Test-Path -LiteralPath $name) { 'A file named ' + $name + ' already exists in this folder, so nothing was downloaded.'; return }; try { Invoke-WebRequest -Uri $u -UseBasicParsing -TimeoutSec 300 -MaximumRedirection 10 -UserAgent 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)' -OutFile $name; $f = Get-Item -LiteralPath $name; 'Saved ' + $f.FullName + ' (' + [math]::Round($f.Length / 1KB, 1) + ' KB)' } catch { if ($_.Exception.Response) { 'The server answered ' + [int]$_.Exception.Response.StatusCode + ' ' + $_.Exception.Response.StatusDescription + ' for ' + $u } else { 'Could not reach ' + $u + ': ' + $_.Exception.Message } }`

### download file as

Downloads a file from a website address into the current folder under the file name you choose.

- How to type it: `download <website address> as <file name>`
- Examples: `download https://example.com/report.pdf as monthly report.pdf`
- Also understood: `download <url> as <name>`, `download file from <url> as <name>`, `save download from <url> as <name>`, `download <url> to file <name>`
- Safety: **Caution.** Asks yes or no first. This downloads from <url> and saves it as <name> in the current folder, replacing a file of that name if one exists. Open the result only if you trust the source.
- In Windows: Downloads the address with `Invoke-WebRequest -OutFile` into the current folder under the name given, which must be a plain file name without folder parts. A file of that name in the current folder is replaced. Redirects are followed and TLS 1.2 is allowed.
- The line it runs (PowerShell): `$u = <url>; if ($u -notmatch '^https?://') { if ($u -match '^[a-z][a-z0-9+.-]*://') { 'Only http and https addresses are supported: ' + $u; return }; $u = 'https://' + $u }; $uri = $null; if (-not [Uri]::TryCreate($u, [UriKind]::Absolute, [ref]$uri) -or -not $uri.Host) { 'That does not look like a website address: ' + $u; return }; [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12; $name = <name>; if ($name.IndexOfAny([IO.Path]::GetInvalidFileNameChars()) -ge 0) { 'That is not a plain file name: ' + $name; return }; try { Invoke-WebRequest -Uri $u -UseBasicParsing -TimeoutSec 300 -MaximumRedirection 10 -UserAgent 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)' -OutFile $name; $f = Get-Item -LiteralPath $name; 'Saved ' + $f.FullName + ' (' + [math]::Round($f.Length / 1KB, 1) + ' KB)' } catch { if ($_.Exception.Response) { 'The server answered ' + [int]$_.Exception.Response.StatusCode + ' ' + $_.Exception.Response.StatusDescription + ' for ' + $u } else { 'Could not reach ' + $u + ': ' + $_.Exception.Message } }`

### text on page

Checks whether a word or sentence appears on a web page and how many times.

- How to type it: `does page <website address> contain <text>`
- Examples: `does page example.com contain example domain`, `search page example.com for welcome`
- Also understood: `does page <url> contain <text>`, `page <url> contains <text>`, `check page <url> for text <text>`, `search page <url> for <text>`
- Safety: Safe. Runs straight away.
- In Windows: Downloads the page with `Invoke-WebRequest -UseBasicParsing` and counts case-insensitive matches of the text in the page source, so text inside scripts or hidden parts is counted as well. Nothing is stored.
- The line it runs (PowerShell): `$u = <url>; if ($u -notmatch '^https?://') { if ($u -match '^[a-z][a-z0-9+.-]*://') { 'Only http and https addresses are supported: ' + $u; return }; $u = 'https://' + $u }; $uri = $null; if (-not [Uri]::TryCreate($u, [UriKind]::Absolute, [ref]$uri) -or -not $uri.Host) { 'That does not look like a website address: ' + $u; return }; [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12; $needle = <text>; try { $r = Invoke-WebRequest -Uri $u -UseBasicParsing -TimeoutSec 20 -MaximumRedirection 10 -UserAgent 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)'; $html = $r.Content; $count = ([regex]::Matches($html, [regex]::Escape($needle), 'IgnoreCase')).Count; if ($count -gt 0) { 'Found ' + $count + ' time(s) on ' + $r.BaseResponse.ResponseUri.AbsoluteUri } else { 'Not found on ' + $r.BaseResponse.ResponseUri.AbsoluteUri } } catch { if ($_.Exception.Response) { 'The server answered ' + [int]$_.Exception.Response.StatusCode + ' ' + $_.Exception.Response.StatusDescription + ' for ' + $u } else { 'Could not reach ' + $u + ': ' + $_.Exception.Message } }`

### page links

Lists the links on a web page as full addresses, up to fifty, without duplicates.

- How to type it: `links on page <website address>`
- Examples: `links on page example.com`
- Also understood: `links on page <url>`, `links from page <url>`, `website links <url>`, `all links on <url>`
- Safety: Safe. Runs straight away.
- In Windows: Downloads the page with `Invoke-WebRequest -UseBasicParsing`, resolves each link address against the final page address, keeps http and https links only, removes duplicates and prints up to fifty. Links created later by scripts are not seen.
- The line it runs (PowerShell): `$u = <url>; if ($u -notmatch '^https?://') { if ($u -match '^[a-z][a-z0-9+.-]*://') { 'Only http and https addresses are supported: ' + $u; return }; $u = 'https://' + $u }; $uri = $null; if (-not [Uri]::TryCreate($u, [UriKind]::Absolute, [ref]$uri) -or -not $uri.Host) { 'That does not look like a website address: ' + $u; return }; [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12; try { $r = Invoke-WebRequest -Uri $u -UseBasicParsing -TimeoutSec 20 -MaximumRedirection 10 -UserAgent 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)'; $html = $r.Content; $base = $r.BaseResponse.ResponseUri; $links = @($r.Links | ForEach-Object { $_.href } | Where-Object { $_ } | ForEach-Object { try { (New-Object Uri($base, $_)).AbsoluteUri } catch { } } | Where-Object { $_ -match '^https?://' } | Sort-Object -Unique); if ($links.Count -eq 0) { 'No links were found on that page. Links built by scripts are not seen by this check.' } else { $links | Select-Object -First 50; if ($links.Count -gt 50) { '... and ' + ($links.Count - 50) + ' more links' } } } catch { if ($_.Exception.Response) { 'The server answered ' + [int]$_.Exception.Response.StatusCode + ' ' + $_.Exception.Response.StatusDescription + ' for ' + $u } else { 'Could not reach ' + $u + ': ' + $_.Exception.Message } }`

### broken links

Checks the first twenty links on a web page and reports the ones that answer with an error or do not answer.

- How to type it: `broken links on page <website address>`
- Examples: `broken links on page example.com`
- Also understood: `check links on page <url>`, `check broken links on <url>`
- Safety: Safe. Runs straight away.
- In Windows: Downloads the page with `Invoke-WebRequest -UseBasicParsing`, takes up to twenty different http and https links, and sends each a HEAD request with an eight second limit, following redirects. Links answering 400 or above, or not answering at all, are listed as broken.
- The line it runs (PowerShell): `$u = <url>; if ($u -notmatch '^https?://') { if ($u -match '^[a-z][a-z0-9+.-]*://') { 'Only http and https addresses are supported: ' + $u; return }; $u = 'https://' + $u }; $uri = $null; if (-not [Uri]::TryCreate($u, [UriKind]::Absolute, [ref]$uri) -or -not $uri.Host) { 'That does not look like a website address: ' + $u; return }; [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12; try { $r = Invoke-WebRequest -Uri $u -UseBasicParsing -TimeoutSec 20 -MaximumRedirection 10 -UserAgent 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)'; $html = $r.Content; $base = $r.BaseResponse.ResponseUri; $links = @($r.Links | ForEach-Object { $_.href } | Where-Object { $_ } | ForEach-Object { try { (New-Object Uri($base, $_)).AbsoluteUri } catch { } } | Where-Object { $_ -match '^https?://' } | Sort-Object -Unique); $check = @($links | Select-Object -First 20); $broken = 0; foreach ($link in $check) { $code = 0; try { $q = [Net.HttpWebRequest]::Create($link); $q.Method = 'HEAD'; $q.Timeout = 8000; $q.UserAgent = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)'; $resp = $q.GetResponse(); $code = [int]$resp.StatusCode; $resp.Close() } catch [Net.WebException] { if ($_.Exception.Response) { $code = [int]$_.Exception.Response.StatusCode; $_.Exception.Response.Close() } }; if ($code -ge 400 -or $code -eq 0) { $broken++; if ($code -eq 0) { 'No answer  ' + $link } else { $code.ToString() + '  ' + $link } } }; if ($check.Count -eq 0) { 'No links were found on that page to check.' } else { 'Checked ' + $check.Count + ' link(s): ' + $broken + ' broken.' } } catch { if ($_.Exception.Response) { 'The server answered ' + [int]$_.Exception.Response.StatusCode + ' ' + $_.Exception.Response.StatusDescription + ' for ' + $u } else { 'Could not reach ' + $u + ': ' + $_.Exception.Message } }`

### page text

Shows the readable text of a web page in the window, without its layout, scripts or pictures.

- How to type it: `page text <website address>`
- Examples: `page text example.com`
- Also understood: `text of page <url>`, `read page <url>`, `website text <url>`
- Safety: Safe. Runs straight away.
- In Windows: Downloads the page with `Invoke-WebRequest -UseBasicParsing`, removes scripts, styles and markup, decodes HTML entities and prints the first eighty non-empty lines. Text that a page builds with scripts after loading is not included.
- The line it runs (PowerShell): `$u = <url>; if ($u -notmatch '^https?://') { if ($u -match '^[a-z][a-z0-9+.-]*://') { 'Only http and https addresses are supported: ' + $u; return }; $u = 'https://' + $u }; $uri = $null; if (-not [Uri]::TryCreate($u, [UriKind]::Absolute, [ref]$uri) -or -not $uri.Host) { 'That does not look like a website address: ' + $u; return }; [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12; try { $r = Invoke-WebRequest -Uri $u -UseBasicParsing -TimeoutSec 20 -MaximumRedirection 10 -UserAgent 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)'; $html = $r.Content; $nl = [Environment]::NewLine; $t = $html -replace '(?is)<script.*?</script>', ' ' -replace '(?is)<style.*?</style>', ' ' -replace '(?i)</(p|div|li|h[1-6]|tr|section|article)>', $nl -replace '<[^>]+>', ' '; $t = [Net.WebUtility]::HtmlDecode($t); $lines = @($t -split '\r?\n' | ForEach-Object { ($_ -replace '\s+', ' ').Trim() } | Where-Object { $_ }); if ($lines.Count -eq 0) { 'No readable text was found on that page.' } else { $lines | Select-Object -First 80; if ($lines.Count -gt 80) { '... (first 80 lines shown)' } } } catch { if ($_.Exception.Response) { 'The server answered ' + [int]$_.Exception.Response.StatusCode + ' ' + $_.Exception.Response.StatusDescription + ' for ' + $u } else { 'Could not reach ' + $u + ': ' + $_.Exception.Message } }`

### json from website

Downloads JSON data from a website address, such as an API, and prints it neatly formatted.

- How to type it: `json from <website address>`
- Examples: `json from https://api.github.com/repos/PowerShell/PowerShell`
- Also understood: `json from <url>`, `api response from <url>`, `get json from <url>`, `json response from <url>`
- Safety: Safe. Runs straight away.
- In Windows: Requests the address with `Invoke-RestMethod` (20 second limit, TLS 1.2 allowed), which reads JSON into objects, then prints it again with `ConvertTo-Json` so it is easy to read. A plain text answer is printed as it arrived.
- The line it runs (PowerShell): `$u = <url>; if ($u -notmatch '^https?://') { if ($u -match '^[a-z][a-z0-9+.-]*://') { 'Only http and https addresses are supported: ' + $u; return }; $u = 'https://' + $u }; $uri = $null; if (-not [Uri]::TryCreate($u, [UriKind]::Absolute, [ref]$uri) -or -not $uri.Host) { 'That does not look like a website address: ' + $u; return }; [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12; try { $data = Invoke-RestMethod -Uri $u -TimeoutSec 20 -UserAgent 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)'; if ($data -is [string]) { $data } else { $data | ConvertTo-Json -Depth 6 } } catch { if ($_.Exception.Response) { 'The server answered ' + [int]$_.Exception.Response.StatusCode + ' ' + $_.Exception.Response.StatusDescription + ' for ' + $u } else { 'Could not reach ' + $u + ': ' + $_.Exception.Message } }`

## Battery

Battery health and cycles, charging rate, wake timers and lid and power button actions.

### battery capacity health

Shows the design capacity of the battery beside its present full charge capacity and the health percentage.

- How to type it: `battery capacity health`
- Examples: `battery capacity health`
- Also understood: `battery design capacity`, `battery full charge capacity`, `battery wear level`, `how worn is battery`, `battery health percentage`
- Safety: Safe. Runs straight away.
- In Windows: Reads DesignedCapacity from BatteryStaticData and FullChargedCapacity from BatteryFullChargedCapacity in the root\wmi namespace, without the battery serial number. With more than one battery only the first pair is shown.
- The line it runs (PowerShell): `$s = @(Get-CimInstance -Namespace root\wmi -ClassName BatteryStaticData -ErrorAction SilentlyContinue); $f = @(Get-CimInstance -Namespace root\wmi -ClassName BatteryFullChargedCapacity -ErrorAction SilentlyContinue); if ($s.Count -eq 0 -or $f.Count -eq 0) { 'This PC does not report battery capacity figures. It may have no battery, or the battery driver does not provide them.' } else { [pscustomobject]@{ 'Design capacity (mWh)' = $s[0].DesignedCapacity; 'Full charge capacity now (mWh)' = $f[0].FullChargedCapacity; 'Health percent' = [math]::Round(100 * $f[0].FullChargedCapacity / $s[0].DesignedCapacity, 1) } | Format-List }`

### battery cycles

Shows how many charge cycles the battery has been through, where the battery reports it.

- How to type it: `battery cycles`
- Examples: `battery cycles`
- Also understood: `battery cycle count`, `charge cycles`, `how many battery cycles`, `battery charge cycles`
- Safety: Safe. Runs straight away.
- In Windows: Reads CycleCount from BatteryCycleCount in the root\wmi namespace. Many batteries report 0 or nothing at all, which means the figure is not available rather than a new battery.
- The line it runs (PowerShell): `$c = @(Get-CimInstance -Namespace root\wmi -ClassName BatteryCycleCount -ErrorAction SilentlyContinue); if ($c.Count -eq 0) { 'This PC does not report a battery cycle count.' } else { $c | Select-Object CycleCount | Format-List }`

### charging rate

Shows whether the battery is charging or discharging right now, and at what rate.

- How to type it: `charging rate`
- Examples: `charging rate`
- Also understood: `battery charging rate`, `battery discharge rate`, `charging or discharging`, `battery power rate`, `how fast is battery charging`
- Safety: Safe. Runs straight away.
- In Windows: Reads BatteryStatus in the root\wmi namespace: the charging and discharging flags, the charge or discharge rate in milliwatts, remaining capacity and voltage.
- The line it runs (PowerShell): `$b = @(Get-CimInstance -Namespace root\wmi -ClassName BatteryStatus -ErrorAction SilentlyContinue); if ($b.Count -eq 0) { 'This PC does not report live battery charging figures.' } else { $b | Select-Object Charging, Discharging, ChargeRate, DischargeRate, RemainingCapacity, Voltage | Format-List }`

### power requests

Lists the programs, drivers and services that are currently stopping the PC from sleeping.

- How to type it: `power requests`
- Examples: `power requests`
- Also understood: `what is stopping pc sleeping`, `what blocks sleep`, `why will pc not sleep`, `things blocking sleep`, `programs preventing sleep`
- Safety: **Caution.** Asks yes or no first. This only reads the list of power requests and changes nothing, but Windows needs administrator permission to show it, so an administrator window will open.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `powercfg /requests` in an administrator window. An entry under DISPLAY, SYSTEM or AWAYMODE names what is holding the PC awake; NONE everywhere means nothing is blocking sleep.
- The line it runs (cmd): `powercfg /requests`

### wake timers

Lists the timers that are set to wake the PC from sleep, and what set each one.

- How to type it: `wake timers`
- Examples: `wake timers`
- Also understood: `scheduled wake timers`, `timers that wake pc`, `what will wake pc`, `wake up timers`
- Safety: **Caution.** Asks yes or no first. This only reads the active wake timers and changes nothing, but Windows needs administrator permission to show them, so an administrator window will open.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `powercfg /waketimers` in an administrator window. A timer only wakes the PC if wake timers are allowed in the active power plan.
- The line it runs (cmd): `powercfg /waketimers`

### hibernation file size

Shows how much disk space the hibernation file hiberfil.sys is using.

- How to type it: `hibernation file size`
- Examples: `hibernation file size`
- Also understood: `hiberfil size`, `size of hiberfil`, `how big is hiberfil`, `hibernation file space`
- Safety: Safe. Runs straight away.
- In Windows: Reads the length of C:\hiberfil.sys. If the file is missing, hibernation is switched off and the file takes no space.
- The line it runs (PowerShell): `$f = Get-Item -LiteralPath 'C:\hiberfil.sys' -Force -ErrorAction SilentlyContinue; if (-not $f) { 'There is no hibernation file on the Windows drive, so hibernation is switched off.' } else { [pscustomobject]@{ 'File' = $f.FullName; 'Size (GB)' = [math]::Round($f.Length / 1GB, 2) } | Format-List }`

### enable fast startup

Switches fast startup on, so shutdown saves part of the system state for a quicker next start.

- How to type it: `enable fast startup`
- Examples: `enable fast startup`
- Also understood: `turn on fast startup`, `switch on fast startup`, `fast startup on`
- Safety: **Caution.** Asks yes or no first. This switches fast startup on. Shutdown then saves part of the system state, so some driver and update changes finish only after a restart, and dual-boot systems can be affected.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Sets HiberbootEnabled to 1 under HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power in an administrator window. Fast startup works only while hibernation is switched on.
- The line it runs (cmd): `reg add "HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power" /v HiberbootEnabled /t REG_DWORD /d 1 /f`

### disable fast startup

Switches fast startup off, so every shutdown is a full shutdown.

- How to type it: `disable fast startup`
- Examples: `disable fast startup`
- Also understood: `turn off fast startup`, `switch off fast startup`, `fast startup off`
- Safety: **Caution.** Asks yes or no first. This switches fast startup off. The PC may start more slowly after shutdown, but every shutdown becomes a full shutdown, which suits dual-boot systems and driver troubleshooting.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Sets HiberbootEnabled to 0 under HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power in an administrator window. Hibernation itself stays as it is.
- The line it runs (cmd): `reg add "HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power" /v HiberbootEnabled /t REG_DWORD /d 0 /f`

### battery saver threshold

Shows the charge level at which battery saver switches itself on in the active power plan.

- How to type it: `battery saver threshold`
- Examples: `battery saver threshold`
- Also understood: `battery saver level`, `when does battery saver turn on`, `battery saver percentage`, `energy saver threshold`
- Safety: Safe. Runs straight away.
- In Windows: Reads the ESBATTTHRESHOLD setting of the active power plan with `powercfg /query`. The figure is the percentage at which battery saver starts by itself; it does not say whether battery saver is on right now.
- The line it runs (PowerShell): `$o = @(powercfg /query SCHEME_CURRENT SUB_ENERGYSAVER ESBATTTHRESHOLD); $v = @($o | Select-String 'Power Setting Index' | ForEach-Object { if ($_.Line -match '0x([0-9a-fA-F]+)') { [Convert]::ToInt32($Matches[1], 16) } }); if ($v.Count -ge 2) { 'Battery saver starts at ' + $v[0] + ' percent when plugged in.'; 'Battery saver starts at ' + $v[1] + ' percent on battery.' } else { $o }`

### lid close action

Shows what closing the laptop lid does, plugged in and on battery.

- How to type it: `lid close action`
- Examples: `lid close action`
- Also understood: `closing lid action`, `what happens when lid closes`, `lid action`, `close lid behaviour`
- Safety: Safe. Runs straight away.
- In Windows: Reads the LIDACTION setting of the active power plan with `powercfg /query` and names the stored values: do nothing, sleep, hibernate or shut down.
- The line it runs (PowerShell): `$o = @(powercfg /query SCHEME_CURRENT SUB_BUTTONS LIDACTION); $v = @($o | Select-String 'Power Setting Index' | ForEach-Object { if ($_.Line -match '0x([0-9a-fA-F]+)') { [Convert]::ToInt32($Matches[1], 16) } }); $names = @('Do nothing', 'Sleep', 'Hibernate', 'Shut down'); if ($v.Count -ge 2 -and $v[0] -le 3 -and $v[1] -le 3) { 'When plugged in, closing the lid: ' + $names[$v[0]]; 'On battery, closing the lid: ' + $names[$v[1]] } else { $o }`

### power button action

Shows what pressing the power button does, plugged in and on battery.

- How to type it: `power button action`
- Examples: `power button action`
- Also understood: `pressing power button`, `what does power button do`, `power button behaviour`, `power button setting`
- Safety: Safe. Runs straight away.
- In Windows: Reads the PBUTTONACTION setting of the active power plan with `powercfg /query` and names the stored values: do nothing, sleep, hibernate, shut down or turn off the display.
- The line it runs (PowerShell): `$o = @(powercfg /query SCHEME_CURRENT SUB_BUTTONS PBUTTONACTION); $v = @($o | Select-String 'Power Setting Index' | ForEach-Object { if ($_.Line -match '0x([0-9a-fA-F]+)') { [Convert]::ToInt32($Matches[1], 16) } }); $names = @('Do nothing', 'Sleep', 'Hibernate', 'Shut down', 'Turn off the display'); if ($v.Count -ge 2 -and $v[0] -le 4 -and $v[1] -le 4) { 'When plugged in, the power button: ' + $names[$v[0]]; 'On battery, the power button: ' + $names[$v[1]] } else { $o }`

### critical battery level

Shows the critical battery level of the active power plan, the point where Windows takes its critical action.

- How to type it: `critical battery level`
- Examples: `critical battery level`
- Also understood: `critical battery percentage`, `battery critical level`, `when is battery critical`
- Safety: Safe. Runs straight away.
- In Windows: Reads the BATLEVELCRIT setting of the active power plan with `powercfg /query`. At this level Windows carries out the critical battery action, usually hibernation.
- The line it runs (PowerShell): `$o = @(powercfg /query SCHEME_CURRENT SUB_BATTERY BATLEVELCRIT); $v = @($o | Select-String 'Power Setting Index' | ForEach-Object { if ($_.Line -match '0x([0-9a-fA-F]+)') { [Convert]::ToInt32($Matches[1], 16) } }); if ($v.Count -ge 2) { 'Critical battery level when plugged in: ' + $v[0] + ' percent.'; 'Critical battery level on battery: ' + $v[1] + ' percent.' } else { $o }`

## Machine details

Edition, language, region, time zone, device name and core hardware details of this PC.

### windows edition

Shows the Windows edition in full, such as Home or Pro, with its edition code and build.

- How to type it: `windows edition`
- Examples: `windows edition`
- Also understood: `edition of windows`, `home or pro`, `is windows home or pro`, `which edition of windows`
- Safety: Safe. Runs straight away.
- In Windows: Reads ProductName, EditionID, DisplayVersion, CurrentBuild and UBR from the Windows NT CurrentVersion registry key. No product key is shown.
- The line it runs (PowerShell): `Get-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion' | Select-Object ProductName, EditionID, DisplayVersion, CurrentBuild, UBR | Format-List`

### last boot time

Shows the exact date and time this PC last started, rather than only how long it has been running.

- How to type it: `last boot time`
- Examples: `last boot time`
- Also understood: `exact last boot time`, `boot up time`, `last start time`, `when exactly did pc start`, `pc start time`
- Safety: Safe. Runs straight away.
- In Windows: Reads LastBootUpTime from `Win32_OperatingSystem`. With fast startup the recorded time can be the last full restart rather than the last power-on.
- The line it runs (PowerShell): `(Get-CimInstance Win32_OperatingSystem).LastBootUpTime.ToString('dddd, d MMMM yyyy, HH:mm:ss')`

### display language

Shows the language Windows itself is displayed in for your account.

- How to type it: `current display language`
- Examples: `current display language`
- Also understood: `current display language`, `windows display language`, `language windows is in`, `ui language in use`, `language of windows display`
- Safety: Safe. Runs straight away.
- In Windows: Reads the user interface culture with `Get-UICulture` and any override set with `Get-WinUILanguageOverride`. An empty override means Windows follows the first language in your language list.
- The line it runs (PowerShell): `$o = Get-WinUILanguageOverride; [pscustomobject]@{ 'Display language in use' = (Get-UICulture).Name; 'Name' = (Get-UICulture).DisplayName; 'Override' = if ($o) { $o } else { '(none set)' } } | Format-List`

### keyboard layouts

Lists the languages of your account and the keyboard layout code attached to each one.

- How to type it: `keyboard layouts`
- Examples: `keyboard layouts`
- Also understood: `keyboard layout list`, `installed keyboard layouts`, `input languages`, `typing languages`, `keyboard languages`
- Safety: Safe. Runs straight away.
- In Windows: Reads your language list with `Get-WinUserLanguageList`. Each InputMethodTips code names a keyboard layout, for example 0409:00000409 is US English.
- The line it runs (PowerShell): `Get-WinUserLanguageList | Format-List LanguageTag, LocalizedName, InputMethodTips`

### add keyboard layout

Adds one language, with its default keyboard layout, to the language list of your account.

- How to type it: `add keyboard layout <language>`
- Examples: `add keyboard layout ur-PK`, `add keyboard layout en-GB`
- Also understood: `add keyboard language <language>`, `add input language <language>`, `add typing language <language>`
- Safety: **Caution.** Asks yes or no first. This adds the language <language> to your account, so it appears in the language switcher and its keyboard layout can be selected while typing. It can be removed again in Settings.
- In Windows: Appends the language tag to the list from `Get-WinUserLanguageList` and writes the whole list back with `Set-WinUserLanguageList`, so languages already present are kept. The tag must be a valid one such as ur-PK or en-GB, and the language pack may still need to download in Settings before every feature works.
- The line it runs (PowerShell): `$list = Get-WinUserLanguageList; $list.Add(<language>); Set-WinUserLanguageList $list -Force; Get-WinUserLanguageList | Select-Object LanguageTag, LocalizedName | Format-Table -AutoSize`

### time zone list

Lists every time zone Windows knows, with the exact name needed to switch to one.

- How to type it: `all time zones`
- Examples: `all time zones`
- Also understood: `all time zones`, `available time zones`, `world time zones`, `every time zone`, `zone names list`
- Safety: Safe. Runs straight away.
- In Windows: Runs `tzutil /l`. The name in brackets on each pair of lines is the exact name to type after `change time zone to`.
- The line it runs (cmd): `tzutil /l`

### change time zone

Switches this PC to another time zone, named exactly as in the time zone list.

- How to type it: `change time zone to <zone>`
- Examples: `change time zone to Pakistan Standard Time`, `change time zone to GMT Standard Time`
- Also understood: `switch time zone to <zone>`, `use time zone <zone>`, `apply time zone <zone>`
- Safety: **Caution.** Asks yes or no first. This changes the time zone of this PC to <zone> for every user. Clocks, calendar reminders and scheduled tasks shift to the new zone at once.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `tzutil /s` with the zone name in an administrator window. Type `all time zones` first to see the exact names Windows accepts.
- The line it runs (cmd): `tzutil /s <zone>`

### region and format

Shows the region and the date, time and number format your account is set to.

- How to type it: `region and format`
- Examples: `region and format`
- Also understood: `region format`, `regional format`, `number and date format`, `home location`, `country region setting`
- Safety: Safe. Runs straight away.
- In Windows: Reads your culture with `Get-Culture`, which decides date, time and number formats, and your home location with `Get-WinHomeLocation`.
- The line it runs (PowerShell): `$c = Get-Culture; $h = Get-WinHomeLocation; [pscustomobject]@{ 'Format' = $c.Name; 'Format name' = $c.DisplayName; 'Short date' = $c.DateTimeFormat.ShortDatePattern; 'Home location' = $h.HomeLocation; 'GeoId' = $h.GeoId } | Format-List`

### system locale

Shows the system locale, the language older programs without Unicode support fall back to.

- How to type it: `system locale`
- Examples: `system locale`
- Also understood: `locale for older programs`, `non unicode language`, `language for non unicode programs`, `ansi code page language`
- Safety: Safe. Runs straight away.
- In Windows: Reads the system locale with `Get-WinSystemLocale`. This is separate from your display language and region format, and changing it needs a restart.
- The line it runs (PowerShell): `Get-WinSystemLocale | Format-List Name, DisplayName, LCID`

### device name

Shows the name of this PC, the name other devices on the network see.

- How to type it: `device name`
- Examples: `device name`
- Also understood: `computer name`, `pc name`, `name of this pc`, `name of this computer`
- Safety: Safe. Runs straight away.
- In Windows: Prints the COMPUTERNAME environment variable, the same name Settings shows under System, About.
- The line it runs (PowerShell): `$env:COMPUTERNAME`

### change pc name

Renames this PC; the new name takes effect after a restart.

- How to type it: `change pc name to <name>`
- Examples: `change pc name to ARK-LAPTOP`, `change pc name to OFFICE-PC2`
- Also understood: `change computer name to <name>`, `change device name to <name>`, `new pc name <name>`, `pc rename to <name>`
- Safety: **Caution.** Asks yes or no first. This renames this PC to <name>. The new name applies after a restart, and network shares, remote connections and saved links that use the old name will stop finding this PC.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Rename-Computer` in an administrator window without restarting, so you choose when to restart. Names may use letters, digits and hyphens, up to 15 characters.
- The line it runs (PowerShell): `Rename-Computer -NewName <name> -Force; Write-Output 'The new name applies after the next restart.'`

### workgroup name

Shows whether this PC belongs to a workgroup or a domain, and the name of either one.

- How to type it: `workgroup name`
- Examples: `workgroup name`
- Also understood: `domain status`, `is pc on a domain`, `joined domain`, `pc workgroup`, `domain membership details`
- Safety: Safe. Runs straight away.
- In Windows: Reads Domain, Workgroup and PartOfDomain from `Win32_ComputerSystem`. On a home PC PartOfDomain is False and the workgroup is usually WORKGROUP.
- The line it runs (PowerShell): `Get-CimInstance Win32_ComputerSystem | Format-List Domain, Workgroup, PartOfDomain`

### cpu cores and threads

Shows the physical cores and logical processors (threads) of the processor, with its cache sizes.

- How to type it: `cpu cores and threads`
- Examples: `cpu cores and threads`
- Also understood: `cpu cores`, `processor cores`, `how many cores`, `how many threads`, `cores and threads`
- Safety: Safe. Runs straight away.
- In Windows: Reads `Win32_Processor`. NumberOfCores is the physical core count and NumberOfLogicalProcessors is the thread count Windows schedules work on.
- The line it runs (PowerShell): `Get-CimInstance Win32_Processor | Format-List Name, NumberOfCores, NumberOfLogicalProcessors, MaxClockSpeed, L2CacheSize, L3CacheSize`

### ram slots

Shows how many memory slots this PC has and the module fitted in each occupied slot.

- How to type it: `ram slots`
- Examples: `ram slots`
- Also understood: `memory slots`, `ram slot details`, `which ram slots are used`, `installed ram sticks`, `free ram slots`
- Safety: Safe. Runs straight away.
- In Windows: Reads the slot count from `Win32_PhysicalMemoryArray` and each fitted module from `Win32_PhysicalMemory`, without module serial numbers. Some laptops report the slot count inaccurately, and empty slots are not listed one by one.
- The line it runs (PowerShell): `$a = Get-CimInstance Win32_PhysicalMemoryArray | Select-Object -First 1; Write-Output ('Memory slots reported: ' + $a.MemoryDevices); Get-CimInstance Win32_PhysicalMemory | Select-Object DeviceLocator, BankLabel, @{ Name = 'CapacityGB'; Expression = { [math]::Round($_.Capacity / 1GB, 2) } }, Speed, ConfiguredClockSpeed, Manufacturer | Format-Table -AutoSize`

### graphics memory

Shows each graphics adapter and the amount of its own video memory Windows reports.

- How to type it: `graphics memory`
- Examples: `graphics memory`
- Also understood: `video memory`, `gpu memory`, `vram`, `how much vram`, `dedicated graphics memory`
- Safety: Safe. Runs straight away.
- In Windows: Reads AdapterRAM from `Win32_VideoController`. This value is capped near 4 GB on many adapters, so a card with more memory can be under-reported here; Task Manager shows the fuller figure.
- The line it runs (PowerShell): `Get-CimInstance Win32_VideoController | Select-Object Name, @{ Name = 'AdapterRAM_GB'; Expression = { if ($_.AdapterRAM) { [math]::Round($_.AdapterRAM / 1GB, 2) } } }, VideoProcessor | Format-List`

## Maintenance

Space used by temporary files, caches and dumps, cleared when you choose.

### temp files size

Shows how many temporary files there are and how much space they use, in your temp folder and the Windows temp folder.

- How to type it: `temp files size`
- Examples: `temp files size`
- Also understood: `temporary files size`, `temp folder size`, `how big is temp folder`, `size of temporary files`
- Safety: Safe. Runs straight away.
- In Windows: Counts and measures the files under your `%TEMP%` folder and `C:\Windows\Temp` with `Get-ChildItem`. Files Windows will not let your account read are skipped, so the Windows folder figure can be low. Nothing is deleted; the existing clean temp command does that.
- The line it runs (PowerShell): `$paths = @($env:TEMP, 'C:\Windows\Temp'); foreach ($p in $paths) { $f = @(Get-ChildItem -LiteralPath $p -Recurse -File -Force -ErrorAction SilentlyContinue); [pscustomobject]@{ Folder = $p; Files = $f.Count; SizeMB = [math]::Round((($f | Measure-Object Length -Sum).Sum) / 1MB, 1) } } | Format-Table -AutoSize`

### recycle bin size

Shows how many deleted files are waiting in the Recycle Bin and how much space they use across all drives.

- How to type it: `recycle bin size`
- Examples: `recycle bin size`
- Also understood: `how big is recycle bin`, `size of recycle bin`, `recycle bin contents size`, `how much is in recycle bin`
- Safety: Safe. Runs straight away.
- In Windows: Measures the files in the `$Recycle.Bin` folder of every local drive that your account can read. Other user accounts have their own bins, which are not counted. Nothing is emptied; the existing empty recycle bin command does that.
- The line it runs (PowerShell): `$f = @(foreach ($d in Get-PSDrive -PSProvider FileSystem) { Get-ChildItem -LiteralPath (Join-Path $d.Root '$Recycle.Bin') -Recurse -File -Force -ErrorAction SilentlyContinue }); [pscustomobject]@{ Files = $f.Count; SizeMB = [math]::Round((($f | Measure-Object Length -Sum).Sum) / 1MB, 1) } | Format-List`

### update cache size

Shows how much space the downloaded Windows Update files waiting to be installed are using.

- How to type it: `update cache size`
- Examples: `windows update cache size`
- Also understood: `windows update cache size`, `size of update cache`, `how big is update cache`, `downloaded updates size`, `downloaded update files size`
- Safety: **Caution.** Asks yes or no first. This only measures the Windows Update download folder and deletes nothing, but Windows keeps that folder for administrators, so a permission prompt appears first.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Measures `C:\Windows\SoftwareDistribution\Download` in an administrator window. A large figure is normal while an update is downloading or waiting for a restart.
- The line it runs (PowerShell): `$p = 'C:\Windows\SoftwareDistribution\Download'; if (Test-Path -LiteralPath $p) { $f = @(Get-ChildItem -LiteralPath $p -Recurse -File -Force -ErrorAction SilentlyContinue); [pscustomobject]@{ Folder = $p; Files = $f.Count; SizeMB = [math]::Round((($f | Measure-Object Length -Sum).Sum) / 1MB, 1) } | Format-List } else { 'The Windows Update download folder was not found.' }`

### delivery optimisation cache size

Shows how much space the Delivery Optimisation cache of downloaded update parts is using.

- How to type it: `delivery optimisation cache size`
- Examples: `delivery optimisation cache size`
- Also understood: `delivery optimization cache size`, `delivery optimisation size`, `how big is delivery optimisation cache`, `cache size for delivery optimisation`
- Safety: **Caution.** Asks yes or no first. This only measures the Delivery Optimisation cache folders and deletes nothing, but Windows keeps them for administrators and system accounts, so a permission prompt appears.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Measures both places Windows keeps the Delivery Optimisation cache: under `SoftwareDistribution` and under the Network Service profile. Delivery Optimisation shares update parts with other PCs, so some cache is expected.
- The line it runs (PowerShell): `$paths = @('C:\Windows\SoftwareDistribution\DeliveryOptimization', 'C:\Windows\ServiceProfiles\NetworkService\AppData\Local\Microsoft\Windows\DeliveryOptimization\Cache'); foreach ($p in $paths) { if (Test-Path -LiteralPath $p) { $f = @(Get-ChildItem -LiteralPath $p -Recurse -File -Force -ErrorAction SilentlyContinue); [pscustomobject]@{ Folder = $p; Files = $f.Count; SizeMB = [math]::Round((($f | Measure-Object Length -Sum).Sum) / 1MB, 1) } } else { [pscustomobject]@{ Folder = $p; Files = 0; SizeMB = 0 } } } | Format-Table -AutoSize`

### component store analysis

Analyses the Windows component store and reports its size and whether a clean-up is recommended.

- How to type it: `component store analysis`
- Examples: `component store analysis`
- Also understood: `analyse component store`, `analyze component store`, `component store size`, `winsxs size`, `how big is winsxs`
- Safety: **Caution.** Asks yes or no first. This only analyses the component store and removes nothing, but it needs administrator rights and can take several minutes. Leave the window open until the report appears.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `dism /Online /Cleanup-Image /AnalyzeComponentStore`. The report gives the real size of the WinSxS component store and says whether Windows recommends cleaning it; the folder size in Explorer overstates it because of hard links.
- The line it runs (cmd): `dism /Online /Cleanup-Image /AnalyzeComponentStore`

### clear update cache

Deletes the downloaded Windows Update files so Windows downloads them again from scratch.

- How to type it: `clear update cache`
- Examples: `clear update cache`
- Also understood: `clear windows update cache`, `empty update cache`, `reset windows update cache`, `clear downloaded updates`
- Safety: **Critical.** You must type `UPDATE` to continue. This stops the Windows Update service, deletes every downloaded update file, then restarts the service. Do not run it while an update is installing; the next update downloads again from the start.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Stops the `wuauserv` service, deletes the contents of `C:\Windows\SoftwareDistribution\Download`, and restarts the service in a finally block so it runs again even if a file cannot be deleted. Files still locked by another service stay behind. Update history and installed updates are untouched.
- The line it runs (PowerShell): `$was = (Get-Service -Name wuauserv).Status; try { Stop-Service -Name wuauserv -Force -ErrorAction Stop; Get-ChildItem -LiteralPath 'C:\Windows\SoftwareDistribution\Download' -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue; 'The Windows Update download cache was cleared. Locked files, if any, were left behind.' } finally { if ($was -eq 'Running') { Start-Service -Name wuauserv -ErrorAction SilentlyContinue } }`

### clear thumbnail cache

Deletes the cached picture and video thumbnails so Explorer builds them again.

- How to type it: `clear thumbnail cache`
- Examples: `clear thumbnail cache`
- Also understood: `thumbnail cache clear`, `empty thumbnail cache`, `reset thumbnail cache`, `rebuild thumbnail cache`
- Safety: **Caution.** Asks yes or no first. This deletes your cached thumbnails. Folders of pictures and videos open more slowly the first time afterwards while Explorer rebuilds them; your actual files are not touched.
- In Windows: Deletes the `thumbcache_*.db` files in your `Microsoft\Windows\Explorer` local app data folder. Files Explorer is using at that moment stay behind and can be cleared after a restart.
- The line it runs (PowerShell): `Get-ChildItem -LiteralPath (Join-Path $env:LOCALAPPDATA 'Microsoft\Windows\Explorer') -Filter 'thumbcache_*.db' -Force -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue; 'Thumbnail cache files that were not in use were deleted. Explorer rebuilds them as folders are opened.';`

### rebuild icon cache

Deletes the cached icons and restarts Explorer so every icon is drawn again from scratch.

- How to type it: `rebuild icon cache`
- Examples: `rebuild icon cache`
- Also understood: `clear icon cache`, `reset icon cache`, `icon cache rebuild`, `fix blank icons`
- Safety: **Caution.** Asks yes or no first. This closes Explorer, so the taskbar, desktop icons and every open Explorer window disappear for a few seconds, then Explorer restarts and icons are redrawn. Save work in Explorer windows first.
- In Windows: Stops `explorer.exe`, deletes the `iconcache_*.db` files and the older `IconCache.db`, then starts Explorer again in a finally block so the desktop returns even if a file cannot be deleted. This is the standard cure for blank or wrong icons.
- The line it runs (PowerShell): `try { Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue; Start-Sleep -Seconds 2; Get-ChildItem -LiteralPath (Join-Path $env:LOCALAPPDATA 'Microsoft\Windows\Explorer') -Filter 'iconcache_*.db' -Force -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue; Remove-Item -LiteralPath (Join-Path $env:LOCALAPPDATA 'IconCache.db') -Force -ErrorAction SilentlyContinue; 'The icon cache was cleared. Icons may take a moment to reappear.' } finally { if (-not (Get-Process -Name explorer -ErrorAction SilentlyContinue)) { Start-Process explorer.exe } }`

### crash dumps

Lists the crash dump files Windows saved after blue screens and app crashes, with their sizes and dates.

- How to type it: `crash dumps`
- Examples: `crash dumps`
- Also understood: `crash dump list`, `memory dump files`, `blue screen dumps`, `minidump files`, `how big are crash dumps`
- Safety: **Caution.** Asks yes or no first. This only lists crash dump files and deletes nothing, but the Windows minidump folder is kept for administrators, so a permission prompt appears first.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Lists `C:\Windows\Minidump\*.dmp`, `C:\Windows\MEMORY.DMP` and the per-user `CrashDumps` folder of the account that approved the prompt, newest first. These are the files a technician reads to find why the PC crashed.
- The line it runs (PowerShell): `$files = @(); $files += @(Get-ChildItem -LiteralPath 'C:\Windows\Minidump' -Filter '*.dmp' -File -ErrorAction SilentlyContinue); $files += @(Get-ChildItem -LiteralPath 'C:\Windows\MEMORY.DMP' -File -ErrorAction SilentlyContinue); $files += @(Get-ChildItem -LiteralPath (Join-Path $env:LOCALAPPDATA 'CrashDumps') -Filter '*.dmp' -File -ErrorAction SilentlyContinue); if ($files.Count) { $files | Sort-Object LastWriteTime -Descending | Select-Object FullName, @{ Name = 'SizeMB'; Expression = { [math]::Round($_.Length / 1MB, 1) } }, LastWriteTime | Format-Table -AutoSize } else { 'No crash dump files were found.' }`

### clear crash dumps

Deletes the saved crash dump files from blue screens and app crashes.

- How to type it: `clear crash dumps`
- Examples: `clear crash dumps`
- Also understood: `crash dumps clear`, `empty crash dumps`, `memory dumps clear`, `clear minidumps`
- Safety: **Caution.** Asks yes or no first. This permanently deletes the crash dump files. They are the evidence used to find why the PC blue-screened, so keep them if you still want that fault diagnosed.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Deletes `C:\Windows\Minidump\*.dmp`, `C:\Windows\MEMORY.DMP` and the `CrashDumps` folder files of the account that approved the prompt. A large MEMORY.DMP can free several gigabytes.
- The line it runs (PowerShell): `Get-ChildItem -LiteralPath 'C:\Windows\Minidump' -Filter '*.dmp' -File -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue; Remove-Item -LiteralPath 'C:\Windows\MEMORY.DMP' -Force -ErrorAction SilentlyContinue; Get-ChildItem -LiteralPath (Join-Path $env:LOCALAPPDATA 'CrashDumps') -Filter '*.dmp' -File -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue; 'Crash dump files were deleted. Files in use, if any, were left behind.';`

### memory dump settings

Shows what kind of dump file Windows writes when the PC blue-screens, and where it writes it.

- How to type it: `memory dump settings`
- Examples: `memory dump settings`
- Also understood: `crash dump settings`, `dump file settings`, `blue screen dump settings`, `crash control settings`
- Safety: Safe. Runs straight away.
- In Windows: Reads the `CrashControl` registry values: CrashDumpEnabled (0 none, 1 complete, 2 kernel, 3 small minidump, 7 automatic), the dump file path, the minidump folder, and whether the PC restarts by itself after a crash.
- The line it runs (PowerShell): `$p = Get-ItemProperty -LiteralPath 'HKLM:\SYSTEM\CurrentControlSet\Control\CrashControl'; $p | Select-Object CrashDumpEnabled, DumpFile, MinidumpDir, AutoReboot, Overwrite | Format-List; 'CrashDumpEnabled: 0 = none, 1 = complete, 2 = kernel, 3 = small (minidump), 7 = automatic.';`

### search index status

Shows whether the Windows Search service is running and how large the search index file is.

- How to type it: `search index status`
- Examples: `search index status`
- Also understood: `windows search index size`, `search index size`, `how big is search index`, `indexing status`
- Safety: **Caution.** Asks yes or no first. This only reads the Windows Search service and index file and changes nothing, but the index folder is kept for administrators, so a permission prompt appears first.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Reads the `WSearch` service state and measures `Windows.edb` in `C:\ProgramData\Microsoft\Search\Data\Applications\Windows`, the default index location. If the index was moved, the size shown is for the old location.
- The line it runs (PowerShell): `$s = Get-Service -Name WSearch -ErrorAction SilentlyContinue; $f = Get-Item -LiteralPath 'C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb' -ErrorAction SilentlyContinue; [pscustomobject]@{ Service = if ($s) { $s.Status } else { 'Not found' }; StartType = if ($s) { $s.StartType } else { 'Not found' }; IndexSizeMB = if ($f) { [math]::Round($f.Length / 1MB, 1) } else { 'Not found in the default location' }; IndexModified = if ($f) { $f.LastWriteTime } else { 'Not found' } } | Format-List`

### rebuild search index

Deletes the Windows Search index file so Windows builds the index again from scratch.

- How to type it: `rebuild search index`
- Examples: `rebuild search index`
- Also understood: `reset windows search index`, `clear search index`, `rebuild windows search`, `fix windows search index`
- Safety: **Caution.** Asks yes or no first. This deletes the search index. Searching files and Outlook mail is incomplete and the PC works harder until Windows finishes rebuilding it, which can take hours on a large disk.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Stops the `WSearch` service, deletes `Windows.edb` from its default location, and restarts the service in a finally block if it was running. Windows then re-indexes in the background. If the index was moved to another folder, nothing is deleted and the command says so.
- The line it runs (PowerShell): `$was = (Get-Service -Name WSearch).Status; try { if ($was -eq 'Running') { Stop-Service -Name WSearch -Force -ErrorAction Stop }; if (Test-Path -LiteralPath 'C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb') { Remove-Item -LiteralPath 'C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb' -Force -ErrorAction Stop; 'The search index file was deleted. Windows will rebuild the index in the background.' } else { 'No search index file was found in the default location, so nothing was deleted.' } } finally { if ($was -eq 'Running') { Start-Service -Name WSearch -ErrorAction SilentlyContinue } }`

### windows.old size

Shows how much space the previous Windows installation in the Windows.old folder is using.

- How to type it: `windows.old size`
- Examples: `windows.old size`
- Also understood: `how big is windows.old`, `previous windows size`, `old windows folder size`, `windows old folder size`
- Safety: **Caution.** Asks yes or no first. This only measures the Windows.old folder and deletes nothing, but parts of it are kept for administrators, so a permission prompt appears for a true figure.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Measures `C:\Windows.old` in an administrator window. Windows keeps it for about ten days after an upgrade so you can go back, then removes it by itself.
- The line it runs (PowerShell): `$p = 'C:\Windows.old'; if (Test-Path -LiteralPath $p) { $f = @(Get-ChildItem -LiteralPath $p -Recurse -File -Force -ErrorAction SilentlyContinue); [pscustomobject]@{ Folder = $p; Files = $f.Count; SizeGB = [math]::Round((($f | Measure-Object Length -Sum).Sum) / 1GB, 2) } | Format-List } else { 'There is no Windows.old folder on drive C.' }`

### remove windows.old

Deletes the previous Windows installation in Windows.old and frees the space it uses.

- How to type it: `windows.old removal`
- Examples: `windows.old removal`
- Also understood: `windows.old removal`, `get rid of windows.old`, `clear windows.old`, `windows.old cleanup`, `previous windows removal`
- Safety: **Critical.** You must type `REMOVE` to continue. This permanently deletes Windows.old. You can no longer go back to the previous version of Windows, and any files left in the old user folders inside it are lost for good.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Takes ownership of `C:\Windows.old` with `takeown`, grants administrators full control with `icacls`, then deletes the folder with `rd /S /Q`. It can take a long time on a large folder, and a few files may survive until after a restart.
- The line it runs (cmd): `if not exist C:\Windows.old echo No Windows.old folder was found on drive C. & if exist C:\Windows.old takeown /F C:\Windows.old /R /A /D Y >nul & if exist C:\Windows.old icacls C:\Windows.old /grant administrators:F /T /C /Q >nul & if exist C:\Windows.old rd /S /Q C:\Windows.old & if exist C:\Windows.old echo Some of Windows.old could not be removed. Restart the PC and try again, or use Storage settings.`

## Virtual machines

Hyper-V machines and checkpoints, Windows Sandbox, virtualisation settings.

### hyper-v status

Shows whether the Hyper-V feature is turned on and whether its management service is running.

- How to type it: `hyper-v status`
- Examples: `hyper-v status`
- Also understood: `is hyper-v enabled`, `hyper-v feature status`, `hyper-v enabled`, `check hyper-v`
- Safety: **Caution.** Asks yes or no first. This only reads the Hyper-V feature and service state and changes nothing, but Windows releases feature state to administrators, so a permission prompt appears first.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Reads the `Microsoft-Hyper-V-All` optional feature and the `vmms` management service. Hyper-V needs Windows Pro, Enterprise or Education; on Home the feature is absent and the command says so.
- The line it runs (PowerShell): `$f = Get-WindowsOptionalFeature -Online -FeatureName 'Microsoft-Hyper-V-All' -ErrorAction SilentlyContinue; $s = Get-Service -Name vmms -ErrorAction SilentlyContinue; if (-not $f) { 'Hyper-V is not available on this PC. It needs Windows Pro, Enterprise or Education.' } else { [pscustomobject]@{ HyperVFeature = $f.State; ManagementService = if ($s) { $s.Status } else { 'Not installed' } } | Format-List }`

### virtual machines

Lists every Hyper-V virtual machine on this PC with its state and assigned memory.

- How to type it: `virtual machines`
- Examples: `virtual machines`
- Also understood: `virtual machine list`, `all virtual machines`, `hyper-v virtual machines`, `hyper-v vms`
- Safety: **Caution.** Asks yes or no first. This only lists virtual machines and changes nothing, but the Hyper-V commands need administrator rights and the Hyper-V feature turned on, so a permission prompt appears.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Get-VM` and shows each machine with its state and assigned memory. It needs Hyper-V enabled on Windows Pro, Enterprise or Education; without the feature the command fails and says why.
- The line it runs (PowerShell): `$v = @(Get-VM -ErrorAction Stop); if ($v.Count) { $v | Sort-Object Name | Select-Object Name, State, @{ Name = 'MemoryGB'; Expression = { [math]::Round($_.MemoryAssigned / 1GB, 1) } }, Uptime | Format-Table -AutoSize } else { 'No virtual machines exist on this PC yet.' }`

### running virtual machines

Lists only the Hyper-V virtual machines that are running right now.

- How to type it: `running virtual machines`
- Examples: `running virtual machines`
- Also understood: `virtual machines running`, `which virtual machines are running`, `hyper-v running vms`, `active virtual machines`
- Safety: **Caution.** Asks yes or no first. This only lists running virtual machines and changes nothing, but the Hyper-V commands need administrator rights and the Hyper-V feature turned on, so a permission prompt appears.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Get-VM` filtered to the Running state. It needs Hyper-V enabled on Windows Pro, Enterprise or Education; without the feature the command fails and says why.
- The line it runs (PowerShell): `$v = @(Get-VM -ErrorAction Stop | Where-Object { $_.State -eq 'Running' }); if ($v.Count) { $v | Sort-Object Name | Select-Object Name, State, @{ Name = 'MemoryGB'; Expression = { [math]::Round($_.MemoryAssigned / 1GB, 1) } }, Uptime | Format-Table -AutoSize } else { 'No virtual machine is running at the moment.' }`

### power on virtual machine

Starts one Hyper-V virtual machine by name.

- How to type it: `power on virtual machine <name>`
- Examples: `power on virtual machine Ubuntu`
- Also understood: `turn on virtual machine <name>`, `virtual machine start <name>`, `boot virtual machine <name>`, `hyper-v start <name>`
- Safety: **Caution.** Asks yes or no first. This starts the virtual machine <name>. It uses processor time and the memory assigned to it, and anything set to run at its start-up will run inside it.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Start-VM` for the named machine. It needs Hyper-V enabled on Windows Pro, Enterprise or Education and administrator rights. The machine starts in the background; open Hyper-V Manager to see its screen.
- The line it runs (PowerShell): `Start-VM -Name <name> -ErrorAction Stop`

### power off virtual machine

Shuts down one running Hyper-V virtual machine by name.

- How to type it: `power off virtual machine <name>`
- Examples: `power off virtual machine Ubuntu`
- Also understood: `shut down virtual machine <name>`, `virtual machine stop <name>`, `turn off virtual machine <name>`, `hyper-v stop <name>`
- Safety: **Caution.** Asks yes or no first. This asks the operating system inside <name> to shut down. Unsaved work inside that machine can be lost, just as when shutting down a real PC without saving first.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Stop-VM` without the force switch, so the guest operating system gets a proper shutdown request through the Hyper-V integration services. A guest without those services, or one that ignores the request, stays running and the command reports the failure.
- The line it runs (PowerShell): `Stop-VM -Name <name> -ErrorAction Stop`

### virtual machine checkpoints

Lists the checkpoints saved for one Hyper-V virtual machine, with their dates.

- How to type it: `checkpoints of <name>`
- Examples: `checkpoints of Ubuntu`
- Also understood: `checkpoints of <name>`, `checkpoints for virtual machine <name>`, `hyper-v checkpoints <name>`, `snapshot list for <name>`
- Safety: **Caution.** Asks yes or no first. This only lists checkpoints and changes nothing, but the Hyper-V commands need administrator rights and the Hyper-V feature turned on, so a permission prompt appears.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Get-VMSnapshot` for the named machine. Checkpoints are also called snapshots in older Hyper-V versions. It needs Hyper-V enabled on Windows Pro, Enterprise or Education.
- The line it runs (PowerShell): `$c = @(Get-VMSnapshot -VMName <name> -ErrorAction Stop); if ($c.Count) { $c | Sort-Object CreationTime | Select-Object Name, CreationTime, SnapshotType | Format-Table -AutoSize } else { 'That virtual machine has no checkpoints.' }`

### create checkpoint

Creates a checkpoint of one Hyper-V virtual machine, named with the current date and time.

- How to type it: `checkpoint virtual machine <name>`
- Examples: `checkpoint virtual machine Ubuntu`
- Also understood: `checkpoint virtual machine <name>`, `snapshot virtual machine <name>`, `hyper-v checkpoint <name>`, `checkpoint <name>`
- Safety: **Caution.** Asks yes or no first. This creates a checkpoint of <name>. Checkpoints use growing disk space and slow the machine down over time, and a checkpoint is not a backup if the disk itself fails.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Checkpoint-VM` with a name built from the current date and time. It needs Hyper-V enabled on Windows Pro, Enterprise or Education and administrator rights. Production checkpoints use the guest backup service when it is available.
- The line it runs (PowerShell): `Checkpoint-VM -Name <name> -SnapshotName ('Checkpoint ' + (Get-Date -Format 'yyyy-MM-dd HH:mm')) -ErrorAction Stop`

### virtual machine memory

Shows how much memory one Hyper-V virtual machine is assigned, wants, and is allowed to use.

- How to type it: `virtual machine memory <name>`
- Examples: `virtual machine memory Ubuntu`
- Also understood: `memory of virtual machine <name>`, `hyper-v memory <name>`, `how much memory does <name> use`
- Safety: **Caution.** Asks yes or no first. This only reads the memory figures of <name> and changes nothing, but the Hyper-V commands need administrator rights and the Hyper-V feature turned on, so a prompt appears.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Get-VM` for the named machine and shows assigned and demanded memory plus the dynamic memory limits. It needs Hyper-V enabled on Windows Pro, Enterprise or Education.
- The line it runs (PowerShell): `Get-VM -Name <name> -ErrorAction Stop | Select-Object Name, State, @{ Name = 'AssignedGB'; Expression = { [math]::Round($_.MemoryAssigned / 1GB, 1) } }, @{ Name = 'DemandGB'; Expression = { [math]::Round($_.MemoryDemand / 1GB, 1) } }, DynamicMemoryEnabled, @{ Name = 'MinimumGB'; Expression = { [math]::Round($_.MemoryMinimum / 1GB, 1) } }, @{ Name = 'MaximumGB'; Expression = { [math]::Round($_.MemoryMaximum / 1GB, 1) } } | Format-List`

### virtual switches

Lists the Hyper-V virtual network switches and the real network adapter each one uses.

- How to type it: `virtual switches`
- Examples: `virtual switches`
- Also understood: `hyper-v switches`, `virtual network switches`, `hyper-v virtual switches`, `virtual switch list`
- Safety: **Caution.** Asks yes or no first. This only lists virtual switches and changes nothing, but the Hyper-V commands need administrator rights and the Hyper-V feature turned on, so a permission prompt appears.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Get-VMSwitch`. An external switch is tied to a real network adapter; internal and private switches talk only inside this PC. It needs Hyper-V enabled on Windows Pro, Enterprise or Education.
- The line it runs (PowerShell): `$s = @(Get-VMSwitch -ErrorAction Stop); if ($s.Count) { $s | Sort-Object Name | Select-Object Name, SwitchType, NetAdapterInterfaceDescription | Format-Table -AutoSize } else { 'No virtual switches exist on this PC yet.' }`

### windows sandbox status

Shows whether the Windows Sandbox feature is turned on and whether a sandbox is running.

- How to type it: `windows sandbox status`
- Examples: `windows sandbox status`
- Also understood: `is windows sandbox enabled`, `sandbox feature status`, `sandbox status`, `windows sandbox enabled`
- Safety: **Caution.** Asks yes or no first. This only reads the Windows Sandbox feature state and changes nothing, but Windows releases feature state to administrators, so a permission prompt appears first.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Reads the `Containers-DisposableClientVM` optional feature and checks for a running WindowsSandbox process. Windows Sandbox needs Windows Pro, Enterprise or Education and virtualisation turned on in the firmware.
- The line it runs (PowerShell): `$f = Get-WindowsOptionalFeature -Online -FeatureName 'Containers-DisposableClientVM' -ErrorAction SilentlyContinue; if (-not $f) { 'Windows Sandbox is not available on this PC. It needs Windows Pro, Enterprise or Education.' } else { [pscustomobject]@{ SandboxFeature = $f.State; SandboxRunning = [bool](Get-Process -Name WindowsSandbox -ErrorAction SilentlyContinue) } | Format-List }`

### launch windows sandbox

Opens Windows Sandbox, a clean temporary Windows desktop that is thrown away when closed.

- How to type it: `launch windows sandbox`
- Examples: `launch windows sandbox`
- Also understood: `windows sandbox`, `launch sandbox`, `windows sandbox app`, `sandbox launch`
- Safety: Safe. Runs straight away.
- In Windows: Starts `WindowsSandbox.exe` if it exists. Everything inside the sandbox is deleted when it closes. If the program is missing, the Windows Sandbox feature is not turned on and the command says so instead of failing silently.
- The line it runs (PowerShell): `$p = Join-Path $env:SystemRoot 'System32\WindowsSandbox.exe'; if (Test-Path -LiteralPath $p) { Start-Process -FilePath $p; 'Windows Sandbox is starting. Everything inside it is deleted when it closes.' } else { 'Windows Sandbox is not turned on. It needs Windows Pro, Enterprise or Education, with the Windows Sandbox feature enabled.' }`

### virtualisation status

Shows whether processor virtualisation is enabled in the firmware and whether a hypervisor is already running.

- How to type it: `virtualisation status`
- Examples: `virtualisation status`
- Also understood: `virtualization status`, `is virtualisation enabled`, `firmware virtualisation`, `hypervisor present`, `cpu virtualisation`
- Safety: Safe. Runs straight away.
- In Windows: Reads `VirtualizationFirmwareEnabled` and second-level address translation from the processor, and `HypervisorPresent` from the computer system. When a hypervisor such as Hyper-V is already running, the firmware flag can report false even though virtualisation is on; HypervisorPresent is then the trustworthy line.
- The line it runs (PowerShell): `$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1; $cs = Get-CimInstance Win32_ComputerSystem; [pscustomobject]@{ Processor = $cpu.Name; VirtualisationInFirmware = $cpu.VirtualizationFirmwareEnabled; SecondLevelAddressTranslation = $cpu.SecondLevelAddressTranslationExtensions; HypervisorPresent = $cs.HypervisorPresent } | Format-List`

### memory integrity status

Shows whether memory integrity, the core isolation protection, is configured on.

- How to type it: `memory integrity status`
- Examples: `memory integrity status`
- Also understood: `core isolation status`, `is memory integrity on`, `hvci status`, `memory integrity enabled`
- Safety: Safe. Runs straight away.
- In Windows: Reads the `Enabled` value under the HypervisorEnforcedCodeIntegrity device guard scenario in the registry: 1 means configured on, 0 means off, and no value means it was never configured. A change needs a restart before it runs, so this shows the configured state.
- The line it runs (PowerShell): `$p = Get-ItemProperty -LiteralPath 'HKLM:\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity' -ErrorAction SilentlyContinue; if ($null -eq $p) { 'Memory integrity is not configured in the registry on this PC.' } elseif ($p.Enabled -eq 1) { 'Memory integrity is configured on. A restart may be needed before it runs.' } else { 'Memory integrity is configured off.' }`

## Network tools

Release and renew addresses, connections, routes, hosts entries, traffic.

### release ip address

Gives up the IP addresses this PC obtained automatically, disconnecting it from the network.

- How to type it: `release ip address`
- Examples: `release ip address`
- Also understood: `release ip`, `give up ip address`, `drop ip address`, `release network address`
- Safety: **Caution.** Asks yes or no first. This releases the automatically assigned IP address of every adapter. Network and internet access stop until an address is renewed, and downloads and calls in progress are cut off.
- In Windows: Runs `ipconfig /release`, which releases the DHCP address of every adapter that has one. Adapters with a fixed address entered by hand are not affected.
- The line it runs (cmd): `ipconfig /release`

### renew ip address

Asks the network for a fresh automatically assigned IP address for each adapter.

- How to type it: `renew ip address`
- Examples: `renew ip address`
- Also understood: `renew ip`, `get new ip address`, `refresh ip address`, `renew network address`
- Safety: **Caution.** Asks yes or no first. This asks the router or network for a new IP address for every adapter. Connections can drop briefly while the address is renewed, and the address this PC ends up with may change.
- In Windows: Runs `ipconfig /renew`, which renews the DHCP address of every adapter that uses one. Adapters with a fixed address entered by hand are not affected.
- The line it runs (cmd): `ipconfig /renew`

### wifi signal

Shows the signal strength and details of the Wi-Fi network this PC is connected to.

- How to type it: `wifi signal`
- Examples: `wifi signal`
- Also understood: `current wifi signal`, `wifi strength`, `signal strength of wifi`, `how strong is wifi`
- Safety: Safe. Runs straight away.
- In Windows: Runs `netsh wlan show interfaces` and prints the name, state, network name, signal, radio type, channel and link rates of the connected Wi-Fi interface. Nothing is changed.
- The line it runs (PowerShell): `$o = netsh wlan show interfaces; $s = $o | Select-String 'Signal'; if (-not $s) { 'No connected Wi-Fi interface was found. Connect to a Wi-Fi network first, then try again.' } else { $o | Select-String '^\s+(Name|State|SSID|Signal|Radio type|Channel|Receive rate|Transmit rate)\s+:' | ForEach-Object { $_.Line.Trim() } }`

### established connections

Lists the TCP connections that are established right now, with the program behind each one.

- How to type it: `established connections`
- Examples: `established connections`
- Also understood: `established tcp connections`, `active tcp connections`, `live tcp connections`, `current tcp connections`
- Safety: Safe. Runs straight away.
- In Windows: Reads the established TCP connections with `Get-NetTCPConnection -State Established` and adds the name of the owning program. Listening and closing connections are not shown. Nothing is changed.
- The line it runs (PowerShell): `$c = @(Get-NetTCPConnection -State Established -ErrorAction SilentlyContinue); if ($c.Count -eq 0) { 'There are no established TCP connections at the moment.' } else { $c | Sort-Object RemoteAddress, RemotePort | Select-Object LocalAddress, LocalPort, RemoteAddress, RemotePort, @{ Name = 'Program'; Expression = { (Get-Process -Id $_.OwningProcess -ErrorAction SilentlyContinue).ProcessName } }, OwningProcess | Format-Table -AutoSize }`

### listening programs

Lists each program that is listening for incoming TCP connections, grouped by program with its ports.

- How to type it: `listening programs`
- Examples: `listening programs`
- Also understood: `programs listening`, `which programs are listening`, `listening applications`, `programs waiting for connections`
- Safety: Safe. Runs straight away.
- In Windows: Reads the listening TCP sockets with `Get-NetTCPConnection -State Listen`, groups them by owning program and lists the ports of each program once. UDP listeners are not shown. Nothing is changed.
- The line it runs (PowerShell): `$c = @(Get-NetTCPConnection -State Listen -ErrorAction SilentlyContinue); if ($c.Count -eq 0) { 'No program is listening for TCP connections at the moment.' } else { $c | Group-Object OwningProcess | ForEach-Object { [PSCustomObject]@{ Program = (Get-Process -Id $_.Name -ErrorAction SilentlyContinue).ProcessName; ProcessId = $_.Name; Ports = (($_.Group.LocalPort | Sort-Object -Unique) -join ', '); Sockets = $_.Count } } | Sort-Object Program | Format-Table -AutoSize }`

### connections of program

Lists the TCP connections of one running program, in every state.

- How to type it: `connections of program <program name>`
- Examples: `connections of program chrome`
- Also understood: `network connections of <program>`, `connections used by <program>`, `program connections <program>`, `tcp connections of <program>`
- Safety: Safe. Runs straight away.
- In Windows: Finds every running process with that program name (with or without .exe) and lists its TCP connections with `Get-NetTCPConnection`, including listening and established ones. Nothing is changed.
- The line it runs (PowerShell): `$p = <program>; $ids = @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -eq $p -or $_.ProcessName -eq ($p -replace '\.exe$', '') } | Select-Object -ExpandProperty Id); if ($ids.Count -eq 0) { 'No running program has that name. Use the program name without .exe, for example chrome.' } else { $c = @(Get-NetTCPConnection -ErrorAction SilentlyContinue | Where-Object { $ids -contains $_.OwningProcess }); if ($c.Count -eq 0) { 'That program has no TCP connections at the moment.' } else { $c | Sort-Object State, RemoteAddress | Select-Object State, LocalAddress, LocalPort, RemoteAddress, RemotePort, OwningProcess | Format-Table -AutoSize } }`

### clear arp cache

Clears the remembered hardware addresses of devices on the local network.

- How to type it: `clear arp cache`
- Examples: `clear arp cache`
- Also understood: `clear arp table`, `empty arp cache`, `clear address resolution cache`, `flush arp cache`
- Safety: **Caution.** Asks yes or no first. This clears the ARP cache of every adapter, so Windows must look up the hardware address of the router and other local devices again. Local connections can pause briefly while it does so.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `netsh interface ip delete arpcache` in an administrator window, which empties the IPv4 address resolution cache. The entries are rebuilt automatically as traffic flows.
- The line it runs (cmd): `netsh interface ip delete arpcache`

### add route

Adds a route for one network through a gateway, for this session only.

- How to type it: `add route to <destination> mask <mask> via <gateway>`
- Examples: `add route to 10.20.0.0 mask 255.255.0.0 via 192.168.1.1`
- Also understood: `add network route <destination> mask <mask> gateway <gateway>`, `create route to <destination> mask <mask> via <gateway>`, `add ip route <destination> mask <mask> via <gateway>`
- Safety: **Caution.** Asks yes or no first. This sends traffic for <destination> with mask <mask> through gateway <gateway> until the PC restarts. If the gateway is wrong, that network becomes unreachable until the route is deleted.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `route add` in an administrator window without the persistent switch, so the route lasts only until the PC restarts. Use `routing table` to check the result.
- The line it runs (cmd): `route add <destination> mask <mask> <gateway>`

### route delete

Deletes the route for one network through a gateway.

- How to type it: `ip route delete to <destination> mask <mask> via <gateway>`
- Examples: `ip route delete to 10.20.0.0 mask 255.255.0.0 via 192.168.1.1`
- Also understood: `ip route delete to <destination> mask <mask> via <gateway>`, `network route delete <destination> mask <mask> gateway <gateway>`, `cancel route to <destination> mask <mask> via <gateway>`, `take out route to <destination> mask <mask> via <gateway>`
- Safety: **Caution.** Asks yes or no first. This deletes the route to <destination> with mask <mask> through gateway <gateway>. If that network is only reachable through this route, it stops being reachable from this PC at once.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `route delete` in an administrator window with the destination, mask and gateway you gave, which must match the route as shown by `routing table`.
- The line it runs (cmd): `route delete <destination> mask <mask> <gateway>`

### active hosts entries

Lists the active name-to-address entries of the hosts file, without its comment lines.

- How to type it: `active hosts entries`
- Examples: `active hosts entries`
- Also understood: `hosts mappings`, `active entries in hosts file`, `hosts address mappings`, `name mappings in hosts file`
- Safety: Safe. Runs straight away.
- In Windows: Reads `C:\Windows\System32\drivers\etc\hosts`, removes comment text and blank lines, and lists each remaining address with the names mapped to it. The file is only read.
- The line it runs (PowerShell): `$f = Join-Path $env:SystemRoot 'System32\drivers\etc\hosts'; $rows = @(Get-Content -LiteralPath $f | ForEach-Object { $line = ($_ -replace '#.*$', '').Trim(); if ($line) { $parts = $line -split '\s+'; if ($parts.Count -gt 1) { [PSCustomObject]@{ Address = $parts[0]; Names = ($parts[1..($parts.Count - 1)] -join ', ') } } } }); if ($rows.Count -eq 0) { 'The hosts file has no active entries. Comment lines are not shown.' } else { $rows | Format-Table -AutoSize }`

### add hosts entry

Adds one name-to-address entry to the hosts file, unless the name is already there.

- How to type it: `add hosts entry <address> for <host name>`
- Examples: `add hosts entry 127.0.0.1 for myapp.local`
- Also understood: `add host <hostname> at <address>`, `hosts entry <address> for <hostname>`, `map <hostname> to <address> in hosts file`
- Safety: **Caution.** Asks yes or no first. This makes <hostname> resolve to <address> on this PC, overriding DNS for that name. If the address is wrong, that site or local server stops opening until the entry is removed again.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Checks that the name has no active hosts entry yet, copies the hosts file to hosts.bak beside it, appends the new line with `Add-Content` and clears the DNS cache, all in an administrator window.
- The line it runs (PowerShell): `$h = <hostname>; $a = <address>; $f = Join-Path $env:SystemRoot 'System32\drivers\etc\hosts'; $active = @(Get-Content -LiteralPath $f | ForEach-Object { ($_ -replace '#.*$', '').Trim() } | Where-Object { $_ }); $found = @($active | Where-Object { ($_ -split '\s+') -contains $h }); if ($found.Count -gt 0) { 'That host name already has an entry in the hosts file. Nothing was changed.' } else { Copy-Item -LiteralPath $f -Destination ($f + '.bak') -Force; Add-Content -LiteralPath $f -Value ($a + ' ' + $h) -Encoding ASCII; ipconfig /flushdns | Out-Null; 'The hosts entry was added and the DNS cache was cleared. A copy of the previous file is hosts.bak beside it.' }`

### hosts entry remove

Removes one host name from the active entries of the hosts file.

- How to type it: `hosts entry remove <host name>`
- Examples: `hosts entry remove myapp.local`
- Also understood: `hosts entry delete <hostname>`, `host <hostname> remove from hosts file`, `hosts file remove <hostname>`
- Safety: **Caution.** Asks yes or no first. This removes <hostname> from the hosts file, so the name is resolved through DNS again. A local site or test server that only existed through this entry stops opening by that name.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Rewrites the hosts file in an administrator window without that name, keeping other names on the same line and keeping comment lines; a comment on a changed line is lost. The previous file is copied to hosts.bak first and the DNS cache is cleared.
- The line it runs (PowerShell): `$h = <hostname>; $f = Join-Path $env:SystemRoot 'System32\drivers\etc\hosts'; $lines = @(Get-Content -LiteralPath $f); $changed = $false; $out = @(foreach ($line in $lines) { $code = ($line -replace '#.*$', '').Trim(); $parts = @($code -split '\s+' | Where-Object { $_ }); if ($parts.Count -gt 1 -and $parts[1..($parts.Count - 1)] -contains $h) { $changed = $true; $names = @($parts[1..($parts.Count - 1)] | Where-Object { $_ -ne $h }); if ($names.Count -gt 0) { $parts[0] + ' ' + ($names -join ' ') } } else { $line } }); if (-not $changed) { 'That host name was not found in the active entries of the hosts file. Nothing was changed.' } else { Copy-Item -LiteralPath $f -Destination ($f + '.bak') -Force; Set-Content -LiteralPath $f -Value $out -Encoding ASCII; ipconfig /flushdns | Out-Null; 'The hosts entry was removed and the DNS cache was cleared. A copy of the previous file is hosts.bak beside it.' }`

### adapter driver details

Shows the driver provider, version, date and file of each network adapter.

- How to type it: `adapter driver details`
- Examples: `adapter driver details`
- Also understood: `network adapter drivers`, `adapter driver versions`, `driver details of adapters`, `network driver details`
- Safety: Safe. Runs straight away.
- In Windows: Reads every adapter with `Get-NetAdapter` and shows its description together with the driver provider, version, date and file Windows has loaded for it. Nothing is changed.
- The line it runs (PowerShell): `Get-NetAdapter | Sort-Object Name | Select-Object Name, InterfaceDescription, DriverProvider, DriverVersion, @{ Name = 'DriverDate'; Expression = { if ($_.DriverDate) { ([datetime]$_.DriverDate).ToString('yyyy-MM-dd') } } }, DriverFileName | Format-Table -AutoSize`

### adapter traffic

Shows how much data one adapter has transferred in total and its current transfer rate.

- How to type it: `adapter traffic <adapter name>`
- Examples: `adapter traffic Wi-Fi`
- Also understood: `bandwidth of adapter <adapter>`, `traffic of adapter <adapter>`, `data transferred by adapter <adapter>`, `adapter bandwidth <adapter>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the counters of the adapter with `Get-NetAdapterStatistics`, waits two seconds and reads them again, so the rate is the traffic of those two seconds and the totals are the counters since the adapter last started.
- The line it runs (PowerShell): `$n = <adapter>; $a = Get-NetAdapterStatistics -Name $n -ErrorAction SilentlyContinue; if (-not $a) { 'No network adapter has exactly that name. Use `network adapters` to see the exact names.' } else { Start-Sleep -Seconds 2; $b = Get-NetAdapterStatistics -Name $n; [PSCustomObject]@{ Adapter = $n; ReceivedMB = [math]::Round($b.ReceivedBytes / 1MB, 2); SentMB = [math]::Round($b.SentBytes / 1MB, 2); ReceivingKBps = [math]::Round(($b.ReceivedBytes - $a.ReceivedBytes) / 2 / 1KB, 1); SendingKBps = [math]::Round(($b.SentBytes - $a.SentBytes) / 2 / 1KB, 1) } | Format-List }`

### packet errors

Shows the error and discarded packet counts of each network adapter.

- How to type it: `packet errors`
- Examples: `packet errors`
- Also understood: `adapter packet errors`, `network packet errors`, `dropped packets`, `discarded packets`
- Safety: Safe. Runs straight away.
- In Windows: Reads the counters of every adapter with `Get-NetAdapterStatistics` and shows received and sent packet errors and discarded packets since each adapter last started. Nothing is changed.
- The line it runs (PowerShell): `Get-NetAdapterStatistics | Sort-Object Name | Select-Object Name, ReceivedPacketErrors, OutboundPacketErrors, ReceivedDiscardedPackets, OutboundDiscardedPackets | Format-Table -AutoSize`

## Peripherals

Paired Bluetooth, printer drivers, USB history, camera, microphone, audio.

### paired bluetooth list

Lists the paired Bluetooth peripheral entries Windows knows, without the Bluetooth adapter itself.

- How to type it: `paired bluetooth list`
- Examples: `paired bluetooth list`
- Also understood: `bluetooth paired list`, `bluetooth peripherals`, `known bluetooth peripherals`, `bluetooth accessories list`
- Safety: Safe. Runs straight away.
- In Windows: Reads the Bluetooth device class with `Get-PnpDevice -Class Bluetooth` and keeps only the peripheral entries (instance names beginning BTHENUM), so the adapter and its helper entries are left out. A device with several services can appear more than once; Status OK means present now. Nothing is changed.
- The line it runs (PowerShell): `$d = @(Get-PnpDevice -Class Bluetooth -ErrorAction SilentlyContinue | Where-Object { $_.InstanceId -like 'BTHENUM*' }); if ($d.Count -eq 0) { 'No paired Bluetooth peripheral entries were found on this PC.' } else { $d | Sort-Object FriendlyName | Select-Object FriendlyName, Status | Format-Table -AutoSize }`

### printer drivers

Lists the printer drivers installed on this PC with their maker and version.

- How to type it: `printer drivers`
- Examples: `printer drivers`
- Also understood: `printer driver list`, `installed printer drivers`, `drivers for printers`, `printing drivers`
- Safety: Safe. Runs straight away.
- In Windows: Reads the installed printer drivers with `Get-PrinterDriver` and shows the name, manufacturer, version, environment and driver file of each one. Nothing is changed.
- The line it runs (PowerShell): `Get-PrinterDriver | Sort-Object Name | Select-Object Name, Manufacturer, MajorVersion, MinorVersion, PrinterEnvironment, InfPath | Format-Table -AutoSize`

### printer ports

Lists the ports printers can use, with the network address of network ports.

- How to type it: `printer ports`
- Examples: `printer ports`
- Also understood: `printer port list`, `ports for printers`, `printing ports`
- Safety: Safe. Runs straight away.
- In Windows: Reads the printer ports with `Get-PrinterPort` and shows the name, description, host address and port number of each one; the address columns are empty for USB and file ports. Nothing is changed.
- The line it runs (PowerShell): `Get-PrinterPort | Sort-Object Name | Select-Object Name, Description, PrinterHostAddress, PortNumber | Format-Table -AutoSize`

### restart print spooler

Restarts the Windows print spooler service that manages print jobs.

- How to type it: `restart print spooler`
- Examples: `restart print spooler`
- Also understood: `restart spooler`, `restart printing service`, `reset print spooler`, `fix print spooler`
- Safety: **Caution.** Asks yes or no first. This restarts the print spooler service, so printing pauses for a few seconds. A job that is printing at that moment can fail or start again from the beginning, but queued jobs are kept.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `Restart-Service -Name Spooler -Force` in an administrator window and then shows the state of the service. Queued jobs are not deleted; use `clear printer queue` for that.
- The line it runs (PowerShell): `Restart-Service -Name Spooler -Force; Get-Service -Name Spooler | Select-Object Name, Status, StartType | Format-Table -AutoSize`

### usb storage history

Lists the USB storage devices Windows has a record of on this PC, connected or not.

- How to type it: `usb storage history`
- Examples: `usb storage history`
- Also understood: `usb drives used before`, `previous usb storage`, `usb storage devices history`, `usb drive history`
- Safety: Safe. Runs straight away.
- In Windows: Reads the device records under the USBSTOR key of the Registry, where Windows keeps an entry for each USB storage device it has seen. The list proves a device was connected at some point; it does not show when. Nothing is changed.
- The line it runs (PowerShell): `$root = 'HKLM:\SYSTEM\CurrentControlSet\Enum\USBSTOR'; $rows = @(Get-ChildItem -Path $root -ErrorAction SilentlyContinue | ForEach-Object { $device = $_.PSChildName -replace '&', ' '; Get-ChildItem -Path $_.PSPath -ErrorAction SilentlyContinue | ForEach-Object { $p = Get-ItemProperty -Path $_.PSPath -ErrorAction SilentlyContinue; [PSCustomObject]@{ Device = $device; Name = $p.FriendlyName; Instance = $_.PSChildName } } }); if ($rows.Count -eq 0) { 'No USB storage device records were found, or Windows does not allow reading them without administrator rights.' } else { $rows | Sort-Object Name, Device | Format-Table -AutoSize }`

### camera status

Shows each camera with its device state and whether Windows allows apps to use the camera.

- How to type it: `camera status`
- Examples: `camera status`
- Also understood: `webcam status`, `is camera working`, `camera health`, `camera device status`
- Safety: Safe. Runs straight away.
- In Windows: Reads the camera devices from `Win32_PnPEntity` (name, maker, status and problem code, where 0 means no problem) and the camera access setting of your account from the CapabilityAccessManager consent store. Nothing is changed and the camera is not switched on.
- The line it runs (PowerShell): `$d = @(Get-CimInstance Win32_PnPEntity | Where-Object { $_.PNPClass -eq 'Camera' }); $consent = (Get-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\webcam' -ErrorAction SilentlyContinue).Value; Write-Output ('Windows camera access for apps: ' + $(if ($consent) { $consent } else { 'not recorded' })); if ($d.Count -eq 0) { 'No camera device was found on this PC.' } else { $d | Sort-Object Name | Select-Object Name, Manufacturer, Status, ConfigManagerErrorCode | Format-Table -AutoSize }`

### microphone status

Shows each recording endpoint with its state and whether Windows allows apps to use the microphone.

- How to type it: `microphone status`
- Examples: `microphone status`
- Also understood: `mic status`, `is microphone working`, `microphone health`, `recording device status`
- Safety: Safe. Runs straight away.
- In Windows: Reads the recording endpoints and their states (active, disabled, not present or unplugged) from the MMDevices part of the Registry and the microphone access setting of your account from the CapabilityAccessManager consent store. The input level is not read. Nothing is changed.
- The line it runs (PowerShell): `$consent = (Get-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone' -ErrorAction SilentlyContinue).Value; Write-Output ('Windows microphone access for apps: ' + $(if ($consent) { $consent } else { 'not recorded' })); $base = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Capture'; $rows = @(Get-ChildItem -Path $base -ErrorAction SilentlyContinue | ForEach-Object { $state = (Get-ItemProperty -Path $_.PSPath -ErrorAction SilentlyContinue).DeviceState; $props = Get-ItemProperty -Path ($_.PSPath + '\Properties') -ErrorAction SilentlyContinue; $name = $null; if ($props) { $name = ($props.PSObject.Properties | Where-Object { $_.Name -like '*a45c254e*' } | Select-Object -First 1).Value }; [PSCustomObject]@{ Microphone = $name; State = $(switch ($state) { 1 { 'Active' } 2 { 'Disabled' } 4 { 'Not present' } 8 { 'Unplugged' } default { 'State ' + $state } }) } }); if ($rows.Count -eq 0) { 'No recording endpoints were found on this PC.' } else { $rows | Sort-Object Microphone | Format-Table -AutoSize }`

### default playback device

Shows the playback device Windows has recorded as the default for your account.

- How to type it: `current default playback device`
- Examples: `current default playback device`
- Also understood: `current default playback device`, `current playback device`, `default speaker`, `which speaker is default`, `playback device in use`
- Safety: Safe. Runs straight away.
- In Windows: Reads the Playback entry of the Sound Mapper key of your account in the Registry, where Windows records the default playback device name. If Windows has recorded no name, the active playback endpoints from the MMDevices part of the Registry are listed instead and no guess is made. Nothing is changed.
- The line it runs (PowerShell): `$v = (Get-ItemProperty -Path 'HKCU:\Software\Microsoft\Multimedia\Sound Mapper' -ErrorAction SilentlyContinue).Playback; if ($v) { 'Default playback device recorded by Windows: ' + $v } else { 'Windows has not recorded a default playback device name for your account. The active playback endpoints are:'; Get-ChildItem -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render' -ErrorAction SilentlyContinue | ForEach-Object { $state = (Get-ItemProperty -Path $_.PSPath -ErrorAction SilentlyContinue).DeviceState; if ($state -eq 1) { $props = Get-ItemProperty -Path ($_.PSPath + '\Properties') -ErrorAction SilentlyContinue; if ($props) { ($props.PSObject.Properties | Where-Object { $_.Name -like '*a45c254e*' } | Select-Object -First 1).Value } } } }`

### default recording device

Shows the recording device Windows has recorded as the default for your account.

- How to type it: `current default recording device`
- Examples: `current default recording device`
- Also understood: `current default recording device`, `current recording device`, `default microphone`, `which microphone is default`, `recording device in use`
- Safety: Safe. Runs straight away.
- In Windows: Reads the Record entry of the Sound Mapper key of your account in the Registry, where Windows records the default recording device name. If Windows has recorded no name, the active recording endpoints from the MMDevices part of the Registry are listed instead and no guess is made. Nothing is changed.
- The line it runs (PowerShell): `$v = (Get-ItemProperty -Path 'HKCU:\Software\Microsoft\Multimedia\Sound Mapper' -ErrorAction SilentlyContinue).Record; if ($v) { 'Default recording device recorded by Windows: ' + $v } else { 'Windows has not recorded a default recording device name for your account. The active recording endpoints are:'; Get-ChildItem -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Capture' -ErrorAction SilentlyContinue | ForEach-Object { $state = (Get-ItemProperty -Path $_.PSPath -ErrorAction SilentlyContinue).DeviceState; if ($state -eq 1) { $props = Get-ItemProperty -Path ($_.PSPath + '\Properties') -ErrorAction SilentlyContinue; if ($props) { ($props.PSObject.Properties | Where-Object { $_.Name -like '*a45c254e*' } | Select-Object -First 1).Value } } } }`

### audio endpoints

Lists every playback and recording endpoint with its state, including disabled and unplugged ones.

- How to type it: `audio endpoints`
- Examples: `audio endpoints`
- Also understood: `sound endpoints`, `all audio endpoints`, `playback and recording endpoints`, `audio endpoint states`
- Safety: Safe. Runs straight away.
- In Windows: Reads the playback (Render) and recording (Capture) endpoints from the MMDevices part of the Registry with their states: active, disabled, not present or unplugged. Unlike `audio devices`, endpoints that are not present now are included. Nothing is changed.
- The line it runs (PowerShell): `$rows = @(); foreach ($dir in 'Render', 'Capture') { $base = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\' + $dir; $rows += @(Get-ChildItem -Path $base -ErrorAction SilentlyContinue | ForEach-Object { $state = (Get-ItemProperty -Path $_.PSPath -ErrorAction SilentlyContinue).DeviceState; $props = Get-ItemProperty -Path ($_.PSPath + '\Properties') -ErrorAction SilentlyContinue; $name = $null; if ($props) { $name = ($props.PSObject.Properties | Where-Object { $_.Name -like '*a45c254e*' } | Select-Object -First 1).Value }; [PSCustomObject]@{ Direction = $(if ($dir -eq 'Render') { 'Playback' } else { 'Recording' }); Endpoint = $name; State = $(switch ($state) { 1 { 'Active' } 2 { 'Disabled' } 4 { 'Not present' } 8 { 'Unplugged' } default { 'State ' + $state } }) } }) }; if ($rows.Count -eq 0) { 'No audio endpoints were found on this PC.' } else { $rows | Sort-Object Direction, Endpoint | Format-Table -AutoSize }`

### monitor refresh rate

Shows the refresh rate in hertz that each display adapter is currently driving.

- How to type it: `monitor refresh rate`
- Examples: `monitor refresh rate`
- Also understood: `refresh rate of monitor`, `current refresh rate`, `refresh rate in hertz`, `monitor hertz`
- Safety: Safe. Runs straight away.
- In Windows: Reads the current resolution and refresh rate of each display adapter from `Win32_VideoController`. The figure is reported per adapter, so on a PC with several monitors it is the rate of the display mode, not a separate reading for each screen. Nothing is changed.
- The line it runs (PowerShell): `$d = @(Get-CimInstance Win32_VideoController | Where-Object { $_.CurrentRefreshRate }); if ($d.Count -eq 0) { 'Windows does not report a current refresh rate for any display adapter on this PC.' } else { $d | Select-Object Name, @{ Name = 'Resolution'; Expression = { [string]$_.CurrentHorizontalResolution + ' x ' + $_.CurrentVerticalResolution } }, @{ Name = 'RefreshRateHz'; Expression = { $_.CurrentRefreshRate } } | Format-Table -AutoSize }`

### graphics driver details

Shows the installed display driver package with its maker, version, date, file and signer.

- How to type it: `graphics driver details`
- Examples: `graphics driver details`
- Also understood: `video adapter driver details`, `graphics driver package`, `video driver package`, `monitor adapter driver details`
- Safety: Safe. Runs straight away.
- In Windows: Reads the installed drivers of the device class DISPLAY from `Win32_PnPSignedDriver`, including the INF file name and whether the package is signed and by whom. Nothing is changed.
- The line it runs (PowerShell): `$d = @(Get-CimInstance Win32_PnPSignedDriver | Where-Object { $_.DeviceClass -eq 'DISPLAY' -and $_.DeviceName }); if ($d.Count -eq 0) { 'No display driver package is recorded on this PC.' } else { $d | Sort-Object DeviceName | Format-Table DeviceName, Manufacturer, DriverVersion, @{ Name = 'Date'; Expression = { if ($_.DriverDate) { $_.DriverDate.ToString('yyyy-MM-dd') } } }, InfName, IsSigned, Signer -AutoSize }`

## Documents

Document statistics, properties, Word and PDF detail, markdown outlines.

### document statistics

Shows the paragraphs, sentences, average sentence length and reading time of a text or markdown file.

- How to type it: `document statistics of <file>`
- Examples: `document statistics of essay.md`, `reading time of notes.txt`
- Also understood: `paragraph count of <file>`, `count paragraphs in <file>`, `reading time of <file>`, `how long to read <file>`, `document sentences in <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the whole text file and counts paragraphs (blocks separated by blank lines), sentences (ending in a full stop, question mark or exclamation mark), words, the average words per sentence, the longest line and the reading time at 200 words per minute. Abbreviations such as `e.g.` count as sentence endings, so the sentence figures are a guide. The file is not changed.
- The line it runs (PowerShell): `$t = Get-Content -LiteralPath <file> -Raw; if (-not $t -or -not $t.Trim()) { 'The file is empty.' } else { $words = [regex]::Matches($t, '\S+').Count; $paras = @($t -split '\r?\n\s*\r?\n' | Where-Object { $_.Trim() }).Count; $sentences = [regex]::Matches($t, '[.!?]+(?=\s|$)').Count; $longest = ($t -split '\r?\n' | ForEach-Object { $_.Length } | Measure-Object -Maximum).Maximum; [pscustomobject]@{ Words = $words; Paragraphs = $paras; Sentences = $sentences; 'Words per sentence' = $(if ($sentences -gt 0) { [math]::Round($words / $sentences, 1) } else { 'No sentence endings found' }); 'Longest line (characters)' = $longest; 'Reading time (minutes)' = [math]::Max(1, [math]::Ceiling($words / 200)) } | Format-List }`

### document properties

Shows the author, title, subject, page count and other properties Windows holds for one document.

- How to type it: `document properties of <file>`
- Examples: `document properties of report.docx`, `author of document thesis.pdf`
- Also understood: `properties of document <file>`, `author of document <file>`, `document author of <file>`, `document title of <file>`
- Safety: Safe. Runs straight away.
- In Windows: Asks the Windows shell (`Shell.Application`) for the same property values File Explorer shows in its Details pane, and prints the ones that are filled in: author, title, subject, category, pages, comments, word count and company among them. What is available depends on the file type and on the property handlers installed; a plain text file has few. Nothing is changed.
- The line it runs (PowerShell): `$f = Get-Item -LiteralPath <file>; $shell = New-Object -ComObject Shell.Application; $folder = $shell.NameSpace($f.DirectoryName); $item = $folder.ParseName($f.Name); $want = @('Name', 'Size', 'Item type', 'Date modified', 'Authors', 'Title', 'Subject', 'Category', 'Pages', 'Comments', 'Word count', 'Company', 'Content type', 'Language'); $rows = @(); for ($n = 0; $n -lt 320; $n++) { $heading = $folder.GetDetailsOf($null, $n); if ($want -contains $heading) { $value = $folder.GetDetailsOf($item, $n); if ($value) { $rows += [pscustomobject]@{ Property = $heading; Value = $value } } } }; [System.Runtime.InteropServices.Marshal]::ReleaseComObject($shell) | Out-Null; if ($rows.Count -eq 0) { 'Windows holds no document properties for that file.' } else { $rows | Format-Table -AutoSize -Wrap }`

### documents in folder

Lists the documents directly inside one folder, with type, size and date changed.

- How to type it: `documents in <folder>`
- Examples: `documents in folder Reports`
- Also understood: `documents in <folder>`, `document files in <folder>`, `office documents in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Lists the document files directly inside the folder (sub-folders are not entered): PDF, Word, Excel, PowerPoint, text, markdown, rich text, OpenDocument and CSV files, sorted by name. Nothing is opened or changed.
- The line it runs (PowerShell): `$ext = @('.pdf', '.doc', '.docx', '.xls', '.xlsx', '.ppt', '.pptx', '.txt', '.md', '.rtf', '.odt', '.ods', '.odp', '.csv'); $rows = @(Get-ChildItem -LiteralPath <folder> -File | Where-Object { $ext -contains $_.Extension.ToLower() } | Sort-Object Name | Select-Object Name, @{ n = 'Type'; e = { $_.Extension.TrimStart('.').ToUpper() } }, @{ n = 'Size (KB)'; e = { [math]::Ceiling($_.Length / 1KB) } }, LastWriteTime); if ($rows.Count -eq 0) { 'No documents were found in that folder.' } else { $rows | Format-Table -AutoSize }`

### newest documents

Lists the fifteen most recently changed documents in a folder and its sub-folders.

- How to type it: `newest documents in <folder>`
- Examples: `newest documents in Reports`
- Also understood: `latest documents in <folder>`, `recent documents in <folder>`, `documents newest first in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Searches the folder and its sub-folders for document files with `Get-ChildItem -Recurse` and sorts them by the time each file was last written, newest first. Nothing is opened or changed.
- The line it runs (PowerShell): `$ext = @('.pdf', '.doc', '.docx', '.xls', '.xlsx', '.ppt', '.pptx', '.txt', '.md', '.rtf', '.odt', '.ods', '.odp', '.csv'); $rows = @(Get-ChildItem -LiteralPath <folder> -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $ext -contains $_.Extension.ToLower() } | Sort-Object LastWriteTime -Descending | Select-Object -First 15 | Select-Object Name, LastWriteTime, @{ n = 'Size (KB)'; e = { [math]::Ceiling($_.Length / 1KB) } }, DirectoryName); if ($rows.Count -eq 0) { 'No documents were found in that folder.' } else { $rows | Format-Table -AutoSize }`

### documents by type

Counts the documents in a folder and its sub-folders by file type, with the total size of each type.

- How to type it: `documents by type in <folder>`
- Examples: `documents by type in Reports`
- Also understood: `document types in <folder>`, `documents per format in <folder>`, `how many documents of each type in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Searches the folder and its sub-folders for document files and groups them by extension with `Group-Object`, showing how many there are of each type and how much space they take together. Nothing is opened or changed.
- The line it runs (PowerShell): `$ext = @('.pdf', '.doc', '.docx', '.xls', '.xlsx', '.ppt', '.pptx', '.txt', '.md', '.rtf', '.odt', '.ods', '.odp', '.csv'); $rows = @(Get-ChildItem -LiteralPath <folder> -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $ext -contains $_.Extension.ToLower() } | Group-Object { $_.Extension.ToLower() } | Sort-Object Count -Descending | Select-Object @{ n = 'Type'; e = { $_.Name } }, Count, @{ n = 'Total (MB)'; e = { [math]::Round(($_.Group | Measure-Object Length -Sum).Sum / 1MB, 2) } }); if ($rows.Count -eq 0) { 'No documents were found in that folder.' } else { $rows | Format-Table -AutoSize }`

### largest documents

Lists the fifteen largest document files in a folder and its sub-folders, by file size.

- How to type it: `largest documents in <folder>`
- Examples: `largest documents in Reports`
- Also understood: `biggest documents in <folder>`, `documents by size in <folder>`, `heaviest documents in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Searches the folder and its sub-folders for document files with `Get-ChildItem -Recurse` and sorts them by file size, largest first, which helps find the scans and slide decks that fill a drive. Nothing is opened or changed.
- The line it runs (PowerShell): `$ext = @('.pdf', '.doc', '.docx', '.xls', '.xlsx', '.ppt', '.pptx', '.txt', '.md', '.rtf', '.odt', '.ods', '.odp', '.csv'); $rows = @(Get-ChildItem -LiteralPath <folder> -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $ext -contains $_.Extension.ToLower() } | Sort-Object Length -Descending | Select-Object -First 15 | Select-Object Name, @{ n = 'Size (MB)'; e = { [math]::Round($_.Length / 1MB, 2) } }, LastWriteTime, DirectoryName); if ($rows.Count -eq 0) { 'No documents were found in that folder.' } else { $rows | Format-Table -AutoSize }`

### word document text

Prints the plain text of a Word .docx document, one paragraph per line, without opening Word.

- How to type it: `word document text of <file>`
- Examples: `word document text of report.docx`
- Also understood: `text of word document <file>`, `read word document <file>`, `docx text of <file>`, `extract text from <file>`
- Safety: Safe. Runs straight away.
- In Windows: A .docx file is a zip archive, so this opens it with the .NET zip reader, reads `word/document.xml` inside and prints the text of each paragraph. Formatting, tables layout, headers, footers and footnotes are not shown, and tabs inside a paragraph are dropped. The document is only read; Word is not started.
- The line it runs (PowerShell): `Add-Type -AssemblyName System.IO.Compression.FileSystem; $p = <file>; $f = Get-Item -LiteralPath $p; if ($f.Extension.ToLower() -ne '.docx') { 'Choose a Word .docx file. Older .doc files cannot be read this way.' } else { $z = [System.IO.Compression.ZipFile]::OpenRead($p); try { $e = $z.GetEntry('word/document.xml'); if (-not $e) { 'That file does not look like a Word .docx document.' } else { $r = New-Object System.IO.StreamReader($e.Open()); $xml = [xml]$r.ReadToEnd(); $r.Close(); $lines = @($xml.SelectNodes('//*[local-name()=''p'']') | ForEach-Object { (($_.SelectNodes('.//*[local-name()=''t'']') | ForEach-Object { $_.InnerText }) -join '') } | Where-Object { $_.Trim() }); if ($lines.Count -eq 0) { 'No text was found in that document.' } else { $lines } } } finally { $z.Dispose() } }`

### word document count

Counts the words, characters and paragraphs inside a Word .docx document.

- How to type it: `words in word document <file>`
- Examples: `words in word document report.docx`, `word count of document essay.docx`
- Also understood: `words in word document <file>`, `word count of document <file>`, `count words in document <file>`, `docx word count of <file>`
- Safety: Safe. Runs straight away.
- In Windows: Opens the .docx file as a zip archive, reads `word/document.xml` inside and counts the words, characters and paragraphs of the main text. Headers, footers, footnotes and text boxes are not counted, so the figure can differ a little from the count inside Word. The document is only read.
- The line it runs (PowerShell): `Add-Type -AssemblyName System.IO.Compression.FileSystem; $p = <file>; $f = Get-Item -LiteralPath $p; if ($f.Extension.ToLower() -ne '.docx') { 'Choose a Word .docx file. Older .doc files cannot be read this way.' } else { $z = [System.IO.Compression.ZipFile]::OpenRead($p); try { $e = $z.GetEntry('word/document.xml'); if (-not $e) { 'That file does not look like a Word .docx document.' } else { $r = New-Object System.IO.StreamReader($e.Open()); $xml = [xml]$r.ReadToEnd(); $r.Close(); $lines = @($xml.SelectNodes('//*[local-name()=''p'']') | ForEach-Object { (($_.SelectNodes('.//*[local-name()=''t'']') | ForEach-Object { $_.InnerText }) -join '') } | Where-Object { $_.Trim() }); $text = $lines -join ' '; [pscustomobject]@{ Words = [regex]::Matches($text, '\S+').Count; Characters = $text.Length; Paragraphs = $lines.Count } | Format-List } } finally { $z.Dispose() } }`

### markdown headings

Lists the headings of a markdown file in order, so the outline can be checked at a glance.

- How to type it: `markdown headings of <file>`
- Examples: `markdown headings of README.md`
- Also understood: `headings in markdown <file>`, `outline of markdown <file>`, `markdown outline of <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file and prints every line that starts with one to six `#` characters, in file order. Headings underlined with `===` or `---` and `#` lines inside code blocks are not recognised. The file is not changed.
- The line it runs (PowerShell): `$rows = @(Get-Content -LiteralPath <file> | Where-Object { $_ -match '^\s{0,3}#{1,6}\s+\S' } | ForEach-Object { $_.Trim() }); if ($rows.Count -eq 0) { 'No markdown headings were found in that file.' } else { $rows }`

### markdown links

Lists the link text and address of every inline link in a markdown file.

- How to type it: `links in markdown <file>`
- Examples: `links in markdown README.md`
- Also understood: `links in markdown <file>`, `links of markdown file <file>`, `urls in markdown <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file and finds inline markdown links of the form `[text](address)` with a pattern match, printing the text and the address of each one. Reference-style links defined at the bottom of the file and bare addresses without brackets are not listed. The file is not changed, and no address is opened.
- The line it runs (PowerShell): `$t = Get-Content -LiteralPath <file> -Raw; $rows = @([regex]::Matches($t, '\[([^\]]*)\]\(([^)\s]+)[^)]*\)') | ForEach-Object { [pscustomobject]@{ Text = $_.Groups[1].Value; Address = $_.Groups[2].Value } }); if ($rows.Count -eq 0) { 'No inline markdown links were found in that file.' } else { $rows | Format-Table -AutoSize -Wrap }`

### todo comments

Finds TODO, FIXME and HACK comments in the text and code files of a folder and its sub-folders.

- How to type it: `todo comments in <folder>`
- Examples: `todo comments in Project`
- Also understood: `fixme comments in <folder>`, `unfinished work in <folder>`, `todo list in <folder>`, `tasks in code folder <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Searches the text and code files under the folder with `Select-String` for the words TODO, FIXME and HACK, skipping the `.git` folder, and prints the file, line number and line of the first hundred matches. Binary files are not searched. Nothing is changed.
- The line it runs (PowerShell): `$ext = @('.txt', '.md', '.ps1', '.py', '.js', '.ts', '.cs', '.java', '.c', '.cpp', '.h', '.html', '.css', '.json', '.xml', '.toml', '.yml', '.yaml', '.rs', '.go', '.php', '.rb', '.sh', '.bat', '.cmd'); $rows = @(Get-ChildItem -LiteralPath <folder> -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $ext -contains $_.Extension.ToLower() -and $_.FullName -notmatch '\\\.git\\' } | Select-String -Pattern 'TODO|FIXME|HACK' -ErrorAction SilentlyContinue | Select-Object -First 100 | Select-Object @{ n = 'File'; e = { $_.Path } }, LineNumber, @{ n = 'Line'; e = { $_.Line.Trim() } }); if ($rows.Count -eq 0) { 'No TODO, FIXME or HACK comments were found in that folder.' } else { $rows | Format-Table -AutoSize -Wrap }`

### pdf details

Shows the PDF version, page count, title and author of a PDF file when they can be read directly.

- How to type it: `pdf details of <file>`
- Examples: `pdf details of manual.pdf`, `how many pages in pdf thesis.pdf`
- Also understood: `pdf pages in <file>`, `page count of pdf <file>`, `how many pages in pdf <file>`, `pdf info of <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the PDF file itself and looks for the version marker, the page tree count and the title and author entries. Many modern PDFs compress that information, and for those the page count is reported as not readable this way rather than guessed; open the file in a PDF reader for the exact count. The file is only read.
- The line it runs (PowerShell): `$p = <file>; $f = Get-Item -LiteralPath $p; if ($f.Extension.ToLower() -ne '.pdf') { 'Choose a PDF file.' } else { $t = [System.Text.Encoding]::GetEncoding(28591).GetString([System.IO.File]::ReadAllBytes($p)); $version = [regex]::Match($t, '%PDF-([0-9.]+)').Groups[1].Value; $counts = @([regex]::Matches($t, '/Type\s*/Pages\b[^>]*?/Count\s+(\d+)') | ForEach-Object { [int]$_.Groups[1].Value }); $pages = 'Not readable without a PDF reader (compressed file)'; if ($counts.Count -gt 0) { $pages = ($counts | Measure-Object -Maximum).Maximum }; $title = [regex]::Match($t, '/Title\s*\(([^)]*)\)').Groups[1].Value; $author = [regex]::Match($t, '/Author\s*\(([^)]*)\)').Groups[1].Value; if (-not $title) { $title = 'Not recorded' }; if (-not $author) { $author = 'Not recorded' }; [pscustomobject]@{ File = $f.Name; 'PDF version' = $version; Pages = $pages; Title = $title; Author = $author; 'Size (KB)' = [math]::Ceiling($f.Length / 1KB); Modified = $f.LastWriteTime } | Format-List }`

### empty documents

Lists the zero-byte document and text files in a folder and its sub-folders.

- How to type it: `empty documents in <folder>`
- Examples: `empty documents in Reports`
- Also understood: `blank documents in <folder>`, `zero byte documents in <folder>`, `documents with no content in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Searches the folder and its sub-folders for document files whose size is exactly zero bytes, which usually means a download or save that never finished. The files are only listed; nothing is deleted or changed.
- The line it runs (PowerShell): `$ext = @('.pdf', '.doc', '.docx', '.xls', '.xlsx', '.ppt', '.pptx', '.txt', '.md', '.rtf', '.odt', '.ods', '.odp', '.csv'); $rows = @(Get-ChildItem -LiteralPath <folder> -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $ext -contains $_.Extension.ToLower() -and $_.Length -eq 0 } | Sort-Object FullName | Select-Object Name, LastWriteTime, DirectoryName); if ($rows.Count -eq 0) { 'No empty documents were found in that folder.' } else { $rows | Format-Table -AutoSize }`

### documents changed this week

Lists the documents in a folder and its sub-folders that were changed in the last seven days.

- How to type it: `documents changed this week in <folder>`
- Examples: `documents changed this week in Reports`
- Also understood: `documents edited this week in <folder>`, `documents modified this week in <folder>`, `documents from this week in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Searches the folder and its sub-folders for document files last written within the last seven days with `Get-ChildItem -Recurse`, newest first. Nothing is opened or changed.
- The line it runs (PowerShell): `$ext = @('.pdf', '.doc', '.docx', '.xls', '.xlsx', '.ppt', '.pptx', '.txt', '.md', '.rtf', '.odt', '.ods', '.odp', '.csv'); $since = (Get-Date).AddDays(-7); $rows = @(Get-ChildItem -LiteralPath <folder> -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $ext -contains $_.Extension.ToLower() -and $_.LastWriteTime -ge $since } | Sort-Object LastWriteTime -Descending | Select-Object -First 50 | Select-Object Name, LastWriteTime, @{ n = 'Size (KB)'; e = { [math]::Ceiling($_.Length / 1KB) } }, DirectoryName); if ($rows.Count -eq 0) { 'No documents were changed in that folder in the last seven days.' } else { $rows | Format-Table -AutoSize }`

## Pictures

Inspect, resize, convert, rotate and flip pictures; desktop wallpaper.

### picture details

Shows the format, pixel size, resolution, file size and date taken of one picture.

- How to type it: `picture details <file>`
- Examples: `picture details holiday.jpg`, `dimensions of picture screenshot.png`
- Also understood: `image details of <file>`, `photo details of <file>`, `dimensions of picture <file>`, `picture size of <file>`, `how big is picture <file>`
- Safety: Safe. Runs straight away.
- In Windows: Opens the picture with the .NET `System.Drawing` image reader and prints its real format (from the file contents, not the name), width and height in pixels, megapixels, resolution in dots per inch, pixel format and the camera date taken when the picture carries one. The file is only read and is closed again afterwards. Formats Windows cannot decode, such as HEIC, are reported as unreadable.
- The line it runs (PowerShell): `Add-Type -AssemblyName System.Drawing; $p = <file>; $f = Get-Item -LiteralPath $p; $s = [System.IO.File]::OpenRead($p); try { $i = [System.Drawing.Image]::FromStream($s); $names = @{ 'b96b3caa-0728-11d3-9d7b-0000f81ef32e' = 'BMP (memory)'; 'b96b3cab-0728-11d3-9d7b-0000f81ef32e' = 'BMP'; 'b96b3cac-0728-11d3-9d7b-0000f81ef32e' = 'EMF'; 'b96b3cad-0728-11d3-9d7b-0000f81ef32e' = 'WMF'; 'b96b3cae-0728-11d3-9d7b-0000f81ef32e' = 'JPEG'; 'b96b3caf-0728-11d3-9d7b-0000f81ef32e' = 'PNG'; 'b96b3cb0-0728-11d3-9d7b-0000f81ef32e' = 'GIF'; 'b96b3cb1-0728-11d3-9d7b-0000f81ef32e' = 'TIFF'; 'b96b3cb2-0728-11d3-9d7b-0000f81ef32e' = 'EXIF'; 'b96b3cb5-0728-11d3-9d7b-0000f81ef32e' = 'Icon' }; $format = $names[$i.RawFormat.Guid.ToString()]; if (-not $format) { $format = 'Unknown' }; $taken = 'Not recorded'; if ($i.PropertyIdList -contains 36867) { $taken = [System.Text.Encoding]::ASCII.GetString($i.GetPropertyItem(36867).Value).Trim([char]0) }; [pscustomobject]@{ File = $f.Name; Format = $format; Width = $i.Width; Height = $i.Height; Megapixels = [math]::Round($i.Width * $i.Height / 1000000, 1); 'Size (KB)' = [math]::Ceiling($f.Length / 1KB); 'Horizontal DPI' = [math]::Round($i.HorizontalResolution); 'Vertical DPI' = [math]::Round($i.VerticalResolution); 'Pixel format' = $i.PixelFormat; 'Date taken' = $taken; Modified = $f.LastWriteTime } | Format-List; $i.Dispose() } catch { 'That file could not be read as a picture. It may be damaged or in a format Windows cannot decode, such as HEIC.' } finally { $s.Dispose() }`

### pictures in folder

Lists the pictures in one folder with the width and height of each one.

- How to type it: `pictures in <folder>`
- Examples: `pictures in folder Holiday`, `images in folder Screenshots`
- Also understood: `pictures in <folder>`, `images in folder <folder>`, `photos in folder <folder>`, `picture dimensions in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the picture files directly inside the folder (sub-folders are not entered) and opens each one briefly with `System.Drawing` to read its width and height. A picture Windows cannot decode, such as a WebP file, is listed with blank dimensions. Nothing is changed.
- The line it runs (PowerShell): `Add-Type -AssemblyName System.Drawing; $ext = @('.jpg', '.jpeg', '.png', '.gif', '.bmp', '.tif', '.tiff', '.webp'); $rows = @(Get-ChildItem -LiteralPath <folder> -File | Where-Object { $ext -contains $_.Extension.ToLower() } | Sort-Object Name | ForEach-Object { $w = ''; $h = ''; $s = $null; try { $s = [System.IO.File]::OpenRead($_.FullName); $i = [System.Drawing.Image]::FromStream($s); $w = $i.Width; $h = $i.Height; $i.Dispose() } catch { }; if ($s) { $s.Dispose() }; [pscustomobject]@{ Name = $_.Name; Width = $w; Height = $h; 'Size (KB)' = [math]::Ceiling($_.Length / 1KB); Modified = $_.LastWriteTime } }); if ($rows.Count -eq 0) { 'No pictures were found in that folder.' } else { $rows | Format-Table -AutoSize }`

### largest pictures

Lists the fifteen largest picture files in a folder and its sub-folders, by file size.

- How to type it: `largest pictures in <folder>`
- Examples: `largest pictures in Holiday`
- Also understood: `biggest pictures in <folder>`, `pictures by size in <folder>`, `largest photos in <folder>`, `heaviest pictures in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Searches the folder and its sub-folders for picture files with `Get-ChildItem -Recurse` and sorts them by file size, largest first. Only the names, sizes and dates are read; the pictures are not opened or changed.
- The line it runs (PowerShell): `$ext = @('.jpg', '.jpeg', '.png', '.gif', '.bmp', '.tif', '.tiff', '.webp'); $rows = @(Get-ChildItem -LiteralPath <folder> -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $ext -contains $_.Extension.ToLower() } | Sort-Object Length -Descending | Select-Object -First 15 | Select-Object Name, @{ n = 'Size (MB)'; e = { [math]::Round($_.Length / 1MB, 2) } }, LastWriteTime, DirectoryName); if ($rows.Count -eq 0) { 'No pictures were found in that folder.' } else { $rows | Format-Table -AutoSize }`

### newest pictures

Lists the fifteen most recently changed picture files in a folder and its sub-folders.

- How to type it: `newest pictures in <folder>`
- Examples: `newest pictures in Holiday`
- Also understood: `latest pictures in <folder>`, `recent pictures in <folder>`, `newest photos in <folder>`, `pictures newest first in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Searches the folder and its sub-folders for picture files with `Get-ChildItem -Recurse` and sorts them by the time each file was last written, newest first. Nothing is opened or changed.
- The line it runs (PowerShell): `$ext = @('.jpg', '.jpeg', '.png', '.gif', '.bmp', '.tif', '.tiff', '.webp'); $rows = @(Get-ChildItem -LiteralPath <folder> -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $ext -contains $_.Extension.ToLower() } | Sort-Object LastWriteTime -Descending | Select-Object -First 15 | Select-Object Name, LastWriteTime, @{ n = 'Size (KB)'; e = { [math]::Ceiling($_.Length / 1KB) } }, DirectoryName); if ($rows.Count -eq 0) { 'No pictures were found in that folder.' } else { $rows | Format-Table -AutoSize }`

### pictures by type

Counts the pictures in a folder and its sub-folders by file type, with the total size of each type.

- How to type it: `pictures by type in <folder>`
- Examples: `pictures by type in Holiday`
- Also understood: `picture types in <folder>`, `pictures per format in <folder>`, `how many pictures of each type in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Searches the folder and its sub-folders for picture files and groups them by extension with `Group-Object`, showing how many there are of each type and how much space they take together. Nothing is opened or changed.
- The line it runs (PowerShell): `$ext = @('.jpg', '.jpeg', '.png', '.gif', '.bmp', '.tif', '.tiff', '.webp'); $rows = @(Get-ChildItem -LiteralPath <folder> -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $ext -contains $_.Extension.ToLower() } | Group-Object { $_.Extension.ToLower() } | Sort-Object Count -Descending | Select-Object @{ n = 'Type'; e = { $_.Name } }, Count, @{ n = 'Total (MB)'; e = { [math]::Round(($_.Group | Measure-Object Length -Sum).Sum / 1MB, 2) } }); if ($rows.Count -eq 0) { 'No pictures were found in that folder.' } else { $rows | Format-Table -AutoSize }`

### camera details

Shows the camera make, model, date taken and exposure settings recorded inside one photo.

- How to type it: `camera details of <file>`
- Examples: `camera details of IMG_2041.jpg`, `exif of holiday.jpg`
- Also understood: `camera of photo <file>`, `photo camera details <file>`, `exif of <file>`, `exif details of <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the EXIF records stored inside the photo with `System.Drawing`: camera make and model, the date and time the photo was taken, exposure time, aperture, ISO speed and focal length. A field the camera did not record, or that an editor removed, is shown as not recorded. The file is only read.
- The line it runs (PowerShell): `Add-Type -AssemblyName System.Drawing; $p = <file>; $s = [System.IO.File]::OpenRead($p); try { $i = [System.Drawing.Image]::FromStream($s); function Text-Of($id) { if ($i.PropertyIdList -contains $id) { [System.Text.Encoding]::ASCII.GetString($i.GetPropertyItem($id).Value).Trim([char]0) } else { 'Not recorded' } }; function Ratio-Of($id) { if ($i.PropertyIdList -contains $id) { $v = $i.GetPropertyItem($id).Value; $d = [System.BitConverter]::ToUInt32($v, 4); if ($d -ne 0) { [math]::Round([System.BitConverter]::ToUInt32($v, 0) / $d, 2) } else { 'Not recorded' } } else { 'Not recorded' } }; $iso = 'Not recorded'; if ($i.PropertyIdList -contains 34855) { $iso = [System.BitConverter]::ToUInt16($i.GetPropertyItem(34855).Value, 0) }; [pscustomobject]@{ 'Camera make' = Text-Of 271; 'Camera model' = Text-Of 272; 'Date taken' = Text-Of 36867; 'Exposure (seconds)' = Ratio-Of 33434; 'Aperture (f-number)' = Ratio-Of 33437; ISO = $iso; 'Focal length (mm)' = Ratio-Of 37386 } | Format-List; $i.Dispose() } catch { 'That file could not be read as a picture, so no camera details can be shown.' } finally { $s.Dispose() }`

### resize picture

Saves a resized copy of a picture at the width you give, keeping the shape and leaving the original unchanged.

- How to type it: `resize picture <file> to width <width>`
- Examples: `resize picture holiday.jpg to width 800`
- Also understood: `resize image <file> to width <width>`, `resize <file> to <width> pixels wide`, `picture <file> at width <width>`, `smaller picture <file> width <width>`
- Safety: **Caution.** Asks yes or no first. This creates a resized copy of <file> at <width> pixels wide and leaves the original unchanged. It refuses to overwrite an existing copy, and an animated GIF copy keeps only its first frame.
- In Windows: Reads the picture with `System.Drawing`, draws it onto a new image of the chosen width (the height follows the original shape, using high-quality scaling) and saves the copy beside the original with the width in its name, for example `holiday-800px.jpg`. The format stays the same; a JPEG copy is saved at the usual Windows quality and transparent parts become white. If the copy already exists, nothing is written.
- The line it runs (PowerShell): `Add-Type -AssemblyName System.Drawing; $p = <file>; $w = <width>; $formats = @{ '.png' = [System.Drawing.Imaging.ImageFormat]::Png; '.jpg' = [System.Drawing.Imaging.ImageFormat]::Jpeg; '.jpeg' = [System.Drawing.Imaging.ImageFormat]::Jpeg; '.bmp' = [System.Drawing.Imaging.ImageFormat]::Bmp; '.gif' = [System.Drawing.Imaging.ImageFormat]::Gif; '.tif' = [System.Drawing.Imaging.ImageFormat]::Tiff; '.tiff' = [System.Drawing.Imaging.ImageFormat]::Tiff }; if ($w -lt 16 -or $w -gt 20000) { 'Choose a width between 16 and 20000 pixels.' } else { $f = Get-Item -LiteralPath $p; $format = $formats[$f.Extension.ToLower()]; $out = Join-Path $f.DirectoryName ($f.BaseName + '-' + $w + 'px' + $f.Extension); if (-not $format) { 'Only PNG, JPEG, BMP, GIF and TIFF pictures can be resized this way.' } elseif (Test-Path -LiteralPath $out) { 'Not saved: ' + $out + ' already exists. Rename or move it first.' } else { $s = [System.IO.File]::OpenRead($p); try { $i = [System.Drawing.Image]::FromStream($s); $h = [math]::Max(1, [int][math]::Round($i.Height * $w / $i.Width)); $b = New-Object System.Drawing.Bitmap($w, $h); $g = [System.Drawing.Graphics]::FromImage($b); $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic; if ($f.Extension.ToLower() -in @('.jpg', '.jpeg')) { $g.Clear([System.Drawing.Color]::White) }; $g.DrawImage($i, 0, 0, $w, $h); $g.Dispose(); $b.Save($out, $format); $b.Dispose(); $i.Dispose(); 'Saved ' + $out + ' (' + $w + ' x ' + $h + '). The original was not changed.' } catch { 'That picture could not be resized. It may be damaged or in a format Windows cannot decode.' } finally { $s.Dispose() } } }`

### convert picture

Saves a copy of a picture in another format: png, jpg, bmp, gif or tiff. The original is left unchanged.

- How to type it: `convert picture <file> to <format>`
- Examples: `convert picture logo.bmp to png`, `convert picture holiday.png to jpg`
- Also understood: `convert image <file> to <format>`, `picture <file> as <format>`, `change picture <file> to <format>`, `photo <file> as <format>`
- Safety: **Caution.** Asks yes or no first. This saves a new copy of <file> in <format> format beside the original and refuses to overwrite an existing file. JPEG and GIF copies lose some quality, and transparent parts become white in JPEG.
- In Windows: Reads the picture with `System.Drawing` and saves it again in the chosen format with the same name and the new extension. The original file is not touched, and nothing is written if a file with the new name already exists. An animated GIF converted to another format keeps only its first frame.
- The line it runs (PowerShell): `Add-Type -AssemblyName System.Drawing; $p = <file>; $target = <format>.ToLower(); $map = @{ 'png' = @('.png', [System.Drawing.Imaging.ImageFormat]::Png); 'jpg' = @('.jpg', [System.Drawing.Imaging.ImageFormat]::Jpeg); 'jpeg' = @('.jpg', [System.Drawing.Imaging.ImageFormat]::Jpeg); 'bmp' = @('.bmp', [System.Drawing.Imaging.ImageFormat]::Bmp); 'gif' = @('.gif', [System.Drawing.Imaging.ImageFormat]::Gif); 'tiff' = @('.tiff', [System.Drawing.Imaging.ImageFormat]::Tiff); 'tif' = @('.tif', [System.Drawing.Imaging.ImageFormat]::Tiff) }; $choice = $map[$target]; $f = Get-Item -LiteralPath $p; if (-not $choice) { 'Choose one of these formats: png, jpg, bmp, gif, tiff.' } else { $out = Join-Path $f.DirectoryName ($f.BaseName + $choice[0]); if ($out -eq $f.FullName) { 'The picture is already in that format, so nothing was written.' } elseif (Test-Path -LiteralPath $out) { 'Not saved: ' + $out + ' already exists. Rename or move it first.' } else { $s = [System.IO.File]::OpenRead($p); try { $i = [System.Drawing.Image]::FromStream($s); if ($choice[0] -eq '.jpg') { $b = New-Object System.Drawing.Bitmap($i.Width, $i.Height); $g = [System.Drawing.Graphics]::FromImage($b); $g.Clear([System.Drawing.Color]::White); $g.DrawImage($i, 0, 0, $i.Width, $i.Height); $g.Dispose(); $b.Save($out, $choice[1]); $b.Dispose() } else { $i.Save($out, $choice[1]) }; $i.Dispose(); 'Saved ' + $out + '. The original was not changed.' } catch { 'That picture could not be converted. It may be damaged or in a format Windows cannot decode.' } finally { $s.Dispose() } } }`

### greyscale picture

Saves a black-and-white copy of a picture as a PNG file. The original is left unchanged.

- How to type it: `greyscale picture <file>`
- Examples: `greyscale picture holiday.jpg`
- Also understood: `grayscale picture <file>`, `black and white picture <file>`, `picture <file> in greyscale`, `picture <file> without colours`
- Safety: **Caution.** Asks yes or no first. This saves a black-and-white PNG copy of <file> beside the original and refuses to overwrite an existing copy. The colours cannot be recovered from the copy, but the original keeps them.
- In Windows: Draws the picture through the standard luminance colour matrix (0.299 red, 0.587 green, 0.114 blue) with `System.Drawing` and saves the result as a PNG with `-greyscale` added to the name, so no further quality is lost. Transparency is kept. The original file is not touched.
- The line it runs (PowerShell): `Add-Type -AssemblyName System.Drawing; $p = <file>; $f = Get-Item -LiteralPath $p; $out = Join-Path $f.DirectoryName ($f.BaseName + '-greyscale.png'); if (Test-Path -LiteralPath $out) { 'Not saved: ' + $out + ' already exists. Rename or move it first.' } else { $s = [System.IO.File]::OpenRead($p); try { $i = [System.Drawing.Image]::FromStream($s); $b = New-Object System.Drawing.Bitmap($i.Width, $i.Height); $g = [System.Drawing.Graphics]::FromImage($b); $m = New-Object System.Drawing.Imaging.ColorMatrix; $m.Matrix00 = 0.299; $m.Matrix01 = 0.299; $m.Matrix02 = 0.299; $m.Matrix10 = 0.587; $m.Matrix11 = 0.587; $m.Matrix12 = 0.587; $m.Matrix20 = 0.114; $m.Matrix21 = 0.114; $m.Matrix22 = 0.114; $a = New-Object System.Drawing.Imaging.ImageAttributes; $a.SetColorMatrix($m); $g.DrawImage($i, (New-Object System.Drawing.Rectangle(0, 0, $i.Width, $i.Height)), 0, 0, $i.Width, $i.Height, [System.Drawing.GraphicsUnit]::Pixel, $a); $g.Dispose(); $a.Dispose(); $b.Save($out, [System.Drawing.Imaging.ImageFormat]::Png); $b.Dispose(); $i.Dispose(); 'Saved ' + $out + '. The original was not changed.' } catch { 'That picture could not be converted. It may be damaged or in a format Windows cannot decode.' } finally { $s.Dispose() } }`

### rotate picture

Saves a copy of a picture turned by 90, 180 or 270 degrees. The original is left unchanged.

- How to type it: `rotate picture <file> by <degrees> degrees`
- Examples: `rotate picture holiday.jpg by 90 degrees`
- Also understood: `rotate image <file> by <degrees> degrees`, `turn picture <file> by <degrees> degrees`, `picture <file> rotated <degrees> degrees`
- Safety: **Caution.** Asks yes or no first. This saves a turned copy of <file> beside the original and refuses to overwrite an existing copy. A JPEG copy is saved again, which loses a little quality; the original is unchanged.
- In Windows: Turns the picture with the `System.Drawing` rotate operation, which swaps width and height for 90 and 270 degrees without stretching, and saves the copy in the same format with `-rotated` added to the name. Only 90, 180 and 270 degrees are accepted, because other angles would need cropping or empty corners. An animated GIF copy keeps only its first frame.
- The line it runs (PowerShell): `Add-Type -AssemblyName System.Drawing; $p = <file>; $d = <degrees>; $formats = @{ '.png' = [System.Drawing.Imaging.ImageFormat]::Png; '.jpg' = [System.Drawing.Imaging.ImageFormat]::Jpeg; '.jpeg' = [System.Drawing.Imaging.ImageFormat]::Jpeg; '.bmp' = [System.Drawing.Imaging.ImageFormat]::Bmp; '.gif' = [System.Drawing.Imaging.ImageFormat]::Gif; '.tif' = [System.Drawing.Imaging.ImageFormat]::Tiff; '.tiff' = [System.Drawing.Imaging.ImageFormat]::Tiff }; $turns = @{ 90 = [System.Drawing.RotateFlipType]::Rotate90FlipNone; 180 = [System.Drawing.RotateFlipType]::Rotate180FlipNone; 270 = [System.Drawing.RotateFlipType]::Rotate270FlipNone }; $f = Get-Item -LiteralPath $p; $format = $formats[$f.Extension.ToLower()]; $out = Join-Path $f.DirectoryName ($f.BaseName + '-rotated' + $f.Extension); if (-not $turns.ContainsKey($d)) { 'Choose 90, 180 or 270 degrees.' } elseif (-not $format) { 'Only PNG, JPEG, BMP, GIF and TIFF pictures can be rotated this way.' } elseif (Test-Path -LiteralPath $out) { 'Not saved: ' + $out + ' already exists. Rename or move it first.' } else { $s = [System.IO.File]::OpenRead($p); try { $i = [System.Drawing.Image]::FromStream($s); $i.RotateFlip($turns[$d]); $i.Save($out, $format); $i.Dispose(); 'Saved ' + $out + '. The original was not changed.' } catch { 'That picture could not be rotated. It may be damaged or in a format Windows cannot decode.' } finally { $s.Dispose() } }`

### flip picture

Saves a mirror copy of a picture, flipped horizontally or vertically. The original is left unchanged.

- How to type it: `flip <horizontally or vertically> picture <file>`
- Examples: `flip horizontally picture holiday.jpg`
- Also understood: `flip <direction> picture <file>`, `flip <direction> image <file>`, `mirror <direction> picture <file>`, `picture <file> flipped <direction>`
- Safety: **Caution.** Asks yes or no first. This saves a mirror copy of <file> beside the original and refuses to overwrite an existing copy. Any writing in the picture will read backwards in the copy; the original is unchanged.
- In Windows: Mirrors the picture with the `System.Drawing` flip operation and saves the copy in the same format with `-flipped` added to the name. Horizontally means left and right swap places; vertically means top and bottom swap. The original file is not touched.
- The line it runs (PowerShell): `Add-Type -AssemblyName System.Drawing; $p = <file>; $direction = <direction>.ToLower(); $formats = @{ '.png' = [System.Drawing.Imaging.ImageFormat]::Png; '.jpg' = [System.Drawing.Imaging.ImageFormat]::Jpeg; '.jpeg' = [System.Drawing.Imaging.ImageFormat]::Jpeg; '.bmp' = [System.Drawing.Imaging.ImageFormat]::Bmp; '.gif' = [System.Drawing.Imaging.ImageFormat]::Gif; '.tif' = [System.Drawing.Imaging.ImageFormat]::Tiff; '.tiff' = [System.Drawing.Imaging.ImageFormat]::Tiff }; $flips = @{ 'horizontally' = [System.Drawing.RotateFlipType]::RotateNoneFlipX; 'horizontal' = [System.Drawing.RotateFlipType]::RotateNoneFlipX; 'vertically' = [System.Drawing.RotateFlipType]::RotateNoneFlipY; 'vertical' = [System.Drawing.RotateFlipType]::RotateNoneFlipY }; $f = Get-Item -LiteralPath $p; $format = $formats[$f.Extension.ToLower()]; $out = Join-Path $f.DirectoryName ($f.BaseName + '-flipped' + $f.Extension); if (-not $flips.ContainsKey($direction)) { 'Choose horizontally or vertically.' } elseif (-not $format) { 'Only PNG, JPEG, BMP, GIF and TIFF pictures can be flipped this way.' } elseif (Test-Path -LiteralPath $out) { 'Not saved: ' + $out + ' already exists. Rename or move it first.' } else { $s = [System.IO.File]::OpenRead($p); try { $i = [System.Drawing.Image]::FromStream($s); $i.RotateFlip($flips[$direction]); $i.Save($out, $format); $i.Dispose(); 'Saved ' + $out + '. The original was not changed.' } catch { 'That picture could not be flipped. It may be damaged or in a format Windows cannot decode.' } finally { $s.Dispose() } }`

### square picture

Saves a square copy of a picture, cropped from the centre. The original is left unchanged.

- How to type it: `square picture <file>`
- Examples: `square picture holiday.jpg`, `crop picture portrait.png to square`
- Also understood: `crop picture <file> to square`, `picture <file> as square`, `centre crop picture <file>`, `square crop of <file>`
- Safety: **Caution.** Asks yes or no first. This saves a square PNG copy of <file> cropped from the centre and refuses to overwrite an existing copy. The parts outside the square are missing from the copy; the original is unchanged.
- In Windows: Crops the largest square that fits in the middle of the picture with `System.Drawing` and saves it as a PNG with `-square` added to the name, a shape that suits profile pictures. Nothing is stretched. The original file is not touched.
- The line it runs (PowerShell): `Add-Type -AssemblyName System.Drawing; $p = <file>; $f = Get-Item -LiteralPath $p; $out = Join-Path $f.DirectoryName ($f.BaseName + '-square.png'); if (Test-Path -LiteralPath $out) { 'Not saved: ' + $out + ' already exists. Rename or move it first.' } else { $s = [System.IO.File]::OpenRead($p); try { $i = [System.Drawing.Image]::FromStream($s); $side = [math]::Min($i.Width, $i.Height); $x = [int](($i.Width - $side) / 2); $y = [int](($i.Height - $side) / 2); $b = New-Object System.Drawing.Bitmap($side, $side); $g = [System.Drawing.Graphics]::FromImage($b); $g.DrawImage($i, (New-Object System.Drawing.Rectangle(0, 0, $side, $side)), $x, $y, $side, $side, [System.Drawing.GraphicsUnit]::Pixel); $g.Dispose(); $b.Save($out, [System.Drawing.Imaging.ImageFormat]::Png); $b.Dispose(); $i.Dispose(); 'Saved ' + $out + ' (' + $side + ' x ' + $side + '). The original was not changed.' } catch { 'That picture could not be cropped. It may be damaged or in a format Windows cannot decode.' } finally { $s.Dispose() } }`

### current wallpaper

Shows the picture file currently used as the desktop wallpaper and how it is fitted to the screen.

- How to type it: `current wallpaper`
- Examples: `current wallpaper`
- Also understood: `wallpaper path`, `desktop wallpaper path`, `wallpaper file`, `desktop picture path`
- Safety: Safe. Runs straight away.
- In Windows: Reads the `WallPaper`, `WallpaperStyle` and `TileWallpaper` values under `HKCU\Control Panel\Desktop` in the registry and reports the picture path, the fit style (fill, fit, stretch, centre, tile or span) and whether that file still exists. With a Windows spotlight or slideshow background the path points at the cached copy Windows is showing. Nothing is changed.
- The line it runs (PowerShell): `$k = Get-ItemProperty -Path 'HKCU:\Control Panel\Desktop'; $path = $k.WallPaper; if (-not $path) { 'No wallpaper picture is set. The desktop uses a plain colour.' } else { $styles = @{ '0' = 'Centre'; '2' = 'Stretch'; '6' = 'Fit'; '10' = 'Fill'; '22' = 'Span' }; $style = $styles[[string]$k.WallpaperStyle]; if ($k.TileWallpaper -eq '1') { $style = 'Tile' }; if (-not $style) { $style = 'Unknown (style ' + $k.WallpaperStyle + ')' }; [pscustomobject]@{ Wallpaper = $path; Style = $style; 'File exists' = (Test-Path -LiteralPath $path) } | Format-List }`

### wallpaper from picture

Uses one picture file as the desktop wallpaper, fitted to fill the screen.

- How to type it: `wallpaper from <file>`
- Examples: `wallpaper from holiday.jpg`, `use sunset.png as wallpaper`
- Also understood: `wallpaper from <file>`, `desktop wallpaper from <file>`, `use <file> as wallpaper`, `new wallpaper from <file>`, `wallpaper picture <file>`
- Safety: **Caution.** Asks yes or no first. This replaces your desktop wallpaper with <file> in fill style for your account only. Keep the picture file where it is; if it is moved or deleted, Windows may drop the wallpaper.
- In Windows: Writes the picture path and the fill style to `HKCU\Control Panel\Desktop` in the registry, then asks Windows to apply it at once with the `SystemParametersInfo` desktop call, the same setting the Background page of Settings changes. Only JPEG, PNG, BMP and GIF pictures are accepted. Other accounts on this PC keep their own wallpaper.
- The line it runs (PowerShell): `$p = <file>; $f = Get-Item -LiteralPath $p; if ($f.Extension.ToLower() -notin @('.jpg', '.jpeg', '.png', '.bmp', '.gif')) { 'Choose a JPEG, PNG, BMP or GIF picture for the wallpaper.' } else { Set-ItemProperty -Path 'HKCU:\Control Panel\Desktop' -Name WallPaper -Value $f.FullName; Set-ItemProperty -Path 'HKCU:\Control Panel\Desktop' -Name WallpaperStyle -Value '10'; Set-ItemProperty -Path 'HKCU:\Control Panel\Desktop' -Name TileWallpaper -Value '0'; Add-Type -Namespace Native -Name Wallpaper -MemberDefinition ('[DllImport(' + [char]34 + 'user32.dll' + [char]34 + ')] public static extern bool SystemParametersInfo(int action, int param, string value, int flags);'); [Native.Wallpaper]::SystemParametersInfo(20, 0, $f.FullName, 3) | Out-Null; 'Wallpaper set to ' + $f.FullName + ' (fill style).' }`

## Sign-ins

Sign-in state and events, sessions, profile sizes, automatic sign-in.

### last logon

Shows when one local account last signed in to this PC.

- How to type it: `last logon of <name>`
- Examples: `last logon of alex`
- Also understood: `last sign in of <name>`, `last login of <name>`, `when did <name> last sign in`
- Safety: Safe. Runs straight away.
- In Windows: Reads the account with `Get-LocalUser`. A blank LastLogon means the account has never signed in on this PC, or Windows has no record of it.
- The line it runs (PowerShell): `Get-LocalUser -Name <name> | Select-Object Name, Enabled, LastLogon | Format-List`

### password expiry

Shows when one local account password was last set, when it expires, and when the account itself expires.

- How to type it: `password expiry <name>`
- Examples: `password expiry alex`
- Also understood: `password last set <name>`, `password age <name>`, `account expiry <name>`, `when does password of <name> expire`
- Safety: Safe. Runs straight away.
- In Windows: Reads the account with `Get-LocalUser`. Microsoft accounts and domain accounts follow their own password rules, which this local view does not show.
- The line it runs (PowerShell): `Get-LocalUser -Name <name> | Select-Object Name, PasswordLastSet, @{ n = 'PasswordExpires'; e = { if ($_.PasswordExpires) { $_.PasswordExpires } else { 'Never, or no expiry is set' } } }, AccountExpires, PasswordRequired, UserMayChangePassword | Format-List`

### account locked

Shows whether one local account is locked out after failed sign-in attempts, and the failed attempt count.

- How to type it: `account locked <name>`
- Examples: `account locked alex`
- Also understood: `is account <name> locked`, `is user <name> locked out`, `locked status of <name>`
- Safety: Safe. Runs straight away.
- In Windows: Reads `IsAccountLocked` and `BadPasswordAttempts` for the local account through the WinNT provider.
- The line it runs (PowerShell): `$u = [ADSI]('WinNT://' + $env:COMPUTERNAME + '/' + <name> + ',user'); [pscustomobject]@{ Account = <name>; LockedOut = [bool]$u.IsAccountLocked; BadPasswordAttempts = $u.BadPasswordAttempts } | Format-List`

### unlock account

Clears the lockout on one local account so it can sign in again without waiting.

- How to type it: `unlock account <name>`
- Examples: `unlock account alex`
- Also understood: `unlock user <name>`, `account unlock <name>`, `clear account lockout <name>`
- Safety: **Caution.** Asks yes or no first. Unlocking <name> clears the lockout at once, so sign-in attempts can start again immediately. Unlock only when you are sure the failed attempts were not someone guessing the password.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Sets `IsAccountLocked` to false for the local account through the WinNT provider, in an administrator window. The password itself is not changed.
- The line it runs (PowerShell): `$u = [ADSI]('WinNT://' + $env:COMPUTERNAME + '/' + <name> + ',user'); $u.IsAccountLocked = $false; $u.SetInfo(); Write-Output ('The lockout on account ' + <name> + ' has been cleared, if it was locked.')`

### failed logons

Shows the 20 most recent failed sign-in attempts recorded in the Security log, with the account, sign-in type and source address.

- How to type it: `failed logons`
- Examples: `failed logons`
- Also understood: `failed sign ins`, `recent failed logons`, `failed login attempts`, `logon failures`
- Safety: **Caution.** Asks yes or no first. This only reads failed sign-in events from the Security log and changes nothing, but Windows keeps that log for administrators, so a permission prompt appears first.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Reads event 4625 from the Security log in an administrator window. Nothing is shown when sign-in auditing is off or the log was cleared.
- The line it runs (PowerShell): `$events = @(Get-WinEvent -FilterHashtable @{ LogName = 'Security'; Id = 4625 } -MaxEvents 20 -ErrorAction SilentlyContinue); if ($events.Count -eq 0) { Write-Output 'No failed sign-in events (4625) were found. Sign-in auditing may be off, or the Security log was cleared.' } else { $events | Select-Object @{ n = 'Time'; e = { $_.TimeCreated } }, @{ n = 'Account'; e = { $_.Properties[5].Value } }, @{ n = 'LogonType'; e = { $_.Properties[10].Value } }, @{ n = 'SourceAddress'; e = { $_.Properties[19].Value } } | Format-Table -AutoSize }`

### successful logons

Shows the 20 most recent successful interactive sign-ins recorded in the Security log, leaving out service sign-ins.

- How to type it: `successful logons`
- Examples: `successful logons`
- Also understood: `successful sign ins`, `recent successful logons`, `recent sign ins`, `sign in history`
- Safety: **Caution.** Asks yes or no first. This only reads successful sign-in events from the Security log and changes nothing, but Windows keeps that log for administrators, so a permission prompt appears first.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Reads event 4624 from the Security log in an administrator window, keeping sign-in types 2 (at this PC), 10 (Remote Desktop) and 11 (cached) so service sign-ins do not flood the list.
- The line it runs (PowerShell): `$events = @(Get-WinEvent -FilterHashtable @{ LogName = 'Security'; Id = 4624 } -MaxEvents 300 -ErrorAction SilentlyContinue | Where-Object { $_.Properties[8].Value -in 2, 10, 11 } | Select-Object -First 20); if ($events.Count -eq 0) { Write-Output 'No successful interactive sign-in events (4624) were found. Sign-in auditing may be off, or the Security log was cleared.' } else { $events | Select-Object @{ n = 'Time'; e = { $_.TimeCreated } }, @{ n = 'Account'; e = { $_.Properties[5].Value } }, @{ n = 'LogonType'; e = { $_.Properties[8].Value } }, @{ n = 'SourceAddress'; e = { $_.Properties[18].Value } } | Format-Table -AutoSize }`

### remote sessions

Lists every session on this PC, including Remote Desktop sessions and their state, such as active or disconnected.

- How to type it: `remote sessions`
- Examples: `remote sessions`
- Also understood: `remote desktop sessions`, `rdp sessions`, `terminal sessions`, `session list`
- Safety: Safe. Runs straight away.
- In Windows: Runs `qwinsta`, which lists console, services and Remote Desktop sessions with their identifiers and states.
- The line it runs (cmd): `qwinsta`

### user profile sizes

Measures each user profile folder on this PC and lists them largest first, with load state and last use.

- How to type it: `user profile sizes`
- Examples: `user profile sizes`
- Also understood: `profile folder sizes`, `size of user profiles`, `how big are user profiles`
- Safety: **Caution.** Asks yes or no first. This only measures the profile folders and deletes nothing, but other users folders need administrator rights and measuring a large profile can take a while.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Lists profiles from `Win32_UserProfile` and measures each folder in an administrator window. Files Windows refuses to read are left out, so a size can be slightly low.
- The line it runs (PowerShell): `$profiles = @(Get-CimInstance Win32_UserProfile | Where-Object { -not $_.Special }); $rows = foreach ($p in $profiles) { $bytes = (Get-ChildItem -LiteralPath $p.LocalPath -Recurse -File -Force -ErrorAction SilentlyContinue | Measure-Object -Property Length -Sum).Sum; [pscustomobject]@{ Profile = $p.LocalPath; SizeGB = [math]::Round($bytes / 1GB, 2); Loaded = $p.Loaded; LastUseTime = $p.LastUseTime } }; $rows | Sort-Object SizeGB -Descending | Format-Table -AutoSize`

### autologon status

Shows whether automatic sign-in is switched on and which account it signs in. The stored password is never read or shown.

- How to type it: `autologon status`
- Examples: `autologon status`
- Also understood: `automatic sign in status`, `is autologon on`, `auto sign in status`, `automatic logon status`
- Safety: Safe. Runs straight away.
- In Windows: Reads `AutoAdminLogon`, `DefaultUserName` and `DefaultDomainName` from the Winlogon registry key. The stored password value is deliberately not read.
- The line it runs (PowerShell): `$p = Get-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon' -ErrorAction SilentlyContinue; [pscustomobject]@{ AutomaticSignIn = if ($p.AutoAdminLogon -eq '1') { 'On' } else { 'Off or not set' }; DefaultUserName = $p.DefaultUserName; DefaultDomainName = $p.DefaultDomainName } | Format-List; Write-Output 'The stored password, if any, is never read or shown by this command.'`

### password policy

Shows the local password and account lockout policy, including minimum password age and length and the lockout threshold.

- How to type it: `password policy`
- Examples: `password policy`
- Also understood: `account lockout policy`, `local password policy`, `lockout threshold`, `password rules`
- Safety: Safe. Runs straight away.
- In Windows: Runs `net accounts`, which reports the local account policy. A domain policy, when present, can override these values.
- The line it runs (cmd): `net accounts`

### domain membership

Shows whether this PC is joined to a domain or in a workgroup, and the domain or workgroup name.

- How to type it: `domain membership`
- Examples: `domain membership`
- Also understood: `is pc domain joined`, `pc domain or workgroup`, `domain joined status`, `which domain is pc in`
- Safety: Safe. Runs straight away.
- In Windows: Reads `Domain` and `PartOfDomain` from `Win32_ComputerSystem`. When PartOfDomain is false, the name shown is the workgroup.
- The line it runs (PowerShell): `$c = Get-CimInstance Win32_ComputerSystem; [pscustomobject]@{ ComputerName = $c.Name; DomainOrWorkgroup = $c.Domain; DomainJoined = $c.PartOfDomain } | Format-List`

## Protection

Defender exclusions and quarantine, saved credentials, protection layers.

### defender exclusions

Lists the folders, programs and file types Microsoft Defender is told not to scan.

- How to type it: `defender exclusions`
- Examples: `defender exclusions`
- Also understood: `defender exclusion list`, `exclusion list`, `excluded folders`, `what is excluded from defender`
- Safety: Safe. Runs straight away.
- In Windows: Reads the exclusion lists from `Get-MpPreference`. Windows can hide these lists from standard accounts, so an empty list from a standard account is not proof that no exclusions exist.
- The line it runs (PowerShell): `$p = Get-MpPreference; $rows = @(); $rows += @($p.ExclusionPath | Where-Object { $_ } | ForEach-Object { [pscustomobject]@{ Kind = 'Folder or file'; Excluded = $_ } }); $rows += @($p.ExclusionProcess | Where-Object { $_ } | ForEach-Object { [pscustomobject]@{ Kind = 'Program'; Excluded = $_ } }); $rows += @($p.ExclusionExtension | Where-Object { $_ } | ForEach-Object { [pscustomobject]@{ Kind = 'File type'; Excluded = $_ } }); if ($rows.Count -eq 0) { Write-Output 'No Defender exclusions are listed. If exclusions were set, check again from an administrator account, because Windows can hide the lists from standard accounts.' } else { $rows | Format-Table -AutoSize -Wrap }`

### add exclusion folder

Tells Microsoft Defender to stop scanning one folder and everything inside it.

- How to type it: `add exclusion folder <folder>`
- Examples: `add exclusion folder Projects`
- Also understood: `add defender exclusion <folder>`, `exclude folder from defender <folder>`, `defender exclude <folder>`
- Safety: **Caution.** Asks yes or no first. Defender will stop scanning <folder> and everything inside it. Malware placed there will not be detected, so exclude only a folder you fully trust and control.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Adds the folder with `Add-MpPreference -ExclusionPath` in an administrator window.
- The line it runs (PowerShell): `Add-MpPreference -ExclusionPath <folder>`

### remove exclusion folder

Removes one folder from the Microsoft Defender exclusion list so it is scanned again.

- How to type it: `defender exclusion remove <folder>`
- Examples: `defender exclusion remove Projects`
- Also understood: `exclusion folder remove <folder>`, `defender exclusion remove <folder>`, `defender unexclude <folder>`, `take exclusion off folder <folder>`
- Safety: **Caution.** Asks yes or no first. Defender will scan <folder> again, including anything already inside it. Files there that were previously ignored may now be quarantined if Defender judges them harmful.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Removes the folder with `Remove-MpPreference -ExclusionPath` in an administrator window. The folder does not need to still exist.
- The line it runs (PowerShell): `Remove-MpPreference -ExclusionPath <folder>`

### quarantine list

Lists the items Microsoft Defender is holding in quarantine, without restoring any of them.

- How to type it: `quarantine list`
- Examples: `quarantine list`
- Also understood: `quarantined files`, `defender quarantine`, `files in quarantine`, `quarantine`
- Safety: **Caution.** Asks yes or no first. This only lists what Defender has quarantined and restores nothing, but the quarantine store is kept for administrators, so a permission prompt appears first.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `MpCmdRun -Restore -ListAll` in an administrator window, which lists quarantined items and changes nothing.
- The line it runs (PowerShell): `$exe = Join-Path $env:ProgramFiles 'Windows Defender\MpCmdRun.exe'; if (Test-Path -LiteralPath $exe) { & $exe -Restore -ListAll } else { Write-Output 'MpCmdRun.exe was not found, so the quarantine list is not available on this PC.' }`

### controlled folder access

Shows whether Controlled Folder Access is off, blocking or auditing, with its protected folders and allowed programs.

- How to type it: `controlled folder access`
- Examples: `controlled folder access`
- Also understood: `ransomware protection status`, `is controlled folder access on`
- Safety: Safe. Runs straight away.
- In Windows: Reads `EnableControlledFolderAccess` and the protected folder and allowed program lists from `Get-MpPreference`.
- The line it runs (PowerShell): `$p = Get-MpPreference; $s = switch ([int]$p.EnableControlledFolderAccess) { 0 { 'Off' } 1 { 'On (blocking)' } 2 { 'Audit only' } 3 { 'Block disk modification only' } 4 { 'Audit disk modification only' } default { 'Unknown' } }; [pscustomobject]@{ ControlledFolderAccess = $s; ProtectedFolders = (@($p.ControlledFolderAccessProtectedFolders) -join '; '); AllowedApps = (@($p.ControlledFolderAccessAllowedApplications) -join '; ') } | Format-List`

### exploit protection

Shows the system-wide exploit protection mitigations, such as DEP, ASLR and control flow guard.

- How to type it: `exploit protection`
- Examples: `exploit protection`
- Also understood: `process mitigation settings`, `system mitigations`
- Safety: Safe. Runs straight away.
- In Windows: Runs `Get-ProcessMitigation -System`, which reports the mitigation settings that apply to programs across the whole PC.
- The line it runs (PowerShell): `Get-ProcessMitigation -System | Format-List`

### attack surface reduction rules

Lists the configured attack surface reduction rules by rule identifier, with each rule set to off, block, audit or warn.

- How to type it: `attack surface reduction rules`
- Examples: `attack surface reduction rules`
- Also understood: `attack surface reduction status`, `asr rules`, `defender asr status`
- Safety: Safe. Runs straight away.
- In Windows: Reads `AttackSurfaceReductionRules_Ids` and `AttackSurfaceReductionRules_Actions` from `Get-MpPreference`. These rules are usually set by an organisation policy, so an empty list is normal on a home PC.
- The line it runs (PowerShell): `$p = Get-MpPreference; $ids = @($p.AttackSurfaceReductionRules_Ids); $acts = @($p.AttackSurfaceReductionRules_Actions); if ($ids.Count -eq 0 -or -not $ids[0]) { Write-Output 'No attack surface reduction rules are configured on this PC. They are usually set by an organisation policy.' } else { $rows = for ($i = 0; $i -lt $ids.Count; $i++) { [pscustomobject]@{ RuleId = $ids[$i]; Action = @{ 0 = 'Off'; 1 = 'Block'; 2 = 'Audit'; 6 = 'Warn' }[[int]$acts[$i]] } }; $rows | Format-Table -AutoSize }`

### saved credentials

Lists the targets and user names saved in Windows Credential Manager. Passwords are never shown.

- How to type it: `saved credentials`
- Examples: `saved credentials`
- Also understood: `credential manager list`, `stored credentials`, `saved logins`, `windows credentials list`
- Safety: Safe. Runs straight away.
- In Windows: Runs `cmdkey /list`, which shows saved target names and user names only; it cannot reveal the saved passwords.
- The line it runs (cmd): `cmdkey /list`

### remove saved credential

Deletes one saved credential from Windows Credential Manager by its target name.

- How to type it: `saved credential remove <target>`
- Examples: `saved credential remove fileserver`
- Also understood: `saved credential remove <target>`, `credential remove <target>`, `forget saved login <target>`, `saved login forget <target>`
- Safety: **Caution.** Asks yes or no first. The saved sign-in for <target> is deleted permanently. Windows and programs using it will ask for the password again, so make sure you still know it.
- In Windows: Runs `cmdkey /delete:` followed by the target name. Use `saved credentials` first to copy the exact target name.
- The line it runs (PowerShell): `cmdkey.exe ('/delete:' + <target>); if ($?) { Write-Output ('The saved credential for ' + <target> + ' was deleted.') }`

### windows hello status

Shows whether a Windows Hello PIN is set up for the signed-in user, as reported by Windows itself.

- How to type it: `windows hello status`
- Examples: `windows hello status`
- Also understood: `hello pin status`, `is windows hello set up`, `windows hello pin`
- Safety: Safe. Runs straight away.
- In Windows: Reads the `NgcSet` line from `dsregcmd /status`. NgcSet YES means a Hello PIN is enrolled for the signed-in user; face and fingerprint enrolment are not reported by this command.
- The line it runs (PowerShell): `$lines = @(dsregcmd /status | Select-String -Pattern 'NgcSet'); if ($lines.Count -gt 0) { $lines | ForEach-Object { $_.Line.Trim() }; Write-Output 'NgcSet YES means a Windows Hello PIN is set up for the signed-in user. Face and fingerprint enrolment are not shown here.' } else { Write-Output 'Windows did not report a Hello PIN state (NgcSet) for this sign-in.' }`

### lsass protection

Shows the configured protection level for LSASS, the Windows process that holds sign-in credentials in memory.

- How to type it: `lsass protection`
- Examples: `lsass protection`
- Also understood: `is lsass protected`, `runasppl status`
- Safety: Safe. Runs straight away.
- In Windows: Reads the `RunAsPPL` and `LsaCfgFlags` values under the Lsa registry key. This is the configured setting; a change takes effect after a restart, and a value of 2 means the setting is locked by UEFI.
- The line it runs (PowerShell): `$p = Get-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\Lsa' -ErrorAction SilentlyContinue; $v = $p.RunAsPPL; $s = if ($v -eq 1) { 'On (RunAsPPL = 1)' } elseif ($v -eq 2) { 'On, with UEFI lock (RunAsPPL = 2)' } elseif ($v -eq 0) { 'Off (RunAsPPL = 0)' } else { 'Not configured (no RunAsPPL value); the Windows default applies' }; [pscustomobject]@{ LsassProtection = $s; RunAsPPL = $v; LsaCfgFlags = $p.LsaCfgFlags } | Format-List; Write-Output 'This is the configured setting. A change to it takes effect after a restart.'`

### device guard status

Shows whether virtualisation-based security is running and which of its services, such as Credential Guard, are configured and running.

- How to type it: `device guard status`
- Examples: `device guard status`
- Also understood: `credential guard status`, `virtualisation based security status`, `vbs status`, `is credential guard on`
- Safety: Safe. Runs straight away.
- In Windows: Reads the `Win32_DeviceGuard` class. Service codes: 1 Credential Guard, 2 memory integrity, 3 System Guard secure launch, 4 SMM firmware measurement.
- The line it runs (PowerShell): `$d = Get-CimInstance -Namespace 'root\Microsoft\Windows\DeviceGuard' -ClassName Win32_DeviceGuard -ErrorAction SilentlyContinue; if (-not $d) { Write-Output 'Device Guard information is not available on this PC.' } else { [pscustomobject]@{ VirtualisationBasedSecurity = @('Off', 'Configured but not running', 'Running')[[int]$d.VirtualizationBasedSecurityStatus]; SecurityServicesConfigured = (@($d.SecurityServicesConfigured) -join ', '); SecurityServicesRunning = (@($d.SecurityServicesRunning) -join ', ') } | Format-List; Write-Output 'Service codes: 1 Credential Guard, 2 memory integrity, 3 System Guard secure launch, 4 SMM firmware measurement.' }`

### smartscreen status

Shows the recorded SmartScreen settings for apps and files and for Store apps.

- How to type it: `smartscreen status`
- Examples: `smartscreen status`
- Also understood: `smart screen status`, `is smartscreen on`, `smartscreen`
- Safety: Safe. Runs straight away.
- In Windows: Reads `SmartScreenEnabled` for apps and files and `EnableWebContentEvaluation` for Store apps from the registry. A blank value means Windows has not recorded a choice there.
- The line it runs (PowerShell): `$p = Get-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer' -ErrorAction SilentlyContinue; $u = Get-ItemProperty -Path 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\AppHost' -ErrorAction SilentlyContinue; [pscustomobject]@{ SmartScreenForAppsAndFiles = $p.SmartScreenEnabled; SmartScreenForStoreApps = $u.EnableWebContentEvaluation } | Format-List; Write-Output 'SmartScreenForAppsAndFiles is usually RequireAdmin, Prompt or Off. SmartScreenForStoreApps is 1 when on and 0 when off; a blank value means no choice is recorded there.'`

### firewall log

Shows the last 40 lines of the Windows Firewall log, when firewall logging is switched on.

- How to type it: `firewall log`
- Examples: `firewall log`
- Also understood: `recent firewall log`, `firewall activity log`
- Safety: Safe. Runs straight away.
- In Windows: Reads the last 40 lines of `pfirewall.log` in the Windows folder. The file exists only when firewall logging is switched on, and Windows can keep it for administrators.
- The line it runs (PowerShell): `$f = Join-Path $env:SystemRoot 'System32\LogFiles\Firewall\pfirewall.log'; $lines = @(Get-Content -LiteralPath $f -Tail 40 -ErrorAction SilentlyContinue); if ($lines.Count -gt 0) { $lines } else { Write-Output 'No firewall log could be read. Firewall logging is probably switched off, or the log file is kept for administrators.' }`

## App packages

Winget sources, pins, export and import, and reports about installed apps.

### app package sources

Lists the package sources winget searches when it looks for apps to install.

- How to type it: `app package sources`
- Examples: `app package sources`
- Also understood: `sources for app packages`, `package sources for apps`, `sources of winget`, `app sources list`
- Safety: Safe. Runs straight away.
- In Windows: Runs `winget source list`. The usual sources are the winget catalogue and the Microsoft Store.
- The line it runs (cmd): `winget source list`
- Needs `winget` to be installed.

### add app package source

Adds a new package source to winget, so apps can be searched and installed from it.

- How to type it: `add app package source <name> at <url>`
- Examples: `add app package source Contoso at https://packages.contoso.example/feed`
- Also understood: `add package source <name> at <url>`, `add source <name> at <url> for apps`, `new app package source <name> at <url>`
- Safety: **Caution.** Asks yes or no first. This adds <url> as a source winget trusts for app downloads, for every user of this PC. Add only sources you know, because a bad source can offer harmful installers.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `winget source add` with the name and address in an administrator window, as winget asks for administrator permission to change sources.
- The line it runs (cmd): `winget source add --name <name> --arg <url>`
- Needs `winget` to be installed.

### remove app package source

Removes one package source from winget, so it is no longer searched for apps.

- How to type it: `remove app package source <name>`
- Examples: `take out app package source Contoso`
- Also understood: `take out app package source <name>`, `app package source <name> removal`, `drop app package source <name>`, `forget app package source <name>`
- Safety: **Caution.** Asks yes or no first. This removes the <name> source from winget for every user of this PC. Apps installed from it stay, but they can no longer be found or updated through that source.
- Needs *administrator* permission; Windows asks for it for this one command.
- In Windows: Runs `winget source remove` with the name in an administrator window, as winget asks for administrator permission to change sources.
- The line it runs (cmd): `winget source remove --name <name>`
- Needs `winget` to be installed.

### pin app version

Pins an installed app to one version, so winget stops offering updates for it.

- How to type it: `pin app <id> to version <version>`
- Examples: `pin app Microsoft.VisualStudioCode to version 1.85.0`
- Also understood: `pin app <app> to version <version>`, `pin <app> at version <version>`, `keep app <app> at version <version>`, `hold app <app> on version <version>`
- Safety: **Caution.** Asks yes or no first. This pins <app> to version <version>, so updates for it are no longer offered. The app then misses security fixes until it is unpinned again.
- In Windows: Runs `winget pin add` with the package identifier and version. Use the exact identifier shown by the installed apps list or an app search.
- The line it runs (cmd): `winget pin add --id <app> --exact --version <version>`
- Needs `winget` to be installed.

### pinned apps

Lists the apps whose version is pinned, so winget does not offer updates for them.

- How to type it: `pinned apps`
- Examples: `pinned apps`
- Also understood: `pinned app versions`, `apps pinned by winget`, `held app versions`, `apps held back from updates`
- Safety: Safe. Runs straight away.
- In Windows: Runs `winget pin list`. An empty list means no app is pinned.
- The line it runs (cmd): `winget pin list`
- Needs `winget` to be installed.

### unpin app

Removes the version pin from an app, so winget offers updates for it again.

- How to type it: `unpin app <id>`
- Examples: `unpin app Microsoft.VisualStudioCode`
- Also understood: `unpin <app>`, `take pin off app <app>`, `release app <app> for updates`
- Safety: **Caution.** Asks yes or no first. This removes the version pin from <app>, so the next update of all apps can replace it with a newer version. Save your work in the app before updating it.
- In Windows: Runs `winget pin remove` with the package identifier. The app itself is not updated by this command.
- The line it runs (cmd): `winget pin remove --id <app> --exact`
- Needs `winget` to be installed.

### export installed apps

Writes the list of installed apps to a file, so the same set can be installed on another PC.

- How to type it: `export installed apps to <file>`
- Examples: `export installed apps to apps.json`
- Also understood: `save installed apps to <file>`, `export app list to <file>`, `backup installed apps to <file>`
- Safety: **Caution.** Asks yes or no first. This writes the installed app list to <file>, replacing that file if it already exists. The file holds app names and versions only, not app settings or data.
- In Windows: Runs `winget export` with the file name. The file can later be used with the import apps command on this or another PC.
- The line it runs (cmd): `winget export --output <file> --accept-source-agreements`
- Needs `winget` to be installed.

### import apps from file

Installs every app listed in a file written by the export installed apps command.

- How to type it: `import apps from <file>`
- Examples: `import apps from apps.json`
- Also understood: `import apps from <file>`, `bulk install apps from <file>`, `restore apps from <file>`, `import app list from <file>`
- Safety: **Caution.** Asks yes or no first. This downloads and installs every app listed in <file>, accepting their licence agreements for you. Use only a file you made or trust, as installers can change system settings.
- In Windows: Runs `winget import` with the file. Apps that are already installed are left as they are, and Windows may ask for administrator permission during an install.
- The line it runs (cmd): `winget import --import-file <file> --accept-package-agreements --accept-source-agreements`
- Needs `winget` to be installed.

### size of app on disk

Shows how much disk space an installed app reports using, with its publisher and version.

- How to type it: `size of app <name> on disk`
- Examples: `size of app Visual Studio Code on disk`
- Also understood: `size of app <name> on disk`, `disk size of app <name>`, `installed size of app <name>`, `space used by app <name>`, `how much space does app <name> use`
- Safety: Safe. Runs straight away.
- In Windows: Reads the uninstall entries of the Registry and shows the size each matching app reported when it was installed. Some apps report no size, and data the app created later is not counted.
- The line it runs (PowerShell): `$n = <name>; $paths = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'; Get-ItemProperty -Path $paths -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like ('*' + $n + '*') } | Select-Object @{ n = 'App'; e = { $_.DisplayName } }, Publisher, DisplayVersion, @{ n = 'SizeMB'; e = { if ($_.EstimatedSize) { [math]::Round($_.EstimatedSize / 1024, 1) } else { 'not reported' } } } | Format-Table -AutoSize`

### recently installed apps

Lists the twenty most recently installed apps, newest first, with publisher and version.

- How to type it: `recently installed apps`
- Examples: `recently installed apps`
- Also understood: `newest installed apps`, `latest installed programs`, `apps installed recently`, `recent app installations`
- Safety: Safe. Runs straight away.
- In Windows: Reads the install dates in the uninstall entries of the Registry. Apps that recorded no install date, and Microsoft Store apps, are not shown.
- The line it runs (PowerShell): `$paths = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'; Get-ItemProperty -Path $paths -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -and $_.InstallDate -match '^\d{8}$' } | ForEach-Object { [pscustomobject]@{ App = $_.DisplayName; Publisher = $_.Publisher; Version = $_.DisplayVersion; Installed = [datetime]::ParseExact($_.InstallDate, 'yyyyMMdd', $null) } } | Sort-Object Installed -Descending | Select-Object -First 20 | Format-Table -AutoSize`

### apps by publisher

Lists the installed apps from one publisher, with their versions and install dates.

- How to type it: `apps by publisher <publisher>`
- Examples: `apps by publisher Microsoft`
- Also understood: `apps from publisher <publisher>`, `installed apps by <publisher>`, `programs by publisher <publisher>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the uninstall entries of the Registry and keeps the apps whose publisher contains the words typed. Microsoft Store apps are not in that list.
- The line it runs (PowerShell): `$p = <publisher>; $paths = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'; Get-ItemProperty -Path $paths -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -and $_.Publisher -like ('*' + $p + '*') } | Select-Object @{ n = 'App'; e = { $_.DisplayName } }, Publisher, DisplayVersion, InstallDate | Sort-Object App | Format-Table -AutoSize`

### store app updates available

Lists the Microsoft Store apps that have a newer version available, without installing anything.

- How to type it: `store app updates available`
- Examples: `store app updates available`
- Also understood: `updates for store apps`, `microsoft store app updates`, `available store app updates`, `which store apps can update`
- Safety: Safe. Runs straight away.
- In Windows: Runs `winget upgrade` limited to the Microsoft Store source, which only lists what could be updated. Nothing is downloaded or installed.
- The line it runs (cmd): `winget upgrade --source msstore --accept-source-agreements`
- Needs `winget` to be installed.

### chocolatey packages

Lists the packages installed with Chocolatey on this PC, with their versions.

- How to type it: `chocolatey packages`
- Examples: `chocolatey packages`
- Also understood: `installed chocolatey packages`, `packages installed with chocolatey`, `packages from chocolatey`
- Safety: Safe. Runs straight away.
- In Windows: Runs `choco list --local-only`, which lists what Chocolatey installed on this PC and changes nothing.
- The line it runs (cmd): `choco list --local-only`
- Needs `choco` to be installed.

### installed scoop apps

Lists the apps installed with Scoop for your account, with their versions.

- How to type it: `installed scoop apps`
- Examples: `installed scoop apps`
- Also understood: `apps installed with scoop`, `packages from scoop`, `apps from scoop`
- Safety: Safe. Runs straight away.
- In Windows: Runs `scoop list`, which lists what Scoop installed for your account and changes nothing.
- The line it runs (cmd): `scoop list`
- Needs `scoop` to be installed.

## Developer toolchains

Java, .NET, Go, Rust, Node.js, PHP and Ruby versions; project reports.

### version of java

Shows the version of the Java runtime that Windows finds first, with its vendor and build.

- How to type it: `version of java`
- Examples: `version of java`
- Also understood: `installed version of java`, `which java version is installed`, `jdk version`, `version of jdk`, `installed jdk version`
- Safety: Safe. Runs straight away.
- In Windows: Runs `java -version`. Java prints the answer as error output, which is normal and does not mean anything failed.
- The line it runs (cmd): `java -version`
- Needs `java` to be installed.

### installed dotnet sdks

Lists every .NET SDK installed on this PC, with the folder each one lives in.

- How to type it: `installed dotnet sdks`
- Examples: `installed dotnet sdks`
- Also understood: `sdks of dotnet`, `sdk versions of dotnet`, `installed sdks for dotnet`, `which dotnet sdks are installed`
- Safety: Safe. Runs straight away.
- In Windows: Runs `dotnet --list-sdks`. An empty list means only runtimes are installed, so projects cannot be built until an SDK is added.
- The line it runs (cmd): `dotnet --list-sdks`
- Needs `dotnet` to be installed.

### installed dotnet runtimes

Lists every modern .NET runtime installed on this PC, with the folder each one lives in.

- How to type it: `installed dotnet runtimes`
- Examples: `installed dotnet runtimes`
- Also understood: `runtimes of dotnet`, `runtime versions of dotnet`, `installed runtimes for dotnet`, `which dotnet runtimes are installed`
- Safety: Safe. Runs straight away.
- In Windows: Runs `dotnet --list-runtimes`. This covers the modern .NET runtimes only, not the older .NET Framework that comes with Windows.
- The line it runs (cmd): `dotnet --list-runtimes`
- Needs `dotnet` to be installed.

### version of go

Shows the version of the Go toolchain installed on this PC and the platform it was built for.

- How to type it: `version of go`
- Examples: `version of go`
- Also understood: `installed version of go`, `golang version`, `which go version is installed`
- Safety: Safe. Runs straight away.
- In Windows: Runs `go version`.
- The line it runs (cmd): `go version`
- Needs `go` to be installed.

### version of rust

Shows the Rust compiler and Cargo versions, and every toolchain rustup has installed.

- How to type it: `version of rust`
- Examples: `version of rust`
- Also understood: `installed version of rust`, `rust toolchains`, `installed rust toolchains`, `versions of rust and cargo`, `which rust version is installed`
- Safety: Safe. Runs straight away.
- In Windows: Runs `rustc --version` and `cargo --version`, then `rustup toolchain list` when rustup is installed; the toolchain in use is marked as the default.
- The line it runs (PowerShell): `rustc --version; cargo --version; if (Get-Command rustup -CommandType Application -ErrorAction SilentlyContinue) { 'Installed toolchains:'; rustup toolchain list } else { 'rustup is not installed, so the installed toolchains cannot be listed.' }`
- Needs `rustc` to be installed.

### installed node versions

Shows the Node.js version in use, every node program Windows can find, and the versions nvm-windows manages.

- How to type it: `installed node versions`
- Examples: `installed node versions`
- Also understood: `versions of node installed`, `all node versions`, `installations of node`, `versions managed by nvm`
- Safety: Safe. Runs straight away.
- In Windows: Runs `node --version`, lists every node program in PATH in search order, and runs `nvm list` when nvm-windows is installed; its current version is marked with a star.
- The line it runs (PowerShell): `node --version; Get-Command node -CommandType Application -All -ErrorAction SilentlyContinue | Select-Object Name, Version, Source | Format-Table -AutoSize; if (Get-Command nvm -CommandType Application -ErrorAction SilentlyContinue) { 'Versions managed by nvm-windows:'; nvm list }`
- Needs `node` to be installed.

### version of php

Shows the version of PHP installed on this PC, with its build details.

- How to type it: `version of php`
- Examples: `version of php`
- Also understood: `installed version of php`, `which php version is installed`, `php interpreter version`
- Safety: Safe. Runs straight away.
- In Windows: Runs `php --version`.
- The line it runs (cmd): `php --version`
- Needs `php` to be installed.

### version of ruby

Shows the versions of Ruby and of its gem package manager installed on this PC.

- How to type it: `version of ruby`
- Examples: `version of ruby`
- Also understood: `installed version of ruby`, `which ruby version is installed`, `versions of ruby and gem`
- Safety: Safe. Runs straight away.
- In Windows: Runs `ruby --version` and `gem --version`, each under a label.
- The line it runs (cmd): `echo Ruby version: & ruby --version & echo gem version: & gem --version`
- Needs `ruby` to be installed.

### lines of code in folder

Counts the lines in the source files of a folder and all its sub-folders, skipping build and package folders.

- How to type it: `lines of code in <folder>`
- Examples: `lines of code in Project`
- Also understood: `lines of code in <folder>`, `count lines of code in <folder>`, `how many lines of code in <folder>`, `total lines of code in <folder>`, `size of codebase in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Counts the lines of common source file types under the folder, leaving out node_modules, .git, bin, obj, .venv and target. Blank lines and comments are counted, so the figure is a guide, not an exact measure.
- The line it runs (PowerShell): `$ext = '.cs', '.py', '.js', '.ts', '.tsx', '.jsx', '.java', '.c', '.cpp', '.h', '.hpp', '.rs', '.go', '.php', '.rb', '.html', '.css', '.ps1', '.sh', '.sql', '.kt', '.swift', '.vue'; $files = Get-ChildItem -LiteralPath <folder> -Recurse -File -Force -ErrorAction SilentlyContinue | Where-Object { $ext -contains $_.Extension.ToLower() -and $_.FullName -notmatch '\\(node_modules|\.git|bin|obj|\.venv|target)\\' }; $total = 0; foreach ($f in $files) { $total += (Get-Content -LiteralPath $f.FullName -ErrorAction SilentlyContinue | Measure-Object -Line).Lines }; [pscustomobject]@{ Folder = <folder>; SourceFiles = @($files).Count; Lines = $total } | Format-List`

### project folder tree

Prints the folders and files of a project as an indented tree, down to the depth you choose.

- How to type it: `project folder tree <folder> depth <depth>`
- Examples: `project folder tree Project depth 2`
- Also understood: `folder tree of <folder> depth <depth>`, `structure tree of project <folder> depth <depth>`, `project structure of <folder> depth <depth>`
- Safety: Safe. Runs straight away.
- In Windows: Walks the folder to the chosen depth, folders first, and leaves out the .git and node_modules folders so the tree stays readable. Nothing is changed.
- The line it runs (PowerShell): `function Show-Tree { param($p, $d) if ($d -le 0) { return }; Get-ChildItem -LiteralPath $p -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -notin '.git', 'node_modules' } | Sort-Object @{ e = { -not $_.PSIsContainer } }, Name | ForEach-Object { ('  ' * ($script:root - $d)) + $_.Name; if ($_.PSIsContainer) { Show-Tree $_.FullName ($d - 1) } } }; $script:root = <depth>; <folder>; Show-Tree <folder> <depth>`

### largest source files

Lists the twenty largest source files in a folder and its sub-folders, biggest first.

- How to type it: `largest source files in <folder>`
- Examples: `largest source files in Project`
- Also understood: `biggest source files in <folder>`, `largest code files in <folder>`, `source files by size in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Looks at common source file types under the folder, leaving out node_modules, .git, bin, obj, .venv and target, and shows the twenty largest with their sizes.
- The line it runs (PowerShell): `$ext = '.cs', '.py', '.js', '.ts', '.tsx', '.jsx', '.java', '.c', '.cpp', '.h', '.hpp', '.rs', '.go', '.php', '.rb', '.html', '.css', '.ps1', '.sh', '.sql', '.kt', '.swift', '.vue'; Get-ChildItem -LiteralPath <folder> -Recurse -File -Force -ErrorAction SilentlyContinue | Where-Object { $ext -contains $_.Extension.ToLower() -and $_.FullName -notmatch '\\(node_modules|\.git|bin|obj|\.venv|target)\\' } | Sort-Object Length -Descending | Select-Object -First 20 @{ n = 'SizeKB'; e = { [math]::Round($_.Length / 1KB, 1) } }, FullName | Format-Table -AutoSize`

### dependency tree of project

Prints the dependency tree of the Node.js project in the current folder, three levels deep.

- How to type it: `dependency tree of project`
- Examples: `dependency tree of project`
- Also understood: `dependency tree of node project`, `project dependencies as tree`, `dependencies tree of project`, `full dependency tree of project`
- Safety: Safe. Runs straight away.
- In Windows: Runs `npm list --depth=3` in the current folder, which shows which packages pull in which other packages. Nothing is installed or changed.
- The line it runs (cmd): `npm list --depth=3`
- Needs `npm` to be installed.

### virtual environments in folder

Finds the Python virtual environments inside a folder and its sub-folders.

- How to type it: `virtual environments in <folder>`
- Examples: `virtual environments in Project`
- Also understood: `virtual environments in <folder>`, `venvs in folder <folder>`, `environments for python in <folder>`, `locate virtual environments in <folder>`, `venvs for python in <folder>`
- Safety: Safe. Runs straight away.
- In Windows: Searches the folder for pyvenv.cfg files, which every Python virtual environment contains, and lists the folder of each one found.
- The line it runs (PowerShell): `$v = @(Get-ChildItem -LiteralPath <folder> -Recurse -File -Filter 'pyvenv.cfg' -Force -ErrorAction SilentlyContinue | Select-Object @{ n = 'VirtualEnvironment'; e = { $_.DirectoryName } }); if ($v.Count) { $v | Format-Table -AutoSize } else { 'No Python virtual environment was found in that folder.' }`

### version of vs code

Shows the installed version of Visual Studio Code, which also confirms the editor is installed and in PATH.

- How to type it: `version of vs code`
- Examples: `version of vs code`
- Also understood: `installed version of visual studio code`, `vs code version installed`, `check vs code installation`, `editor version of vs code`
- Safety: Safe. Runs straight away.
- In Windows: Runs `code --version`, which prints the version, the build commit and the processor type.
- The line it runs (cmd): `code --version`
- Needs `code` to be installed.

## Dates

Add or subtract days and months, ages, weekdays and business days.

### add days

Works out the date a chosen number of days after a date.

- How to type it: `add <number> days to <date>`
- Examples: `add 30 days to 2026-12-28`
- Also understood: `add <count> days to <date>`, `days after <date> plus <count>`, `plus <count> days from <date>`, `result <count> days after <date>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the date with the .NET `DateTime.Parse` method, which follows the date format of your Windows region, adds the days with `AddDays`, and prints the result in full and in ISO form so that you can see how the date was read.
- The line it runs (PowerShell): `$d = [datetime]::Parse(<date>).Date.AddDays(<count>); $d.ToString('dddd, d MMMM yyyy') + ' (' + $d.ToString('yyyy-MM-dd') + ')'`

### subtract days

Works out the date a chosen number of days before a date.

- How to type it: `subtract <number> days from <date>`
- Examples: `subtract 14 days from 2027-01-15`
- Also understood: `subtract <count> days from <date>`, `minus <count> days from <date>`, `result <count> days before <date>`, `days before <date> minus <count>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the date with the .NET `DateTime.Parse` method, which follows the date format of your Windows region, subtracts the days with `AddDays`, and prints the result in full and in ISO form so that you can see how the date was read.
- The line it runs (PowerShell): `$d = [datetime]::Parse(<date>).Date.AddDays(-<count>); $d.ToString('dddd, d MMMM yyyy') + ' (' + $d.ToString('yyyy-MM-dd') + ')'`

### add months

Works out the date a chosen number of calendar months after a date.

- How to type it: `add <number> months to <date>`
- Examples: `add 6 months to 2026-12-28`
- Also understood: `add <count> months to <date>`, `plus <count> months from <date>`, `result <count> months after <date>`, `months after <date> plus <count>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the date with the .NET `DateTime.Parse` method and adds calendar months with `AddMonths`, which keeps the same day of the month where it can and uses the last day of a shorter month where it cannot.
- The line it runs (PowerShell): `$d = [datetime]::Parse(<date>).Date.AddMonths(<count>); $d.ToString('dddd, d MMMM yyyy') + ' (' + $d.ToString('yyyy-MM-dd') + ')'`

### age from birth date

Works out the age in whole years of a person born on a date, as of today.

- How to type it: `age if born <date>`
- Examples: `age if born 2000-05-17`
- Also understood: `age if born <date>`, `how old if born <date>`, `age of person born <date>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the birth date with the .NET `DateTime.Parse` method and compares it with today, counting a year only once the birthday has been reached. The birth date is printed back in full so that you can see how it was read.
- The line it runs (PowerShell): `$b = [datetime]::Parse(<date>).Date; $t = (Get-Date).Date; if ($b -gt $t) { 'That birth date is in the future: ' + $b.ToString('dddd, d MMMM yyyy') } else { $a = $t.Year - $b.Year; if ($t -lt $b.AddYears($a)) { $a = $a - 1 }; [string]$a + ' years old (born ' + $b.ToString('dddd, d MMMM yyyy') + ')' }`

### weekday of date

Shows which day of the week a date falls on.

- How to type it: `weekday of <date>`
- Examples: `weekday of 2027-01-01`
- Also understood: `weekday of <date>`, `day of week of <date>`, `which weekday is <date>`, `weekday for <date>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the date with the .NET `DateTime.Parse` method, which follows the date format of your Windows region, and prints it back in full with its weekday.
- The line it runs (PowerShell): `([datetime]::Parse(<date>)).ToString('dddd, d MMMM yyyy')`

### days in month

Shows how many days there are in the month of a date.

- How to type it: `days in month of <date>`
- Examples: `days in month of 2028-02-01`
- Also understood: `how many days in month of <date>`, `length of month of <date>`, `days in the month containing <date>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the date with the .NET `DateTime.Parse` method and asks `DateTime.DaysInMonth` for that month and year, so February in a leap year is counted correctly.
- The line it runs (PowerShell): `$d = [datetime]::Parse(<date>); $d.ToString('MMMM yyyy') + ' has ' + [string][datetime]::DaysInMonth($d.Year, $d.Month) + ' days.'`

### leap year

Shows whether a year is a leap year, with 29 days in February.

- How to type it: `leap year <year>`
- Examples: `leap year 2028`
- Also understood: `is <year> a leap year`, `check leap year <year>`
- Safety: Safe. Runs straight away.
- In Windows: Asks `DateTime.IsLeapYear`, which follows the Gregorian calendar rule including the century exceptions.
- The line it runs (PowerShell): `$y = <year>; if ($y -lt 1 -or $y -gt 9999) { 'Choose a year from 1 to 9999.' } elseif ([datetime]::IsLeapYear($y)) { [string]$y + ' is a leap year, with 366 days.' } else { [string]$y + ' is not a leap year, with 365 days.' }`

### next weekday

Shows the date of the next named day of the week, not counting today.

- How to type it: `next <weekday>`
- Examples: `next friday`
- Also understood: `next <weekday>`, `next <weekday> date`, `when is next <weekday>`, `coming <weekday> date`
- Safety: Safe. Runs straight away.
- In Windows: Works out how many days ahead the named weekday next falls, from one to seven days, and adds that to today. If today is that weekday, the answer is the same day next week.
- The line it runs (PowerShell): `$w = [Enum]::Parse([DayOfWeek], <weekday>, $true); $n = ([int]$w - [int](Get-Date).DayOfWeek + 7) % 7; if ($n -eq 0) { $n = 7 }; (Get-Date).Date.AddDays($n).ToString('dddd, d MMMM yyyy')`

### business days between

Counts the weekdays, Monday to Friday, from one date to another, including both end dates.

- How to type it: `business days between <date> and <date>`
- Examples: `business days between 2027-01-04 and 2027-01-15`
- Also understood: `working days between <from> and <to>`, `weekdays between <from> and <to>`, `business days from <from> to <to>`
- Safety: Safe. Runs straight away.
- In Windows: Reads both dates with the .NET `DateTime.Parse` method and counts each day from the first to the second, including both ends, that is not a Saturday or a Sunday. Public holidays are not taken into account, and the two dates may be given in either order.
- The line it runs (PowerShell): `$a = [datetime]::Parse(<from>).Date; $b = [datetime]::Parse(<to>).Date; if ($b -lt $a) { $x = $a; $a = $b; $b = $x }; $n = 0; for ($d = $a; $d -le $b; $d = $d.AddDays(1)) { if ($d.DayOfWeek -ne 'Saturday' -and $d.DayOfWeek -ne 'Sunday') { $n = $n + 1 } }; [string]$n + ' business days from ' + $a.ToString('dddd, d MMMM yyyy') + ' to ' + $b.ToString('dddd, d MMMM yyyy') + ', including both end dates.'`

### week dates

Shows the Monday and Sunday of the week containing a date.

- How to type it: `week dates of <date>`
- Examples: `week dates of 2026-12-28`
- Also understood: `monday and sunday of week of <date>`, `week containing <date>`, `beginning and end of week of <date>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the date with the .NET `DateTime.Parse` method and steps back to the Monday of its week, then adds six days for the Sunday. Weeks are counted from Monday, as in ISO 8601.
- The line it runs (PowerShell): `$d = [datetime]::Parse(<date>).Date; $m = $d.AddDays(-(([int]$d.DayOfWeek + 6) % 7)); [pscustomobject]@{ Monday = $m.ToString('dddd, d MMMM yyyy'); Sunday = $m.AddDays(6).ToString('dddd, d MMMM yyyy') } | Format-List`

### month boundaries

Shows the first and last day of the month containing a date.

- How to type it: `month boundaries of <date>`
- Examples: `month boundaries of 2028-02-10`
- Also understood: `first and last day of month of <date>`, `beginning and end of month of <date>`, `month start and end for <date>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the date with the .NET `DateTime.Parse` method, takes the first day of its month, and asks `DateTime.DaysInMonth` for the last day, so February in a leap year ends on the 29th.
- The line it runs (PowerShell): `$d = [datetime]::Parse(<date>).Date; $f = Get-Date -Year $d.Year -Month $d.Month -Day 1; [pscustomobject]@{ 'First day' = $f.ToString('dddd, d MMMM yyyy'); 'Last day' = $f.AddDays([datetime]::DaysInMonth($d.Year, $d.Month) - 1).ToString('dddd, d MMMM yyyy') } | Format-List`

### quarter of date

Shows which calendar quarter of its year a date falls in, and the months of that quarter.

- How to type it: `quarter of <date>`
- Examples: `quarter of 2026-12-28`
- Also understood: `quarter of <date>`, `which quarter is <date>`, `calendar quarter of <date>`, `quarter containing <date>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the date with the .NET `DateTime.Parse` method and works the quarter out from its month: January to March is quarter 1, and so on.
- The line it runs (PowerShell): `$d = [datetime]::Parse(<date>); $q = [int][math]::Floor(($d.Month - 1) / 3) + 1; $d.ToString('dddd, d MMMM yyyy') + ' is in quarter ' + [string]$q + ' of ' + [string]$d.Year + ' (' + (Get-Date -Year $d.Year -Month (($q - 1) * 3 + 1) -Day 1).ToString('MMMM') + ' to ' + (Get-Date -Year $d.Year -Month ($q * 3) -Day 1).ToString('MMMM') + ').'`

### day of year of date

Shows the number of a date within its year, and how many days remain after it.

- How to type it: `day of year of <date>`
- Examples: `day of year of 2026-12-28`
- Also understood: `day of year of <date>`, `day number in year of <date>`, `which day of year is <date>`, `days remaining after <date>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the date with the .NET `DateTime.Parse` method and uses its `DayOfYear` value, with the length of that year worked out from 31 December so that leap years are counted correctly.
- The line it runs (PowerShell): `$d = [datetime]::Parse(<date>).Date; $y = (Get-Date -Year $d.Year -Month 12 -Day 31).DayOfYear; [pscustomobject]@{ Date = $d.ToString('dddd, d MMMM yyyy'); 'Day of year' = [string]$d.DayOfYear + ' of ' + [string]$y; 'Days remaining after it' = $y - $d.DayOfYear } | Format-List`

### date formats

Prints a date in long, ISO and short forms, ready to copy into a document or file name.

- How to type it: `formats of date <date>`
- Examples: `formats of date 2026-12-28`
- Also understood: `formats of date <date>`, `long and iso form of <date>`, `iso form of date <date>`, `written forms of date <date>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the date with the .NET `DateTime.Parse` method, which follows the date format of your Windows region, and prints it back in several standard forms. The short form follows your Windows region setting.
- The line it runs (PowerShell): `$d = [datetime]::Parse(<date>); [pscustomobject]@{ 'Long date' = $d.ToString('dddd, d MMMM yyyy'); 'ISO date' = $d.ToString('yyyy-MM-dd'); 'Short date' = $d.ToShortDateString(); 'Day and month' = $d.ToString('d MMM yyyy') } | Format-List`

## Writing tools

Word counts, case and slug conversion, extraction, placeholder text.

### words in file

Counts the words, characters and sentences in a text file.

- How to type it: `words in file <file>`
- Examples: `words in file notes.txt`, `word count of file report final.txt`
- Also understood: `word count of file <file>`, `count words in file <file>`, `how many words in file <file>`, `words characters and sentences in file <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the whole file with `Get-Content -Raw`, counts words by splitting at whitespace, and counts sentences by their ending full stops, question marks and exclamation marks. The file is not changed.
- The line it runs (PowerShell): `$t = Get-Content -Raw -LiteralPath <file>; if ($null -eq $t) { $t = '' }; [pscustomobject]@{ Words = @($t -split '\s+' | Where-Object { $_ }).Count; Characters = $t.Length; Sentences = @([regex]::Matches($t, '[.!?]+')).Count } | Format-List`

### sentences in text

Counts the sentences and words in a piece of text you type.

- How to type it: `sentences in text <text>`
- Examples: `sentences in text Meeting ended early. Everyone went home.`
- Also understood: `sentence count of <text>`, `count sentences in <text>`, `how many sentences in <text>`
- Safety: Safe. Runs straight away.
- In Windows: Counts groups of full stops, question marks and exclamation marks as sentence endings, and counts words by splitting at spaces. Text with no ending punctuation counts as no complete sentence.
- The line it runs (PowerShell): `$t = <text>; [pscustomobject]@{ Sentences = @([regex]::Matches($t, '[.!?]+')).Count; Words = @($t -split ' +' | Where-Object { $_ }).Count } | Format-List`

### proper case

Prints text in title case, with the first letter of each word in capitals.

- How to type it: `proper case <text>`
- Examples: `proper case quarterly sales report`
- Also understood: `heading case <text>`, `capitalise words in <text>`, `words capitalised in <text>`, `headline case <text>`
- Safety: Safe. Runs straight away.
- In Windows: Lower-cases the text first, then applies the title-case rule of your Windows language with `TextInfo.ToTitleCase`, so every word starts with a capital letter.
- The line it runs (PowerShell): `(Get-Culture).TextInfo.ToTitleCase((<text>).ToLower())`

### slug

Turns text into a web-address slug of lower-case letters, digits and hyphens.

- How to type it: `slug <text>`
- Examples: `slug My New Product Launch!`
- Also understood: `create slug from <text>`, `url slug <text>`, `web address slug <text>`
- Safety: Safe. Runs straight away.
- In Windows: Lower-cases the text and replaces every run of characters other than English letters and digits with one hyphen, then removes hyphens at both ends. Letters outside the English alphabet are dropped.
- The line it runs (PowerShell): `((<text>).ToLower() -replace '[^a-z0-9]+', '-').Trim('-')`

### reverse text

Prints a piece of text backwards, character by character.

- How to type it: `reverse text <text>`
- Examples: `reverse text quarterly report`
- Also understood: `text reversed <text>`, `backwards text <text>`, `reverse characters of <text>`
- Safety: Safe. Runs straight away.
- In Windows: Turns the text into a list of characters, reverses the list with `Array.Reverse`, and joins it back into one piece of text.
- The line it runs (PowerShell): `$c = (<text>).ToCharArray(); [array]::Reverse($c); -join $c`

### repeat text

Prints a piece of text repeated a chosen number of times, up to 1000 times.

- How to type it: `repeat text <number> times <text>`
- Examples: `repeat text 3 times well done`
- Also understood: `repeat <count> times <text>`, `repeated text <count> times <text>`, `text repeated <count> times <text>`
- Safety: Safe. Runs straight away.
- In Windows: Joins the chosen number of copies with single spaces and prints the result. Nothing is saved to a file.
- The line it runs (PowerShell): `$n = <count>; if ($n -lt 1 -or $n -gt 1000) { 'Choose a number of times from 1 to 1000.' } else { ((<text> + ' ') * $n).TrimEnd() }`

### emails in file

Lists every email address found in a text file, each one once, in alphabetical order.

- How to type it: `emails in file <file>`
- Examples: `emails in file contacts.txt`
- Also understood: `email addresses in file <file>`, `extract emails from file <file>`, `collect emails from file <file>`, `addresses in file <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file and picks out text shaped like an email address with a regular expression, then removes repeats and sorts the list. The file is not changed.
- The line it runs (PowerShell): `$t = Get-Content -Raw -LiteralPath <file>; $m = @([regex]::Matches([string]$t, '[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z][A-Za-z]+') | ForEach-Object { $_.Value.ToLower() } | Sort-Object -Unique); if ($m.Count) { $m } else { 'No email addresses were found in that file.' }`

### links in file

Lists every web link found in a text file, each one once, in alphabetical order.

- How to type it: `links in file <file>`
- Examples: `links in file reading list.txt`
- Also understood: `web links in file <file>`, `extract links from file <file>`, `urls in file <file>`, `web addresses in file <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file and picks out links beginning with http:// or https://, trims punctuation that belongs to the surrounding sentence, then removes repeats and sorts the list. The file is not changed.
- The line it runs (PowerShell): `$t = Get-Content -Raw -LiteralPath <file>; $m = @([regex]::Matches([string]$t, 'https?://[^\s]+') | ForEach-Object { $_.Value.TrimEnd('.', ',', ';', ':', ')', ']') } | Sort-Object -Unique); if ($m.Count) { $m } else { 'No web links were found in that file.' }`

### unique words

Prints the words of a piece of text with repeated words removed, keeping the first order.

- How to type it: `unique words in {text}`
- Examples: `unique words in cat and dog and cat and bird`
- Also understood: `duplicate words removed from <text>`, `words without repeats in <text>`, `deduplicate words in <text>`
- Safety: Safe. Runs straight away.
- In Windows: Splits the text at spaces and keeps each word the first time it appears, ignoring capital letters when comparing. The result is printed only; nothing is saved.
- The line it runs (PowerShell): `(@(<text> -split ' +' | Where-Object { $_ } | Select-Object -Unique) -join ' ')`

### words alphabetically

Prints the words of a piece of text in alphabetical order.

- How to type it: `words alphabetically <text>`
- Examples: `words alphabetically pear apple orange banana`
- Also understood: `alphabetical words <text>`, `order words alphabetically <text>`, `words in alphabetical order <text>`
- Safety: Safe. Runs straight away.
- In Windows: Splits the text at spaces, sorts the words with `Sort-Object`, and joins them back with single spaces. Repeated words are kept.
- The line it runs (PowerShell): `(@(<text> -split ' +' | Where-Object { $_ } | Sort-Object) -join ' ')`

### word frequency

Shows the 20 most used words in a text file, with how often each one appears.

- How to type it: `word frequency in file <file>`
- Examples: `word frequency in file essay.txt`
- Also understood: `most used words in file <file>`, `common words in file <file>`, `top words in file <file>`, `frequent words in file <file>`
- Safety: Safe. Runs straight away.
- In Windows: Reads the file, lower-cases it, picks out words made of English letters and digits, groups identical words and prints the 20 largest groups. The file is not changed.
- The line it runs (PowerShell): `$t = Get-Content -Raw -LiteralPath <file>; [regex]::Matches([string]$t.ToLower(), '[a-z][a-z0-9]*') | ForEach-Object { $_.Value } | Group-Object | Sort-Object Count -Descending | Select-Object -First 20 Count, Name | Format-Table -AutoSize`

### reading time

Estimates how long a text file takes to read at 200 words per minute.

- How to type it: `reading time of file <file>`
- Examples: `reading time of file chapter one.txt`
- Also understood: `how long to read file <file>`, `minutes to read file <file>`
- Safety: Safe. Runs straight away.
- In Windows: Counts the words in the file and divides by 200 words per minute, a typical adult reading speed, rounding up to whole minutes. The file is not changed.
- The line it runs (PowerShell): `$t = Get-Content -Raw -LiteralPath <file>; $w = @([string]$t -split '\s+' | Where-Object { $_ }).Count; [pscustomobject]@{ Words = $w; 'Reading time' = [string][math]::Max(1, [math]::Ceiling($w / 200)) + ' minutes at 200 words per minute' } | Format-List`

### lorem ipsum

Prints placeholder paragraphs in the style of Lorem ipsum, up to 50 paragraphs.

- How to type it: `lorem ipsum <number> paragraphs`
- Examples: `lorem ipsum 3 paragraphs`
- Also understood: `placeholder paragraphs <count>`, `placeholder text <count> paragraphs`, `filler paragraphs <count>`
- Safety: Safe. Runs straight away.
- In Windows: Builds each paragraph from four sentences of randomly chosen Latin placeholder words with `Get-Random`, capitalising the first word of each sentence. The text is printed only; nothing is saved.
- The line it runs (PowerShell): `$n = <count>; if ($n -lt 1 -or $n -gt 50) { 'Choose a number of paragraphs from 1 to 50.' } else { $w = 'lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor incididunt ut labore et dolore magna aliqua enim ad minim veniam quis nostrud exercitation ullamco laboris nisi aliquip ex ea commodo consequat duis aute irure in reprehenderit voluptate velit esse cillum fugiat nulla pariatur' -split ' '; 1..$n | ForEach-Object { $p = @(); 1..4 | ForEach-Object { $s = (Get-Random -InputObject $w -Count (Get-Random -Minimum 8 -Maximum 15)) -join ' '; $p += $s.Substring(0, 1).ToUpper() + $s.Substring(1) + '.' }; $p -join ' '; '' } }`

### passphrase

Prints a memorable passphrase of 3 to 10 common words joined by hyphens. It is shown once and stored nowhere.

- How to type it: `passphrase <number> words`
- Examples: `passphrase 5 words`
- Also understood: `word passphrase <count>`, `memorable passphrase <count> words`
- Safety: Safe. Runs straight away.
- In Windows: Picks words from a built-in list of 64 common words with the Windows cryptographic random generator and joins them with hyphens. More words make the passphrase far harder to guess; it stays visible on the screen until it scrolls away or the screen is cleared.
- The line it runs (PowerShell): `$n = <count>; if ($n -lt 3 -or $n -gt 10) { 'Choose a number of words from 3 to 10.' } else { $w = 'apple river stone bridge garden window market silver meadow harbour castle velvet thunder copper willow marble lantern compass harvest crystal forest ocean desert island mountain valley autumn winter spring summer morning evening golden quiet rapid gentle brave clever honest patient simple bright calm merry noble proud steady tender vivid warm wise young ancient modern northern southern eastern western central royal urban rural coastal alpine' -split ' '; $b = New-Object byte[] $n; $r = [Security.Cryptography.RandomNumberGenerator]::Create(); $r.GetBytes($b); ($b | ForEach-Object { $w[$_ % $w.Count] }) -join '-' }`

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
| kubectl | Critical, type `DELETE` | This deletes the namespace and everything inside it, including pods, services and stored data. It cannot be undone, and finalizers can leave it stuck for a long time. |
| kubectl | Caution | This deletes the named cluster resources at once. Workloads served by them go offline, and anything not kept in a file or repository must be recreated by hand. |
| kubectl with `apply` or `create` | Caution | This creates or changes cluster resources in the current context. Check the current context first, or the change can land in a production cluster. |
| kubectl | Caution | This changes which cluster every later kubectl command acts on. A later delete or scale then hits that cluster, so confirm the context name before going on. |
| kubectl | Caution | This changes how many replicas of the workload run, and zero stops it completely. Whatever it serves can go offline and in-memory work in the pods is lost. |
| az / az.cmd | Caution | This changes the default Azure subscription. Later create, change and delete commands act there, with its billing and resources, until it is switched back. |
| az / az.cmd | Critical, type `DELETE` | This deletes the resource group and every Azure resource inside it. Databases, disks and sites in the group are erased and cannot be restored. |
| gcloud / gcloud.cmd | Caution | This changes the default Google Cloud project or account. Later commands then create, change or delete resources there until it is changed back. |
| gh | Caution | This signs the GitHub CLI out on this PC. Commands that need your GitHub account stop working until you sign in again in a terminal. |
| cipher with `/e` or `/d` | Caution | This changes EFS encryption for the folders and files you named. Without a backed-up encryption certificate and key, encrypted files can become unreadable for good. |
| compact with `/c` or `/u` or `/exe` | Caution | This rewrites files with NTFS compression or removes it, and a whole drive can take a very long time. Check the folder named before you continue. |
| subst with `/d` | Caution | This removes the substituted drive letter at once. Programs using that letter will lose their path, although the files themselves stay put. |
| expand with `-f:*` or `-f` | Caution | This extracts files from a cabinet file into the folder you named. Files already there with the same names may be overwritten without being kept. |
| xcopy with `/y` | Caution | With /y, xcopy overwrites destination files without asking, including newer versions. There is no Recycle Bin step, so an overwritten file cannot be brought back. |
| copy / move with `/y` | Caution | With /y, this overwrites the destination file without asking. If that file held the newer or only copy of your work, it is replaced at once and cannot be restored. |
| copy-item / move-item with `-force` | Caution | With -Force, this replaces destination files without asking and can overwrite read-only files. An overwritten destination version is gone; nothing goes to the Recycle Bin. |
| curl with `-o` or `--output` or `--output-dir` | Caution | This downloads a file from the internet and replaces a file of the same name in this folder without asking. Only download from sources you trust, and check the saved name before opening it. |
| invoke-webrequest / iwr with `-outfile` | Caution | This downloads a file from the internet and replaces the destination file without asking. Only download from sources you trust, and check the saved name before opening it. |
| invoke-expression / iex | Critical, type `EXECUTE` | This runs code as a command on this PC with your permissions, and code piped in from the internet is a common way to install unwanted software. There is no undo once it has run. |
| certutil with `-urlcache` | Caution | certutil with -urlcache downloads a file from the internet and replaces the target file without asking. Only fetch files from sources you trust. |
| bitsadmin / start-bitstransfer with `/transfer` | Caution | This downloads a file in the background and replaces the destination file without asking. The transfer can keep running after this window closes. |
| remove-vm | Caution | This deletes the virtual machine registration from Hyper-V. Its virtual hard disks usually stay on disk, but the machine, its settings and checkpoints are gone. |
| restore-vmsnapshot | Caution | This rolls the virtual machine back to the checkpoint. Everything changed inside the machine since that checkpoint, including files and updates, is lost. |
| remove-vmsnapshot | Caution | This deletes the checkpoint and merges its differencing disk. You can no longer roll the machine back to that point, and the merge can take a long time. |
| stop-vm with `-turnoff` or `-force` | Caution | This cuts power to the virtual machine without shutting the guest down. Unsaved work inside it is lost and its file system may need repair at next start. |
| dism with `/startcomponentcleanup` | Caution | This removes superseded component versions from WinSxS. It can run for a long time, and some updates can no longer be uninstalled afterwards. |
| cleanmgr with `/sagerun` or `/verylowdisk` | Caution | This runs Disk Clean-up with preset choices and deletes without asking per file type. Check what the preset includes before letting it clear update and dump files. |
| taskkill with `/f` | Caution | With /f, taskkill force-closes the named program at once. Unsaved work in it is lost, and force-closing Explorer removes the taskbar and desktop until it restarts. |
| cmdkey with `/delete` | Caution | This deletes a saved credential from Windows Credential Manager. Programs and network shares that used it will ask for the password again, and it cannot be recovered. |
| mpcmdrun with `-restore` | Critical, type `RESTORE` | Without -ListAll, this restores quarantined items that Defender judged harmful back onto this PC. Only restore a file you are certain is safe. |
| auditpol with `/set` | Caution | This changes which events Windows records in the security log. Turning auditing off can hide sign-ins and changes, and the missing records cannot be recreated. |
| arp with `-d` | Caution | This clears entries from the ARP cache that maps network addresses to devices. Connections can pause or fail until the entries are learned again. |
| winget with `add` or `remove` or `reset` | Caution | This changes where winget looks for apps to install. A source you do not trust can offer harmful packages under familiar names to every later install. |
| winget | Caution | This installs every app listed in the import file. Check the file first, because a list from someone else can install software you never chose. |
| choco / scoop with `uninstall` | Caution | This removes the named package and the program it installed. Settings or data kept inside the package folder can go with it and cannot be restored. |
| rustup with `uninstall` | Caution | This removes a Rust toolchain, or rustup itself with self uninstall. Projects that need that compiler stop building until it is installed again. |
| nvm with `uninstall` | Caution | This removes that Node.js version and the global packages installed under it. Projects pinned to that version stop running until it is installed again. |
| date / time | Caution | Typed without /t, date and time do not just show the clock: they prompt to set it. A wrong system clock breaks sign-ins, certificates and scheduled tasks. |
| rename-computer | Caution | This renames this PC. The new name applies after a restart, and shares or remote connections that use the old name will stop finding this PC. |
| powercfg with `/setacvalueindex` or `/setdcvalueindex` or `/setactive` | Caution | This rewrites a setting in the active power plan, such as what the lid or power button does. The change applies at once and is not shown in the usual Settings pages. |
| powercfg with `/size` or `-size` | Caution | This changes the size of the hibernation file. Too small a file can stop hibernation and fast startup from working until the size is restored. |

## What contacts the internet

`public ip` is the only command of arkShell that asks an internet service for information by itself: it sends one request to api.ipify.org and shows the address that comes back. `internet check` sends two test messages (ping) to your router and to the public address 1.1.1.1 and looks up one website name, and reads nothing else. `ping`, `trace route`, `dns lookup`, `test port`, `remote shell`, `remote desktop`, `send file`, `shares on`, `map drive` and `browse network path` contact only the computer you name. `search apps`, `app info`, `install app`, `update app` and `update all apps` let the Windows package manager (winget) contact its catalogue. `clone repo`, `pull` and `push` let Git contact the repository's server; the Python and Node.js package commands let pip and npm contact their package indexes. `defender update` lets Microsoft Defender download its definitions, `check for updates` opens Windows Update, and `sync clock` asks the Windows time service to contact its time server. `website certificate` contacts only the website you name. `repair windows image` and `enable feature` let Windows fetch missing parts from Windows Update, `add linux distribution` lets WSL download the distribution, and `restore project packages` lets npm contact its package index. The `web` group contacts only the website you name, and downloads only the file you ask for. The `cloud` and `cluster` groups let the GitHub, Azure, AWS, Google Cloud and Kubernetes tools contact the accounts and clusters you are signed in to; `fetch all`, container image and compose commands, and the package audit and outdated checks let Git, Docker, npm and pip contact their servers. No other command uses the network, and arkShell itself sends nothing about you or this PC anywhere.

910 commands in this version.
