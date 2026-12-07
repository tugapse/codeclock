## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| Session | [platform/session.rs](/platform/session.rs) |

This component is responsible for determining the current idle time and lock status of a user's graphical session across various desktop environments. It implements a prioritized fallback mechanism to query different D-Bus services—such as GNOME Mutter, Xfce/Cinnamon ScreenSaver, Wayland compositors, and `logind`—to find the most accurate idle time measurement available.

This `Session` struct acts as a central service layer for session state monitoring. It encapsulates connections to both the session and system D-Bus buses, coordinating calls to specialized modules like [WaylandIdle](/platform/wayland_idle.md) and interacting with system services to provide a unified view of system activity and security state.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Session::connect()` | Function | Establishes connections to the session and system D-Bus buses, initializing the session monitor. Returns a `Result<Self>`. |
| `Session::idle_method()` | Function | Returns a static string identifying which D-Bus source was successfully used to determine the idle time ("mutter", "screensaver", "wayland", "logind", or "none"). |
| `Session::idle_secs()` | Function | Iterates through prioritized idle sources and returns the idle time in seconds (`Option<u64>`). If no source answers, it returns `None` and resets the internal method tracker. |
| `Session::locked()` | Function | Checks the `logind` service to determine if the user's graphical session is currently locked, returning `true` if locked, or `false` if unknown. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `idle_secs` method implements a prioritized search order: Mutter $\rightarrow$ ScreenSaver $\rightarrow$ Wayland $\rightarrow$ Logind. It attempts to retrieve idle time from each source sequentially. If a source successfully returns a value, it is recorded as the active method, and the value is returned. If the active source fails, the method is reset to `None` to allow re-evaluation on the next call.
- **Side Effects:** The code interacts heavily with the D-Bus system, making network/IPC calls to the session and system buses to query services like `org.gnome.Mutter.IdleMonitor` and `org.freedesktop.login1`.
- **Error Handling:** The code uses `anyhow::Result` and `Context` extensively to handle connection failures or missing D-Bus interfaces. If a specific source fails (e.g., `mutter_idle` fails), it is caught, and the loop continues to the next prioritized source.

## 4. Dependencies & Configuration
**Environment & Configuration:**
No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `std::time`, `anyhow`, `zbus`
- **Internal:** [platform/wayland_idle.rs](/platform/wayland_idle.rs)
