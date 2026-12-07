## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **Daemon** | [src/daemon.rs](/src/daemon.rs) |

This component serves as the primary background service responsible for monitoring the user's desktop activity. Its core responsibility is to periodically sample the current state of the system—including the active window, editor, and project context—and translate this raw data into structured observations. It manages the continuous loop that drives the entire application's tracking functionality.

The `Daemon` acts as the central orchestrator, integrating several other services. It initializes the `Sampler` to gather data, interacts with the `Store` to persist results, and manages the `Tracker` to calculate time spent. It also handles spawning the optional `web` dashboard and the system tray interface via [tray.rs](/tray.md), fitting into the application architecture as the main persistent service layer.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Sampler` | Struct | Holds configuration and state necessary for sampling the desktop environment. |
| `Sample` | Struct | Represents a single snapshot of the desktop state, containing window, editor, and project information. |
| `Sampler::new()` | Function | Constructs a new `Sampler` instance, initializing project scanning and attempting to connect to the D-Bus session. |
| `Sampler::sample()` | Method | Executes one cycle of desktop state sampling, returning a `Sample` struct. |
| `run()` | Function | The main entry point for the daemon, setting up all subsystems (store, tracker, web, tray) and entering the main monitoring loop. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `Sampler::sample` method periodically checks for updates to project folders and the focused window. It uses the `Session` object to determine system idle time and lock status. The `run` function enters a continuous loop where it calls `sampler.sample()`, ticks the `Tracker` with the resulting observation, updates the shared live state, and attempts to maintain the system tray icon.
- **Side Effects:** The code interacts heavily with external systems: it reads/writes to the filesystem via the `Store` (opening/saving the database), interacts with the OS via `platform::detect_focus()` and `ksni::blocking::TrayMethods` (for the tray), and potentially spawns a network server via `web::spawn`.
- **Error Handling:** The `run` function handles errors during store opening and dashboard spawning by logging warnings and continuing or setting the component to `None`. The main loop catches errors from `tracker.tick()` and logs them without halting the daemon.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `std::sync::atomic`, `std::sync::Arc`, `std::time::Duration`, `std::time::Instant`, `anyhow`.
- **Internal:** [config.rs](/config.md), [platform.rs](/platform.md), [project.rs](/project.md), [report.rs](/report.md), [store.rs](/store.md), [sync.rs](/sync.md), [tracker.rs](/tracker.md), [tray.rs](/tray.md), [web.rs](/web.md).
