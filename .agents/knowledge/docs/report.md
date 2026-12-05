## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **report.rs** | [/report.rs](/report.rs) |

This component provides utility functions for time manipulation, specifically calculating Unix timestamps for the start of the current day and the start of the current week. It also includes a helper function to format raw time durations (in seconds) into a human-readable string format like "2h 14m".

It serves as a foundational utility module within the application, providing standardized time anchors necessary for reporting, logging, and data windowing operations across other services like [report.md](/report.md).

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `fmt_dur(secs: i64) -> String` | Function | Converts a duration in seconds into a human-readable string format (e.g., "2h 14m"). |
| `start_of_today() -> i64` | Function | Returns the Unix timestamp corresponding to midnight at the beginning of the current local day. |
| `start_of_week() -> i64` | Function | Returns the Unix timestamp corresponding to midnight on the preceding Monday of the current week. |
| `now() -> i64` | Function | Returns the current Unix timestamp based on the local system time. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The functions rely on the `chrono` library to handle date and time calculations. `start_of_today` and `start_of_week` calculate the appropriate date based on the current local time and then convert that date/time to a Unix timestamp. `fmt_dur` performs basic arithmetic on the input seconds to determine hours and minutes for formatting.
- **Side Effects:** The `start_of_today()`, `start_of_week()`, and `now()` functions interact with the system clock to retrieve the current time, which constitutes a side effect.
- **Error Handling:** The internal helper function `local_ts` uses `.unwrap_or_else` to handle potential failures during local time conversion, falling back to UTC timestamp if local conversion fails.

## 4. Dependencies & Configuration
**Environment & Configuration:**
No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `chrono`
- **Internal:** None
