## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| KwinFocus | /platform/kwin.rs |

This component is responsible for monitoring the active window focus within a KDE Plasma environment using the KWin window manager. Since Wayland restricts direct querying of the active window, this module implements a solution by injecting a custom JavaScript script into KWin. This script then communicates focus changes back to the running application via D-Bus.

It serves as a critical service layer within the application architecture, acting as a specialized input source. It interfaces with the underlying operating system's window management system (KWin) to provide real-time focus data, which is then exposed through the `FocusSource` trait for consumption by other parts of the application, such as the logic found in [sync.rs](/sync.md).

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `KwinFocus` | Struct | Manages the connection to KWin via D-Bus and holds the state of the focused window. |
| `KwinFocus::connect()` | Function | Establishes the D-Bus session connection, registers the focus interface, and loads the necessary KWin script. Returns `Result<Self>`. |
| `KwinFocus::focused()` | Method | Retrieves the current `WindowInfo` by checking the internal state, reloading the script if the connection appears stale. |
| `FocusIface` | Struct | Implements the D-Bus interface exposed to KWin, receiving focus updates from the injected script. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The primary logic involves establishing a D-Bus connection on the session bus, exposing a `FocusIface` that listens for `update` calls from KWin. The `load` method generates and writes a JavaScript script containing D-Bus communication logic, which is then loaded and executed by KWin. The `focused` method periodically checks the internal state, ensuring the script remains active by periodically verifying its loaded status.
- **Side Effects:** The code interacts heavily with the network (D-Bus communication), reads/writes to the filesystem (writing the JavaScript script to `std::env::temp_dir()`), and spawns processes implicitly via D-Bus calls.
- **Error Handling:** Uses `anyhow::Result` extensively. Specific errors include failures during D-Bus connection establishment, KWin refusing the loaded script, and failures during the initial script loading sequence. The `Drop` implementation ensures the script is unloaded and the temporary file is removed upon object destruction.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- None

**Module Dependencies:**
- **Standard/External:** `std::path::PathBuf`, `std::sync::{Arc, Mutex}`, `std::time::{Duration, Instant}`, `anyhow`, `zbus`, `serde`.
- **Internal:** [sync.rs](/sync.md)
