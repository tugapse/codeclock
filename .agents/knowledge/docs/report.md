## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **report.rs** | [report.rs](/report.rs) |

This component provides utility functions for time manipulation, specifically calculating Unix timestamps for significant points in time (like the start of the day or week) and formatting time durations into human-readable strings. Its primary responsibility is to standardize time references across the application, ensuring consistent boundaries for data queries and reporting.

This module functions as a core utility service within the application architecture. It is responsible for providing standardized time anchors that other components, such as those handling data retrieval or logging, can rely upon. It does not manage application state but rather provides deterministic, time-based inputs to other services.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `fmt_dur(secs: i64) -> String` | Function | Converts a duration in seconds into a human-readable string format (e.g., "2h 14m", "14m"). |
| `start_of_today() -> i64` | Function | Returns the Unix timestamp corresponding to midnight at the start of the current local day. |
| `start_of_week() -> i64` | Function | Returns the Unix timestamp corresponding to midnight on the preceding Monday of the current week. |
| `now() -> i64` | Function | Returns the current Unix timestamp based on the local system time. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The functions calculate time boundaries by leveraging the `chrono` library to determine the current date and then calculating the appropriate start points (midnight for today, Monday for the week). `fmt_dur` performs basic arithmetic on seconds to separate hours and minutes for formatted output.
- **Side Effects:** The functions `start_of_today()`, `start_of_week()`, and `now()` interact with the system clock to retrieve the current local time, which constitutes a side effect.
- **Error Handling:** The internal helper function `local_ts` uses `.unwrap_or_else` to handle potential failures during local time conversion, falling back to UTC timestamp if local conversion fails.

## 4. Dependencies & Configuration
**Environment & Configuration:**
No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `chrono`
- **Internal:** None
