## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| **Projects** | [src/project.rs](/src/project.rs) |

This component is responsible for identifying and managing distinct software projects within the file system structure. It determines which project a given folder, file path, or window title belongs to, primarily by scanning configured root directories for project subfolders. The core logic distinguishes between a folder's name and its canonical project name, which is derived from the associated Git repository's remote origin.

This module serves as a critical service layer component within the application architecture. It provides methods to map file system locations (`of_path`) and application context (window titles via `in_title`) to a canonical project identifier. It interacts with filesystem metadata (like `.git` configurations) to resolve project names, fitting into the overall context management system alongside components like [config.rs](/config.md) for configuration loading.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Projects` | Struct | Holds the list of configured roots and a map from folder names to project names. |
| `Projects::scan` | Function | Scans a provided list of root paths to build the `Projects` structure, identifying project folders. |
| `Projects::from_names` | Function | A test helper to construct a `Projects` instance from a list of names. |
| `Projects::len` | Method | Returns the total count of identified projects. |
| `Projects::names` | Method | Returns a sorted, unique list of all identified project names. |
| `Projects::renamed` | Method | Returns a list of tuples where the folder name differs from the project name. |
| `Projects::in_title` | Method | Attempts to find the project name associated with a given window title string by parsing separators. |
| `Projects::of_path` | Method | Determines the project name for a given file system path by checking against configured roots. |
| `Projects::detect` | Method | Determines the project name by first checking the title, falling back to the working directory path if the title match fails. |
| `repo_name` | Function | Reads Git configuration files within a directory to determine the canonical repository name from the `origin` remote URL. |
| `strip_markers` | Function | Cleans up window titles by removing common VS Code decorations like dirty markers (`●`) and remote tags (`[SSH: ...]`). |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `Projects::scan` method iterates through provided root directories, reading directory entries. For each non-hidden directory, it attempts to resolve the canonical project name using `repo_name`. `repo_name` recursively reads `.git/config` files to extract remote URLs, prioritizing the "origin" remote. `Projects::detect` implements a prioritized lookup: title parsing first, then path resolution.
- **Side Effects:** The code explicitly interacts with the filesystem via `std::fs::read_dir`, `std::fs::read_to_string`, and `Path::strip_prefix` to scan directories and read Git configuration files.
- **Error Handling:** `Projects::scan` uses `continue` if `std::fs::read_dir` fails for a root. `repo_name` uses `ok()?` chaining to gracefully handle missing or unreadable configuration files during Git metadata extraction.

## 4. Dependencies & Configuration
**Environment & Configuration:**
No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `std::collections::BTreeMap`, `std::path::{Path, PathBuf}`.
- **Internal:** None.
