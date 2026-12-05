## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **web.rs** | [/src/web.rs](/src/web.rs) |

This component implements a small HTTP server designed to serve as the history dashboard for the application. Its primary responsibility is to expose several endpoints—including serving the main HTML page, providing JSON APIs for block data, project summaries, and live status—while enforcing strict security constraints like host validation and required headers for write operations.

The `web.rs` module acts as the primary network interface layer for the application. It integrates the core data management components by utilizing the `Store` from [store.rs](/src/store.rs) to retrieve historical data, the `Live` state structure to report real-time activity, and the `sync` module from [sync.rs](/src/sync.rs) to handle synchronization requests. It orchestrates the entire request lifecycle via the `App` structure.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Live` | Struct | Holds the current state of what the daemon is counting: the active project and block ID. |
| `SharedLive` | Type Alias | An `Arc<Mutex<Live>>` used to safely share the `Live` state across threads. |
| `url()` | Function | Constructs the full URL string for the dashboard server given a port number. |
| `spawn()` | Function | Starts the server on a background thread, suitable for daemon operation. |
| `serve()` | Function | Runs the server in the foreground, suitable for direct execution (e.g., `codeclock serve`). |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `App::handle` method routes incoming HTTP requests based on method and path. It validates security headers (`Host`, `X-Codeclock`) before dispatching to specific handlers (e.g., `/api/blocks`, `/api/sync`). Data retrieval involves querying the `Store` for historical data or reading the shared `Live` state for real-time information.
- **Side Effects:** The code interacts with the network by starting an HTTP server (`tiny_http::Server`). It reads the static HTML content (`PAGE`) from the filesystem and interacts with the filesystem via `Store::open` when initializing.
- **Error Handling:** The `route` method handles request-specific errors by returning appropriate HTTP status codes (e.g., 403 for host mismatch, 409 for overlapping blocks). The main `handle` method catches routing errors and returns a generic 500 response.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `std::io`, `std::path`, `std::sync`, `anyhow`, `chrono`, `serde`, `serde_json`, `tiny_http`.
- **Internal:** [project](/src/project.rs), [store](/src/store.rs), [sync](/src/sync.rs).
