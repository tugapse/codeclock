## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **platform/mod.rs** | [/platform/mod.rs](/platform/mod.rs) |

This component serves as the central abstraction layer for capturing desktop-specific signals, such as the currently focused window, system idle time, and screen lock status. It abstracts away the platform-specific implementations required to gather this information, allowing the rest of the application to interact with a unified interface regardless of whether it is running on Linux (KDE, GNOME, X11) or Windows.

It acts as a dispatcher and aggregator for platform-specific focus sources. It determines the appropriate focus detection mechanism at runtime by checking for available implementations like [kwin](/platform/kwin.md), [gnome](/platform/gnome.md), or [x11](/platform/x11.md) on Unix-like systems, or using the dedicated [windows](/platform/windows.md) implementation on Windows. This ensures robust, cross-platform access to critical system state data.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `WindowInfo` | Struct | Holds metadata about a window, including its class, title, and process ID. |
| `process_name()` | Method | Returns the process name associated with the window, using OS-specific methods. |
| `cwd()` | Method | Returns the working directory of the window's process, using OS-specific methods. |
| `FocusSource` | Trait | Defines the interface for any source capable of reporting the focused window. |
| `name()` | Method | Returns the name of the focus source implementation. |
| `focused()` | Method | Attempts to retrieve the currently focused window information. |
| `detect_focus()` | Function | Attempts to find and return the first available `FocusSource` implementation for the current operating system. |
| `window_info()` | Function | Retrieves detailed `WindowInfo` for a given window ID, using OS-specific implementations. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The module uses conditional compilation (`#[cfg(unix)]` / `#[cfg(windows)]`) to select platform-specific implementations. `detect_focus` attempts to connect to focus sources in a prioritized order (KWin -> GNOME -> X11 on Unix). `WindowInfo` methods rely on OS-specific file system operations (`/proc` on Unix) or external library calls (Windows) to resolve process details.
- **Side Effects:** Reads from the filesystem (e.g., `/proc/<pid>/comm`, `/proc/<pid>/cwd`) on Unix systems. On Windows, it relies on the `windows` module for system interaction.
- **Error Handling:** Uses `anyhow::Result` for operations that might fail (like connecting to a focus source or reading process info). `detect_focus` handles connection errors by logging debug/warn messages and falling back to the next source.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- None

**Module Dependencies:**
- **Standard/External:** `std::path::PathBuf`, `anyhow`
- **Internal:** [platform/kwin.md](/platform/kwin.md), [platform/gnome.md](/platform/gnome.md), [platform/session.md](/platform/session.md), [platform/wayland_idle.md](/platform/wayland_idle.md), [platform/windows.md](/platform/windows.md), [platform/x11.md](/platform/x11.md)
