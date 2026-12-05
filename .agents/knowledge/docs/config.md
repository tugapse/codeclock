## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| Config | /src/config.rs |

This component is responsible for defining, loading, and managing the application's global configuration settings. It structures parameters such as idle timeouts, sampling frequencies, project root definitions, and editor recognition rules into a cohesive `Config` structure. It provides mechanisms to read settings from a TOML file located in the user's configuration directory, falling back gracefully to predefined defaults if the file is absent.

This configuration module serves as the central data model for application behavior, acting as a service provider for runtime parameters. It dictates how the system identifies active work sessions via the `Editor` structure and manages synchronization behavior through `SyncSettings`. Other components, such as those in [sync.md](/src/sync.rs), rely on the settings provided here to operate correctly.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Config` | Struct | Holds all application configuration parameters, including idle limits, project roots, and editor definitions. |
| `SyncSettings` | Struct | Holds settings related to machine identification and synchronization intervals. |
| `Editor` | Struct | Defines criteria (window classes or process names) used to identify specific editors. |
| `Config::path()` | Function | Returns the absolute `PathBuf` where the configuration file should reside. |
| `Config::load()` | Function | Loads the configuration from the expected path, returning defaults if the file is missing. |
| `Config::load_from()` | Function | Loads configuration from a specific provided path, returning defaults if the file does not exist. |
| `Config::write_default_if_missing()` | Function | Ensures the configuration directory and file exist, writing defaults if necessary, and returns the path. |
| `Config::machine()` | Method | Determines the machine identifier string used for synchronization, calling logic in [sync.md](/src/sync.rs) if the setting is empty. |
| `Config::roots()` | Method | Expands and returns a vector of `PathBuf` objects representing the configured project root directories. |
| `Config::editor_for()` | Method | Searches the configured editors to find a matching `Editor` based on provided window class and process name strings. |
| `expand_home()` | Function | Expands tilde (`~`) references in a given string path to the user's home directory. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The primary logic involves deserializing TOML data into Rust structs (`Config`, `SyncSettings`, `Editor`). When loading, it checks for file existence; if absent, it instantiates `Config::default()`. The `machine()` method delegates name cleaning to functions within [sync.md](/src/sync.rs).
- **Side Effects:** Reads from the filesystem (`std::fs::read_to_string`) when loading configuration, and writes to the filesystem (`std::fs::write`, `std::fs::create_dir_all`) when writing defaults.
- **Error Handling:** Uses `anyhow::Result` to propagate errors during file reading or TOML parsing, providing context messages (e.g., "reading path" or "parsing path").

## 4. Dependencies & Configuration
**Environment & Configuration:**
- No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `std::path`, `std::fs`, `anyhow`, `serde`, `toml`, `dirs`.
- **Internal:** [sync.rs](/src/sync.rs)
