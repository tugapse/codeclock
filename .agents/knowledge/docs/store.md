## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **Store** | [src/store.rs](/src/store.rs) |

This component implements the core persistence layer for tracking work blocks, utilizing SQLite for durable storage. Its primary responsibility is to manage the lifecycle of work sessions—creating, updating, and deleting blocks of time associated with specific projects and editors. It handles the complex logic of session continuity, ensuring that blocks are correctly linked even across gaps in time or between different machines during synchronization.

The `Store` acts as the primary data access service for the application. It exposes a `Sink` trait, allowing it to be the concrete implementation for writing and reading time data. It interacts with other components by relying on `sync.rs` to determine the local machine identity and by providing data structures like `Block` and `Event` that are consumed by higher-level logic, such as that found in [tracker.rs](/tracker.rs).

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Block` | Struct | Represents a single, stored continuous block of work, containing metadata like UUID, machine, and session ID. |
| `Sink` | Trait | Defines the interface for writing and querying time blocks: `open_block`, `set_end`, and `resumable`. |
| `Event` | Enum | Represents a change (Put or Delete) intended for synchronization between machines, tagged with an operation type. |
| `Store` | Struct | The main persistence handler, managing the SQLite connection and machine context. |
| `Store::default_path()` | Function | Determines the appropriate file path for the SQLite database, respecting the `CODECLOCK_DB` environment variable. |
| `Store::open(path: &Path)` | Function | Opens or creates the SQLite database at the given path and initializes the store. |
| `Store::in_memory()` | Function | Creates a `Store` instance using an in-memory SQLite database, primarily for testing. |
| `Store::set_session_gap(secs: i64)` | Method | Sets the duration (in seconds) after a block that allows a new block to join the same session. |
| `Store::set_machine(machine: &str)` | Method | Sets the unique identifier for the machine currently operating the store. |
| `Store::totals(from: i64, to: i64)` | Method | Calculates the total time spent per project within a specified time window, returning `(project, total_seconds)`. |
| `Store::project_total(project: &str)` | Method | Calculates the total time spent for a specific project across all recorded blocks. |
| `Store::blocks(from: i64, to: i64)` | Method | Retrieves all blocks that overlap with the given time window, ordered by start time. |
| `Store::projects()` | Method | Retrieves the total time spent for every project recorded in the database. |
| `Store::first_start()` | Method | Returns the Unix timestamp of the start of the oldest recorded block. |
| `Store::overlaps(id: i64, start: i64, end: i64)` | Method | Checks if a given time range overlaps with any other block belonging to the same project as the block identified by `id`. |
| `Store::update_block(id: i64, project: &str, start: i64, end: i64)` | Method | Updates the project, start, and end times of an existing block, potentially changing its session. |
| `Store::delete_block(id: i64)` | Method | Marks a block as deleted (soft delete) for synchronization purposes. |
| `Store::rename_project(from: &str, to: &str, machine: &str)` | Method | Renames all blocks belonging to a specific project name on a specific machine. |
| `Store::machines()` | Method | Lists all unique machines that have recorded blocks in the database. |
| `Store::unsynced()` | Method | Retrieves all local changes (`Event`s) that have not yet been marked as synchronized. |
| `Store::mark_synced(uuid: &str, at: i64)` | Method | Marks a specific block change as synchronized based on its UUID and timestamp. |
| `Store::apply(e: &Event)` | Method | Applies an incoming synchronization `Event` to the local database, prioritizing the change with the latest timestamp. |
| `Store::meta(key: &str)` | Method | Retrieves a specific key-value pair from the database's metadata table. |
| `Store::set_meta(key: &str, value: &str)` | Method | Inserts or updates a key-value pair in the database's metadata table. |
| `Store::file_offset(path: &str)` | Method | Retrieves the last known read offset for a specific sync file path. |
| `Store::set_file_offset(path: &str, offset: u64)` | Method | Records the current read offset for a specific sync file path. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `Store` manages SQLite transactions to ensure data integrity. Block creation (`open_block`) attempts to maintain session continuity based on the `session_gap` and the current day. Synchronization logic in `apply` uses timestamp comparison (`updated_at`) to implement a "last write wins" conflict resolution strategy.
- **Side Effects:** The component interacts heavily with the filesystem (via `PathBuf` and `Connection::open`) and the database (SQLite). It reads and writes to the database file, and `clock()` calls interact with the system time.
- **Error Handling:** The component relies on `anyhow::Result` for error propagation. Database operations use `rusqlite::Result` internally, which is wrapped by `anyhow::Context` when opening the connection.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- `CODECLOCK_DB` — Specifies an absolute path for the SQLite database file. If unset, the database defaults to a location within the user's local data directory.

**Module Dependencies:**
- **Standard/External:** `std::path`, `std::fs`, `anyhow`, `rusqlite`, `serde`, `chrono`.
- **Internal:** [sync.rs](/sync.rs)
