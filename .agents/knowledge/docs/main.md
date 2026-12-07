## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **main.rs** | [main.rs](/main.rs) |

This component serves as the primary entry point and command-line interface (CLI) dispatcher for the `codeclock` application. Its core responsibility is to parse user commands via `clap` and route execution flow to the appropriate subsystem—such as reporting, synchronization, service management, or status checking—based on the user's intent.

It acts as the central controller orchestrating the application's various modules. It initializes logging, loads configuration via [config.md](/config.md), and delegates heavy lifting to specialized components like [daemon.md](/daemon.md) for background operation, [report.md](/report.md) for data analysis, and [sync.md](/sync.md) for data persistence across machines.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Cli` | Struct | CLI argument parser defining the main application structure. |
| `SyncAction` | Enum | Defines specific actions related to data synchronization (e.g., `Init`, `Status`). |
| `Command` | Enum | Defines all available top-level CLI commands (`Run`, `Report`, `Sync`, etc.). |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `main` function parses CLI arguments. It then executes logic based on the matched `Command` variant. For instance, `Command::Report` calls `report_cmd`, which first opens the data store via [store.md](/store.md) and conditionally runs a sync operation before calculating and printing time totals. `Command::Serve` initializes a web server using [web.md](/web.md) and optionally starts a synchronization worker from [sync.md](/sync.md).
- **Side Effects:** The code interacts with the filesystem (reading/writing configuration and data stores), spawns external processes (e.g., `systemctl` on Unix, or starts background processes on Windows), and interacts with the network (when serving the dashboard or syncing).
- **Error Handling:** The function returns `anyhow::Result<()>`, propagating errors from underlying modules. Specific checks are performed, such as ensuring the dashboard port is non-zero before opening the web interface, and handling sync errors by printing local data if remote sync fails.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- None explicitly defined in the code for environment variables, though `env_logger` uses environment variables for filtering.

**Module Dependencies:**
- **Standard/External:** `std::path::PathBuf`, `anyhow`, `clap`, `std::net::TcpStream`, `std::time::Duration`, `std::fs`, `std::process::Command`, `chrono`, `env_logger`.
- **Internal:** [config.md](/config.md), [daemon.md](/daemon.md), [legacy.md](/legacy.md), [project.md](/project.md), [report.md](/report.md), [store.md](/store.md), [sync.md](/sync.md), [tray.rs](/tray.rs), [web.rs](/web.rs).
