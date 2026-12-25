<p align="center">
  <img src="assets/icon/neohtop-512.png" width="112" alt="NeoHtop ghost">
</p>

<h1 align="center">NeoHtop</h1>

<p align="center">
  See what your computer is doing, and what's filling it up.<br>
  A system monitor and disk cleaner in one native app, written in Rust.
</p>

<p align="center">
  <img src="screenshots/processes.png" alt="The Processes tab: a searchable process table above CPU, memory, GPU, storage, system and network cards" width="860">
</p>

This version of NeoHtop is built entirely with [egui](https://github.com/emilk/egui), with no web view. It brings together the look of [NeoHtop](https://github.com/Abdenasser/neohtop) and the disk tools of [SquirrelDisk](https://github.com/adileo/squirreldisk).

## Processes

- **Find it fast.** Search by name or PID, filter by status, and sort by CPU, memory, run time and more. Pinned processes stay at the top.
- **Look closer.** The info button shows a process's parent, executable and full command line, with a button to copy the path.
- **End it safely.** Ending a process takes a second click, and NeoHtop first checks that it's still the same process.
- **The whole machine at a glance.** Cards for CPU (per core), memory, GPU, storage, uptime and network, most with a short history. GPU readings need an NVIDIA card, on Windows or Linux.
- **Your pace.** Refresh every 1, 1.5 or 3 seconds, or pause.

### Replace Task Manager (Windows)

Turn on **Replace Task Manager** in Settings and Ctrl+Shift+Esc opens NeoHtop instead. It's off by default, asks you to confirm, and needs administrator permission.

It changes the Windows registry and adds a small scheduled task, `NeoHtopTaskMgrGuard`, which undoes the change if NeoHtop is deleted. Turning the setting off removes both. If Task Manager ever won't open, run this in an administrator Command Prompt:

```bat
reg delete "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\taskmgr.exe" /v Debugger /f
```

## Disks

<p align="center">
  <img src="screenshots/disks.png" alt="A scanned folder shown as a ring chart, with its largest folders listed beside it" width="860">
</p>

- **See where the space went.** Scan a drive or folder and explore it as rings or as nested boxes (treemap). Click to zoom in, and click the centre of the rings to go back.
- **Collect, then clean up.** Drag slices or list rows into the collector, then move them to the Trash, delete them for good, or back them up first. Permanent deletion can also overwrite files three times. On SSDs some old data may survive that, so rely on disk encryption for real protection.
- **Hard to break things.** System folders, your home folder and whole drives can't be deleted. App and settings folders come with a warning.
- **Real sizes.** The chart shows the space files actually take. Files that exist only in the cloud count as zero.
- **Stays current.** The chart updates when files change on disk.
- **Servers and cloud storage.** Scan a server over SSH, or cloud storage such as S3, Google Drive and Dropbox through [rclone](https://rclone.org), which NeoHtop can install for you.

### Duplicates

<p align="center">
  <img src="screenshots/duplicates.png" alt="The duplicate finder, with sets of identical files and a preview of the selected one" width="860">
</p>

Compare folders, drives, servers and cloud storage to find identical files, whatever they're called. Rules such as `~/Pictures` or `**/Archive/**` protect the copies you always want to keep, and NeoHtop checks that a copy remains before it removes the others.

Big files are compared by sampling them. Turn on **Exact comparison** to read every byte.

## Themes and languages

All 24 NeoHtop themes are here, from Catppuccin to Cyberpunk, along with SquirrelDisk's own. Most of the Disks tab is available in 25 languages. The Processes tab is in English only for now.

## Build and run

There are no ready-made downloads of this version yet. With [Rust](https://rustup.rs) installed, run this from the `egui-app` folder:

```bash
cargo run --release
```

The finished program is `target/release/neohtop` (`neohtop.exe` on Windows). It doesn't update itself.

On Debian and Ubuntu, install these packages first:

```bash
sudo apt install libasound2-dev libxkbcommon-dev libwayland-dev libx11-dev
```

So far it has mainly been tested on Windows 11. The code also targets macOS and Linux, but this version hasn't been tested there.

## Command line

```bash
neohtop <folder>          # open the app and scan a folder
neohtop scan <folder>     # print the largest items without opening a window
```

`scan` takes `--depth`, `--top`, `--json` and `--fresh`. `neohtop --help` explains them.

## Portable mode

On Windows and Linux, create an empty folder named `portable` next to the program. NeoHtop then keeps its settings there, along with the rclone it installs and your cloud accounts. To use another folder, set the `SQUIRRELDISK_CONFIG_DIR` environment variable.

## What goes over the network

NeoHtop has no ads, telemetry or update checks. It goes online only for things you ask for:

- **Cloud storage:** connects to your accounts, and downloads rclone from rclone.org if you ask NeoHtop to install it.
- **SSH scans:** connect to your server and, where possible, place a small helper in `~/.cache/squirreldisk` on it. The helper comes from SquirrelDisk's GitHub releases.

## Credits and licence

- [NeoHtop](https://github.com/Abdenasser/neohtop) by Abdenasser: the design, themes and icon ([MIT](../LICENSE))
- [SquirrelDisk](https://github.com/adileo/squirreldisk) by adileo: the disk tools this app is built on (AGPL-3.0)
- [Lucide](https://lucide.dev): icons ([ISC](src/ui/lucide-LICENSE.txt))

Because it includes SquirrelDisk's code, this app as a whole is licensed under [AGPL-3.0](LICENSE).
