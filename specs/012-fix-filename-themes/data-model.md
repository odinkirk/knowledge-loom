# Data Model: Filename Space Preservation & Theme Detection On-Demand

**Date**: 2026-08-01
**Spec**: [spec.md](spec.md)

## Entity: Note Filename (Modified)

The leaf segment of a note's path within the knowledge base. Produced by `sanitize_filename` + `.md` extension.

### Sanitization Rules (Modified)

| Character | Action | Reason |
|-----------|--------|--------|
| Space (` `) | **Preserved** (CHANGED) | Valid on macOS, Linux, Windows NTFS |
| Colon (`:`) | Replace with `_` | Forbidden on macOS (path separator), restricted on Windows |
| Less-than (`<`) | Replace with `_` | Forbidden on Windows |
| Greater-than (`>`) | Replace with `_` | Forbidden on Windows |
| Pipe (`\|`) | Replace with `_` | Forbidden on Windows |
| Question mark (`?`) | Replace with `_` | Forbidden on Windows |
| Asterisk (`*`) | Replace with `_` | Forbidden on Windows |
| Backslash (`\`) | Replace with `_` | Path separator on Windows |
| Forward slash (`/`) | Preserved (path separator) | Handled by `resolve_note_path`, not `sanitize_filename` |
| ASCII control (U+0000–U+001F) | Replace with `_` | Problematic on all platforms |
| All other chars | Preserved | |

### Path Resolution (Unchanged from Sprint 011)

The `resolve_note_path` algorithm is unchanged — only the sanitization character set is modified:

1. Reject empty titles
2. Strip leading `/`
3. Reject trailing `/`
4. Split on `/`, reject `..` segments
5. Filter empty segments
6. **Sanitize each segment** (modified: spaces preserved)
7. Append `.md` to leaf
8. Join with `kb_root`
9. Check file/directory collision

## Entity: Cached Analytics (Modified)

In-memory cache for graph analytics. Two fields on `GraphState`:

| Field | Type | Purpose |
|-------|------|---------|
| `cached_pagerank` | `Arc<Mutex<Option<HashMap<String, f64>>>>` | PageRank scores keyed by note name |
| `cached_communities` | `Arc<Mutex<Option<HashMap<String, Vec<String>>>>>` | Communities keyed by `Community_N` containing member note names |

### Lifecycle (Modified)

| Event | Old Behavior | New Behavior |
|-------|-------------|-------------|
| `GraphState::new` | Set to `None` | Set to `None` (unchanged) |
| `build_graph` completes | Compute + store `Some` | Compute + store `Some` (unchanged) |
| `update_file` completes | Set to `None` (invalidate) | Set to `None` (unchanged) |
| `get_cached_analytics` called with `None` cache | Return empty `{}` | **Compute on demand**, store `Some`, return results |

### Lazy Computation Flow

```
get_cached_analytics() {
    // Check pagerank cache
    if cached_pagerank is Some(pr) → use it
    else → need computation

    // Check communities cache
    if cached_communities is Some(comm) → use it
    else → need computation

    // If either was None, compute both (inexpensive to compute both together)
    if either was None {
        pr = self.pagerank(0.85, 100).await
        comm = self.detect_communities().await
        store pr into cached_pagerank
        store comm into cached_communities
    }

    return (pr, comm)
}
```

### Concurrency Model

- `cached_pagerank` and `cached_communities` use `tokio::sync::Mutex` — concurrent readers serialize, but contention is brief (clone + unlock).
- Lazy computation releases the cache mutex before calling `pagerank()` / `detect_communities()` to avoid deadlock (those methods lock `self.graph` and `self.node_map`).
- Race window: between cache miss detection and computation completion, another caller may also detect a miss and compute. Both produce identical results from the same graph state, so the last writer wins idempotently. No corruption risk.

## Entity: GraphState (Unchanged Structure)

| Field | Type | Source |
|-------|------|--------|
| `graph` | `Arc<Mutex<DiGraph<String, String>>>` | Loaded from `graph.bin` in `GraphState::new` |
| `node_map` | `Arc<Mutex<HashMap<String, NodeIndex>>>` | Loaded from `graph.bin` in `GraphState::new` |
| `kb_root` | `PathBuf` | Constructor argument |
| `cached_pagerank` | `Arc<Mutex<Option<HashMap<String, f64>>>>` | Always `None` at startup; lazily computed |
| `cached_communities` | `Arc<Mutex<Option<HashMap<String, Vec<String>>>>>` | Always `None` at startup; lazily computed |

No structural changes to `GraphState`. Only `get_cached_analytics()` behavior changes.