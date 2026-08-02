# Implementation Plan: Filename Space Preservation & Theme Detection On-Demand

**Branch**: `012-fix-filename-themes` | **Date**: 2026-08-01 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `/specs/012-fix-filename-themes/spec.md`

## Summary

Two bug fixes: (1) Remove space from `PROBLEMATIC_FILENAME_CHARS` in `sanitize_filename` so spaces are preserved in note filenames — only genuinely cross-platform-unsafe characters (`:`, `<`, `>`, `|`, `?`, `*`, `\`, control chars) are sanitized. (2) Make `get_cached_analytics()` lazily compute PageRank and communities on demand when the cache is `None` and the graph has loaded nodes, fixing `detect_themes` and `rank_notes` returning empty `{}` on every cold server start.

## Technical Context

**Language/Version**: Rust 1.75+ (Async Trait support required)
**Primary Dependencies**: Tantivy (BM25), Petgraph (graph), SQLite/vec (embeddings), rmcp 1.2 (MCP), tokio (async), anyhow/thiserror (error handling)
**Storage**: SQLite (via rusqlite) with sqlite-vec for vector storage, Tantivy index for BM25, bincode for `graph.bin`
**Testing**: cargo test (built-in), tempfile for file system tests, test-vault/ for corpus-based testing
**Target Platform**: Linux, macOS, Windows (cross-platform CLI tool with optional web UI at :8080)
**Project Type**: Library/Package with CLI binary and MCP server
**Performance Goals**: ~150ms unified search for 10k documents, <200ms graph operations for 10k nodes
**Constraints**: <200ms p95 for search operations, memory-efficient indexing, offline-capable
**Scale/Scope**: 10k+ documents, modular search engines, MCP protocol compliance

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Rust-First Architecture | ✅ PASS | Uses idiomatic `Result<T, E>`, `Arc<Mutex>`, `tokio::async` |
| II. Modular Design | ✅ PASS | Changes confined to `src/edits.rs` (sanitizer), `src/graph.rs` (lazy analytics), `src/server.rs` (tool description). No new modules. |
| III. Test-First Development | ✅ PASS | TDD per spec; tests for all error paths and happy paths defined |
| IV. Integration Testing | ✅ PASS | Integration tests in `tests/server_tests.rs` for cold-start theme detection and space preservation |
| V. Quality Gates | ✅ PASS | `cargo fmt`, `cargo clippy -D warnings`, `cargo test --all-features` must pass |
| VI. MCP Protocol Compliance | ✅ PASS | Tool signatures unchanged; backward compatible |
| VII. Performance Standards | ✅ PASS | Lazy computation is O(nodes + edges), well within 200ms for typical vaults |
| VIII. Documentation Requirements | ✅ PASS | Doc comments updated; CHANGELOG.md update; tool description updated |
| IX. Output Conventions | ✅ PASS | No new stdout output; errors via `Result` |
| X. Technical Debt Policy | ✅ PASS | This feature FIXES existing technical debt (over-aggressive sanitization + dead-on-arrival analytics) |
| XI. Code Exploration | ✅ PASS | CRG tools used for code analysis |
| XII. Spec-Kit Workflow | ✅ PASS | Following full spec-kit workflow |

**Gate Result**: PASS — no violations. No complexity tracking needed.

## Project Structure

### Documentation (this feature)

```text
specs/012-fix-filename-themes/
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
├── edits.rs             # MODIFIED: remove space from PROBLEMATIC_FILENAME_CHARS, update doc comments
├── graph.rs             # MODIFIED: lazy computation in get_cached_analytics, update_server dispatch
├── server.rs            # MODIFIED: create_note tool description (remove underscore mention)
└── ...

tests/
├── server_tests.rs      # MODIFIED: update tests asserting underscores, add cold-start theme tests
└── ...
```

**Structure Decision**: Two targeted bug fixes. Changes confined to three existing source files and one test file. No new modules needed.

## Complexity Tracking

> No constitution violations — table intentionally empty.
