# RustDo

A fast, local-first to-do app written in Rust ([egui](https://github.com/emilk/egui)).
It's modeled on Microsoft To Do's workflow, with no account, cloud or telemetry.
Your tasks stay on your device.

<a href="https://apps.microsoft.com/detail/9PK0DF0QBWWM"><img src="https://get.microsoft.com/images/en-us%20dark.svg" alt="Get it from Microsoft" height="48"></a>

> 📱 **RustDo is coming to Google Play: Android testers wanted!** Google needs 12 testers
> for 14 days before a new app can go public. Two steps, two minutes:
> **[rustdo.app/play.html](https://rustdo.app/play.html)**. See [Android on Google Play
> (early access)](#android-on-google-play-early-access).

In English, German, Spanish and French (Settings › Language; Automatic follows your device).

One codebase runs on three platforms:

| Platform | How to get it | Where your tasks live |
|---|---|---|
| **Windows** | [Get it from the Microsoft Store](https://apps.microsoft.com/detail/9PK0DF0QBWWM) (recommended: no security warning, updates through the Store), or `RustDo-<version>-setup.exe` from [Releases](https://github.com/metman2013/RustDo/releases). It installs for your user only and doesn't need admin rights. A portable `.exe` is also attached. | `Documents\RustDo\tasks.json` |
| **Linux** | From [Releases](https://github.com/metman2013/RustDo/releases): install `rustdo_<version>_amd64.deb` on Ubuntu/Debian/Mint (once: from then on it [updates through Update Manager](#linux-updates-through-update-manager)) or `rustdo-<version>-1.x86_64.rpm` on Fedora/openSUSE. Raspberry Pi and other ARM64 computers have the same downloads with `arm64`/`aarch64` in the name. On any distro: `RustDo-<version>-x86_64.AppImage` (`chmod +x` it, then run it), or unpack `RustDo-<version>-linux-x86_64.tar.gz` and run `sh install.sh` (just you) or `sudo sh install.sh` (everyone). Needs GTK 3, which desktop installs have. | `~/Documents/RustDo/tasks.json` |
| **Android** | **Google Play (early access):** [become a tester](https://rustdo.app/play.html), updates through Play. Or `RustDo-<version>.apk` from [Releases](https://github.com/metman2013/RustDo/releases): allow "Install unknown apps" for your browser when Android asks; it updates itself from GitHub. | The app's private storage |
| **Web (PWA)** | Open **https://rustdo.app**, then choose **Install app** (desktop Chrome/Edge) or **Add to Home screen** (phones). It works offline. | The browser's local storage for that site |

Each device keeps its own task list, unless you turn on **Sync my devices** or share a list
(see [Sync and family sharing](#sync-and-family-sharing-rustdo-hub)).

## Android on Google Play (early access)

RustDo is in **closed testing** on Google Play. Google asks new apps for **12 testers who
stay opted in for 14 days** before they can be published for everyone, so every tester
helps.

1. **Join the tester group** with the Google account you use on your Android phone:
   [groups.google.com/g/rustdo-testers](https://groups.google.com/g/rustdo-testers)
2. **Opt in and install:**
   [play.google.com/apps/testing/io.github.metman2013.rustdo](https://play.google.com/apps/testing/io.github.metman2013.rustdo),
   then **Download it on Google Play**. Keep it installed for at least 14 days.

Both steps, with tips, are on **[rustdo.app/play.html](https://rustdo.app/play.html)**.

- **"App not available"?** Join the group first, with the same Google account as your Play
  Store, then wait a few minutes and open the opt-in link again.
- **Switching from the GitHub APK:** back up first (**⚙ › Backups**), uninstall the APK,
  install from Google Play, then restore. Android won't install the Play version over the
  APK because they're signed differently. If a shared list or sync isn't connected after
  restoring, open its share or sync link again.
- **Updates** come from Google Play: each RustDo release goes to the test track
  automatically and reaches testers after Google's review. The Play version doesn't check
  GitHub for updates.
- **Feedback:** open an [issue](https://github.com/metman2013/RustDo/issues) or post on the
  Discord. Requires Android 7 or later, 64-bit (arm64).
- Nothing extra is collected in the Play version: see the
  [privacy policy](https://rustdo.app/privacy.html).

**Community:** join the RustDo Discord at **https://discord.gg/HtEFHsP4TK** for questions, ideas
and bug reports. In the app, it's under **⚙ → Join the RustDo Discord**.

## For the household

Share several lists at once with the people you live with (**⚙ › Sync & sharing › Start a
household**), and:

- **Chores lists**: who does it, several people on one chore, **Take turns**, who did how many
  (**Who does what**), and who's **away**.
- **Shopping lists**: sorted by aisle, with quantities, a basket and **Buy again**.
- **Week**: the next seven days for all lists or one; drag a task to another day.
- RustDo tells you when someone gives you a chore, and can send a summary each morning
  (**⚙ › Reminders**).

## Notifications

Give a task a reminder (🔔 **Remind me** in its details) and RustDo notifies you at that
time. Turn them off under **⚙ → Notify me about reminders**.

| Platform | When you're notified |
|---|---|
| **Windows** | **Always, even after you close RustDo.** The background companion (`rustdo.exe --companion`, the same program that keeps [sticky notes](#on-the-desktop-windows-and-linux) on the desktop) shows a Windows notification at the reminder time. It starts with RustDo, and the installed version also starts it when you sign in to Windows (even with the tray icon turned off, it then runs quietly for reminders). Turning notifications and background notes off stops it; uninstalling removes it. |
| **Linux** | While RustDo is running (minimized is fine). |
| **Web** | While the app is open, after you click **Allow notifications** in ⚙. Browsers can't notify for a closed web page. |
| **Android** | **Always, even when RustDo is closed** and after the phone restarts. Android asks once to allow notifications; allow **Alarms & reminders** too for reminders exactly on time. |

## Backups

Everything is under **⚙ → Backups**.

| | Windows | Android | Web |
|---|---|---|---|
| Automatic daily backup | `Documents\RustDo\Backups\RustDo-backup-<date>.json`, last 14 days | In the app's storage, last 14 days (removed if you uninstall) | In the browser, last 7 days |
| Extra backup folder | **Also back up to a folder…** (e.g. OneDrive or a USB stick) | — | — |
| Manual export | **Export backup…** saves a `.json` wherever you choose, and the next export starts in the same folder | **Copy backup to clipboard**, then paste it into a note or email | **Export backup…** downloads a `.json` file. After 30 days without one, a banner offers to export |
| Restore | **Restore from backup…**, or drop the file on the window | **Restore from pasted backup…** | **Restore from backup…** |

The automatic backup is written when the app starts, then at most every 5 minutes
while you make changes. Restoring replaces all tasks and lists, after saving your
current ones to `Backups\RustDo-before-restore-<time>.json`. A backup file is the same
JSON as `tasks.json`, so it also works as a way to move your tasks to another device:
export on one, restore on the other.

## Sticky notes

**Web app and Android:** open **Sticky notes** for a wall of notes: drag a note by its top
bar, resize it from the corner, and **Tidy up** to line them up. On a phone-sized screen the
wall becomes a column of notes. The web app keeps notes in the browser (**Back up notes… /
Restore notes…** download and open a notes file); Android keeps them in `notes.json` on the
phone, in the daily backups, and **Back up notes** copies them to the clipboard (paste them
back with **Restore from pasted backup**). Both include notes in the full backup.

### On the desktop (Windows and Linux)

Put notes on your desktop, like Microsoft's Sticky Notes. Open **Desktop notes → Sticky
notes** in the sidebar and click **+ New note**. Each note is its own small window:

- Drag the top bar to move it and the bottom-right corner to resize it. **+** adds another note.
- The **🎨** menu sets the note colour (ready-made colours or any colour), the text size, and
  the text colour. Text colour is automatic by default: dark on light notes, light on dark ones.
- **Keep on top** keeps a note above other windows. **✖** hides a note; show it again from the
  Sticky notes page.

With **Settings › Background › Keep sticky notes running in the background** (on by default),
notes stay on the desktop after you close RustDo. A RustDo tray icon (Windows: by the clock;
Linux: in the panel's tray, which GNOME shows with the AppIndicator extension) keeps them
running: click it to open RustDo, or right-click it for New sticky note, Show / Hide all
notes and Quit. It's the same program started as `rustdo.exe --companion`, and it starts at
sign-in unless you untick **Start with Windows** (Linux: **Start when I sign in**). On
Windows it also delivers reminder notifications. Without it, notes show only while RustDo is
open.

Notes reopen where you left them.
They are saved in `notes.json` next to `tasks.json` and are never synced to a RustDo Hub
or shared.

Backups: each day's automatic backup also writes `Backups\RustDo-notes-<date>.json` (last
14 days, and to your extra backup folder if set). **Export backup** includes the notes and
**Restore from backup** brings them back (after saving a copy of your current notes). To back
up or restore only notes, use **Back up notes… / Restore notes…** on the Sticky notes page or
in Settings › Backups; restoring notes merges them with the ones you have.

## Sync and family sharing (RustDo Hub)

You run a tiny **RustDo Hub** yourself: a Windows exe, a Docker container on a NAS, home
server or Raspberry Pi (optionally behind your own HTTPS subdomain), or a **Home Assistant
app** (add this repository in Home Assistant's app store). No cloud.

- **Sync my devices:** your lists, tasks, sticky notes and settings stay the same on all
  your devices, including the web app (which needs the hub on `https://`). Settings ›
  Sync my devices; the first device gets a sync key for the others.
- **Family sharing:** share a list (groceries, chores, packing) with people at home. A
  shared list has its own code, separate from your sync key.
- **Home Assistant to-do lists:** the RustDo integration (HACS) shows your lists on
  dashboards, for voice and in automations. See [RustDo in Home Assistant](docs/home-assistant.md).

```bash
docker run -d --name rustdo-hub --init --restart unless-stopped -p 7979:7979 -v rustdo-hub-data:/data ghcr.io/metman2013/rustdo-hub:latest
```

Then in RustDo: right-click a list (long-press on a phone) → **👥 Share list…** → enter
the hub's address → you get a code like `K7QM-2XPD`. Others choose **⚙ → Family sharing →
Join a shared list…** and enter the code. Shared lists sync every 30 seconds, and My Day
stays personal. Works in every RustDo app, including the web app (with the hub on `https://`).

Full guide, including the Windows exe and using it away from home: [docs/hub.md](docs/hub.md).

## Updates

- **Windows and the Android APK** check this repository's latest GitHub Release at most once a day.
  (The Microsoft Store and Google Play versions are updated by their stores instead.)
  When there's a newer version, a banner offers **Update now**:
  - **Windows**: **Update & restart** downloads the new installer and runs it silently, with no
    wizard and no clicks. RustDo closes, updates and reopens on its own in a few seconds.
    Your tasks are kept. The setup wizard is only used for the first install.
  - **Windows auto-update** (installed version, on by default): each time RustDo opens it
    checks for a new version and, if there is one, updates itself the same silent way. It
    waits if you've started typing a new task, and only acts right after launch; otherwise you
    get the banner. Turn it off under **⚙ → Install updates automatically**. The portable exe
    never updates itself.
  - **Android (APK)** downloads the new version and asks Android to install it over the old one.
- **Linux (.deb)** updates through the system: see below.
- To turn the check off, or check right away, use the **⚙** menu. The check is an anonymous
  request to GitHub's public API. No task data is sent. The only other network traffic is
  to your own [RustDo Hub](#sync-and-family-sharing-rustdo-hub), and only if you share a list.
- **Web** updates itself. Each published build gets a new service-worker cache, and open
  copies reload into the new version.

### Linux updates through Update Manager

Since 0.7.5 the `.deb` adds RustDo's package repository (`https://rustdo.app/apt`, signed),
so new versions arrive with your other updates in Linux Mint's **Update Manager**, Ubuntu's
**Software Updater**, or `sudo apt update && sudo apt upgrade` on Debian and Raspberry Pi OS
(amd64 and arm64).

Install it once from a terminal in the folder you downloaded it to:

```bash
sudo apt install ./rustdo_<version>_amd64.deb
```

(Double-clicking the file usually works too; if Mint's installer window just flashes and
closes, use the command above, which also shows any error.)

The package installs `/etc/apt/sources.list.d/rustdo.sources` and the repository's public
key, `/usr/share/keyrings/rustdo-archive-keyring.gpg` (fingerprint
`D791 EA74 BFDB FC38 1199 CFA4 81AB 5173 2EB1 003E`). Uninstalling RustDo removes both.
The `.rpm`, AppImage and `.tar.gz` don't update themselves; download the new version from
Releases.

## Features

| Microsoft To Do | RustDo |
|---|---|
| My Day (resets every day) | ✅ `☀ My Day`. Tasks added to it drop out automatically the next day. |
| Important | ✅ Star any task |
| Planned | ✅ Grouped into Earlier / Today / Tomorrow / Next 7 days / Later |
| All, Completed | ✅ |
| Custom lists | ✅ Create, rename (double-click or right-click), delete |
| Steps (subtasks) | ✅ Add them right after a task ("Subtasks for …"), in the task's details, or from the list. Show them under the task with ▸, tick them off there. Progress shows as "1 of 3 subtasks". |
| Due dates | ✅ Today / Tomorrow / Next week presets, plus a date picker. Overdue tasks show in red. |
| Reminders | ✅ System notifications (see [Notifications](#notifications)), plus an in-app popup with Complete / Open / Snooze (10 min, 1 h, tomorrow). |
| Repeat | ✅ Daily, weekdays, weekly, monthly, yearly. Completing a task schedules the next one. |
| Notes | ✅ |
| Search | ✅ Searches titles, notes and subtasks |
| Sort | ✅ Newest, due date, A–Z, importance |
| Light / dark theme | ✅ System / light / dark (button next to the logo) |
| Undo delete | ✅ |
| Bring your tasks over | ✅ Import from Microsoft To Do (see below) |
| Sticky Notes | ✅ Desktop windows on Windows and Linux, a notes wall in the web app and on Android (see [Sticky notes](#sticky-notes)) |

### Keyboard shortcuts

| Key | Action |
|---|---|
| `Ctrl+N` | New task |
| `Ctrl+F` | Search |
| `Enter` | Save the task or subtask you're typing |
| `Del` | Delete the selected task (you can undo) |
| `Esc` | Clear the search, or close the details pane |

Right-click a task (long-press on a phone) for quick actions: My Day, importance,
complete, delete.

On a touch screen, pull the task list down and let go to refresh. In the web app this
reloads, which also picks up a newly published version. On Android and desktop it re-reads
your tasks and checks for updates.

Narrow windows and phones get a one-column layout: tap ☰ for your lists, tap a task for
its details, and use **< Back** to return.

## Importing from Microsoft To Do

Microsoft To Do has no export button. RustDo reads your tasks through Microsoft's own
Graph API instead, which keeps lists, steps, notes, due dates, reminders, repeats,
importance and completed tasks.

**Easiest: sign in.** Click **⬇ Import from Microsoft To Do…** in the menu, then **Sign in
with Microsoft**. On Windows, Linux and Android, RustDo shows a short code: open the page
it shows, enter the code and sign in with the account you use for To Do. The web app goes
to Microsoft's sign-in page and comes back. RustDo then reads all your lists and shows
what it will import. It only asks for read access (`Tasks.Read`), changes nothing in To
Do, and doesn't keep the sign-in. Personal (Outlook.com) and work or school accounts work.
Work accounts may need an administrator to allow the app.

**Or with an export file:**

**1. Export.** In PowerShell, from this folder, run:

```bash
powershell -ExecutionPolicy Bypass -File .\tools\Export-MicrosoftToDo.ps1
```

The script installs Microsoft's `Microsoft.Graph.Authentication` module for your user
account if needed. It then asks you to sign in to Microsoft and writes
`mstodo-export.json` to your Desktop. It only asks for the read-only `Tasks.Read`
permission and changes nothing in your account.

- Personal account (outlook.com, hotmail, live) and sign-in fails? Add `-TenantId consumers`.
- No sign-in window appears? Add `-UseDeviceCode` and sign in with the code at microsoft.com/devicelogin.

**2. Import.** In RustDo (Windows or web), click **Import from Microsoft To Do…** at the
bottom of the sidebar, or drag the file onto the window. A preview shows what will be added
before anything changes. The Android app doesn't import files yet; use the web app on your
phone if you need your tasks there.

- Your built-in "Tasks" list goes into RustDo's Tasks list. Lists with the same name are merged.
- Completed tasks are left out unless you tick the box.
- Importing the same file again skips tasks you already imported. This is safe to repeat.
- Your current data is backed up to `Backups\RustDo-before-import-<time>.json` first.
- Reminders that are already in the past won't pop up.

**Other import sources:**

- **Graph Explorer.** At developer.microsoft.com/graph/graph-explorer, sign in and run
  `GET https://graph.microsoft.com/v1.0/me/todo/lists/{list-id}/tasks?$expand=checklistItems`.
  Save the response as `<List name>.json` and import it. The list is named after the file.
- **Classic Outlook CSV.** Use *File → Open & Export → Import/Export → Export to a file →
  CSV*, then pick a Tasks folder. RustDo needs the English column names. The list is named
  after the file, and `Tasks.csv` goes into the Tasks list.

What doesn't carry over: My Day (Microsoft doesn't expose it), file attachments, and
shared-list membership. Unusual repeats, like every 2 weeks or several days a week,
become the nearest simple repeat. The preview lists each one.

## Releasing a new version

GitHub Actions ([.github/workflows/build.yml](.github/workflows/build.yml)) builds everything.
Each push to `main` runs the tests and all builds, and publishes the web app.

To release:

1. Set the new version for every platform: `.\tools\set-version.ps1 0.2.0`.
2. Add a `## 0.2.0 - <date>` section to [CHANGELOG.md](CHANGELOG.md), written for people who
   use RustDo. The app shows it in **What's new** after the update, and the GitHub Release
   uses it as its notes. A test fails if the current version has no entry.
3. Get it onto `main`: merge a pull request, or commit and push.

That's it. When `main` has a version that hasn't been released yet, the workflow creates the
`v0.2.0` tag and a GitHub Release, and attaches:
- the Windows installer and portable exe
- the Linux packages
- the APK
- the RustDo Hub exe

It also publishes the Hub's Docker image as `:0.2.0` and `:latest`, and, if the
`DISCORD_WEBHOOK_URL` repository secret is set, posts "RustDo 0.2.0 is out" with the
release notes to that Discord channel. Nothing is released
unless every build succeeds. Installed copies pick the release up through their update
check. Pushing a `v0.2.0` tag yourself also works.

### One-time setup

- **Web hosting:** the app is served from GitHub Pages at **https://rustdo.app**. The
  domain's DNS is at Cloudflare. See [docs/hosting.md](docs/hosting.md) for the exact
  settings.
- **apt repository signing (Linux updates):** the repository on rustdo.app/apt is signed
  with an OpenPGP key. Its public half is `assets/apt/rustdo-archive-keyring.gpg` (shipped in
  the .deb); the private half is the repository secret `APT_SIGNING_KEY` (armored, no
  passphrase). CI refuses to publish if the two don't match. Never replace the key casually:
  every installed RustDo trusts only this one.
- **Android signing:** Android only installs an update if it's signed with the same key as
  the installed app. Create a key once, and keep the file and password somewhere safe. If
  you lose them, users must uninstall before the next update.

  ```bash
  keytool -genkeypair -keystore rustdo-release.jks -alias rustdo -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=metman2013"
  ```

  `keytool` comes with any Java JDK, for example `winget install Microsoft.OpenJDK.21`.
  Then add two repository secrets under *Settings → Secrets and variables → Actions*:
  `ANDROID_KEYSTORE_BASE64` with the file's base64 (`[Convert]::ToBase64String([IO.File]::ReadAllBytes("rustdo-release.jks"))`)
  and `ANDROID_KEYSTORE_PASSWORD`. Until those secrets exist, CI signs with a throwaway key.
  That APK installs fine, but later builds can't update it.
- **Windows SmartScreen:** the installer isn't code-signed, so Windows shows *"Windows
  protected your PC"* the first time. Click **More info → Run anyway**. Removing the warning
  requires a code-signing certificate, a paid service.

## Build locally

You need Rust (<https://rustup.rs>). On Windows, either toolchain works:

- **MSVC** (default): needs the Visual Studio C++ Build Tools.
- **GNU**: needs a full MinGW-w64 on `PATH`, for example `winget install BrechtSanders.WinLibs.POSIX.UCRT`.
  Rust's bundled `dlltool` can't run without `as.exe`.

| Target | Command |
|---|---|
| Desktop app | `cargo run --release` |
| Tests | `cargo test` |
| Release exe with no personal paths embedded | `tools\build-release.ps1` |
| Windows installer | `iscc /DAppVersion=0.1.0 installer\rustdo.iss`, with [Inno Setup 6](https://jrsoftware.org/isinfo.php) |
| Web app into `dist/` | `tools\build-web.ps1`, which needs `rustup target add wasm32-unknown-unknown` and `cargo install wasm-bindgen-cli` at the version in Cargo.lock |
| Serve the web app locally | `tools\serve-web.ps1`, then open http://localhost:8765 |
| Android APK and App Bundle | In `android/`: `cargo ndk -t arm64-v8a --platform 24 -o app/src/main/jniLibs build --release`, then `gradle assembleRelease bundleRelease`. Needs the Android SDK and NDK, JDK 17 and `cargo install cargo-ndk` (CI does this for you) |
| Regenerate icons | `tools\make-icons.ps1` |

By default Rust embeds source paths that include your Windows user folder in binaries.
`build-release.ps1` and `build-web.ps1` rewrite those paths to neutral names.

## Microsoft Store

RustDo is packaged for the Microsoft Store as an MSIX (`installer/msix/AppxManifest.xml`,
built by `tools/build-msix.ps1` in the `store` CI job). The Store signs the package, so a
Store install shows no SmartScreen warning. The Store copy:

- doesn't check for or install updates itself (the Store does);
- starts the background companion at sign-in through the package's startup task (Settings ›
  Background › Start with Windows turns it on and off) instead of the registry;
- keeps tasks and notes in `Documents\RustDo`, the same place as the installer version.

**Publishing a version:** every CI run uploads the package as the **store** artifact. Download
`RustDo-<version>.msix` from the run on `main`, then in Partner Center open the app, create a
submission, and upload it under **Packages**. The package identity (`KoebleEffect.RustDo`, publisher
KoebleEffect) comes from Partner Center › Product management › Product identity and is kept
in `tools/build-msix.ps1`. The listing text is drafted in
[docs/store-listing.md](docs/store-listing.md). The listing's privacy policy URL is
https://rustdo.app/privacy.html.

## Requirements and troubleshooting

- **Windows 10 or 11** (64-bit). Windows 7 and 8 aren't supported: current Rust programs
  don't run there, and the installer says so. No Visual C++ Redistributable is needed.
- **Linux**: any recent 64-bit distribution with X11 or Wayland.
- **Graphics (Windows)**: RustDo tries, in order, the graphics card (Direct3D 12, Vulkan or
  OpenGL 3.3+), OpenGL, and finally Windows' own software renderer (Direct3D 12 WARP), which
  needs no graphics driver, so it also opens in virtual machines and over Remote Desktop.
  Whichever worked is tried first next time. To pick one yourself, set the environment
  variable `RUSTDO_RENDERER` to `gpu`, `opengl` or `software` (or start RustDo with
  `--software`). The log says which one was used.
- **Graphics (Linux)**: RustDo draws with OpenGL; in a VM or remote session without 3D,
  Mesa's software OpenGL (llvmpipe, in every distribution) does the job.
- **Last resort on Windows (Mesa)**: if even the software renderer fails, Mesa's software
  OpenGL works: from [mesa-dist-win](https://github.com/pal1000/mesa-dist-win/releases)
  (the `release-msvc` archive), copy `x64\opengl32.dll` and `x64\libgallium_wgl.dll` into
  RustDo's folder (`%LOCALAPPDATA%\Programs\RustDo` for the installed version), and set the
  user environment variables `GALLIUM_DRIVER=llvmpipe` (without it Mesa may try its
  Direct3D 12 driver, which fails the same way) and `RUSTDO_RENDERER=opengl`. Thanks to the
  Proxmox user who worked this out.

**Logs.** Each start and any problem are written to `rustdo.log` (and `companion.log` for
the background companion) in `%LOCALAPPDATA%\RustDo\logs` on Windows or
`~/.local/share/rustdo/logs` on Linux. If RustDo has to close because of an error, it shows
a message saying so. **Settings › Help › Copy diagnostic info** copies the version, system
details and the end of the logs, ready to paste into a report.

## Your data

| | |
|---|---|
| Location | `Documents\RustDo\tasks.json` on Windows (`~/Documents/RustDo/` on macOS and Linux). If Documents is synced to OneDrive, so is RustDo. Uninstalling doesn't delete it. Version 0.1 used `%APPDATA%\RustDo\data`; that data is moved automatically, and the old file is kept as `tasks.json.moved-to-Documents`. |
| Override | Set the `RUSTDO_DATA` environment variable to a file path |
| Backup | `tasks.json.bak` holds the last copy that loaded successfully. See [Backups](#backups) for the daily backups. |
| Safety | Saves are atomic (write to a temp file, then rename). If the file is damaged, it's renamed to `tasks.corrupt-<timestamp>.json` and never overwritten. |

To sync between PCs, point `RUSTDO_DATA` at a file in OneDrive, Dropbox or Syncthing.
Only run the app on one machine at a time.

## Known limitations

- Linux and web notifications need the app running; see [Notifications](#notifications).
- Only shared lists sync between devices, through a [RustDo Hub](docs/hub.md); the web
  app can't use a hub.
- **Android** is the newest platform and in [early access on Google Play](#android-on-google-play-early-access):
  reports from testers are very welcome. TalkBack (the screen reader) doesn't work with it
  yet; see the [accessibility statement](https://rustdo.app/accessibility.html).
- The export script hasn't been tested against every kind of Microsoft account
  (work, school and personal accounts sign in differently). If it fails, use the Graph Explorer route.

## Project layout

```
src/main.rs        desktop entry point
src/lib.rs         web (wasm) and Android entry points
src/app.rs         egui UI, with wide and phone layouts
src/model.rs       data model + rules (My Day, recurrence, reminders), with tests
src/storage.rs     saving: JSON file (desktop/Android) or browser storage (web)
src/import.rs      Microsoft To Do (Graph JSON) and Outlook CSV import, with tests
src/update.rs      GitHub Releases update check
src/platform.rs    Android hooks (data folder, on-screen keyboard)
src/sync.rs        family sharing: syncing shared lists with a RustDo Hub, with tests
hub/               RustDo Hub server (Windows exe / Docker image), its own workspace
android/           APK wrapper crate, launcher icons
web/               PWA page, manifest, service worker, icons
installer/         Inno Setup script for the Windows installer
tools/             build, export and icon scripts
```
