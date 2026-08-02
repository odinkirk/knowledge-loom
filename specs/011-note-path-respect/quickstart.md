# Quickstart: Note Path Respect on Creation

**Feature**: 011-note-path-respect  
**Date**: 2026-06-28  

## What Changed

The `create_note` MCP tool now respects forward-slash path separators in the note title, creating notes at nested locations within the knowledge base instead of flattening all notes to the root.

## Before (Bug)

```
create_note(title="Projects/Research/Quarterly Review", content="Q3 results")
→ Creates file: /vault/Projects_Research_Quarterly_Review.md  (root, flattened)
```

## After (Fixed)

```
create_note(title="Projects/Research/Quarterly Review", content="Q3 results")
→ Creates file: /vault/Projects/Research/Quarterly_Review.md  (nested, correct)
→ Returns: "/vault/Projects/Research/Quarterly_Review.md"
```

## Quick Examples

### Create a nested note

```json
{
  "title": "Projects/Research/Quarterly Review",
  "content": "# Quarterly Review\n\nQ3 results are in."
}
```
Result: Note created at `Projects/Research/Quarterly_Review.md`. Intermediate directories created automatically.

### Create a simple note (backward compatible)

```json
{
  "title": "My Note",
  "content": "Hello world"
}
```
Result: Note created at `My_Note.md` in the KB root. Same as before.

### Error: Path traversal

```json
{
  "title": "../../etc/passwd",
  "content": "malicious"
}
```
Result: Error — "Title must not contain '..' path segments"

### Error: Note already exists

```json
{
  "title": "Existing Note",
  "content": "new content"
}
```
Result: Error — "A note already exists at 'Existing_Note.md'. Use edit_note to modify it."

## How to Test

```bash
# Run all tests
cargo test

# Run specifically the create_note tests
cargo test create_note

# Run server tests (integration)
cargo test --test server_tests
```

## Migration Notes

- **Titles with slashes**: If you previously relied on slashes being replaced with underscores (e.g., `"Projects/Research"` → `Projects_Research.md`), this will now create a nested directory structure instead. Rename existing flattened files if needed.
- **Existing note creation**: If you previously called `create_note` on a path that already existed (silently overwriting), you will now get an error. Use `edit_note` instead to modify existing notes.
