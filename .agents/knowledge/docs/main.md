## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **main.rs** | [main.rs](/main.rs) |

This component serves as the primary entry point and command-line interface (CLI) dispatcher for the CodeClock application. Its core responsibility is to parse user commands via `clap` and route execution flow to the appropriate subsystem—such as reporting, synchronization, service installation, or running the main daemon. It initializes logging and manages the application's lifecycle based on the provided arguments.

Architecturally, `main.rs` acts as the top-level controller. It orchestrates interactions between various specialized modules like [config.md](/config.md) for settings, [store.md](/store.md) for data persistence, [sync.md](/sync.md) for data exchange, and [report.md](/report.md) for generating usage statistics. It determines whether to run as a foreground process, a background daemon, or a specific utility command.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Cli` | Struct | Parses command-line arguments for the application. |
| `SyncAction` | Enum | Defines specific actions related to data synchronization (e.g., `Init`, `Status`). |
| `Command` | Enum | Defines the primary operational modes of the application (e.g., `Run`, `Report`, `Sync`). |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `main` function parses CLI arguments. It then executes logic based on the matched `Command`. For reporting, it opens the data store and calculates totals based on time ranges (today, week, all time). For serving, it initializes a synchronization worker if enabled and starts the web server.
- **Side Effects:** The code interacts heavily with the filesystem (reading/writing configuration and data stores), network sockets (for web serving and status checks), and system services (installing systemd units or autostart entries).
- **Error Handling:** It uses `anyhow::Result` throughout, providing context (`Context`) for errors. Specific checks ensure that required ports are open before attempting to open the dashboard, and it handles sync failures by falling back to local data.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- None

**Module Dependencies:**
- **Standard/External:** `anyhow`, `clap`, `std::path`, `std::net`, `std::fs`, `std::process`, `env_logger`, `chrono`
- **Internal:** [config.md](/config.md), [daemon.md](/daemon.md), [legacy.md](/legacy.md), [platform.md](/platform.md), [project.md](/project.md), [report.md](/report.md), [store.md](/store.md), [sync.md](/sync.md), [tracker.rs](/tracker.md), [tray.rs](/tray.rs), [web.rs](/web.rs), [weekly.rs](/weekly.rs)
