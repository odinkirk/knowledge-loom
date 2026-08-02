# Data Model: Note Path Respect on Creation

**Feature**: 011-note-path-respect  
**Date**: 2026-06-28  

## Entities

### NoteTitle (input)

The user-provided string passed to `create_note(title, content)`. May contain forward-slash path separators to indicate a desired nested location.

**Attributes**:
- `raw`: The original string as received from the caller
- `segments`: `Vec<String>` — path segments after splitting on `/`, with empty segments filtered out and `..` segments rejected
- `leaf_filename`: `String` — the final segment with sanitization applied and `.md` appended

**Validation Rules**:
- Must not be empty after processing
- Must not contain `..` as any segment
- Must not end with `/` (trailing separator)
- After splitting, must have at least one non-empty segment
- Each segment must not be empty after sanitization

**State Transitions**:
```
raw title
  → strip leading `/`
  → reject if trailing `/` present
  → reject if any segment is `..`
  → split on `/`
  → filter empty segments
  → sanitize each segment (replace spaces + problematic chars with `_`)
  → append `.md` to leaf segment
  → join segments into relative path
```

### ResolvedNotePath (derived)

The computed relative path within the knowledge base root, ready for file creation.

**Attributes**:
- `relative_path`: `PathBuf` — relative path from KB root (e.g., `Projects/Research/Quarterly_Review.md`)
- `absolute_path`: `PathBuf` — `kb_root.join(relative_path)` (e.g., `/vault/Projects/Research/Quarterly_Review.md`)

**Validation Rules**:
- `absolute_path` must start with `kb_root` (path traversal check)
- `absolute_path` must not already exist as a file (no silent overwrite)
- `absolute_path` must not already exist as a directory (no directory collision)

**Relationships**:
- Derived 1:1 from `NoteTitle` via the resolution algorithm
- Joined with `KnowledgeBaseRoot` to produce `absolute_path`

### KnowledgeBaseRoot (existing)

The top-level directory of the knowledge base. All note paths are resolved relative to this root.

**Attributes**:
- `path`: `PathBuf` — absolute path to the KB root directory

**Relationships**:
- 1:many with `ResolvedNotePath` — all note paths are children of KB root

## Path Resolution Algorithm

```
fn resolve_note_path(title: &str, kb_root: &Path) -> Result<PathBuf, NotePathError>:
  1. if title.is_empty() → return Err(EmptyTitle)
  2. stripped = title.trim_start_matches('/')
  3. if stripped.ends_with('/') → return Err(TrailingSeparator)
  4. segments = stripped.split('/').collect()
  5. if any segment == ".." → return Err(PathTraversal)
  6. segments = segments.filter(|s| !s.is_empty())  // collapse consecutive separators
  7. if segments.is_empty() → return Err(EmptyTitle)
  8. sanitized_segments = segments.map(sanitize_filename)  // replace spaces + problematic chars with _
  9. leaf = sanitized_segments.last() + ".md"
 10. relative = sanitized_segments[..-1].join('/') + '/' + leaf  (or just leaf if single segment)
 11. absolute = kb_root.join(relative)
 12. if absolute.exists() && absolute.is_file() → return Err(NoteAlreadyExists)
 13. if absolute.exists() && absolute.is_dir() → return Err(DirectoryCollision)
 14. return Ok(absolute)
```

### Sanitization Function

```
fn sanitize_filename(segment: &str) -> String:
  segment.chars().map(|c| {
    if c == ' ' || c == ':' || c == '<' || c == '>' || c == '|' || c == '?' || c == '*' || c == '\\' || c.is_control() {
      '_'
    } else {
      c
    }
  }).collect()
```

## Error Types

| Error | Condition | Message Pattern |
|-------|-----------|-----------------|
| `EmptyTitle` | Title is empty or only separators | "Title must not be empty" |
| `TrailingSeparator` | Title ends with `/` | "Title must not end with a path separator" |
| `PathTraversal` | Any segment is `..` | "Title must not contain '..' path segments" |
| `NoteAlreadyExists` | Target file path already exists | "A note already exists at '{path}'. Use edit_note to modify it." |
| `DirectoryCollision` | Target path is an existing directory | "A directory already exists at '{path}'" |
