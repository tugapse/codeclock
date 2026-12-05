## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **weekly** | [src/weekly.rs](/src/weekly.rs) |

This component is responsible for generating comprehensive, time-based Markdown reports summarizing activity over weekly periods. It processes raw time blocks stored in a database, aggregates them by machine, project, and day, and formats this data into structured reports suitable for version control systems like Git.

This module acts as a high-level reporting service within the application architecture. It consumes raw data from the [store](/store.md) and utilizes formatting utilities from [report](/report.md) to construct three primary types of output: a weekly detail page (`reports/<YYYY>/<YYYY>-W<WW>.md`), a current week summary (`README.md`), and a global index of all weeks (`reports/README.md`).

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `PATHS` | Constant | An array of strings defining the paths where reports are placed in the repository. |
| `monday_of(day: NaiveDate)` | Function | Calculates the date corresponding to Monday of the week containing the input `day`. |
| `week_path(monday: NaiveDate)` | Function | Generates the file path string for a specific ISO week, formatted as `YYYY/YYYY-WWW.md`. |
| `update(store: &Store, dir: &Path, today: NaiveDate)` | Function | The primary entry point. Rebuilds all weekly reports in the specified directory (`dir`) based on the data in the `store`, returning `true` if any file was written or deleted. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `Week` struct aggregates blocks into weekly summaries. It calculates total time, daily totals, and project shares. The `Run` struct logic handles grouping blocks into continuous sessions, accounting for a `RUN_GAP` to correctly merge adjacent or closely spaced activity blocks. The `update` function iterates through all relevant weeks, generates the necessary Markdown pages (`week_page`, `front_page`, `index_page`), and uses the `put` helper to write or overwrite files in the target directory.
- **Side Effects:** The code explicitly interacts with the filesystem via `std::fs` functions (`read_to_string`, `create_dir_all`, `write`, `read_dir`, `remove_file`, `remove_dir`) when executing the `update` function to write or clean up report files.
- **Error Handling:** The `update` function returns `anyhow::Result<bool>`, propagating I/O errors from filesystem operations. The `put` helper checks if the target file already contains the exact content before writing, preventing unnecessary modifications.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- None

**Module Dependencies:**
- **Standard/External:** `std::collections`, `std::fs`, `std::path`, `chrono`, `anyhow`
- **Internal:** [report](/report.md), [store](/store.md)
