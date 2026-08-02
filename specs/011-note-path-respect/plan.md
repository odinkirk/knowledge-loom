# Implementation Plan: Note Path Respect on Creation

**Branch**: `011-note-path-respect` | **Date**: 2026-06-28 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `/specs/011-note-path-respect/spec.md`

## Summary

The `create_note` MCP tool currently replaces all forward slashes in the note title with underscores (`title.replace([' ', '/'], "_")`), flattening any intended directory structure and placing every note at the knowledge base root. This fix separates path resolution from filename sanitization: forward slashes are interpreted as directory separators to create nested notes, while spaces and cross-platform problematic characters are sanitized only in the leaf filename. Additional validation rejects path traversal (`..`), trailing separators, existing files, and directory collisions.

## Technical Context

**Language/Version**: Rust 1.75+ (Async Trait support required)
**Primary Dependencies**: Tantivy (BM25), Petgraph (graph), SQLite/vec (embeddings), rmcp 1.2 (MCP), tokio (async), anyhow/thiserror (error handling)
**Storage**: SQLite (via rusqlite) with sqlite-vec for vector storage, Tantivy index for BM25
**Testing**: cargo test (built-in), tempfile for file system tests, test-vault/ for corpus-based testing
**Target Platform**: Linux, macOS, Windows (cross-platform CLI tool with optional web UI at :8080)
**Project Type**: Library/Package with CLI binary and MCP server
**Performance Goals**: ~150ms unified search for 10k documents, <50ms BM25 search, <100ms vector search
**Constraints**: <200ms p95 for search operations, memory-efficient indexing, offline-capable
**Scale/Scope**: 10k+ documents, modular search engines, MCP protocol compliance

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Rust-First Architecture | ✅ PASS | Uses idiomatic `Result<T, E>`, `PathBuf`, `tokio::async` |
| II. Modular Design | ✅ PASS | Changes confined to `src/edits.rs` (path logic) and `src/server.rs` (tool description). No new modules. |
| III. Test-First Development | ✅ PASS | TDD required per spec; tests for all error paths and happy paths defined in spec |
| IV. Integration Testing | ✅ PASS | Integration tests in `tests/server_tests.rs` for MCP dispatch + nested path creation |
| V. Quality Gates | ✅ PASS | `cargo fmt`, `cargo clippy -D warnings`, `cargo test --all-features` must pass |
| VI. MCP Protocol Compliance | ✅ PASS | Tool signature unchanged (`title`, `content`); backward compatible for simple titles |
| VII. Performance Standards | ✅ PASS | No new perf-critical paths; `write_file` already creates dirs; `reindex_file` already handles arbitrary depth |
| VIII. Documentation Requirements | ✅ PASS | Doc comments on new path resolution function; CHANGELOG.md update |
| IX. Output Conventions | ✅ PASS | No new stdout output; errors returned via `Result` |
| X. Technical Debt Policy | ✅ PASS | This feature FIXES existing technical debt (path flattening bug) |
| XI. Code Exploration | ✅ PASS | CRG tools used for code analysis |
| XII. Spec-Kit Workflow | ✅ PASS | Following full spec-kit workflow |

**Gate Result**: PASS — no violations. No complexity tracking needed.

## Project Structure

### Documentation (this feature)

```text
specs/011-note-path-respect/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
│   └── mcp-tool-contract.md
└── tasks.md             # Phase 2 output (not created by /speckit.plan)
```

### Source Code (repository root)

```text
src/
├── edits.rs             # MODIFIED: create_note path resolution logic
├── server.rs            # MODIFIED: create_note tool description update
└── ...

tests/
├── server_tests.rs      # MODIFIED: new tests for nested path creation
└── ...
```

**Structure Decision**: This is a targeted bug fix. Changes are confined to two existing source files and one test file. No new modules are needed.

## Complexity Tracking

> No constitution violations — table intentionally empty.
