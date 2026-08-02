# Tasks: Note Path Respect on Creation

**Input**: Design documents from `/specs/011-note-path-respect/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Tests are included per Constitution Section III (Test-First Development, NON-NEGOTIABLE).

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- **Knowledge Loom**: `src/`, `tests/` at repository root
- **Modules**: Server (`src/server.rs`), Edits (`src/edits.rs`), Vault (`src/vault.rs`)
- **Tests**: `tests/` with `*_tests.rs` naming convention
- **Test corpus**: `test-vault/` for corpus-based testing

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Verify existing codebase is healthy before making changes

- [x] T001 Run `cargo test --all-features` to verify existing tests pass
- [x] T002 [P] Run `cargo fmt --all -- --check` to verify formatting
- [x] T003 [P] Run `cargo clippy -- -D warnings` to verify linting

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core path resolution infrastructure that ALL user stories depend on

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [x] T004 [P] Define `NotePathError` enum with variants (EmptyTitle, TrailingSeparator, PathTraversal, NoteAlreadyExists, DirectoryCollision) and `Display` impl in `src/edits.rs`
- [x] T005 [P] Implement `sanitize_filename` helper function that replaces spaces, `:`, `<`, `>`, `|`, `?`, `*`, `\`, and ASCII control chars with `_` in `src/edits.rs`
- [x] T006 Write unit tests for `sanitize_filename` covering: spaces, each problematic char, control chars, mixed input, no-op for clean input in `src/edits.rs` (inline `#[cfg(test)]` module)
- [x] T007 Implement `resolve_note_path` function following the algorithm in `data-model.md`: strip leading `/`, reject trailing `/`, reject `..` segments, split on `/`, filter empty segments, sanitize each segment, append `.md` to leaf, join into relative path, join with `kb_root`, check file/dir collision — in `src/edits.rs`
- [x] T008 Write unit tests for `resolve_note_path` covering all cases from `contracts/mcp-tool-contract.md` input→output table: simple title, nested path, leading slash, consecutive separators, trailing separator error, `..` traversal error, empty title error, separator-only error, existing file error, directory collision error — in `src/edits.rs` (inline `#[cfg(test)]` module)
- [x] T009 Add doc comments (`///`) to `NotePathError`, `sanitize_filename`, and `resolve_note_path` in `src/edits.rs`

**Checkpoint**: Foundation ready — `resolve_note_path` is tested and working. User story implementation can now begin.

---

## Phase 3: User Story 1 - Create Note at Nested Path (Priority: P1) 🎯 MVP

**Goal**: The `create_note` tool creates notes at nested paths when the title contains forward-slash separators, with intermediate directories auto-created.

**Independent Test**: Call `create_note(title="Projects/Research/My Note", content="test")` and verify the file exists at `Projects/Research/My_Note.md` within the KB root, not at root as `Projects_Research_My_Note.md`.

### Tests for User Story 1

> **NOTE**: Write these tests FIRST, ensure they FAIL before implementation

- [x] T010 [P] [US1] Write integration test `test_create_note_nested_path` in `tests/server_tests.rs`: call `create_note` with title `"Projects/Research/Quarterly Review"`, assert result is Ok, assert file exists at `Projects/Research/Quarterly_Review.md` relative to KB root
- [x] T011 [P] [US1] Write integration test `test_create_note_nested_intermediate_dirs_created` in `tests/server_tests.rs`: call `create_note` with title `"A/B/C/Deep Note"`, assert all intermediate directories `A/`, `A/B/`, `A/B/C/` are created
- [x] T012 [P] [US1] Write integration test `test_create_note_simple_title_backward_compat` in `tests/server_tests.rs`: call `create_note` with title `"Simple Note"` (no slashes), assert file created at `Simple_Note.md` in KB root (same as old behavior)
- [x] T013 [P] [US1] Write integration test `test_create_note_returns_full_path` in `tests/server_tests.rs`: call `create_note` with nested title, assert returned string contains the full nested path including `.md` extension

### Implementation for User Story 1

- [x] T014 [US1] Modify `create_note` method in `src/edits.rs:503-516` to call `resolve_note_path(&title, &self.kb_root)` instead of `title.replace([' ', '/'], "_") + ".md"`, returning `NotePathError` as `std::io::Error` on failure
- [x] T015 [US1] Update `create_note` tool description in `src/server.rs:171-173` to document that title may contain forward-slash path separators for nested placement (per contract in `contracts/mcp-tool-contract.md`)

**Checkpoint**: User Story 1 is fully functional — nested notes are created at correct paths. Run `cargo test test_create_note` to verify.

---

## Phase 4: User Story 2 - Reindex After Nested Note Creation (Priority: P2)

**Goal**: Notes created at nested paths are immediately discoverable via search, with no additional latency vs root-level notes.

**Independent Test**: Create a note at a nested path with unique content, then search for that content and verify the note appears in results.

### Tests for User Story 2

- [x] T016 [P] [US2] Write integration test `test_nested_note_searchable_after_creation` in `tests/server_tests.rs`: create note at path `"Projects/Research/Findings"` with unique content `"pathfindermarker123"`, then search for `"pathfindermarker123"` and assert the nested note appears in results
- [x] T017 [P] [US2] Write integration test `test_nested_note_included_in_full_reindex` in `tests/server_tests.rs`: create a nested note, trigger a full reindex, assert no errors and the note is indexed

### Implementation for User Story 2

- [x] T018 [US2] Verify `reindex_file` in `src/edits.rs:332-386` correctly handles nested paths (it uses `path.strip_prefix(&self.kb_root)` which should work for nested paths). If any issue found, fix the relative path computation for nested files in `src/edits.rs`

**Checkpoint**: User Story 2 is functional — nested notes are searchable. Run `cargo test test_nested_note` to verify.

---

## Phase 5: User Story 3 - Error Handling for Invalid Paths (Priority: P3)

**Goal**: Invalid path inputs produce clear error messages rather than silent failures or misplaced files.

**Independent Test**: Attempt to create notes with empty title, separator-only title, trailing separator, `..` segments, existing file path, and directory collision — verify each returns a descriptive error.

### Tests for User Story 3

- [x] T019 [P] [US3] Write integration test `test_create_note_empty_title_error` in `tests/server_tests.rs`: call `create_note` with empty title `""`, assert result is Err with message containing "empty"
- [x] T020 [P] [US3] Write integration test `test_create_note_separator_only_error` in `tests/server_tests.rs`: call `create_note` with title `"///"`, assert result is Err with message containing "empty"
- [x] T021 [P] [US3] Write integration test `test_create_note_trailing_separator_error` in `tests/server_tests.rs`: call `create_note` with title `"Projects/Research/"`, assert result is Err with message containing "trailing" or "separator"
- [x] T022 [P] [US3] Write integration test `test_create_note_path_traversal_error` in `tests/server_tests.rs`: call `create_note` with title `"../../etc/passwd"`, assert result is Err with message containing ".." or "traversal"
- [x] T023 [P] [US3] Write integration test `test_create_note_existing_file_error` in `tests/server_tests.rs`: create a note, then call `create_note` again with same title, assert second call is Err with message containing "already exists" or "edit_note"
- [x] T024 [P] [US3] Write integration test `test_create_note_directory_collision_error` in `tests/server_tests.rs`: create a directory at `Some Dir.md/` in KB root, then call `create_note` with title `"Some Dir"`, assert result is Err with message containing "directory"

### Implementation for User Story 3

- [x] T025 [US3] Verify error messages from `NotePathError` are propagated correctly through `create_note` in `src/edits.rs` to the MCP dispatch in `src/server.rs:386-394` (errors should be returned as strings via `map_err(|e| e.to_string())`)

**Checkpoint**: All error paths are tested and return clear messages. Run `cargo test test_create_note` to verify all create_note tests pass.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Documentation, quality gates, and final verification

- [x] T026 [P] Update `CHANGELOG.md` with: fixed note path flattening bug, added nested path support, added path traversal protection, added existing file detection, added cross-platform filename sanitization
- [x] T027 [P] Run `cargo fmt --all -- --check` to verify formatting
- [x] T028 [P] Run `cargo clippy -- -D warnings` to verify linting
- [x] T029 Run `cargo test --all-features` to verify all tests pass (existing + new)
- [x] T030 [P] Verify MCP protocol compliance: tool signature unchanged, `create_note` still listed in tool list in `tests/server_tests.rs` tool enumeration test
- [x] T031 Validate quickstart.md examples manually: test each input→output mapping from `contracts/mcp-tool-contract.md`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies — can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion — BLOCKS all user stories
- **User Story 1 (Phase 3)**: Depends on Foundational (Phase 2)
- **User Story 2 (Phase 4)**: Depends on User Story 1 (Phase 3) — needs working nested note creation to test searchability
- **User Story 3 (Phase 5)**: Depends on Foundational (Phase 2) — error types are defined there; can run in parallel with US2 after US1
- **Polish (Phase 6)**: Depends on all user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Depends on Foundational only. MVP — implement first.
- **User Story 2 (P2)**: Depends on US1 (needs nested note creation working to test searchability)
- **User Story 3 (P3)**: Depends on Foundational only. Can run in parallel with US2 after US1.

### Within Each User Story

- Tests MUST be written and FAIL before implementation (TDD per Constitution)
- Tests before code changes
- Run story-specific tests after implementation to verify

### Parallel Opportunities

- Setup tasks T002, T003 can run in parallel with T001
- Foundational tasks T004, T005 can run in parallel (different functions in same file, but logically independent)
- US1 test tasks T010–T013 can all run in parallel (independent test functions)
- US3 test tasks T019–T024 can all run in parallel (independent test functions)
- US2 and US3 can run in parallel after US1 completes (different test scenarios, US2 may need a small code fix while US3 is pure verification)

---

## Parallel Example: User Story 1

```bash
# Launch all tests for User Story 1 together:
Task: "Write test_create_note_nested_path in tests/server_tests.rs"
Task: "Write test_create_note_nested_intermediate_dirs_created in tests/server_tests.rs"
Task: "Write test_create_note_simple_title_backward_compat in tests/server_tests.rs"
Task: "Write test_create_note_returns_full_path in tests/server_tests.rs"

# After tests fail, implement:
Task: "Modify create_note in src/edits.rs to use resolve_note_path"
Task: "Update tool description in src/server.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup (verify existing tests pass)
2. Complete Phase 2: Foundational (path resolution function + tests)
3. Complete Phase 3: User Story 1 (nested path creation)
4. **STOP and VALIDATE**: Run `cargo test test_create_note` — all nested + backward compat tests pass
5. Run quality gates: `cargo fmt`, `cargo clippy`, `cargo test`
6. At this point, the core bug is fixed and notes respect path separators

### Incremental Delivery

1. Complete Setup + Foundational → Path resolution infrastructure ready
2. Add User Story 1 → Nested notes work → Run quality gates → Core bug fixed (MVP!)
3. Add User Story 2 → Searchability verified → Run quality gates
4. Add User Story 3 → Error handling complete → Run quality gates
5. Polish → Documentation updated → Final quality gates

### Quality Gates (Must Pass Before Merge)

- **Formatting**: `cargo fmt --all -- --check` must pass
- **Linting**: `cargo clippy -- -D warnings` must pass
- **Testing**: `cargo test --all-features` must pass
- **Coverage**: Minimum 80% line coverage for modified code in `src/edits.rs`
- **Security**: Path traversal protection verified (no `..` segments allowed)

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
- The `write_file` method in `src/vault.rs:176-182` already creates parent directories via `fs::create_dir_all` — no vault changes needed
- The `reindex_file` method in `src/edits.rs:332-386` uses `path.strip_prefix(&self.kb_root)` which should work for nested paths — verify but likely no changes needed
