## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **platform/mod.rs** | [/platform/mod.rs](/platform/mod.rs) |

This component serves as the central dispatcher for platform-specific desktop signals, such as tracking the focused window, monitoring idle time, and detecting screen lock events. It abstracts the underlying operating system differences by providing a unified interface for these desktop interactions.

It acts as a core service layer within the application architecture, responsible for gathering real-time state information about the user's environment. It delegates the actual implementation details to OS-specific modules like `kwin`, `x11`, or `windows`, ensuring that higher-level components like [project.md](/project.md) can interact with desktop state uniformly.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `WindowInfo` | Struct | Holds metadata about a window, including its class, title, and process ID. |
| `WindowInfo::process_name()` | Method | Retrieves the process name for the window, using OS-specific methods based on `pid`. |
| `WindowInfo::cwd()` | Method | Retrieves the current working directory of the window's process, using OS-specific methods. |
| `FocusSource` | Trait | Defines the contract for any source capable of reporting the currently focused window. |
| `FocusSource::name()` | Method | Returns a static string identifying the focus source. |
| `FocusSource::focused()` | Method | Attempts to retrieve the focused `WindowInfo` from the source. |
| `detect_focus()` | Function | Attempts to detect and return the first available `FocusSource` implementation for the current OS. |
| `window_info(id: u64)` | Function | Retrieves detailed `WindowInfo` for a specific window ID, using OS-specific implementations. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The module uses conditional compilation (`#[cfg]`) to select the appropriate platform implementation. `detect_focus` attempts to connect to specific focus providers (e.g., KWin, then X11) in a prioritized manner. `WindowInfo` methods rely on OS-specific file system operations (`/proc` on Unix) or external library calls (Windows) to gather process details.
- **Side Effects:** Reads from the filesystem (e.g., `/proc/<pid>/comm`, `/proc/<pid>/cwd`) on Unix systems. It also relies on external library calls for platform-specific window/process information retrieval.
- **Error Handling:** Uses `anyhow::Result` for operations that might fail, such as retrieving window information or reading process details. `detect_focus` handles connection errors by logging debug/warning messages and falling back to the next available source.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- None

**Module Dependencies:**
- **Standard/External:** `anyhow`
- **Internal:** [kwin](/platform/kwin.md), [session](/platform/session.md), [wayland_idle](/platform/wayland_idle.md), [windows](/platform/windows.md), [x11](/platform/x11.md)
