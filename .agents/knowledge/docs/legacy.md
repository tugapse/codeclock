## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **migrate** | [src/legacy.rs](/src/legacy.rs) |

This component is a migration utility designed to handle the transition from an old service name, "playtime," to the new name, "codeclock." Its primary responsibility is to systematically stop the legacy service, relocate configuration files, move the database directory, and update the Git repository configuration within the sync directory to reflect the new naming convention.

This function acts as a one-time bootstrapping or maintenance script within the application's lifecycle. It fits into the system initialization or upgrade path, ensuring that data integrity is maintained during the transition from the old structure (referenced implicitly via constants like `OLD`) to the new structure (referenced via constants like `NEW`), which is managed by components like [config.rs](/config.md) and [sync.rs](/sync.md).

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `migrate()` | Function | Executes the full migration process, moving data and renaming components from the old structure to the new structure. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `migrate` function first checks for existing configuration to prevent re-running. It then checks for the existence of old data, config, and systemd unit files. If found, it disables and removes the old systemd service using `systemctl`. It then attempts to move the data directory, renaming database files and updating the Git configuration within the sync directory to reflect the new service name. Finally, it moves the configuration directory. Helper functions `move_dir` handles safe directory renaming, and `git_email` extracts the machine name from the existing Git configuration to correctly format the new email address.
- **Side Effects:** Interacts heavily with the filesystem (reading, renaming, deleting files and directories) and executes external system commands (`systemctl`, `git`).
- **Error Handling:** Uses `eprintln!` to report failures during file operations (e.g., `std::fs::remove_file`, `std::fs::rename`) and command execution, allowing the migration to attempt continuation where possible.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- `CODECLOCK_DB` — Used to check if the new database directory already exists. If set, migration is skipped.
- `CODECLOCK_SYNC_DIR` — Used to check if the new sync directory already exists. If set, migration is skipped.

**Module Dependencies:**
- **Standard/External:** `std::path`, `std::process`, `dirs` (external crate used for finding local/config directories).
- **Internal:** None explicitly imported from the MANIFEST.
