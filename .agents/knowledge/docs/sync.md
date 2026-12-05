## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **Syncing Blocks** | [src/sync.rs](/src/sync.rs) |

This component is responsible for managing the synchronization of data blocks across multiple machines using a private Git repository as the transport layer. Its primary function is to ensure that changes made locally on one machine are reliably propagated to all other connected machines, while also integrating changes received from remote peers. It achieves this by having each machine append its local changes to specific monthly JSONL files within the repository structure, preventing write conflicts during the pull/push cycle.

This module acts as the core synchronization service within the application architecture. It orchestrates the entire sync workflow: exporting local changes to Git, pulling remote changes, applying those changes to the local database via [Store](/store.md), and finally rebuilding derived artifacts like reports using [Weekly](/weekly.md). It relies heavily on external Git commands to manage the repository state and interacts with the [Store](/store.md) to persist and retrieve state.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `default_machine()` | Function | Determines a canonical machine identifier string based on the system's hostname and OS. |
| `clean_name(name: &str)` | Function | Sanitizes a given string into a filesystem-safe, lowercase name suitable for directory usage. |
| `repo_dir()` | Function | Determines the absolute path to the local synchronization repository, checking for an environment variable first. |
| `is_enabled(dir: &Path)` | Function | Checks if a given directory is initialized as a Git repository. |
| `Outcome` | Struct | Holds the results of a single synchronization attempt, including counts of sent/received changes and error status. |
| `init(url: &str, dir: &Path, machine: &str, reuse: bool)` | Function | Clones the remote repository into the specified directory, preparing it for use by a specific machine, with logic to prevent overwriting existing machine data. |
| `run(store: &Store, dir: &Path, machine: &str, network: bool)` | Function | Executes a single synchronization cycle. If `network` is true, it performs pull/push operations; otherwise, it only handles local file I/O. |
| `status(store: &Store, dir: &Path)` | Function | Generates a JSON object summarizing the sync status, such as last sync time and any recorded errors. |
| `Worker` | Struct | Manages the background synchronization thread. |
| `Worker::start(...)` | Method | Initializes and starts the background worker thread, configured to run at a specified interval. |
| `Worker::sync_now(...)` | Method | Triggers an immediate synchronization run on the background thread and waits for the result up to a specified timeout. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `run` function implements the core sync loop: first, it exports local changes via `export` (writing to machine-specific JSONL files and committing); second, it checks for upstream changes; if online, it attempts a pull/rebase; then, it imports all changes from all machine files via `import` (applying events to the database); finally, it rebuilds reports via `report` and pushes local commits if successful.
- **Side Effects:** The code heavily interacts with the filesystem (reading/writing JSONL files, creating directories, checking `.git` status), executes external processes (`git` commands), and uses inter-thread communication via `std::sync::mpsc`.
- **Error Handling:** The `run` function uses `anyhow::Result` extensively. It implements specific fallback logic, such as aborting a rebase (`git rebase --abort`) if a pull fails, and includes a retry mechanism during the push phase to handle concurrent pushes from other machines.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- `COMPUTERNAME` — Used by `default_machine` to determine the local machine's hostname if other methods fail.
- `CODECLOCK_SYNC_DIR` — Specifies an alternative directory path for the synchronization repository if the default location is not used.

**Module Dependencies:**
- **Standard/External:** `std::fs`, `std::io`, `std::path`, `std::process`, `std::sync::mpsc`, `std::time`, `anyhow`, `serde`, `chrono`.
- **Internal:** [Store](/store.md), [Weekly](/weekly.md).
