## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| GnomeFocus | /platform/gnome.rs |

This component is responsible for detecting the focused window when running within a GNOME Shell environment (GNOME 45+ on Wayland or X11). It achieves this by installing and interacting with a small GNOME Shell extension that exposes a D-Bus method. This mechanism is necessary because Wayland restricts applications from directly querying the focused window information.

This module acts as a specialized focus source, implementing the `FocusSource` trait. It integrates with the broader application architecture by providing window focus data, falling back to an `X11Focus` implementation if the GNOME extension is unavailable or fails to load. It relies on external system tools like `gsettings` to manage the extension's state.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `GnomeFocus` | Struct | Manages the connection to the GNOME Shell D-Bus, handles extension installation, and queries the focused window. |
| `GnomeFocus::connect()` | Function | Initializes the `GnomeFocus` instance, attempts to connect to the session bus, and ensures the necessary GNOME Shell extension is installed and enabled. |
| `GnomeFocus::ask_shell()` | Method | Calls the D-Bus method on the GNOME Shell to retrieve the current focused window's title, class, and PID. |
| `install_extension()` | Function | Writes the required metadata and JavaScript files for the GNOME extension into the appropriate directory and ensures the extension is listed as enabled in `gsettings`. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The primary logic involves establishing a D-Bus connection to `org.gnome.Shell`. If the shell is present, it attempts to call the `FocusedWindow` method via the defined interface. If this call fails, it attempts to install the extension files and enable the extension via `gsettings`. The `focused` method manages the state, switching between the D-Bus result and the fallback `X11Focus` result.
- **Side Effects:** The code interacts heavily with the operating system environment. It reads/writes files to the user's data directory (`dirs::data_dir()`), executes external processes (`Command::new("gsettings")`), and communicates over the D-Bus system bus.
- **Error Handling:** It uses `anyhow::Result` extensively. Failures in D-Bus connection or method calls are caught, and the system attempts to fall back to the `X11Focus` implementation. Specific warnings are logged if the extension is installed but not loaded, or if user extensions are disabled in GNOME settings.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `std::path::PathBuf`, `std::process::Command`, `anyhow`, `zbus`.
- **Internal:** [super::x11::X11Focus](/platform/x11.rs), [super::FocusSource](/platform/focus_source.rs), [super::WindowInfo](/platform/window_info.rs).
