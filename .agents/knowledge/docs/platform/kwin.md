## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| KwinFocus | /platform/kwin.rs |

This component is responsible for monitoring the currently focused window within a KDE Plasma environment (both Wayland and X11) by interacting directly with the KWin window manager via D-Bus. It achieves this by injecting a custom JavaScript script into KWin, which then reports focus changes back to the application via a dedicated D-Bus interface.

It serves as the primary input mechanism for tracking window focus, fitting into the application's service layer. It abstracts the complex, platform-specific details of window management, allowing higher-level components like [FocusSource](/platform/kwin.md) to reliably retrieve the active window's metadata, which is then processed by the application logic.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `KwinFocus` | Struct | Manages the D-Bus connection and script lifecycle to track window focus. |
| `KwinFocus::connect()` | Function | Establishes the D-Bus session connection, registers the focus interface, and loads the necessary KWin script. |
| `KwinFocus::focused()` | Method | Retrieves the currently focused `WindowInfo` by querying the internal state, handling script reloading if the connection is lost. |
| `FocusIface` | Struct | Implements the D-Bus interface that KWin calls to report focus updates. |
| `FocusIface::update()` | Method | Receives focus change notifications from KWin, validates the sender, and updates the internal state. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The component establishes a D-Bus service on a specific path (`/focus`) and implements the `FocusIface`. It then dynamically generates and loads a JavaScript script into KWin, which listens to window activation events. The `KwinFocus` struct manages the state, ensuring that only updates originating from KWin itself are accepted.
- **Side Effects:** Reads/writes to the filesystem (to save the generated JavaScript script to a temporary location), interacts with the network (via D-Bus communication), and mutates internal state (`State`).
- **Error Handling:** Uses `anyhow::Result` extensively. It handles connection failures during D-Bus setup, checks for KWin's ownership on the session bus, and implements fallback logic in `focused()` to reload the script if it detects the script has been unloaded by KWin.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- None

**Module Dependencies:**
- **Standard/External:** `std::path::PathBuf`, `std::sync::{Arc, Mutex}`, `std::time::{Duration, Instant}`, `anyhow`, `zbus`
- **Internal:** [FocusSource](/platform/kwin.md), [WindowInfo](/platform/kwin.md)
