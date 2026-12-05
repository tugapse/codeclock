## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| WindowsFocus | [platform/windows.rs](/platform/windows.rs) |

This component provides platform-specific implementations for monitoring system state on Windows, focusing on window focus, idle time, and session lock status. It encapsulates the necessary Win32 API calls to interact with the operating system's graphical and session management layers.

This module serves as a core platform abstraction layer for the application. It implements the `FocusSource` trait to report window focus and provides utility functions like `Session` to check for system idle time and lock status. It also contains logic for managing application instances via mutexes and handling background execution setup, fitting into the application's service/utility layer.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `wide()` | Function | Converts a string slice into a NUL-terminated UTF-16 vector suitable for Windows API calls. |
| `WindowsFocus` | Struct | Implements `FocusSource` to determine the currently focused window. |
| `WindowsFocus::info()` | Method | Retrieves the class name, window title, and process ID for a given window handle (`HWND`). |
| `WindowsFocus::focused()` | Method | Returns the `WindowInfo` of the foreground window, or `None` if no window has focus. |
| `process_name()` | Function | Extracts the executable name (without path or extension) from a given Process ID (`pid`). |
| `Session` | Struct | Provides methods to check system idle time and session lock status. |
| `Session::connect()` | Method | Creates a new `Session` instance. |
| `Session::idle_secs()` | Method | Calculates the number of seconds since the last keyboard or mouse input. |
| `Session::locked()` | Method | Checks if the current Windows session is locked. |
| `open_url()` | Function | Executes the default system action to open a specified URL using the OS shell. |
| `claim_single_instance()` | Function | Attempts to create a mutex to ensure only one instance of the application runs per session. |
| `already_running()` | Function | Checks if a mutex exists for the application instance lock without claiming it. |
| `owns_console()` | Function | Determines if the current process was started with its own console window. |
| `in_background()` | Function | Checks if the process was launched with the `CODECLOCK_BACKGROUND` environment variable set. |
| `start_in_background()` | Function | Launches a detached, non-console copy of the application executable. |
| `install_autostart()` | Function | Writes a registry key to ensure the application starts automatically upon user sign-in. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `WindowsFocus` implementation relies on `GetForegroundWindow` and `GetWindowThreadProcessId` to identify the active window. The `Session` struct uses `GetLastInputInfo` to calculate idle time by comparing the last input time against the current system tick count. Instance management uses Windows Mutexes (`CreateMutexW`/`OpenMutexW`) to enforce single-instance behavior.
- **Side Effects:** The code interacts heavily with the operating system: it queries window handles, reads/writes to the Windows Registry (`RegSetKeyValueW`), interacts with the file system indirectly via process path resolution, and executes external processes (`ShellExecuteW`, `Command::spawn`).
- **Error Handling:** `anyhow::Result` is used throughout. Specific errors include failure to get window thread/process ID, mutex creation failures, and failure during registry key writing, which are caught and reported via `bail!` or `ensure!`.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- `CODECLOCK_BACKGROUND` — A string flag used to identify processes launched specifically for background operation, allowing the application to distinguish between foreground and background runs.

**Module Dependencies:**
- **Standard/External:** `anyhow`, `windows_sys`
- **Internal:** [platform/windows.md](/platform/windows.md) (Self-reference)
