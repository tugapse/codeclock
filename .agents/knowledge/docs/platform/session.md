## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| Session | [platform/session.rs](/platform/session.rs) |

This component is responsible for determining the current idle time and lock status of the user's graphical session by querying various system services via D-Bus. It implements a prioritized fallback mechanism to ensure that idle time is reported even if one specific desktop environment's monitoring service is unavailable.

It functions as a central service layer within the application architecture, abstracting the complexities of interacting with different desktop environment protocols (GNOME, Xfce, Wayland, systemd-logind). By coordinating calls to services like [platform/session.rs](/platform/session.rs) itself (for session proxying) and external D-Bus interfaces, it provides a unified interface for determining system activity.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Session::connect()` | Function | Establishes connections to the session and system D-Bus buses, initializing the `Session` structure. Returns a `Result<Self>`. |
| `Session::idle_method()` | Method | Returns a static string identifying the D-Bus source currently providing the idle time measurement ("mutter", "screensaver", "wayland", "logind", or "none"). |
| `Session::idle_secs()` | Method | Iterates through prioritized idle sources (Mutter, ScreenSaver, Wayland, Logind) and returns the idle time in seconds, or `None` if no source provides a value. |
| `Session::locked()` | Method | Queries the system session via D-Bus to determine if the user's graphical session is currently locked, returning `true` or `false`. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `idle_secs` method implements a prioritized search algorithm. It attempts to retrieve idle time sequentially from `Mutter`, then `ScreenSaver`, then `Wayland`, and finally `Logind`. The first successful retrieval sets the internal `method` state and returns the value. If all methods fail, the state is reset. The `logind_idle` function calculates idle time by comparing the current time against the `IdleSinceHint` property retrieved from the user session proxy.
- **Side Effects:** The code heavily interacts with the system via D-Bus. It establishes connections to both the session bus and the system bus, making network/IPC calls to services like `org.gnome.Mutter.IdleMonitor`, `org.freedesktop.ScreenSaver`, and `org.freedesktop.login1`.
- **Error Handling:** The use of `anyhow::Result` and `.context()` ensures that connection failures or missing D-Bus properties are propagated up the call stack. The `idle_secs` method handles the case where a previously successful source stops answering by resetting `self.method` to `None` and retrying the search on the next call.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- None

**Module Dependencies:**
- **Standard/External:** `std::time`, `anyhow`, `zbus`
- **Internal:** [platform/session.rs](/platform/session.rs) (via `super::wayland_idle::WaylandIdle`)
