## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| CodeclockTray | /src/tray.rs |

This component is responsible for managing and presenting the application's status via a system tray icon, adapting its behavior for different operating systems (Linux, Windows). Its primary responsibility is to aggregate state information—such as current project status and time spent per project—and translate this into a user-friendly interface element.

This module serves as the primary service layer for desktop integration. It encapsulates the `TrayState`, which holds the core metrics, and the `CodeclockTray` struct, which implements the necessary traits for the tray host. It relies on utility functions from [report.rs](/src/report.rs) for time formatting and interacts with platform-specific modules like `windows` for OS-specific tray interactions.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `TrayState` | Struct | Holds the current operational state of the application, including the active project, time spent today per project, and total time for the current project. |
| `TrayState::headline()` | Method | Generates a summary string describing the application's status based on the current state. |
| `CodeclockTray` | Struct | The main structure implementing the tray icon interface, holding the `TrayState` and the dashboard URL. |
| `open_url` | Function | Opens a specified URL in the system's default web browser, with platform-specific implementations for Unix and Windows. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `TrayState::headline` method calculates the appropriate summary string by checking if a project is active. If active, it formats the current project name along with today's and total time spent using `fmt_dur`. If paused, it sums up all time spent today across all projects. The `CodeclockTray` implements the `ksni::Tray` trait to define the icon's title, icon name, tooltip, and menu structure.
- **Side Effects:** The `open_url` function spawns external processes (`xdg-open` on Unix) to interact with the operating system's default browser. The "Quit" menu item explicitly calls `std::process::exit(0)`.
- **Error Handling:** The `open_url` functions catch errors when spawning the external process and log a warning using `log::warn!`.

## 4. Dependencies & Configuration
**Environment & Configuration:**
No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `std::process`, `log`
- **Internal:** [report.rs](/src/report.rs)
