# MCP Tool Contract: Filename Space Preservation & Theme Detection On-Demand

**Date**: 2026-08-01
**Spec**: [spec.md](../spec.md)

## Tool: `create_note` (Modified Behavior)

**Signature**: Unchanged — `title: string`, `content: string`

**Behavior Change**: Spaces in the title are preserved in the filename. Only cross-platform-unsafe characters are sanitized.

### Input → Output Mapping

| Input Title | Old Output (Sprint 011) | New Output (Sprint 012) |
|-------------|------------------------|------------------------|
| `"Simple Note"` | `Simple_Note.md` | `Simple Note.md` |
| `"Projects/Research/Quarterly Review"` | `Projects/Research/Quarterly_Review.md` | `Projects/Research/Quarterly Review.md` |
| `"Report: Q3"` | `Report__Q3.md` | `Report_ Q3.md` |
| `"A/B/C/Deep Note"` | `A/B/C/Deep_Note.md` | `A/B/C/Deep Note.md` |
| `"Projects/Research/"` | Error: trailing separator | Error: trailing separator (unchanged) |
| `"../../etc/passwd"` | Error: path traversal | Error: path traversal (unchanged) |
| `""` | Error: empty title | Error: empty title (unchanged) |
| `"///"` | Error: empty title | Error: empty title (unchanged) |
| `"Report<Q3>"` | `Report_Q3_.md` | `Report_Q3_.md` (unchanged — `<` and `>` still sanitized) |

### Tool Description (Updated)

```
Create note from title and content. The title may contain forward-slash path separators to specify a nested directory location within the knowledge base (e.g., "Projects/Research/My Note" creates the file at Projects/Research/My Note.md). Spaces in note titles are preserved in the filename. Only genuinely cross-platform-unsafe characters (:, <, >, |, ?, *, \, control chars) are replaced with underscores. Must not contain '..' segments or trailing slashes. Returns the full path of the created note.
```

## Tool: `detect_themes` (Modified Behavior)

**Signature**: Unchanged — no parameters

**Behavior Change**: When the analytics cache is empty (`None`) and the graph has loaded nodes, the tool computes community detection on demand instead of returning `{}`.

### Input → Output Mapping

| Server State | Old Output | New Output |
|-------------|-----------|------------|
| Cold start, `graph.bin` exists with nodes | `{}` | `{"Community_0": ["note1", "note2"], ...}` |
| Cold start, no `graph.bin` | `{}` | `{}` (unchanged — no graph) |
| After `reindex --force` | `{"Community_0": [...]}` | `{"Community_0": [...]}` (unchanged — cache populated) |
| After `replace_lines` (cache invalidated) | `{}` | `{"Community_0": [...]}` (recomputed on demand) |

## Tool: `rank_notes` (Modified Behavior)

**Signature**: Unchanged — no parameters

**Behavior Change**: When the analytics cache is empty (`None`) and the graph has loaded nodes, the tool computes PageRank on demand instead of returning `[]` (empty JSON array).

### Input → Output Mapping

| Server State | Old Output | New Output |
|-------------|-----------|------------|
| Cold start, `graph.bin` exists with nodes | `[]` | `[["note1", 1.5], ["note2", 0.8], ...]` |
| Cold start, no `graph.bin` | `[]` | `[]` (unchanged) |
| After `reindex --force` | `[["note1", ...], ...]` | Unchanged |
| After `replace_lines` (cache invalidated) | `[]` | `[["note1", ...], ...]` (recomputed) |