## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **Daemon** | [src/daemon.rs](/src/daemon.rs) |

This component serves as the core background service responsible for monitoring the user's desktop activity. Its primary responsibility is to sample the current state—including focused windows, active projects, and system idle status—and translate this raw data into structured observations. It continuously runs a loop to capture these snapshots, applying configured rules to track time spent in specific contexts.

The `Daemon` acts as the central processing engine for the application. It orchestrates interactions between several subsystems: it uses [config.md](/config.md) for operational parameters, relies on [tracker.md](/tracker.md) to process the sampled data, updates the persistent state managed by [store.md](/store.md), and interfaces with [web.md](/web.md) to expose status via a dashboard. It also manages the system tray via [tray.rs](/tray.rs) for user visibility.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Sampler` | Struct | Holds the necessary state (configuration, projects, focus source, session) to perform desktop sampling. |
| `Sample` | Struct | Represents a single snapshot of the desktop state, containing window information, editor context, and the resulting `Observation`. |
| `Sampler::new()` | Function | Constructs a new `Sampler` instance, initializing project scanning and attempting to connect to the D-Bus session. |
| `Sampler::sample()` | Method | Executes the sampling logic, returning a `Sample` struct reflecting the current system state. |
| `run()` | Function | The main entry point for the daemon, initializing all subsystems (store, tracker, web server, tray icon) and entering the main monitoring loop. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `Sampler::sample` method periodically checks for updates to project folders and the focused window. It aggregates data from the focus source, checks the system session for idle/locked status, and uses the configured project detection logic to build an `Observation` containing the active `Work` context. The `run` function maintains a continuous loop, calling `sampler.sample()`, feeding the result into `tracker.tick()`, and updating the shared state via `SharedLive`.
- **Side Effects:** The code interacts with the filesystem (opening/writing to the store database), communicates over the network (starting the web dashboard), interacts with the operating system (registering the system tray icon, detecting focus), and uses system signals (`SIGTERM`, `SIGINT`) for graceful shutdown.
- **Error Handling:** The `run` function handles potential errors during store opening and web server startup by logging warnings and continuing or returning an error. The `Sampler` handles focus source failures by logging a warning and setting `self.focus = None`, allowing reconnection on the next cycle.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `std::sync::atomic`, `std::sync::Arc`, `std::time::Duration`, `std::time::Instant`, `anyhow`, `signal_hook`.
- **Internal:** [config.md](/config.md), [platform.rs](/platform.rs), [FocusSource](/platform.rs), [Session](/platform.rs), [WindowInfo](/platform.rs), [project.md](/project.md), [report.rs](/report.rs), [store.md](/store.rs), [tracker.md](/tracker.rs), [tray.rs](/tray.rs), [web.md](/web.rs), [sync.md](/sync.rs).
