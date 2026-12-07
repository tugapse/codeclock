## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **web.rs** | [src/web.rs](/src/web.rs) |

This component implements a small HTTP server responsible for serving the history dashboard interface and providing a JSON API for data interaction. Its primary responsibility is to handle all incoming HTTP requests, routing them to appropriate logic for displaying the main page, querying historical data, managing project information, and facilitating synchronization.

This module acts as the primary network interface for the application, sitting atop the data persistence layer provided by [Store](/store.rs). It utilizes shared state via `SharedLive` to expose real-time counting information, and it integrates with the synchronization mechanism defined in [sync.rs](/sync.rs) to allow for cross-machine data consistency.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Live` | Struct | Holds the current counting state: the active project name and the current block ID. |
| `SharedLive` | Type Alias | An `Arc<Mutex<Live>>` providing thread-safe, shared access to the `Live` state across the server threads. |
| `url(port: u16) -> String` | Function | Constructs the full URL string for the dashboard given a port number. |
| `spawn(port: u16, db: PathBuf, roots: Vec<PathBuf>, live: SharedLive, sync: Option<sync::Worker>) -> Result<()>` | Function | Starts the HTTP server in a background thread, suitable for daemon operation. |
| `serve(port: u16, db: PathBuf, roots: Vec<PathBuf>, sync: Option<sync::Worker>) -> Result<()>` | Function | Runs the HTTP server in the foreground, suitable for direct execution. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `App::handle` method routes requests based on HTTP method and path. GET requests serve HTML, API data (live counts, projects, blocks), or CSV exports. POST/PATCH/DELETE requests handle data modification (sync, block updates/deletions). The `App::edit` method validates inputs (project name length, time validity, overlap) before calling `Store::update_block`.
- **Side Effects:** The code interacts with the filesystem by opening the database specified by `db: PathBuf` via `Store::open`. It also interacts with the network by running an HTTP server (`tiny_http::Server`).
- **Error Handling:** The `route` method catches routing errors and returns appropriate HTTP error codes (403, 404, 400, 409). The `App::handle` wrapper catches internal errors during routing and returns a generic 500 response.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `std::io`, `std::path`, `std::sync`, `anyhow`, `chrono`, `serde`, `serde_json`, `tiny_http`.
- **Internal:** [project](/project.rs), [store](/store.rs), [sync](/sync.rs).
