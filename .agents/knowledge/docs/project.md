## 1. Overview & Purpose
| Component | Source File |
| :--- | :--- |
| Projects | [/src/project.rs](/src/project.rs) |

This component is responsible for identifying and managing distinct development projects within the filesystem structure. It determines which project a given directory, file path, or window title corresponds to, based on configured root directories and repository metadata. Its primary responsibility is to map filesystem locations and application context (like window titles) to a canonical project name, which is derived either from the folder name or the Git repository's `origin` remote name.

This module serves as a core service layer for context awareness within the application. It operates by scanning predefined root paths to build a map of folders to project names, which is then used by other components, such as those handling window events or file operations, to ensure actions are scoped correctly to the intended project, potentially interacting with logic found in [config.md](/config.md) for root definitions.

## 2. Public API & Interfaces
| Entity | Type | Description |
| :--- | :--- | :--- |
| `Projects` | Struct | Holds the list of configured roots and a map from folder names to project names. |
| `Projects::scan` | Function | Scans the provided list of root paths to populate the `Projects` structure, identifying project folders. |
| `Projects::len` | Function | Returns the total count of recognized projects. |
| `Projects::names` | Function | Returns a sorted, unique list of all recognized project names. |
| `Projects::renamed` | Function | Returns a list of tuples where the folder name differs from the assigned project name. |
| `Projects::in_title` | Function | Attempts to find a project name within a given window title string by parsing separators. |
| `Projects::of_path` | Function | Determines the project name associated with a given file system path by checking against configured roots. |
| `Projects::detect` | Function | Combines title and path checking to determine the most likely project name. |
| `repo_name` | Function | Reads Git configuration files within a directory to extract the canonical repository name from the `origin` remote. |
| `name_from_url` | Function | Extracts a clean project name from a raw Git URL string. |
| `strip_markers` | Function | Cleans up extraneous markers (like VS Code decorations) from a title string. |

## 3. Implementation Details & Side Effects
- **Core Logic:** The `Projects::scan` method iterates through provided roots, reads directory entries, and uses `repo_name` to determine the canonical name for each non-hidden folder. `Projects::detect` implements a fallback logic, prioritizing the project name found in the window title before attempting to resolve it via the file path.
- **Side Effects:** The `Projects::scan` function performs filesystem I/O (`std::fs::read_dir`) to inspect directories. The `repo_name` function performs extensive filesystem I/O (`std::fs::read_to_string`) to read `.git/config` files and potentially common directory files to resolve repository metadata.
- **Error Handling:** `Projects::scan` uses `continue` if `std::fs::read_dir` fails for a root. `repo_name` uses `ok()?` chaining to gracefully handle missing files or configuration sections during Git metadata retrieval.

## 4. Dependencies & Configuration
**Environment & Configuration:**
- No environment variables or external configurations required.

**Module Dependencies:**
- **Standard/External:** `std::collections::BTreeMap`, `std::path::{Path, PathBuf}`.
- **Internal:** None referenced from the MANIFEST.
