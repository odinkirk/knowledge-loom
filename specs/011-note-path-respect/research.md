# Research: Note Path Respect on Creation

**Feature**: 011-note-path-respect  
**Date**: 2026-06-28  

## Research Task 1: Current `create_note` Implementation

**Decision**: Replace the single `title.replace([' ', '/'], "_")` with a multi-step path resolution function that separates directory traversal from filename sanitization.

**Rationale**: The current implementation at `src/edits.rs:505` conflates two concerns:
1. Path structure (forward slashes as directory separators)
2. Filename sanitization (spaces and unsafe characters to underscores)

These must be separated. The `write_file` method in `src/vault.rs:176-182` already creates parent directories via `fs::create_dir_all(parent)`, so no changes are needed to the vault layer — it will correctly create nested directories if given a nested path.

**Alternatives considered**:
- Adding a separate `path` parameter to the MCP tool: Rejected per spec assumptions — would break backward compatibility and increase API surface unnecessarily.
- Normalizing paths in the server dispatch layer (`src/server.rs`): Rejected — the path resolution logic belongs in `EditManager` where file operations are centralized, not in the protocol dispatch layer.

## Research Task 2: Path Traversal Prevention

**Decision**: Reject any title containing `..` as a path segment (after splitting on `/`).

**Rationale**: The `..` segment in a path context means "parent directory." Even though this is an MCP tool called by AI agents rather than untrusted external users, defense-in-depth is the right default for a file-writing tool. Rejecting `..` segments is simpler and more predictable than trying to canonicalize the path and verify it stays within the KB root.

**Alternatives considered**:
- Canonicalize the path and verify it stays within KB root (Option C): More complex, requires resolving symlinks and comparing canonical paths. Overkill for this use case.
- Silently strip `..` segments (Option B): Could produce surprising results — the user might not realize their path was modified.

## Research Task 3: Cross-Platform Filename Sanitization

**Decision**: Replace the following characters with underscores in the leaf filename only: spaces, `:`, `<`, `>`, `|`, `?`, `*`, `\`, and ASCII control characters (0x00-0x1F).

**Rationale**: These characters are problematic on Windows (NTFS/ReFS) and some are problematic on other filesystems. Since Knowledge Loom targets Linux, macOS, and Windows, the safest approach is to sanitize the leaf filename to be valid on all platforms. Directory segment names should also be sanitized for the same reason — a directory named `Projects:Research` would fail on Windows.

**Alternatives considered**:
- Leave problematic characters as-is (Option C): Would create files that work on Linux/macOS but fail on Windows. Not acceptable for a cross-platform tool.
- Reject titles with problematic characters (Option A): Too aggressive — users may legitimately include colons in note titles. Replacement is more user-friendly.

**Implementation detail**: The sanitization should be applied to:
1. Each directory segment (after splitting on `/`)
2. The leaf filename segment
This ensures the entire path is cross-platform safe, not just the final filename.

## Research Task 4: Existing File Detection

**Decision**: Check if the target file path exists before writing, and return an error if it does.

**Rationale**: The current `create_note` uses `vault_lock.write_file()` which silently overwrites. Since this tool is called by AI agents that may not realize a note already exists, silently overwriting could destroy content. The caller should use `edit_note` to modify existing notes.

**Alternatives considered**:
- Silently overwrite (current behavior, Option B): Risk of data loss.
- Return a warning but overwrite (Option C): Ambiguous — callers might not check for warnings in the result string.

**Race condition note**: There is a TOCTOU (time-of-check-to-time-of-use) window between the existence check and the write. This is acceptable for this use case since the tool is called by a single-threaded MCP server and the vault lock serializes file operations.

## Research Task 5: Directory Collision Detection

**Decision**: After resolving the full file path, check if the path (or any parent segment) already exists as a directory when the target is supposed to be a file.

**Rationale**: If `Projects` exists as a directory and the user creates a note titled "Projects", the system would try to create a file named `Projects.md` — which is fine. But if the title is just "Projects" (no `.md` collision), the resolved path would be `Projects.md`, which is distinct from the `Projects/` directory. The real collision case is when a directory exists at the exact target file path (e.g., someone created a directory named `Projects.md/`). This is an edge case but should still error clearly.

**Alternatives considered**:
- Skip directory collision check: Would produce a confusing I/O error from the filesystem instead of a clear application-level error.

## Research Task 6: Separator Normalization

**Decision**: 
1. Strip leading `/` characters from the title
2. Reject trailing `/` characters (error, per clarification)
3. Collapse consecutive `/` into a single `/`
4. Split on `/` to get path segments
5. Filter out empty segments (handles cases like `Projects//Research`)

**Rationale**: Leading separators would make the path absolute (escaping KB root). Trailing separators imply the user intended a directory, not a file. Consecutive separators are likely typos. Filtering empty segments after splitting handles the collapse naturally.

**Alternatives considered**:
- Silently strip trailing separators (Option B from clarification): Rejected per user clarification — erroring is more explicit and prevents silent data placement mistakes.
