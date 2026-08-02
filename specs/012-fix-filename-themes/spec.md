# Feature Specification: Filename Space Preservation & Theme Detection On-Demand

**Feature Branch**: `012-fix-filename-themes`  
**Created**: 2026-08-01  
**Status**: Draft  
**Input**: User description: "Two bugs to fix. First, create_note replaces spaces in the leaf filename with underscores — spaces are not problematic on macOS/Linux and should be preserved; only truly cross-platform-unsafe characters (:, <, >, |, ?, *, \, control chars) should be sanitized. Second, the detect_themes MCP tool returns empty {} on every cold server start because cached_communities is initialized to None and only populated during a full reindex --force run in-process — the tool should compute themes on demand when the cache is empty and the graph has nodes (the same bug also affects rank_notes via cached_pagerank)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Preserve Spaces in Note Filenames (Priority: P1)

A knowledge worker creates a note with a title containing spaces (e.g., "Quarterly Review"). The system creates the file with spaces preserved in the filename (`Quarterly Review.md`), not flattened to underscores (`Quarterly_Review.md`). Only characters that are genuinely problematic across all supported platforms — `:`, `<`, `>`, `|`, `?`, `*`, `\`, and ASCII control characters — are replaced with underscores. Spaces, which are valid filename characters on macOS and Linux, are preserved in both directory segments and the leaf filename.

**Why this priority**: Space-to-underscore replacement destroys human readability of filenames in the vault. When users browse their knowledge base in a file manager or terminal, `Quarterly Review.md` is far more legible than `Quarterly_Review.md`. This was an over-aggressive sanitization decision inherited from the pre-sprint-11 codebase and codified in sprint 11's FR-003; it should be corrected.

**Independent Test**: Create a note titled "Quarterly Review" and verify the file exists at `Quarterly Review.md` (with a space), not `Quarterly_Review.md`. Create a note titled "Projects/Budget Report" and verify it lands at `Projects/Budget Report.md` with the space preserved in both the directory and leaf segments.

**Acceptance Scenarios**:

1. **Given** an empty knowledge base, **When** the user creates a note titled "Quarterly Review" with content "Q3 results", **Then** the file is created as `Quarterly Review.md` at the knowledge base root, with the space preserved.
2. **Given** an empty knowledge base, **When** the user creates a note titled "Projects/Budget Report" with content "budget data", **Then** the file is created at `Projects/Budget Report.md`, with spaces preserved in both the directory name and the filename.
3. **Given** an empty knowledge base, **When** the user creates a note titled "Report: Q3 Results", **Then** the colon is replaced with an underscore (`Report_ Q3 Results.md`) since colons are problematic on macOS, but the spaces are preserved.
4. **Given** a knowledge base where a note named `Quarterly Review.md` already exists, **When** the user attempts to create another note with the same title, **Then** the system returns an error indicating the note already exists (backward compatibility with sprint 11's collision detection).
5. **Given** an empty knowledge base, **When** the user creates a note titled "Simple Note", **Then** the file is created as `Simple Note.md` (space preserved, not `Simple_Note.md`).

---

### User Story 2 - Detect Themes Returns Results on Cold Start (Priority: P2)

A knowledge worker starts the MCP server and immediately calls the `detect_themes` tool. Instead of receiving an empty `{}` response, the tool computes theme/community data on demand from the graph loaded from disk and returns meaningful results. The same lazy-compute behavior fixes `rank_notes`, which also returns empty on cold start due to the same caching bug.

**Why this priority**: `detect_themes` and `rank_notes` are advertised MCP tools that silently return empty results on every cold server start. This makes them appear broken to any user who hasn't manually triggered a full `reindex --force` in the current server process. The tools are non-functional without an undocumented prerequisite.

**Independent Test**: Start the MCP server against a knowledge base that has at least two notes linked by wikilinks and a valid `graph.bin` on disk. Without running any reindex, call `detect_themes` and verify the response contains at least one community. Call `rank_notes` and verify the response contains at least one ranked note.

**Acceptance Scenarios**:

1. **Given** a knowledge base with linked notes and a valid `graph.bin` on disk, **When** the MCP server is freshly started and the user calls `detect_themes`, **Then** the tool returns at least one community with its member notes instead of `{}`.
2. **Given** the same fresh server start, **When** the user calls `rank_notes`, **Then** the tool returns PageRank scores for at least one note instead of `{}`.
3. **Given** a knowledge base with no `graph.bin` on disk (never indexed), **When** the user calls `detect_themes`, **Then** the tool returns `{}` (no graph to analyze — this is correct behavior, not a bug).
4. **Given** an MCP server where `detect_themes` was called and returned results, **When** an edit invalidates the graph (e.g., `replace_lines` triggers `update_file`), **Then** the next call to `detect_themes` computes fresh results rather than returning stale cached data.
5. **Given** a knowledge base with a single unlinked note, **When** the user calls `detect_themes` on a fresh server, **Then** the tool returns one community containing that single note.

---

### Edge Cases

- What happens when the leaf filename consists entirely of spaces (e.g., "Projects/   ")? After stripping leading/trailing separators and filtering empty segments, this should be rejected as an empty title error.
- What happens when a directory segment contains a colon (e.g., "Reports:Q3/Budget")? The colon is sanitized to an underscore in the directory name since colons are problematic on macOS path components.
- What happens when `get_cached_analytics` is called concurrently from multiple MCP tool dispatches? The lazy computation must be atomic — only one computation runs, others wait for the result.
- What happens when the graph is loaded from disk but has zero nodes (empty vault)? `detect_themes` returns `{}` — this is correct, not a bug.
- What happens when `detect_communities` computation is slow (large graph)? The MCP tool dispatch must remain async and not block other tool calls.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST preserve spaces in note filenames (both directory segments and leaf filename) when creating notes via `create_note`.
- **FR-002**: System MUST replace only truly cross-platform-unsafe characters (`:`, `<`, `>`, `|`, `?`, `*`, `\`, ASCII control chars U+0000–U+001F) with underscores during filename sanitization.
- **FR-003**: System MUST NOT replace forward slashes (`/`) during sanitization — they are handled as path separators by `resolve_note_path`.
- **FR-004**: System MUST maintain all existing path validation from sprint 011: empty title rejection, trailing separator rejection, path traversal (`..`) rejection, existing file collision detection, and directory collision detection.
- **FR-005**: `detect_themes` MUST return computed community results when the graph has nodes and cached communities are not available, rather than silently returning `{}`.
- **FR-006**: `rank_notes` MUST return computed PageRank results when the graph has nodes and cached PageRank is not available, rather than silently returning `{}`.
- **FR-007**: Lazy computation of cached analytics MUST be atomic — concurrent tool dispatches must not trigger duplicate computations or produce inconsistent results.
- **FR-008**: After an incremental graph update (via `update_file`), the next call to `detect_themes` or `rank_notes` MUST recompute fresh results rather than returning stale or empty data.
- **FR-009**: When the graph has zero nodes (empty vault or no `graph.bin`), `detect_themes` and `rank_notes` MUST return `{}` — this is valid, not an error condition.

### Key Entities

- **Note Filename**: The leaf segment of a note's path within the knowledge base. Sanitization applies only to characters genuinely unsafe across platforms. Spaces are preserved.
- **Cached Analytics**: In-memory cache storing computed graph analytics. When absent, the system must compute on demand if the underlying graph is non-empty.
- **Graph State**: The in-memory wikilink graph loaded from disk. May contain nodes and edges even when analytics caches have not been populated.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Notes created with spaces in titles have spaces preserved in their filenames (verifiable by checking filesystem after creation).
- **SC-002**: Notes created with genuinely problematic characters (`:`, `<`, `>`, `|`, `?`, `*`, `\`, control chars) have those characters replaced with underscores.
- **SC-003**: `detect_themes` returns non-empty results on a cold server start when the knowledge base has linked notes, without requiring a prior reindex.
- **SC-004**: `rank_notes` returns non-empty results on a cold server start when the knowledge base has notes, without requiring a prior reindex.
- **SC-005**: All existing sprint 011 path validation tests continue to pass (backward compatibility for error cases).

## Assumptions

- Existing notes with underscores in their filenames (created under sprint 011 behavior) will NOT be migrated — only new note creation is affected.
- The target platforms for "cross-platform-unsafe" characters are macOS, Linux, and Windows. Spaces are valid on all three; the characters `: < > | ? * \` and control chars are not.
- The on-demand computation cost for community detection and PageRank is acceptable within the MCP tool dispatch latency budget for typical vault sizes (hundreds to low thousands of notes).
- `graph.bin` may exist on disk from a prior reindex session even when the current server process has not run a full reindex.

## Knowledge Loom Specific Requirements

### MCP Protocol Requirements

- **MCP-001**: Tool MUST follow rmcp 1.2 specification
- **MCP-002**: Tool MUST maintain backward compatibility with existing clients — tool signatures (`title`, `content` for `create_note`; no params for `detect_themes` and `rank_notes`) are unchanged
- **MCP-003**: Tool MUST include protocol tests in `tests/server_tests.rs`
- **MCP-004**: Tool MUST document tool signatures and return types
- **MCP-005**: Tool MUST handle errors gracefully and return appropriate error messages

### Graph Analytics Requirements

- **GRAPH-001**: Graph operations MUST use Petgraph for graph data structures
- **GRAPH-002**: Graph MUST support PageRank ranking via on-demand computation when cache is empty
- **GRAPH-003**: Graph MUST support community detection via on-demand computation when cache is empty
- **GRAPH-004**: Graph analytics computation MUST be atomic under concurrent access
- **GRAPH-005**: Graph MUST handle empty graphs gracefully (return empty results, not errors)

### Testing Requirements

- **TEST-001**: Unit tests MUST achieve 80% minimum code coverage for modified code
- **TEST-002**: Integration tests MUST verify space preservation in created note filenames
- **TEST-003**: Integration tests MUST verify `detect_themes` returns non-empty results on cold start with a pre-existing `graph.bin`
- **TEST-004**: Integration tests MUST verify `rank_notes` returns non-empty results on cold start with a pre-existing `graph.bin`
- **TEST-005**: Tests MUST be deterministic (no flaky tests)
- **TEST-006**: Error paths MUST be tested alongside success paths
- **TEST-007**: Existing sprint 011 tests MUST continue to pass (backward compatibility for path validation)

### Module Impact

**Affected Modules** (select all that apply):
- [x] Graph (`src/graph.rs`)
- [ ] BM25 (`src/bm25.rs`)
- [ ] Search (`src/search.rs`)
- [ ] Embed (`src/embed/`)
- [x] Server (`src/server.rs`)
- [x] Edits (`src/edits.rs`)
- [ ] Daemon (`src/daemon.rs`)
- [ ] Vault (`src/vault.rs`)
- [ ] Web (`src/web.rs`)
- [ ] Other: [specify]

**New Modules Required** (if any):
- [x] No

### Documentation Requirements

- **DOC-001**: Public functions MUST have doc comments (`///`)
- **DOC-002**: Complex algorithms MUST have inline comments
- **DOC-003**: Architecture changes MUST update `ARCHITECTURE.md`
- **DOC-004**: New features MUST update `CHANGELOG.md`
- **DOC-005**: The `create_note` tool description in `src/server.rs` MUST be updated to reflect that spaces are preserved in filenames
