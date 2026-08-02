# Quickstart: Filename Space Preservation & Theme Detection On-Demand

**Date**: 2026-08-01
**Spec**: [spec.md](spec.md)

## US1: Create Note with Spaces Preserved

### Space in simple title

```
Tool: create_note
Args: { "title": "Quarterly Review", "content": "Q3 results" }

Result: File created at "Quarterly Review.md" in KB root (space preserved)
```

### Space in nested path

```
Tool: create_note
Args: { "title": "Projects/Budget Report", "content": "budget data" }

Result: File created at "Projects/Budget Report.md" (spaces in both directory and filename)
```

### Problematic character still sanitized

```
Tool: create_note
Args: { "title": "Report: Q3 Results", "content": "data" }

Result: File created at "Report_ Q3 Results.md" (colon → underscore, spaces preserved)
```

### Collision detection still works

```
Tool: create_note
Args: { "title": "Quarterly Review", "content": "duplicate" }

Result: Error — note already exists (must use edit_note to modify)
```

## US2: Detect Themes on Cold Start

### Cold start with existing graph.bin

```
Prerequisite: KB has notes with wikilinks, graph.bin exists from prior reindex session.
Server: Freshly started (no reindex called yet).

Tool: detect_themes
Args: {}

Result: {"Community_0": ["note1", "note2", "note3"], "Community_1": ["note4"]}
```

### Cold start with rank_notes

```
Same fresh server as above.

Tool: rank_notes
Args: {}

Result: [["note1", 1.52], ["note2", 0.89], ["note3", 0.71], ["note4", 0.42]]
```

### After incremental edit (cache invalidated, recomputed)

```
Tool: replace_lines (triggers update_file → cache set to None)
Tool: detect_themes
Args: {}

Result: {"Community_0": [...]} — fresh results computed on demand, not empty
```

### No graph.bin (never indexed)

```
Tool: detect_themes
Args: {}

Result: {} — correct, no graph to analyze
```