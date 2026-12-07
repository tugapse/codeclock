## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| Tracker | /src/tracker.rs |

This component is responsible for implementing the complex logic of tracking active work sessions based on user input and focus changes. It determines when a user is actively working, when a pause is too short to count, and how to handle context switching between different projects. Its primary responsibility is to translate raw system observations into discrete, measurable blocks of time spent on specific tasks.

The `Tracker` acts as the core state machine for session tracking within the application. It consumes `Observation` data, which is provided by external samplers, and interacts with the [Sink](/src/store.rs.md) to record and manage the lifecycle of work blocks. It relies on configuration parameters like `idle_timeout` and `min_switch` to govern its behavior, fitting into the service layer responsible for aggregating user activity data.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `RESUME_GAP` | Constant | The duration (in seconds) after which a previous work block is considered to be carried on if the user returns to the same editor/project. |
| `Observation` | Struct | Represents a snapshot of the system state at a single point in time, including focused work, idle time, and lock status. |
| `Work` | Struct | Defines the specific context of the focused work, containing the project and editor names. |
| `Tracker` | Struct | The main tracking engine, managing the current and pending work blocks. |
| `Tracker::new()` | Function | Constructs a new `Tracker` instance, initializing internal timers based on provided idle and sample intervals. |
| `Tracker::with_min_switch()` | Function | Configures the `Tracker` to only register a project switch if the focus remains on the new project for a minimum duration. |
| `Tracker::current_project()` | Function | Returns an optional string slice representing the project currently being tracked. |
| `Tracker::current_block()` | Function | Returns the unique ID of the work block currently being extended. |
| `Tracker::tick()` | Function | Processes a single system observation, updating the internal state and instructing the `Sink` on block start/end events. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `tick` method manages state transitions based on input availability, lock status, and project changes. It checks for gaps exceeding `max_gap` to terminate blocks due to suspension. It handles project switching by checking if the time spent on the new project is less than `min_switch`, either updating a `Pending` state or finalizing the previous block and starting a new one.
- **Side Effects:** The code interacts with the `Sink` trait, which is responsible for external state management. Specifically, it calls `sink.set_end()` to finalize blocks and `sink.open_block()` or `sink.resumable()` to initiate or continue blocks.
- **Error Handling:** The `tick` method returns `Result<()>`, indicating that it can propagate errors originating from the `Sink` implementation (e.g., failure to set an end time).

## 4. Dependencies & Configuration
**Environment & Configuration:**
- None

**Module Dependencies:**
- **Standard/External:** `anyhow`
- **Internal:** [store.rs](/src/store.rs.md)
