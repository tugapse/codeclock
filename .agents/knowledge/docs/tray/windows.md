## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **windows.rs** | [src/tray/windows.rs](/src/tray/windows.rs) |

This component is responsible for implementing the system tray icon functionality specifically for the Windows operating system. It manages the lifecycle of the tray icon, including its creation, display, updates, and removal, by utilizing Windows API calls like `Shell_NotifyIconW`. It ensures the icon reflects the current state of the application (playing or paused) and provides user interaction via a context menu.

This module serves as the platform-specific implementation layer for the tray functionality, interfacing with the core application state managed by `CodeclockTray`. It integrates with the application's state via `CodeclockTray` and `TrayState`, allowing external components like `tracker.rs` to update the icon's appearance through the `Handle` structure.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Handle` | Struct | Provides a handle to the running tray icon, allowing external components to update its state and manage its lifecycle. |
| `Handle::update` | Method | Triggers a refresh of the tray icon's tooltip and appearance by posting a message to the tray window. |
| `CodeclockTray::spawn` | Method | Initializes and starts the tray icon thread, returning a `Handle` upon successful creation. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The component spawns a dedicated thread to run the Windows message loop (`message_loop`). It registers a window class and creates a hidden top-level window (`CreateWindowExW`). The icon's appearance is dynamically generated using custom bitmap resources (`icon_resource`) based on whether the application is playing or paused. User interactions (clicks) trigger the display of a context menu (`show_menu`), which allows users to view project history or quit.
- **Side Effects:** The code heavily interacts with the operating system: it registers window classes, creates and manages windows, interacts with the notification area (`Shell_NotifyIconW`), and spawns a background thread. It also calls `open_url` when the "Open history" menu item is selected.
- **Error Handling:** Errors during window class registration or icon addition (e.g., if the notification area is unavailable) result in `anyhow::bail!` being called, propagating a `Result` failure back to the caller.

## 4. Dependencies & Configuration
**Environment & Configuration:**
No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `std::cell`, `std::ptr`, `std::sync`, `std::thread`, `anyhow`, `windows_sys`.
- **Internal:** [tray.rs](/tray.md), [project.rs](/project.md), [report.rs](/report.md).
