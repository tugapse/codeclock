# codeclock

codeclock measures how long you really spend coding on each project. It runs in the background and counts only while your editor has focus, the screen is unlocked, and you have used the keyboard or mouse in the last 5 minutes, so browsing, meetings and coffee breaks never inflate the numbers.

It does not depend on any editor or desktop: it is a small standalone Rust program for Linux and Windows, with an optional tray icon, a local history dashboard and optional syncing between your machines.

![The history dashboard, week view](docs/images/week.png)

**[Try the dashboard with sample data](https://tugapse.github.io/codeclock/)**: it runs in your browser, and edits stay on the page.

## How time is counted

- **Only real editor work counts.** Time in a browser, a terminal, or the app you are testing does not count, even if the editor is open behind it. The exception is a quick look away: coming back to the same project in the same editor within 2 minutes carries the block on, and those minutes count.
- **Short pauses count.** Stopping to read or think for a few minutes is part of the work.
- **Long pauses are taken off completely.** Once you have been idle for 5 minutes (configurable), the whole pause is removed, not just the part after the limit. The block ends at your last input.
- **A locked screen or a suspended machine never counts.**
- **One project at a time.** Switching to another project's window closes the current block and starts a new one, from the moment you switched. A passing look at another project's editor (less than 10 seconds, an Alt+Tab through it) does not switch: it counts for the project you were working on.
- **Sessions.** Coming back to a project within 30 minutes, on the same day, continues its session, even if you worked on other projects in between. You can switch back and forth between two projects all afternoon: the dashboard shows one line per project's session, and every second still counts for one project only.

## Supported systems

| Desktop | Status |
| --- | --- |
| GNOME 45 and later, Wayland or X11 | Supported (through a GNOME Shell extension; log out and back in once) |
| KDE Plasma 5 and 6, Wayland or X11 | Supported (through a KWin script) |
| Other X11 desktops and window managers | Supported; idle time depends on the desktop |
| Windows 10 and 11 | Supported |
| Sway, Hyprland, macOS | Not yet |

Each desktop has its own small caveats (tray icons, idle time, lockers, editor flags): see [Desktops and systems](docs/desktops.md). All guides are in [docs/](docs/README.md).

## Install

Download the Linux binary from the [releases](https://github.com/tugapse/codeclock/releases) (needs glibc 2.39 or newer), or build it:

```sh
cargo build --release                       # Rust 1.88 or newer; SQLite is bundled
install -m 755 target/release/codeclock ~/.local/bin/codeclock
codeclock init-config        # writes ~/.config/codeclock/config.toml with the defaults
codeclock install-service    # systemd user service, starts with the graphical session
```

On Windows, build it the same way (with the MSVC toolchain) and install it with cargo, which puts it on your `PATH`:

```powershell
cargo install --path .       # into ~\.cargo\bin; Quit codeclock from its icon before reinstalling
codeclock init-config        # writes %APPDATA%\codeclock\config.toml with the defaults
codeclock install-service    # starts at every sign-in (HKCU\...\Run), and now, in the background
```

Your projects are probably not in `~/Code` on Windows: set `project_roots` in the config (for example `["C:/Code"]`).

Check that it sees your editor. Focus a VS Code window, then from another window run:

```sh
sleep 3; codeclock status    # gives you 3 seconds to switch back to the editor
```

It needs systemd (logind) and a D-Bus session. If something is missing, see [Troubleshooting](docs/troubleshooting.md).

**Upgrading from playtime:** codeclock used to be called playtime. Install the `codeclock` binary and run `codeclock install-service`: the first run stops the old service and moves your config, database and sync clone to the new folders. Then delete `~/.local/bin/playtime`.

## Usage

```sh
codeclock report             # today, per project
codeclock report --week      # since Monday
codeclock report --all       # all time
codeclock status             # what it sees now: window, editor, project, idle time, lock
codeclock open               # open the history dashboard in the browser
codeclock sync               # sync with your other machines now
codeclock run                # the tracker itself, with the tray icon (the service starts it for you)
```

Running `codeclock` with no command shows the help.

The tray icon shows the current project, today's time and the project's all-time total in its tooltip and menu.

## History dashboard

The service serves a dashboard at <http://127.0.0.1:8417>. Open it with `codeclock open` or "Open history" in the tray icon's menu.

- **Periods:** day, week, month, year or all time, with ‹ › (or the arrow keys) to move between them. Click a bar to open that day or month.
- **Projects and machines:** totals and share for the period. Click a project to show only that one; pick a machine to see only its time.
- **Blocks:** in day and week views, the blocks of a session are grouped in one line, with its time span and the sum of its blocks. Open a group to see its blocks: every block can be edited (start, end, project) or deleted. A block moved to another project leaves its session. The block being counted right now cannot be changed until it ends, and edits that would overlap another block of the same project are refused.
- **Export:**
  - **CSV:** every block of the period on screen, clipped to it, so the durations add up to the totals shown.
  - **Markdown:** a report of what is on screen, with the project and machine filters applied: the totals, the projects, the time per hour, day or month, and in day and week views the blocks.
  - **HTML page:** the same report as a single file with the chart. It works offline, follows the light or dark setting, and prints cleanly.

| Day view with its blocks | Year view, dark mode | On a phone |
| --- | --- | --- |
| ![Day view](docs/images/day.png) | ![Year view in dark mode](docs/images/year-dark.png) | ![Week view on a phone](docs/images/phone.png) |

The screenshots use sample data.

Only this machine can reach the dashboard: it listens on 127.0.0.1, rejects requests for any other host name, and only accepts changes sent by its own page. Set `dashboard_port = 0` to turn it off.

## Syncing between machines

```sh
gh repo create codeclock-data --private          # once, from any machine
codeclock sync init https://github.com/you/codeclock-data.git
systemctl --user restart codeclock
```

Run `codeclock sync init` on every machine. Each one counts locally and syncs through the private repository when the service starts, every 15 minutes, when it stops, and when you open the dashboard. Projects are named after their git repository, so the same project counts as one everywhere, whatever its folder is called. The repository's front page (`README.md`) shows this week's report for all your machines, with every past week under `reports/`. Details and caveats: [Syncing between machines](docs/sync.md).

## Configuration

`~/.config/codeclock/config.toml` (on Windows `%APPDATA%\codeclock\config.toml`). Every key is optional; missing keys keep their default.

```toml
idle_timeout_secs = 300      # a pause this long or longer stops counting, all of it
sample_secs = 5              # how often the focused window is checked
min_switch_secs = 10         # focus on another project shorter than this does not switch to it
session_gap_secs = 1800      # coming back to a project within this long continues its session
project_roots = ["~/Code"]   # every direct subfolder is a project
dashboard_port = 8417        # history dashboard on 127.0.0.1; 0 turns it off

[[editors]]
name = "VS Code"
window_classes = ["code", "Code", "code_code", "code-url-handler"]   # code_code = snap
process_names = ["code", "code-oss", "codium"]

[sync]
machine = ""                 # name in the sync repository; empty = <hostname>-<os>
interval_secs = 900          # how often the service syncs
```

Other editors, how projects are found and named, and per-editor caveats: [Editors and projects](docs/editors-and-projects.md).

## Data

Everything is stored on your machine, in `~/.local/share/codeclock/codeclock.db` (on Windows `%LOCALAPPDATA%\codeclock\codeclock.db`), with SQLite. Each row is one continuous block of work:

```sql
blocks(id, uuid, machine, project, editor, start, end, updated_at, deleted, synced)
-- start, end and updated_at are Unix seconds
```

All blocks are your time; `editor` only says which editor it was counted in. Deleted blocks are only marked, so the deletion can sync. With sync turned on, changes also go to your private repository as described in [Syncing between machines](docs/sync.md).

## Uninstall

```sh
systemctl --user disable --now codeclock.service
rm ~/.config/systemd/user/codeclock.service ~/.local/bin/codeclock
rm -r ~/.config/codeclock ~/.local/share/codeclock   # also deletes your recorded time
gnome-extensions disable codeclock@tugapse.github.io   # GNOME only
rm -r ~/.local/share/gnome-shell/extensions/codeclock@tugapse.github.io
```

On Windows, Quit codeclock from its icon, then:

```powershell
reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\Run /v codeclock /f
cargo uninstall codeclock
Remove-Item -Recurse $env:APPDATA\codeclock, $env:LOCALAPPDATA\codeclock   # also deletes your recorded time
```

## Roadmap

- Focus modules for Sway and Hyprland, and a basic mode for desktops without one.
- Counting time spent by AI agents working on a project.
