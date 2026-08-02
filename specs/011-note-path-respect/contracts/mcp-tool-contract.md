# MCP Tool Contract: create_note

**Feature**: 011-note-path-respect  
**Date**: 2026-06-28  

## Tool Signature

```json
{
  "name": "create_note",
  "description": "Create note from title and content. The title may contain forward-slash path separators to specify a nested directory location within the knowledge base (e.g., \"Projects/Research/My Note\" creates the file at Projects/Research/My_Note.md). Returns the full path of the created note.",
  "schema": {
    "type": "object",
    "properties": {
      "title": {
        "type": "string",
        "description": "Note title. May contain forward-slash path separators for nested placement. Spaces and special characters in the filename are replaced with underscores. Must not contain '..' segments or trailing slashes."
      },
      "content": {
        "type": "string",
        "description": "Markdown content for the note."
      }
    },
    "required": ["title", "content"]
  }
}
```

## Behavior Contract

### Input → Output Mapping

| Input Title | Resolved Path | Result |
|-------------|---------------|--------|
| `"Simple Note"` | `Simple_Note.md` | Created at KB root |
| `"Projects/Research/Quarterly Review"` | `Projects/Research/Quarterly_Review.md` | Created nested; dirs auto-created |
| `"/Projects/Note"` | `Projects/Note.md` | Leading `/` stripped; created nested |
| `"Projects//Research///Note"` | `Projects/Research/Note.md` | Consecutive separators collapsed |
| `"Projects/Research/"` | — | Error: trailing separator |
| `"../../etc/passwd"` | — | Error: path traversal |
| `""` | — | Error: empty title |
| `"///"` | — | Error: empty title (only separators) |
| `"Projects"` (dir exists) | `Projects.md` | Created (no collision — different name) |
| `"Existing Note"` (file exists) | — | Error: note already exists |

### Return Values

**Success**: Returns the absolute path of the created note as a string.
```
"/vault/Projects/Research/Quarterly_Review.md"
```

**Error**: Returns an error string describing the validation failure.
```
"Title must not end with a path separator"
```

### Backward Compatibility

- **Unchanged**: Tool name (`create_note`), parameter names (`title`, `content`), parameter types (both `string`)
- **Unchanged**: Simple titles (no `/`) produce the same result as before — file at KB root with spaces replaced by underscores and `.md` appended
- **Changed**: Titles containing `/` now create nested paths instead of having slashes replaced with underscores. This is the intended bug fix.
- **Changed**: Titles that would create a file at an existing path now error instead of silently overwriting. Callers must use `edit_note` to modify existing notes.

## Protocol Compliance

- **rmcp 1.2**: Tool follows the standard MCP tool definition format
- **No new parameters**: The existing `title` parameter absorbs path information
- **Error handling**: Validation errors are returned as string errors via the standard MCP error path (same as existing `create_note` error handling)
