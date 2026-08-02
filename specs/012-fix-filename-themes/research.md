# Research: Filename Space Preservation & Theme Detection On-Demand

**Date**: 2026-08-01
**Spec**: [spec.md](spec.md)

## R1: Cross-Platform Filename Safety — Which Characters Are Truly Problematic?

**Decision**: Remove `' '` (space) from `PROBLEMATIC_FILENAME_CHARS`. Keep `:`, `<`, `>`, `|`, `?`, `*`, `\`, and ASCII control chars (U+0000–U+001F).

**Rationale**:
- **Spaces**: Valid on macOS (HFS+/APFS), Linux (ext4/btrfs/etc.), and Windows (NTFS). The only concern is shell quoting, which is a consumer responsibility, not a filesystem constraint.
- **Colon (`:`)**: Forbidden in paths on macOS (used as path separator in classic Mac OS path style). Restricted on Windows (drive letter delimiter). Genuinely cross-platform-unsafe.
- **Angle brackets (`<`, `>`)**: Forbidden on Windows. Safe on macOS/Linux but kept for cross-platform portability.
- **Pipe (`|`)**: Forbidden on Windows. Safe on macOS/Linux but kept for portability.
- **Question mark (`?`)**: Forbidden on Windows. Safe on macOS/Linux but kept for portability.
- **Asterisk (`*`)**: Forbidden on Windows. Safe on macOS/Linux but kept for portability.
- **Backslash (`\`)**: Forbidden on Windows (path separator). Safe on macOS/Linux but kept for portability.
- **Forward slash (`/`)**: Path separator on all platforms. Already handled by `resolve_note_path` as a directory separator, not sanitized.
- **Control chars (U+0000–U+001F)**: Problematic on all platforms.

**Alternatives considered**:
1. *OS-aware sanitization* (sanitize differently per platform): Rejected — adds runtime complexity for marginal benefit. The remaining problematic chars are a small fixed set that's genuinely unsafe on at least one supported platform.
2. *Remove all sanitization*: Rejected — colons, backslashes, and control chars can cause real filesystem errors.

## R2: Lazy Computation Strategy for Cached Analytics

**Decision**: Modify `get_cached_analytics()` to lazily compute PageRank and communities when the cache is `None` and the graph has nodes. Use a `tokio::sync::Mutex` guard pattern to ensure atomicity — the first caller holds the cache lock, computes, stores the result, and returns it; concurrent callers wait on the mutex and then read the now-populated cache.

**Rationale**:
- The `cached_pagerank` and `cached_communities` fields are already `Arc<Mutex<Option<...>>>` — the locking infrastructure exists.
- `build_graph` already calls `self.pagerank()` and `self.detect_communities()` and stores results. The lazy path reuses these same methods.
- `update_file` sets caches to `None` (invalidation). The next `get_cached_analytics` call will recompute. This is correct — the graph has changed, so stale caches must not be returned.
- The existing `pagerank()` and `detect_communities()` methods lock `self.graph` and `self.node_map` internally. The lazy computation in `get_cached_analytics` must avoid a deadlock: it should release the cache mutex before calling `pagerank()`/`detect_communities()`, then re-acquire the cache mutex to store the result.

**Algorithm for `get_cached_analytics`**:
1. Lock `cached_pagerank` mutex. Check if `Some` → clone and return. If `None` → drop lock.
2. Lock `cached_communities` mutex. Check if `Some` → clone. If `None` → drop lock.
3. If both were `None`, compute both: call `self.pagerank(0.85, 100).await` and `self.detect_communities().await`.
4. Lock `cached_pagerank` mutex, store `Some(result)`, unlock.
5. Lock `cached_communities` mutex, store `Some(result)`, unlock.
6. Return both results.

**Race condition note**: Between steps 1-2 and step 3, another caller may have computed and stored results. After computing in step 3, we should check if the cache is now populated (another task won the race) and use that instead of overwriting. However, both computations produce identical results from the same graph state, so overwriting is idempotent and safe.

**Deadlock analysis**: `pagerank()` locks `self.graph` and `self.node_map`. `get_cached_analytics` locks `cached_pagerank` and `cached_communities`. These are different mutexes — no deadlock risk as long as we don't hold the cache mutex while calling `pagerank()`.

**Alternatives considered**:
1. *Persist caches in `graph.bin`*: Rejected — `GraphData` only stores nodes/edges. Adding analytics would require schema migration and the computation is fast enough to do on demand.
2. *Call `build_graph` at startup when `graph.bin` exists*: Rejected — too heavy (re-scans all files, re-parses content). Lazy computation only touches the already-loaded in-memory graph.
3. *Add a `recompute_analytics()` public method and call it from server dispatch*: Rejected — bundles all logic into `get_cached_analytics` which is the single entry point, reducing surface area.

## R3: Test Updates Required

**Decision**: Update existing tests that assert underscore-replaced spaces, keep all path validation and error tests unchanged.

**Tests to modify**:
- `test_sanitize_filename_spaces` (`src/edits.rs:1159`): Assert spaces are preserved, not replaced.
- `test_sanitize_filename_mixed` (`src/edits.rs:1199`): Update mixed input to expect spaces preserved, only problematic chars replaced.
- `test_sanitize_filename_no_op_for_clean_input` (`src/edits.rs:1204`): Input with spaces should now be a no-op.
- `test_resolve_simple_path` (`src/edits.rs:~1218`): `"Simple Note"` → `Simple Note.md` (not `Simple_Note.md`).
- `test_resolve_nested_path` (`src/edits.rs:1227`): `"Quarterly Review"` → `Quarterly Review.md` (not `Quarterly_Review.md`).
- `test_create_note_nested_path` (`tests/server_tests.rs:~654`): Assert `Quarterly Review.md` (not `Quarterly_Review.md`).
- `test_create_note_returns_full_path` (`tests/server_tests.rs:~663`): Assert path contains `Quarterly Review.md`.
- `test_create_note_simple_title_backward_compat` (`tests/server_tests.rs:~697`): Assert `Simple Note.md` (not `Simple_Note.md`).

**Tests to keep unchanged**:
- `test_sanitize_filename_colon`, `_angle_brackets`, `_pipe`, `_question_mark`, `_asterisk`, `_backslash`, `_control_chars` — all still sanitize problematic chars.
- `test_sanitize_filename_preserves_forward_slash` — unchanged.
- All NotePathError tests (empty title, trailing separator, path traversal, existing file, directory collision) — unchanged.
- All `test_create_note_*_error` tests — unchanged.
- All `test_nested_note_*` tests — unchanged (searchability doesn't depend on filename chars).