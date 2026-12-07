## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **weekly** | [src/weekly.rs](/src/weekly.rs) |

This component is responsible for generating comprehensive, time-based reports summarizing activity across different machines, projects, and days for a given week. It processes raw time blocks from a data store to aggregate total time, calculate daily averages, and detail activity by machine and project. The primary output is a set of Markdown files designed to be version-controlled and readable directly on platforms like GitHub.

This module acts as a high-level reporting service within the application architecture. It consumes raw block data from the [Store](/store.md) and uses helper functions to structure and format the data into weekly, daily, and index pages. It interacts with the filesystem to write these reports into a designated repository directory, coordinating with the [Sync](/sync.md) process to ensure reports are rebuilt upon synchronization.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `PATHS` | Constant Array | Defines the relative paths where reports are stored: `["README.md", "reports"]`. |
| `monday_of()` | Function | Calculates the Monday date corresponding to a given `NaiveDate`. |
| `week_path()` | Function | Generates the specific file path string for a given week, following ISO week numbering conventions (e.g., "YYYY/YYYY-WWW.md"). |
| `update()` | Function | Rebuilds all weekly reports in the specified directory from the data store. Returns `true` if any file was changed. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `Week` struct aggregates blocks into weekly summaries, calculating total time, machine shares, and project contributions. The `Week::new` constructor iterates over blocks within a 7-day window, clipping them to the week's boundaries. It then processes daily data, grouping blocks into "Runs" based on session continuity or proximity (`RUN_GAP`) to accurately represent continuous work sessions. The `update` function orchestrates the generation of the weekly page, the front page (`README.md`), and the index page (`reports/README.md`), managing file creation and deletion based on data presence.
- **Side Effects:** The `update` function explicitly interacts with the filesystem (`std::fs`) to read, create directories, and write Markdown files to the specified report directory.
- **Error Handling:** The `update` function returns `anyhow::Result<bool>`, propagating I/O errors from filesystem operations. The `put` helper function checks if the content already exists before writing to prevent unnecessary file modifications.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `std::collections`, `std::fs`, `std::path`, `anyhow`, `chrono`.
- **Internal:** [report](/report.md), [store](/store.md).
