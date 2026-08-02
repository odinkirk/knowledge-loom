# Tasks: Filename Space Preservation & Theme Detection On-Demand

**Input**: Design documents from `/specs/012-fix-filename-themes/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Tests are included per Constitution Section III (Test-First Development, NON-NEGOTIABLE).

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- **Knowledge Loom**: `src/`, `tests/` at repository root
- **Modules**: Server (`src/server.rs`), Edits (`src/edits.rs`), Graph (`src/graph.rs`), Vault (`src/vault.rs`)
- **Tests**: `tests/` with `*_tests.rs` naming convention
- **Test corpus**: `test-vault/` for corpus-based testing

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Verify existing codebase is healthy before making changes

- [x] T001 Run `cargo test --all-features` to verify existing tests pass
- [x] T002 [P] Run `cargo fmt --all -- --check` to verify formatting
- [x] T003 [P] Run `cargo clippy -- -D warnings` to verify linting

---

## Phase 2: User Story 1 - Preserve Spaces in Note Filenames (Priority: P1) 🎯 MVP

**Goal**: `create_note` preserves spaces in filenames; only genuinely cross-platform-unsafe characters are sanitized.

**Independent Test**: Call `create_note(title="Quarterly Review", content="test")` and verify the file exists at `Quarterly Review.md` (with a space), not `Quarterly_Review.md`.

### Tests for User Story 1

> **NOTE**: Write these test updates FIRST, ensure they FAIL before implementation (TDD)

- [x] T004 [P] [US1] Update `test_sanitize_filename_spaces` in `src/edits.rs:1159` to assert spaces are preserved: change `assert_eq!(sanitize_filename("hello world"), "hello_world")` to `assert_eq!(sanitize_filename("hello world"), "hello world")`
- [x] T005 [P] [US1] Update `test_sanitize_filename_mixed` in `src/edits.rs:1199` to expect spaces preserved and only problematic chars replaced: change expected output from `"a_b_c__d_e_f_g_h"` to `"a_b_c_ d_e_f_g_h"` (space in `"c* d"` preserved → `"c_ d"`, with `*` → `_` and space kept)
- [x] T006 [P] [US1] Update `test_sanitize_filename_no_op_for_clean_input` in `src/edits.rs:1204` to add a case with spaces: assert `sanitize_filename("clean filename 123")` returns `"clean filename 123"` (no-op with spaces)
- [x] T007 [P] [US1] Update `test_resolve_simple_title` in `src/edits.rs:1220` to assert `"Simple Note"` resolves to `Simple Note.md` (not `Simple_Note.md`)
- [x] T008 [P] [US1] Update `test_resolve_nested_path` in `src/edits.rs:1227` to assert `"Quarterly Review"` resolves to `Quarterly Review.md` (not `Quarterly_Review.md`)
- [x] T009 [P] [US1] Update `test_create_note_nested_path` in `tests/server_tests.rs:640` to assert path contains `Quarterly Review.md` and file exists at `Projects/Research/Quarterly Review.md` (with spaces)
- [x] T010 [P] [US1] Update `test_create_note_nested_intermediate_dirs_created` in `tests/server_tests.rs:672` to assert file exists at `Deep Note.md` (not `Deep_Note.md`)
- [x] T011 [P] [US1] Update `test_create_note_simple_title_backward_compat` in `tests/server_tests.rs:697` to assert file exists at `Simple Note.md` (not `Simple_Note.md`)
- [x] T012 [P] [US1] Update `test_create_note_returns_full_path` in `tests/server_tests.rs:715` to assert path ends with `Projects/My Note.md` (not `Projects/My_Note.md`)
- [x] T013 [P] [US1] Write integration test `test_create_note_problematic_char_sanitized` in `tests/server_tests.rs`: call `create_note` with title `"Report: Q3 Results"`, assert file is created at `Report_ Q3 Results.md` (colon replaced with underscore, spaces preserved), verifying acceptance scenario 3 from spec.md

### Implementation for User Story 1

- [x] T014 [US1] Remove `' '` (space) from `PROBLEMATIC_FILENAME_CHARS` constant in `src/edits.rs:81`, changing the array from `&[' ', ':', '<', '>', '|', '?', '*', '\\']` to `&[':', '<', '>', '|', '?', '*', '\\']`
- [x] T015 [US1] Update doc comment on `sanitize_filename` in `src/edits.rs:84-88` to remove "space" from the list of replaced characters and document that spaces are preserved
- [x] T016 [US1] Update `create_note` tool description in `src/server.rs:172` to replace "Spaces and special characters in the filename are replaced with underscores" with text documenting that spaces are preserved and only cross-platform-unsafe characters (`:`, `<`, `>`, `|`, `?`, `*`, `\`, control chars) are replaced with underscores
- [x] T017 [US1] Update `create_note` tool schema description in `src/server.rs:173` for the `title` field to remove the mention of spaces being replaced with underscores

**Checkpoint**: User Story 1 is fully functional — spaces are preserved in note filenames. Run `cargo test test_sanitize_filename` and `cargo test test_create_note` to verify.

---

## Phase 3: User Story 2 - Detect Themes Returns Results on Cold Start (Priority: P2)

**Goal**: `detect_themes` and `rank_notes` return computed results on cold server start when the graph has nodes, without requiring a prior `reindex --force`.

**Independent Test**: Start the MCP server against a knowledge base with linked notes and a valid `graph.bin` on disk. Without running any reindex, call `detect_themes` and verify the response contains at least one community.

### Tests for User Story 2

> **NOTE**: Write these tests FIRST, ensure they FAIL before implementation (TDD)

- [x] T018 [P] [US2] Write integration test `test_detect_themes_cold_start_with_graph` in `tests/server_tests.rs`: create a TempDir with two linked markdown notes, manually build a `graph.bin` by calling `build_graph`, then create a NEW `LoomServer` against the same directory (cold start), call `detect_themes`, assert result is Ok and response contains at least one community (not `{}`)
- [x] T019 [P] [US2] Write integration test `test_rank_notes_cold_start_with_graph` in `tests/server_tests.rs`: same setup as T018, call `rank_notes` on fresh server, assert result is Ok and response is not empty `[]`
- [x] T020 [P] [US2] Write integration test `test_detect_themes_cold_start_empty_graph` in `tests/server_tests.rs`: create a TempDir with no `graph.bin`, start server, call `detect_themes`, assert result is Ok and response is `{}` (correct empty behavior)
- [x] T021 [P] [US2] Write integration test `test_detect_themes_recomputes_after_edit` in `tests/server_tests.rs`: start server with `graph.bin`, call `detect_themes` (returns results), then call `replace_lines` to edit a note (invalidates cache via `update_file`), then call `detect_themes` again — assert it returns recomputed results (not `{}`)
- [x] T022 [P] [US2] Write integration test `test_detect_themes_concurrent_access` in `tests/server_tests.rs`: start server with a `graph.bin` containing linked notes, spawn two concurrent `detect_themes` dispatches using `tokio::join!`, assert both return Ok with non-empty communities and no panic occurs (verifies FR-007 atomicity)
- [x] T023 [P] [US2] Update `test_dispatch_tool_detect_themes` in `tests/server_tests.rs:386` to assert the result contains non-empty communities when the server has notes (create notes with wikilinks before calling `detect_themes`)
- [x] T024 [P] [US2] Update `test_dispatch_tool_rank_notes` in `tests/server_tests.rs:376` to assert the result contains non-empty PageRank entries when the server has notes

### Implementation for User Story 2

- [x] T025 [US2] Modify `get_cached_analytics` in `src/graph.rs:495-511` to implement lazy on-demand computation: when `cached_pagerank` is `None` or `cached_communities` is `None`, compute both by calling `self.pagerank(0.85, 100).await` and `self.detect_communities().await`, store results into the cache mutexes, then return. Must release each cache mutex before calling `pagerank`/`detect_communities` to avoid deadlock (those methods lock `self.graph` and `self.node_map`).
- [x] T026 [US2] Update doc comment on `get_cached_analytics` in `src/graph.rs` to document the lazy computation behavior: computes on demand when cache is empty and graph has nodes; returns empty results when graph is empty

**Checkpoint**: User Story 2 is functional — `detect_themes` and `rank_notes` return results on cold start. Run `cargo test test_detect_themes` and `cargo test test_rank_notes` to verify.

---

## Phase 4: Polish & Cross-Cutting Concerns

**Purpose**: Documentation, quality gates, and final verification

- [x] T027 [P] Update `CHANGELOG.md` with: preserved spaces in note filenames, fixed detect_themes/rank_notes returning empty on cold start, added lazy on-demand analytics computation
- [x] T028 [P] Run `cargo fmt --all -- --check` to verify formatting
- [x] T029 [P] Run `cargo clippy -- -D warnings` to verify linting
- [x] T030 Run `cargo test --all-features` to verify all tests pass (existing + new)
- [x] T031 [P] Verify MCP protocol compliance: tool signatures unchanged, `create_note` still listed in tool enumeration test, `detect_themes` and `rank_notes` still listed
- [x] T032 Validate quickstart.md examples manually: test each input→output mapping from `contracts/mcp-tool-contract.md`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies — can start immediately
- **User Story 1 (Phase 2)**: Depends on Setup completion — modifies `src/edits.rs` and `src/server.rs`
- **User Story 2 (Phase 3)**: Depends on Setup completion — modifies `src/graph.rs`. Independent of US1 (different file, no shared dependencies)
- **Polish (Phase 4)**: Depends on all user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Depends on Setup only. MVP — implement first.
- **User Story 2 (P2)**: Depends on Setup only. Independent of US1 — can run in parallel.

### Within Each User Story

- Tests MUST be written and FAIL before implementation (TDD per Constitution)
- Tests before code changes
- Run story-specific tests after implementation to verify

### Parallel Opportunities

- Setup tasks T002, T003 can run in parallel with T001
- US1 test tasks T004–T013 can all run in parallel (independent test functions in same file)
- US2 test tasks T018–T024 can all run in parallel (independent test functions)
- US1 and US2 can run in parallel (different source files: `src/edits.rs`/`src/server.rs` vs `src/graph.rs`)

---

## Parallel Example: User Stories 1 & 2

```bash
# Launch all tests for User Story 1 together:
Task: "Update test_sanitize_filename_spaces in src/edits.rs:1159"
Task: "Update test_sanitize_filename_mixed in src/edits.rs:1199"
Task: "Update test_resolve_nested_path in src/edits.rs:1227"
Task: "Update test_create_note_nested_path in tests/server_tests.rs:640"

# Launch all tests for User Story 2 together (parallel with US1):
Task: "Write test_detect_themes_cold_start_with_graph in tests/server_tests.rs"
Task: "Write test_rank_notes_cold_start_with_graph in tests/server_tests.rs"
Task: "Write test_detect_themes_recomputes_after_edit in tests/server_tests.rs"

# After tests fail, implement (US1 and US2 in parallel):
Task: "Remove space from PROBLEMATIC_FILENAME_CHARS in src/edits.rs:81"
Task: "Modify get_cached_analytics for lazy computation in src/graph.rs:495"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup (verify existing tests pass)
2. Complete Phase 2: User Story 1 (space preservation)
3. **STOP and VALIDATE**: Run `cargo test test_sanitize_filename` and `cargo test test_create_note` — all space preservation tests pass
4. Run quality gates: `cargo fmt`, `cargo clippy`, `cargo test`
5. At this point, the filename bug is fixed

### Incremental Delivery

1. Complete Setup → verify baseline
2. Add User Story 1 → Spaces preserved → Run quality gates → Filename bug fixed (MVP!)
3. Add User Story 2 → Theme detection works on cold start → Run quality gates
4. Polish → Documentation updated → Final quality gates

### Quality Gates (Must Pass Before Merge)

- **Formatting**: `cargo fmt --all -- --check` must pass
- **Linting**: `cargo clippy -- -D warnings` must pass
- **Testing**: `cargo test --all-features` must pass
- **Coverage**: Minimum 80% line coverage for modified code
- **Security**: Path traversal protection verified (unchanged from sprint 011)

---

## Notes

- [P] tasks = different files or independent functions, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story is independently completable and testable
- Verify tests fail before implementing (TDD approach per Constitution Section III)
- **EXPLICIT CONSENT REQUIRED**: Each git commit requires individual user consent
- Run `cargo fmt` before committing to ensure formatting
- Run `cargo clippy` before committing to catch linting issues
- Run `cargo test` before committing to ensure tests pass
- Minimum 80% code coverage required for merge
- Use `tempfile` for file system tests (existing pattern in `tests/server_tests.rs`)
- Stop at any checkpoint to validate story independently
- US1 and US2 touch different source files (`src/edits.rs`+`src/server.rs` vs `src/graph.rs`) and can be developed in parallel
- The `get_cached_analytics` lazy computation must release cache mutexes before calling `pagerank()`/`detect_communities()` to avoid deadlock (those methods lock `self.graph` and `self.node_map`, which are different mutexes)
- The `detect_themes` tool description in `src/server.rs:127` says "Louvain community/theme detection" but the implementation uses connected-components BFS — this is a pre-existing issue, not addressed in this sprint