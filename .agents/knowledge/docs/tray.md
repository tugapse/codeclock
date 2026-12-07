## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| CodeclockTray | /src/tray.rs |

This component is responsible for managing and presenting the application's status via a system tray icon across different operating systems (Linux, Windows). It encapsulates the state of the running application, including current project tracking and historical time spent per project. Its primary responsibility is to provide a persistent, glanceable interface for the user without requiring the main application window to be active.

This component serves as the primary service layer interface for system integration. It utilizes `TrayState` to hold the operational data, which is then exposed through the `CodeclockTray` structure. This structure implements the necessary traits for system tray integration, allowing it to communicate status updates and user actions (like opening history or quitting) to the operating system shell, potentially interacting with components like [report.rs](/src/report.rs) for time formatting.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `TrayState` | Struct | Holds the current state of project tracking, including the active project, daily time logs, and total time. |
| `TrayState::headline` | Method | Generates a formatted string summarizing the current status based on the `TrayState` data. |
| `CodeclockTray` | Struct | The main structure implementing the system tray interface, holding the application state and dashboard URL. |
| `open_url` | Function | Opens a specified URL in the system's default web browser, with platform-specific implementations for Unix and Windows. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `TrayState::headline` method dynamically constructs a status string. If a project is active, it formats the current project name along with time spent today and total time. If no project is active, it reports the total time spent across all projects today. The `CodeclockTray` implements the `ksni::Tray` trait, which dictates how the icon's title, tooltip, and menu are generated based on the internal `TrayState`.
- **Side Effects:** The `open_url` function spawns external processes (`xdg-open` on Unix) to interact with the operating system's default browser. The menu activation for "Quit" calls `std::process::exit(0)`, terminating the process.
- **Error Handling:** The `open_url` functions catch errors during process spawning and log a warning using `log::warn!` if the URL cannot be opened.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- None

**Module Dependencies:**
- **Standard/External:** `std::process`, `log`
- **Internal:** [report.rs](/src/report.rs)
