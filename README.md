<p align="center">
  <img src="egui-app/assets/icon/neohtop-512.png" width="112" alt="NeoHtop ghost">
</p>

<h1 align="center">NeoHtop</h1>

<p align="center">
  See what your computer is doing, and what's filling it up.<br>
  A system monitor and disk cleaner in one native app, written in Rust.
</p>

<p align="center">
  <a href="#download">Download</a> · <a href="#processes">Processes</a> · <a href="#performance">Performance</a> · <a href="#startup">Startup</a> · <a href="#disks">Disks</a> · <a href="#duplicates">Duplicates</a> · <a href="#build-it-yourself">Build it yourself</a>
</p>

<p align="center">
  <img src="egui-app/screenshots/processes.png" alt="The Processes tab: a searchable process table above CPU, memory, GPU, storage, system and network cards" width="860">
</p>

<p align="center"><sub>Every picture here shows invented programs, files and hardware. See <a href="#demo-mode">Demo mode</a>.</sub></p>

This version of NeoHtop is built entirely with [egui](https://github.com/emilk/egui), with no web view. It brings together the look of [NeoHtop](https://github.com/Abdenasser/neohtop) and the disk tools of [SquirrelDisk](https://github.com/adileo/squirreldisk).

## Download

The first release isn't out yet. Until then, [build it yourself](#build-it-yourself). These files will be on the [releases page](https://github.com/jt-ito/neohtop/releases):

| Your computer | File |
| --- | --- |
| Windows 10 or 11 | `NeoHtop-Windows-Setup.msi`: installs for your account, no administrator needed |
| Windows, nothing to install | `NeoHtop-Windows-Portable.zip`: unzip it and open `neohtop.exe`. Settings stay in the folder |
| Ubuntu 22.04 or newer | `NeoHtop-Ubuntu-amd64.deb`: `sudo apt install ./NeoHtop-Ubuntu-amd64.deb` |
| Mac, Apple or Intel processor | `NeoHtop-Mac.dmg`: drag NeoHtop to Applications |

The files aren't signed with a paid certificate, so Windows and macOS warn you the first time. On Windows, choose **More info**, then **Run anyway**. On a Mac, follow the note inside the disk image. NeoHtop doesn't update itself.

It's mainly tested on Windows 11. The Ubuntu and Mac versions get automatic checks only, so please report anything odd.

## Processes

- **One row per app.** A browser's many processes add up to a single row. Click it to see them, or end them all at once. The button next to the page size turns this off.
- **Find it fast.** Search by name or PID, filter by status, and sort by CPU, memory, disk use, run time and more. Pinned processes stay at the top.
- **Look closer.** The info button shows a process's parent, executable and full command line, with a button to copy the path.
- **Right-click for more.** Open the file location, search for the name online, change the priority, or end a process along with everything it started.
- **End it safely.** Ending anything takes a second click, and NeoHtop first checks that it's still the same process. Windows' own core processes can't be ended as a group.
- **The whole machine at a glance.** Cards for CPU (per core), memory, GPU, storage, uptime and network, most with a short history. Click one of the graphed cards to open it on the Performance tab.
- **Your pace.** Refresh every 1, 1.5 or 3 seconds, or pause.

<p align="center">
  <img src="egui-app/screenshots/process-details.png" alt="Details of a process: parent, status, memory, executable and command line" width="860">
</p>

## Performance

<p align="center">
  <img src="egui-app/screenshots/performance.png" alt="The Performance tab: processor, memory, drives, network adapters and GPUs listed beside a large CPU graph" width="860">
</p>

Every processor, drive, network adapter and GPU has its own entry and graph, much like Task Manager. Choose the last 2, 5, 15 or 60 minutes, and point at the graph to read any moment.

GPU load and memory work for NVIDIA, AMD and Intel on Windows, and for NVIDIA and AMD on Linux. Intel on Linux shows only the name. On a Mac you see the load and the memory in use. On Windows, the Disk column also counts reads that come from memory.

### Replace Task Manager (Windows)

Turn on **Replace Task Manager** in Settings and Ctrl+Shift+Esc opens NeoHtop instead. It's off by default, asks you to confirm, and needs administrator permission.

It changes the Windows registry and adds a small scheduled task, `NeoHtopTaskMgrGuard`, which undoes the change if NeoHtop is deleted. Turning the setting off removes both. If Task Manager ever won't open, run this in an administrator Command Prompt:

```bat
reg delete "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\taskmgr.exe" /v Debugger /f
```

## Startup

<p align="center">
  <img src="egui-app/screenshots/startup.png" alt="The Startup tab: apps that start with Windows, each with a switch" width="860">
</p>

See everything that starts when you sign in to Windows, including Store apps, and switch it on or off. Sort the list by name, by whether it's on, or by who it starts for. It works like Task Manager: the app stays installed, and you can turn it back on at any time. Entries for all users need administrator permission. This tab is on Windows only.

## Disks

<p align="center">
  <img src="egui-app/screenshots/disks-home.png" alt="The Disks tab: three drives with their free space, and buttons to scan a folder, a server or cloud storage" width="860">
</p>

Pick a drive, folder, server or cloud account, and see what fills it as rings or as nested boxes:

<table>
  <tr>
    <td width="50%"><img src="egui-app/screenshots/disks.png" alt="A folder shown as a ring chart, with its largest folders listed beside it"></td>
    <td width="50%"><img src="egui-app/screenshots/treemap.png" alt="The same folder shown as nested boxes"></td>
  </tr>
</table>

- **See where the space went.** Click to zoom in. Go back with the arrow beside the list or the centre of the rings.
- **One drive or all of them.** Scan a drive on its own, or every drive at once in a single view. Drive scans show roughly how long is left.
- **Fast scan (Windows).** For NTFS drives, **Fast scan** reads the drive's file index instead of opening every folder, as WizTree does. It needs administrator permission. On a large, busy drive it took about 20 seconds, where a normal scan took over three minutes.
- **By type.** See how much is videos, photos, music, documents and more, and open a type to list its largest files. It fills in while the scan runs. Sort any list by size or name.
- **Collect, then clean up.** Drag slices or list rows into the collector, then move them to the Trash, delete them for good, or back them up first. Permanent deletion can also overwrite files three times. On SSDs some old data may survive that, so rely on disk encryption for real protection.
- **Hard to break things.** System folders, your home folder and whole drives can't be deleted. App and settings folders come with a warning.
- **Real sizes.** The chart shows the space files actually take. Files that exist only in the cloud count as zero.
- **Stays current.** The chart updates when files change on disk, except in the all-drives view, which updates when you rescan.
- **Servers and cloud storage.** Scan a server over SSH, or cloud storage such as S3, Google Drive and Dropbox through [rclone](https://rclone.org), which NeoHtop can install for you.

<p align="center">
  <img src="egui-app/screenshots/by-type.png" alt="A scanned drive with its files totalled by type: photos, archives, videos, documents and music" width="860">
</p>

### Duplicates

<p align="center">
  <img src="egui-app/screenshots/duplicates.png" alt="The duplicate finder, with sets of identical files and a preview of the selected one" width="860">
</p>

Compare folders, drives, servers and cloud storage to find identical files, whatever they're called. Rules such as `~/Pictures` or `**/Archive/**` protect the copies you always want to keep, and NeoHtop checks that a copy remains before it removes the others.

Files are compared in full. The exceptions are large photos and videos, which are sampled in dozens of spots to save time, and cloud files, which are matched by the checksums the service reports. Turn on **Exact comparison** to read every byte of large photos and videos too.

## Themes and languages

<p align="center">
  <img src="egui-app/screenshots/themes.png" alt="The Processes tab in four themes: Cyberpunk, Nord, GitHub Light and Dracula" width="860">
</p>

Choose from 24 themes in NeoHtop's style, from Catppuccin to Cyberpunk, along with SquirrelDisk's own. Most of the Disks tab is available in 25 languages. The Processes, Performance and Startup tabs, and the newest parts of the Disks tab, are in English only for now.

## Build it yourself

With [Rust](https://rustup.rs) installed, run:

```bash
git clone https://github.com/jt-ito/neohtop.git
cd neohtop/egui-app
cargo run --release
```

The finished program is `egui-app/target/release/neohtop` (`neohtop.exe` on Windows).

On Debian and Ubuntu, install these packages first:

```bash
sudo apt install libasound2-dev libxkbcommon-dev libwayland-dev libx11-dev
```

## Command line

```bash
neohtop <folder>          # open the app and scan a folder
neohtop scan <folder>     # print the largest items without opening a window
```

`scan` takes `--depth`, `--top`, `--json` and `--fresh`. `neohtop --help` explains them.

## Portable mode

On Windows and Linux, create an empty folder named `portable` next to the program. The portable download already has one. NeoHtop then keeps its settings there, along with the rclone it installs and your cloud accounts. To use another folder, set the `SQUIRRELDISK_CONFIG_DIR` environment variable.

## Demo mode

Set the `MARKETING_DEMO` environment variable to fill the app with an invented computer, handy for screenshots. The processes, drives, files and duplicates are all made up, and ending or deleting them does nothing. The server and cloud dialogs can still show names you've saved. In PowerShell, from the `egui-app` folder:

```powershell
$env:MARKETING_DEMO = 1; cargo run --release
```

## What goes over the network

NeoHtop has no ads, telemetry or update checks. It goes online only for things you ask for:

- **Search online:** opens your browser with the program's name, on DuckDuckGo, when you choose it.
- **Cloud storage:** connects to your accounts, and downloads rclone from rclone.org if you ask NeoHtop to install it.
- **SSH scans:** connect to your server and, where possible, place a small helper in `~/.cache/squirreldisk` on it. The helper comes from SquirrelDisk's GitHub releases.

## What's in this repository

- [`egui-app`](egui-app): the app described here
- Everything else is the original [NeoHtop](https://github.com/Abdenasser/neohtop), built with Tauri and Svelte, with a Cyberpunk theme and a few fixes added

## Credits and licence

- [NeoHtop](https://github.com/Abdenasser/neohtop) by Abdenasser: the design, themes and icon ([MIT](LICENSE))
- [SquirrelDisk](https://github.com/adileo/squirreldisk) by adileo: the disk tools this app is built on (AGPL-3.0)
- [Lucide](https://lucide.dev): icons ([ISC](egui-app/src/ui/lucide-LICENSE.txt))

Because it includes SquirrelDisk's code, the app in `egui-app` as a whole is licensed under [AGPL-3.0](egui-app/LICENSE). The original NeoHtop code outside that folder is [MIT](LICENSE).
