## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **WaylandIdle** | [platform/wayland_idle.rs](/platform/wayland_idle.rs) |

This component is responsible for monitoring the idle state of the desktop environment using the `ext-idle-notify-v1` protocol provided by Wayland compositors. It specifically addresses scenarios where standard desktop services (like KDE Plasma's D-Bus interface) do not expose idle time, relying instead on the compositor's native notification mechanism. Its primary function is to track the time elapsed since the last user input event.

The `WaylandIdle` struct acts as a service layer, encapsulating the connection logic to the Wayland compositor. It integrates with the application's state management via `Shared`, which is protected by a `Mutex`. This component fits into the system's input/state monitoring architecture, providing a time-based metric that can be consumed by other parts of the application, such as [store.md](/store.md) or [sync.md](/sync.md), to determine if the user is actively engaged.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `WaylandIdle::connect()` | Function | Establishes a connection to the Wayland compositor, binds necessary interfaces (`wl_registry`, `wl_seat`, `ExtIdleNotifierV1`), and starts the event loop. Returns a `Result` containing the initialized `WaylandIdle` instance. |
| `WaylandIdle::idle_secs()` | Method | Returns the time in seconds since the last input event. Returns `None` if the underlying compositor connection has been lost. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The component initializes a Wayland connection and binds to the `ext-idle-notify-v1` interface. It uses a `Dispatch` implementation on `App` to handle events from `ExtIdleNotificationV1`. When an `Idled` event is received, it records a timestamp offset by `TIMEOUT_MS`. When a `Resumed` event occurs, the idle timestamp is cleared. The main logic runs in a dedicated thread that blocks on dispatching events.
- **Side Effects:** The code interacts heavily with the operating system environment by connecting to the Wayland display via `Connection::connect_to_env()`. It spawns a background thread to handle continuous event reception from the compositor.
- **Error Handling:** It uses `anyhow::Result` throughout the connection process, propagating errors such as "no Wayland display" or missing required interfaces (e.g., "the compositor has no ext-idle-notify").

## 4. Dependencies & Configuration
**Environment & Configuration:**
- None

**Module Dependencies:**
- **Standard/External:** `std::sync::atomic`, `std::sync`, `std::time`, `anyhow`, `wayland_client`, `wayland_protocols`
- **Internal:** [platform/wayland_idle.rs](/platform/wayland_idle.rs)
