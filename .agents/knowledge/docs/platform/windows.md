## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| Windows Implementation | [platform/windows.rs](/platform/windows.rs) |

This component provides platform-specific implementations for tracking system activity and managing application lifecycle events on Windows operating systems. Its primary responsibility is to interface directly with the Windows API to determine which window currently has focus, measure user idle time, and check the session lock status. It also handles system-level tasks such as opening URLs and managing background process instances.

This module serves as the concrete implementation layer for the platform-agnostic tracking logic within the application. It relies on traits defined in the parent module, specifically implementing `FocusSource` for window focus tracking and providing utility functions for session management. It interacts with other components like [tracker.md](/tracker.md) indirectly through its role in determining when tracking should occur.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `wide()` | Function | Converts a string slice into a NUL-terminated UTF-16 vector suitable for Windows API calls. |
| `WindowsFocus` | Struct | Implements the `FocusSource` trait to provide window focus information. |
| `WindowsFocus::info()` | Method | Retrieves the class name, title, and process ID for a given window handle (`HWND`). |
| `WindowsFocus::name()` | Method | Returns the static string identifier for this platform ("windows"). |
| `WindowsFocus::focused()` | Method | Checks the currently focused window handle and returns its `WindowInfo` if one exists. |
| `process_name()` | Function | Retrieves the executable name (without path or extension) given a process ID (`pid`). |
| `Session` | Struct | Manages session-specific metrics like idle time and lock status. |
| `Session::connect()` | Method | Creates a new `Session` instance. |
| `Session::idle_method()` | Method | Returns the static string identifier for idle time tracking ("windows"). |
| `Session::idle_secs()` | Method | Calculates the time in seconds since the last keyboard or mouse input for the current session. |
| `Session::locked()` | Method | Determines if the current Windows session is locked. |
| `open_url()` | Function | Executes the default system action to open a specified URL using the shell. |
| `claim_single_instance()` | Function | Attempts to create a mutex lock to ensure only one instance of the application runs per session. |
| `already_running()` | Function | Checks if a mutex lock already exists, indicating another instance is running. |
| `owns_console()` | Function | Checks if the current process was launched with its own console window. |
| `in_background()` | Function | Checks if the process was started with the `CODECLOCK_BACKGROUND` environment variable set. |
| `start_in_background()` | Function | Spawns a new, detached instance of the application to run in the background. |
| `install_autostart()` | Function | Writes a registry entry to `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` to launch the application on sign-in. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `WindowsFocus` implementation uses `GetForegroundWindow` to identify the active window, then calls `GetClassNameW` and `GetWindowTextW` to extract metadata. The `Session` struct uses `GetLastInputInfo` to calculate idle time relative to the system tick count and `WTSQuerySessionInformationW` to check the session lock state. Instance management relies on creating/opening named mutexes (`CreateMutexW`/`OpenMutexW`).
- **Side Effects:** The code interacts heavily with the operating system: it calls Windows API functions to query process/window information, modifies the Windows Registry via `RegSetKeyValueW` in `install_autostart`, and executes external processes via `ShellExecuteW` and `Command::spawn` in `open_url` and `start_in_background`.
- **Error Handling:** `anyhow::Result` is used throughout. Specific errors are handled by checking return codes from Win32 functions (e.g., `GetLastError` for mutex creation, checking return values from `ShellExecuteW`). `bail!` is used to propagate critical failures.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- `CODECLOCK_BACKGROUND` — A flag used to identify if the running process is the background instance started by `start_in_background`.

**Module Dependencies:**
- **Standard/External:** `anyhow`, `windows_sys`
- **Internal:** [platform/windows.rs](/platform/windows.rs) (Self-reference via `super::FocusSource` and `super::WindowInfo`)
