# arkShell command reference

Every command of arkShell 0.2.0, grouped as in `help`. This file is checked against the command lists in `commands/` by the tests, so it cannot drift from the program.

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

## Apps

See what is installed, and find, install, update or remove apps with the Windows package manager.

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

## What contacts the internet

`public ip` is the only command of arkShell that asks an internet service for information by itself: it sends one request to api.ipify.org and shows the address that comes back. `internet check` sends two test messages (ping) to your router and to the public address 1.1.1.1 and looks up one website name, and reads nothing else. `ping`, `trace route` and `dns lookup` contact only the address you type. `search apps`, `app info`, `install app`, `update app` and `update all apps` let the Windows package manager (winget) contact its catalogue. No other command uses the network, and arkShell itself sends nothing about you or this PC anywhere.

92 commands in this version.
