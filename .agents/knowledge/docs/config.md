## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| Config | /src/config.rs |

This component is responsible for defining, loading, and managing the application's global configuration settings. It encapsulates parameters such as idle timeouts, sampling frequencies, project root definitions, and editor recognition criteria. Its primary responsibility is to provide a centralized, persistent source of truth for how the application should behave across different environments.

This configuration structure forms the foundational data model for the entire application. It is loaded from a TOML file located in the user's configuration directory, falling back to hardcoded defaults if the file is absent. It interacts with other core services, such as determining the machine name via [sync.rs](/src/sync.rs) and resolving project paths, which are managed by logic potentially found in [project.rs](/src/project.rs).

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Config` | Struct | Holds all application settings, including `idle_timeout_secs`, `sample_secs`, `project_roots`, and `sync`. |
| `SyncSettings` | Struct | Holds settings related to machine synchronization, including `machine` name and `interval_secs`. |
| `Editor` | Struct | Defines a recognized editor by its name, window classes, and process names. |
| `Config::path()` | Function | Returns the absolute `PathBuf` where the configuration file should reside. |
| `Config::load()` | Function | Attempts to load the configuration from the standard path, returning defaults if the file is missing. |
| `Config::load_from(path: &Path)` | Function | Loads configuration from a specified file path, returning defaults if the file does not exist. |
| `Config::write_default_if_missing()` | Function | Ensures the configuration directory and a default config file exist at the standard path. |
| `Config::machine()` | Method | Returns the machine identifier string used for synchronization, defaulting to a generated name if the config is empty. |
| `Config::roots()` | Method | Expands all stored project root strings (e.g., `~/Code`) into concrete `PathBuf` objects. |
| `Config::editor_for(window_class: &str, process_name: &str)` | Method | Searches the configured editors to find a match based on the provided window class or process name (case-insensitive). |
| `expand_home(path: &str)` | Function | Expands tilde (`~`) references in a path string to the user's home directory. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The component relies on `serde` and `toml` to deserialize configuration data from a file into the `Config` struct. Default values are provided via `#[serde(default)]` and `impl Default` blocks. Path resolution uses `dirs::config_dir()` and `expand_home` to correctly locate and interpret user-defined paths.
- **Side Effects:** Reads from the filesystem (`std::fs::read_to_string`, `path.exists()`) when loading configuration. Writes to the filesystem (`std::fs::write`, `std::fs::create_dir_all`) when calling `write_default_if_missing()`.
- **Error Handling:** Uses `anyhow::Result` and `Context` to wrap I/O and parsing errors, providing descriptive error messages when reading or parsing the TOML file.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `std::path`, `std::fs`, `anyhow`, `serde`, `toml`, `dirs`.
- **Internal:** [sync.rs](/src/sync.rs) (used in `Config::machine`), [project.rs](/src/project.rs) (implied by path expansion logic).
