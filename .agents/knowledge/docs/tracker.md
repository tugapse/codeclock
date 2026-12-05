## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **Tracker** | [src/tracker.rs](/src/tracker.rs) |

This component is responsible for calculating active work time based on a stream of system observations. It implements complex counting rules that differentiate between active engagement, short interruptions, long pauses, and project switching behavior. Its primary responsibility is to translate raw input data (like focus changes and input timing) into discrete, measurable blocks of time spent on specific projects.

The `Tracker` acts as the core state machine for time tracking within the application. It consumes `Observation` data and interacts with the [Store](/store.md) to record and manage time blocks. It relies on configuration parameters like `idle_timeout` and `min_switch` to define when a session should end or when a project switch should be registered, fitting into the application's service layer responsible for session management.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Observation` | Struct | Represents the state observed at a single point in time, including focused work, idle time, and lock status. |
| `Work` | Struct | Defines the specific project and editor currently in focus. |
| `Tracker` | Struct | The main stateful tracker object used to process time ticks. |
| `Tracker::new()` | Function | Constructs a new `Tracker` instance, initializing internal timing parameters. |
| `Tracker::with_min_switch()` | Function | Configures the `Tracker` to enforce a minimum duration before considering a focus change as a true switch. |
| `Tracker::current_project()` | Function | Returns an optional string slice representing the project currently being tracked. |
| `Tracker::current_block()` | Function | Returns an optional `i64` ID corresponding to the currently active time block. |
| `Tracker::tick()` | Function | Processes a single observation, updating the internal state and communicating changes to the provided `Sink`. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `tick` method manages state transitions based on input timing (`idle_secs`), system state (`locked`), and project focus (`work`). It handles block continuation (if the gap is less than `RESUME_GAP`), block termination (due to exceeding `idle_timeout` or a real project switch), and block initiation (opening a new block via `Sink::open_block` or resuming an existing one via `Sink::resumable`).
- **Side Effects:** The code explicitly interacts with the `Sink` trait, which implies network or persistent state interaction for methods like `set_end`, `resumable`, and `open_block`.
- **Error Handling:** The `tick` method returns `Result<()>`, indicating that failures during sink operations (like I/O or state persistence) are propagated up.

## 4. Dependencies & Configuration
**Environment & Configuration:**
No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `anyhow`
- **Internal:** [store.rs](/store.md)
