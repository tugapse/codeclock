## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **WaylandIdle** | [platform/wayland_idle.rs](/platform/wayland_idle.rs) |

This component is responsible for monitoring the system's idle state by interfacing with the Wayland compositor, specifically utilizing the `ext-idle-notify-v1` protocol. It addresses the need to accurately determine when a user has stopped interacting with the desktop environment, especially in setups where standard D-Bus methods fail or are unavailable.

It functions as a low-level service provider within the application architecture, acting as a specialized input monitor. It feeds its state—the time elapsed since the last user input—to higher-level components, such as those potentially found in [sync.rs](/sync.md) or [store.rs](/store.md), allowing the application to react appropriately to user inactivity.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `WaylandIdle::connect()` | Function | Establishes a connection to the Wayland compositor, binds necessary interfaces, and starts the event loop to monitor idle notifications. Returns a `Result` containing the initialized `WaylandIdle` instance. |
| `WaylandIdle::idle_secs()` | Method | Retrieves the time in seconds since the last user input event. Returns `None` if the underlying Wayland connection has been lost or if the state cannot be read. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The component initializes a connection to the Wayland display, binds the `ext-idle-notifier-v1` and `wl_seat` interfaces. It sets up a dispatch mechanism (`App` struct) to handle `ExtIdleNotificationV1` events. When an `Idled` event is received, it records the time minus a fixed `TIMEOUT_MS` (1000ms); upon receiving a `Resumed` event, it clears this state. The main thread then spawns a background thread to continuously dispatch events from the connection.
- **Side Effects:** Interacts with the network (via Wayland connection) and spawns a background thread to manage the event loop.
- **Error Handling:** Uses `anyhow::Result` for initialization errors, specifically catching failures when connecting to the Wayland display or when required interfaces are missing on the compositor.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- None

**Module Dependencies:**
- **Standard/External:** `std::sync::atomic`, `std::sync`, `std::time`, `anyhow`, `wayland_client`, `wayland_protocols`
- **Internal:** None
