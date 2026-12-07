## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **migrate** | [src/legacy.rs](/src/legacy.rs) |

This component is a migration utility designed to facilitate a transition from an older service name, "playtime," to the current name, "codeclock." Its primary responsibility is to systematically relocate configuration files, database assets, and the synchronization repository from the old directory structure to the new one.

This function acts as a one-time bootstrap or maintenance routine within the application's lifecycle. It fits into the system's initialization or upgrade path, ensuring that legacy data structures are correctly transitioned to align with the architecture defined in components like [config.md](/config.md) and [sync.md](/sync.md).

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `migrate()` | Function | Executes the full migration process: checks for existing configuration, stops the old service, moves data and config, and updates Git repository settings. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `migrate` function first checks environment variables to prevent accidental execution on active systems. It then locates the old and new data/config directories. If the old service unit file exists, it stops and removes it using `systemctl`. It then attempts to move the data directory, renaming old database files and updating Git configuration within the sync clone to reflect the new service name. Finally, it moves the configuration directory. The helper functions `move_dir` and `git_email` manage file system operations and external command execution, respectively.
- **Side Effects:** Interacts heavily with the filesystem (reading, renaming, deleting directories and files) and executes external system commands (`systemctl`, `git`).
- **Error Handling:** It checks for the existence of necessary directories and files before proceeding. File system operations use `match` or `if` checks to catch `std::fs::rename` or `std::fs::remove_file` errors, printing them to `stderr` via `eprintln!`.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- `CODECLOCK_DB` — Used to check if the database is already initialized; if set, migration is skipped.
- `CODECLOCK_SYNC_DIR` — Used to check if the sync directory is already initialized; if set, migration is skipped.

**Module Dependencies:**
- **Standard/External:** `std::path`, `std::process`, `dirs` (External dependency implied by usage).
- **Internal:** None.
