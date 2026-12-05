## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| Store | [src/store.rs](/src/store.rs) |

This component implements the core persistence layer for tracking work blocks, utilizing SQLite for durable storage. Its primary responsibility is managing the lifecycle of work segments—creating, updating, and deleting blocks—while ensuring data integrity across potentially multiple machines through a synchronization mechanism. It defines the `Sink` trait, which abstracts the storage interface, allowing the tracker to interact with the database without knowing the underlying implementation details.

The `Store` struct acts as the concrete implementation of this persistence layer, managing the database connection (`rusqlite::Connection`) and tracking metadata like the local machine identifier. It integrates with the broader application by providing methods to calculate totals, retrieve specific blocks, and manage synchronization events (`Event`), which are crucial for interoperability with other components like [sync.rs](/sync.md).

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Block` | Struct | Represents a single continuous block of work, containing metadata like UUID, machine, and project. |
| `Sink` | Trait | Defines the interface for writing and reading work blocks: `open_block`, `set_end`, and `resumable`. |
| `Event` | Enum | Represents a change to a block (Put or Delete) as serialized for synchronization. |
| `Store` | Struct | The main database handler, providing methods to interact with the SQLite store. |
| `Store::default_path()` | Function | Determines the appropriate file path for the SQLite database, respecting the `CODECLOCK_DB` environment variable. |
| `Store::open(path: &Path)` | Function | Opens or creates the SQLite database at the specified path and initializes the schema. |
| `Store::in_memory()` | Function | Creates a `Store` instance using an in-memory SQLite database for testing. |
| `Store::set_session_gap(secs: i64)` | Method | Sets the duration (in seconds) after a block that allows a new block to join the same session. |
| `Store::set_machine(machine: &str)` | Method | Sets the identifier for the machine currently operating the store. |
| `Store::totals(from: i64, to: i64)` | Method | Calculates the total time spent per project within a given time window. |
| `Store::project_total(project: &str)` | Method | Calculates the total time spent for a specific project across all recorded blocks. |
| `Store::blocks(from: i64, to: i64)` | Method | Retrieves all blocks that overlap the specified time window. |
| `Store::projects()` | Method | Retrieves the total time spent for every project recorded in the database. |
| `Store::first_start()` | Method | Returns the Unix timestamp of the start of the oldest recorded block. |
| `Store::overlaps(id: i64, start: i64, end: i64)` | Method | Checks if a given time range overlaps with any other block belonging to the same project as the block identified by `id`. |
| `Store::update_block(id: i64, project: &str, start: i64, end: i64)` | Method | Updates a block's project, start, and end times, potentially changing its session if the project changes. |
| `Store::delete_block(id: i64)` | Method | Marks a block as deleted (soft delete) for synchronization purposes. |
| `Store::rename_project(from: &str, to: &str, machine: &str)` | Method | Renames all blocks associated with a specific project name on the current machine. |
| `Store::machines()` | Method | Lists all machines that have recorded blocks in the database. |
| `Store::unsynced()` | Method | Retrieves all local changes (`Event`s) that have not yet been marked as synchronized. |
| `Store::mark_synced(uuid: &str, at: i64)` | Method | Marks a specific block change as synchronized based on its UUID and timestamp. |
| `Store::apply(e: &Event)` | Method | Applies an incoming synchronization event (`Event`) to the local database, respecting the newest change wins rule. |
| `Store::meta(key: &str)` | Method | Retrieves a specific key-value pair from the database's metadata table. |
| `Store::set_meta(key: &str, value: &str)` | Method | Inserts or updates a key-value pair in the metadata table. |
| `Store::file_offset(path: &str)` | Method | Retrieves the last recorded read offset for a specific sync file path. |
| `Store::set_file_offset(path: &str, offset: u64)` | Method | Records the current read offset for a specific sync file path. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `Store` initializes a SQLite database, performing schema migrations (up to version 3) to support features like UUIDs, machine tracking, and session grouping. The `apply` method implements conflict resolution by comparing timestamps (`updated_at`) to ensure the most recent change prevails. Session logic in `open_block` determines if a new block should continue an existing session based on proximity and day boundaries.
- **Side Effects:** The code interacts directly with the filesystem when opening the database via `Store::open` (creating directories if necessary) and performs all data persistence operations (read/write) against the SQLite database connection.
- **Error Handling:** The component uses `anyhow::Result` throughout, propagating database errors from `rusqlite` or I/O operations. Specific logic handles version checks during initialization to gracefully handle schema evolution.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- `CODECLOCK_DB` — If set, this string specifies the absolute path to use for the SQLite database file; otherwise, it defaults to a location within the user's local data directory.

**Module Dependencies:**
- **Standard/External:** `std::path`, `std::fs`, `anyhow`, `rusqlite`, `serde`, `chrono`.
- **Internal:** [sync.rs](/sync.md) (used for `crate::sync::default_machine`).
