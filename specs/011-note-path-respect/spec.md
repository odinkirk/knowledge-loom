# Feature Specification: Note Path Respect on Creation

**Feature Branch**: `011-note-path-respect`  
**Created**: 2026-06-28  
**Status**: Draft  
**Input**: User description: "Adding a new note should respect the path given, not place the note at root"

## Clarifications

### Session 2026-06-28

- Q: Should titles containing `..` path segments be handled, and how? → A: Reject titles containing `..` path segments with an error (Option A)
- Q: How should trailing path separators in titles be handled? → A: Reject trailing separators with a clear error (Option A)
- Q: Should characters problematic for cross-platform filenames (e.g., `:`, `<`, `>`, `\|`, `?`, `*`) be sanitized? → A: Replace problematic characters with underscores in the leaf filename only (Option B)
- Q: Should creating a note at a path where a note already exists overwrite or error? → A: Error when a note already exists; agent must use `edit_note` to modify (Option A)

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Create Note at Nested Path (Priority: P1)

A knowledge worker creates a new note with a title that includes a path prefix (e.g., "Projects/Research/Quarterly Review"). The system creates the note at the specified nested location within the knowledge base, creating any intermediate directories that do not yet exist, rather than flattening the path into a single filename at the root.

**Why this priority**: This is the core bug. Users who organize notes into folders lose their intended structure because path separators in the title are silently replaced with underscores, placing every note at the root. This directly undermines the knowledge base's organizational value.

**Independent Test**: Create a note with a title like "Projects/Research/My Note" and verify the file appears at the nested path `Projects/Research/My_Note.md` within the knowledge base, not at root as `Projects_Research_My_Note.md`.

**Acceptance Scenarios**:

1. **Given** an empty knowledge base, **When** the user creates a note titled "Projects/Research/Quarterly Review" with content "Q3 results", **Then** the note file is created at the nested path `Projects/Research/Quarterly_Review.md` within the knowledge base root, and intermediate directories `Projects/` and `Projects/Research/` are created automatically.
2. **Given** a knowledge base that already has a `Projects/` directory, **When** the user creates a note titled "Projects/Research/New Topic", **Then** the existing `Projects/` directory is reused, `Research/` is created if missing, and the note is placed at `Projects/Research/New_Topic.md`.
3. **Given** a user creating a note titled "Simple Note" with no path separators, **When** the note is created, **Then** it is placed at `Simple_Note.md` in the knowledge base root, preserving backward compatibility with existing behavior for simple titles.

---

### User Story 2 - Reindex After Nested Note Creation (Priority: P2)

After a note is created at a nested path, the search index is updated so the new note is immediately discoverable via search, just as it would be for a root-level note.

**Why this priority**: A note that cannot be found is useless. The reindexing step already exists for root-level notes; this story ensures it continues to work correctly when the note is at a nested path.

**Independent Test**: Create a note at a nested path, then immediately search for unique content from that note and verify it appears in search results.

**Acceptance Scenarios**:

1. **Given** a knowledge base with a working search index, **When** the user creates a note at path "Projects/Research/Findings" with unique content "pathfindermarker123", **Then** a subsequent search for "pathfindermarker123" returns the newly created note in its results.
2. **Given** a note created at a nested path, **When** the user performs a full reindex, **Then** the nested note is included in the index without errors.

---

### User Story 3 - Error Handling for Invalid Paths (Priority: P3)

When a user provides a title that results in an invalid or unsafe file path, the system returns a clear error message rather than silently failing or creating files in unexpected locations.

**Why this priority**: Edge case handling prevents data loss and user confusion, but does not block the primary fix.

**Independent Test**: Attempt to create a note with an empty title or a title consisting only of path separators, and verify a descriptive error is returned.

**Acceptance Scenarios**:

1. **Given** a user creating a note with an empty title, **When** the creation is attempted, **Then** the system returns an error indicating the title must not be empty.
2. **Given** a user creating a note with a title consisting only of path separators (e.g., "///"), **When** the creation is attempted, **Then** the system returns an error indicating the resulting filename is invalid.
3. **Given** a user creating a note with a title containing a trailing path separator (e.g., "Projects/Research/"), **When** the creation is attempted, **Then** the system returns a clear error indicating the title must not end with a path separator.

---

### Edge Cases

- What happens when the title contains characters problematic for cross-platform filenames (e.g., `:`, `<`, `>`, `|`, `?`, `*`)? These characters should be replaced with underscores in the leaf filename only, ensuring the file is valid across operating systems.
- What happens when a note with the same path already exists? The system should return a clear error indicating the note already exists, rather than silently overwriting it. The caller must use `edit_note` to modify an existing note.
- What happens when the title contains leading path separators (e.g., "/Projects/Note")? Leading separators should be stripped so the path is resolved relative to the knowledge base root, not an absolute filesystem path.
- What happens when the title contains multiple consecutive path separators (e.g., "Projects//Research///Note")? Consecutive separators should be collapsed into a single separator.
- What happens when a directory already exists at the target note path (e.g., "Projects" exists as a directory and the user creates a note titled "Projects")? The system should return a clear error indicating a directory already exists at that path.
- What happens when the title contains `..` path segments (e.g., "../../etc/passwd" or "Projects/../Secret")? The system should reject the title with a clear error to prevent path traversal outside the knowledge base root.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST respect forward-slash path separators in the note title when determining the file location, using them to create a nested directory structure within the knowledge base root.
- **FR-002**: System MUST create intermediate directories that do not yet exist when a note is created at a nested path.
- **FR-003**: System MUST replace spaces and cross-platform problematic characters (`:`, `<`, `>`, `|`, `?`, `*`, control characters) with underscores in the final filename segment, preserving portability across operating systems.
- **FR-004**: System MUST NOT replace forward slashes with underscores; slashes must be interpreted as path separators.
- **FR-005**: System MUST append the `.md` extension to the leaf filename, preserving current behavior.
- **FR-006**: System MUST return the full path of the created note to the caller, reflecting the actual nested location.
- **FR-007**: System MUST trigger a reindex of the newly created file so it is immediately searchable, consistent with existing behavior for root-level notes.
- **FR-008**: System MUST reject titles that would result in an empty filename after path processing (e.g., empty string, only separators).
- **FR-009**: System MUST collapse multiple consecutive path separators into a single separator.
- **FR-010**: System MUST strip leading path separators so the resulting path is always relative to the knowledge base root.
- **FR-011**: System MUST return a clear error when the target path collides with an existing directory.
- **FR-012**: System MUST reject titles containing `..` path segments to prevent path traversal outside the knowledge base root, returning a clear error.
- **FR-013**: System MUST reject titles with trailing path separators, returning a clear error indicating the title must not end with a separator.
- **FR-014**: System MUST return a clear error when a note file already exists at the target path, rather than silently overwriting it. The caller must use `edit_note` to modify an existing note.

### Key Entities

- **Note Title**: The user-provided string that may contain forward-slash path separators indicating a desired nested location within the knowledge base. The final segment becomes the filename (with spaces replaced by underscores and `.md` appended).
- **Note Path**: The resolved relative path within the knowledge base root, derived from the note title by interpreting forward slashes as directory separators.
- **Knowledge Base Root**: The top-level directory of the knowledge base. All note paths are resolved relative to this root.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of notes created with path-containing titles are placed at the correct nested location within the knowledge base, not at the root.
- **SC-002**: Notes created at nested paths are discoverable via search within the same indexing window as root-level notes (no additional latency).
- **SC-003**: 100% of notes created with simple titles (no path separators) continue to be placed at the knowledge base root, preserving full backward compatibility.
- **SC-004**: All invalid path inputs (empty title, separator-only title, directory collision, path traversal via `..` segments, trailing separator, existing note at target path) produce a descriptive error message rather than silent failures or misplaced files.

## Assumptions

- The knowledge base uses forward slashes as the canonical path separator across all supported operating systems.
- Backslashes in note titles are treated as literal characters (not path separators) and are replaced with underscores in the leaf filename as part of cross-platform character sanitization.
- Overwriting an existing note at the same path is NOT acceptable; the system must error and direct the caller to use `edit_note` to modify existing notes.
- The existing reindex mechanism (used after root-level note creation) works correctly for files at any depth within the knowledge base.
- No new MCP tool parameters are needed; the existing `title` parameter carries the path information. A separate optional `path` or `folder` parameter is out of scope for this fix.

## Knowledge Loom Specific Requirements

### MCP Protocol Requirements *(if feature involves MCP server)*

- **MCP-001**: Tool MUST follow rmcp 1.2 specification
- **MCP-002**: Tool MUST maintain backward compatibility with existing clients — the `create_note` tool signature (`title`, `content`) remains unchanged
- **MCP-003**: Tool MUST include protocol tests in `tests/mcp_protocol_tests.rs`
- **MCP-004**: Tool MUST document that the `title` parameter may contain forward-slash path separators to specify a nested location
- **MCP-005**: Tool MUST handle errors gracefully and return appropriate error codes for invalid paths

### Testing Requirements *(mandatory for all features)*

- **TEST-001**: Unit tests MUST achieve 80% minimum code coverage for the modified note creation logic
- **TEST-002**: Integration tests MUST verify that notes created with nested paths are searchable after creation
- **TEST-003**: Tests MUST use `test-vault/` for corpus-based testing (if applicable)
- **TEST-004**: Tests MUST be deterministic (no flaky tests)
- **TEST-005**: Error paths MUST be tested: empty title, separator-only title, directory collision, leading/trailing separators, consecutive separators, `..` path traversal segments, existing note at target path- **TEST-006**: Backward compatibility tests MUST verify that simple titles (no path) continue to produce root-level notes

### Module Impact *(mandatory for all features)*

**Affected Modules** (select all that apply):
- [ ] BM25 (`src/bm25.rs`)
- [ ] Graph (`src/graph.rs`)
- [ ] Search (`src/search.rs`)
- [ ] Embed (`src/embed/`)
- [x] Server (`src/server.rs`)
- [x] Edits (`src/edits.rs`)
- [ ] Daemon (`src/daemon.rs`)
- [ ] Vault (`src/vault.rs`)
- [ ] Web (`src/web.rs`)
- [ ] Other: [specify]

**New Modules Required** (if any):
- [ ] Yes - [describe new module]
- [x] No

### Documentation Requirements *(mandatory for all features)*

- **DOC-001**: Public functions MUST have doc comments (`///`)
- **DOC-002**: Complex path-handling logic MUST have inline comments explaining separator handling
- **DOC-003**: Architecture changes MUST update `ARCHITECTURE.md` (if applicable)
- **DOC-004**: New features MUST update `CHANGELOG.md`
- **DOC-005**: Breaking changes MUST update migration guide (if applicable) — note that this is a behavior change for titles containing slashes (previously had slashes replaced with underscores) and for existing notes (previously silently overwritten, now errors)
