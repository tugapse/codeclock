## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **Syncing Blocks** | [src/sync.rs](/src/sync.rs) |

This component is responsible for managing the synchronization of data blocks across multiple machines using a private Git repository as the transport layer. Its primary responsibility is to ensure that local changes made on one machine are reliably propagated to others, and conversely, that changes from other machines are integrated into the local database. This is achieved by appending changes to machine-specific JSONL files within the repository, which are then pulled and pushed via Git.

This module acts as the core synchronization service, orchestrating the flow between the local database state managed by [Store](/store.md) and the remote state tracked in the Git repository. It utilizes functions like `export` to push local changes and `import` to ingest remote changes, while also coordinating the rebuilding of reports via [weekly](/weekly.md) before committing the results.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `default_machine()` | Function | Determines a standardized machine identifier string based on the system's hostname and OS. |
| `clean_name(name: &str)` | Function | Sanitizes a given string into a filesystem-safe, lowercase name suitable for use as a directory name. |
| `repo_dir()` | Function | Determines the absolute path for the local Git repository clone, prioritizing an environment variable. |
| `is_enabled(dir: &Path)` | Function | Checks if a given directory is initialized as a Git repository. |
| `Outcome` | Struct | Holds the results of a single synchronization attempt, including counts of sent/received changes and error status. |
| `init(url: &str, dir: &Path, machine: &str, reuse: bool)` | Function | Initializes the local Git repository clone for a specific machine, cloning from a remote URL. |
| `run(store: &Store, dir: &Path, machine: &str, network: bool)` | Function | Executes a single synchronization cycle, handling export, import, reporting, and pushing/pulling. |
| `status(store: &Store, dir: &Path)` | Function | Generates a JSON representation of the current sync status, including last sync times and errors. |
| `Worker` | Struct | Manages the background synchronization thread, allowing for periodic or on-demand sync operations. |
| `Worker::start(...)` | Method | Initializes and starts the background worker thread responsible for periodic synchronization. |
| `Worker::sync_now(...)` | Method | Triggers an immediate synchronization cycle and waits for the result within a specified timeout. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `run` function executes a sequence: first, it calls `export` to write local, unsynced events to the machine's specific file in the repository and commits them. Next, it attempts to pull changes from the remote, using a rebase strategy that favors the local side (`-X ours`) for conflict resolution during the pull. It then calls `import` to read all machine files, applying new events to the [Store](/store.md). Finally, it calls `report` to rebuild and commit updated reports.
- **Side Effects:** The code extensively interacts with the filesystem (creating directories, reading/writing JSONL files, checking Git status) and executes external processes (`git`). The `Worker` spawns a background thread.
- **Error Handling:** Errors from Git operations are caught and wrapped using `anyhow::Context`. In `run`, if a pull fails, it attempts an abort and logs the error. If a push fails, it implements a retry mechanism involving another pull, import, and push attempt.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- `CODECLOCK_SYNC_DIR` — Specifies the absolute directory path where the Git repository should be cloned. If unset, the repository is placed next to the database file.
- `COMPUTERNAME` — Used by `default_machine` to derive a machine name if other system checks fail.

**Module Dependencies:**
- **Standard/External:** `std::fs`, `std::io`, `std::path`, `std::process`, `std::sync::mpsc`, `std::time`, `anyhow`, `serde`, `chrono`.
- **Internal:** [store](/store.md), [weekly](/weekly.md).
