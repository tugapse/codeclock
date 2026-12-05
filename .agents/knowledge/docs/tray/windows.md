## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **windows.rs** | [tray/windows.rs](/tray/windows.rs) |

This component is responsible for implementing the system tray icon functionality specifically for the Windows operating system. It manages the lifecycle of the tray icon, including its creation, display, and destruction, by utilizing Windows API calls such as `Shell_NotifyIconW`. It handles user interactions like clicks on the icon to display context menus.

This module serves as the primary Windows-specific service layer for the application's tray interface. It integrates with the core application state managed by `CodeclockTray` (which is referenced via `tray.md`) to update the icon's appearance and tooltip. It relies on `report.md` for formatting time durations and `tray.md` for the overall tray management structure.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Handle` | Struct | Provides a handle to interact with the running tray icon, allowing external components to trigger updates to the icon's state. |
| `CodeclockTray` | Struct | Contains the core logic for managing the tray state and provides the `spawn` method to initialize the tray icon on a dedicated thread. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The component spawns a dedicated thread to run the Windows message loop (`message_loop`). It registers a window class and creates a hidden top-level window (`CreateWindowExW`). The icon is added to the notification area using `Shell_NotifyIconW`. User interactions trigger the `wndproc`, which displays a context menu (`show_menu`) populated with current project data from the shared `CodeclockTray` state. Icon visuals are generated dynamically using `icon_resource` based on whether the application is playing or paused.
- **Side Effects:** Interacts heavily with the operating system: registers window classes, creates windows, manages threads, interacts with the notification area (`Shell_NotifyIconW`), and potentially opens external URLs via `open_url` when the "Open history" menu item is selected.
- **Error Handling:** Uses `anyhow::Result` to handle failures during window class registration or icon addition. The `spawn` method handles thread termination errors by returning an error if the tray thread stops unexpectedly.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `std::cell`, `std::ptr`, `std::sync`, `anyhow`, `windows_sys`.
- **Internal:** [tray.md](/tray/tray.md), [report.md](/report/report.md).
