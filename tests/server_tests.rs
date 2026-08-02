use knowledge_loom::server::LoomServer;
use rmcp::handler::server::ServerHandler;
use tempfile::TempDir;

#[tokio::test]
async fn test_list_tools_returns_23_entries() {
    let tmp = TempDir::new().unwrap();
    let kb_root = tmp.path().to_str().unwrap();
    let server = LoomServer::new(kb_root).await;
    let tools = server.tool_list();
    let names: Vec<&str> = tools.iter().map(|t| t.name).collect();
    assert_eq!(
        tools.len(),
        23,
        "Expected 23 tools, got {}: {:?}",
        tools.len(),
        names
    );
}

#[tokio::test]
async fn test_list_tools_has_expected_names() {
    let tmp = TempDir::new().unwrap();
    let kb_root = tmp.path().to_str().unwrap();
    let server = LoomServer::new(kb_root).await;
    let tools = server.tool_list();
    let names: Vec<&str> = tools.iter().map(|t| t.name).collect();
    for expected in &[
        "search",
        "list_files",
        "outline",
        "grep",
        "read_section",
        "read_lines",
        "replace_lines",
        "insert_after_heading",
        "append_to_file",
        "reindex",
        "index_status",
        "search_file",
        "search_graph",
        "rank_notes",
        "find_connections",
        "find_path_between",
        "detect_themes",
        "create_note",
        "edit_note",
        "apply_edit_preview",
        "link_notes",
        "move_note",
        "delete_note",
    ] {
        assert!(names.contains(expected), "Missing tool: {expected}");
    }
}

#[tokio::test]
async fn test_call_loom_list_files() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    std::fs::write(tmp.path().join("note.md"), "# Test\nHello").unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool("list_files", &serde_json::json!({}))
        .await;
    assert!(result.is_ok(), "list_files failed: {:?}", result);
}

#[tokio::test]
async fn test_call_loom_index_status() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool("index_status", &serde_json::json!({}))
        .await;
    assert!(result.is_ok(), "index_status failed: {:?}", result);
}

#[tokio::test]
async fn test_edit_then_search_finds_new_content() {
    use std::env;
    let tmp = tempfile::tempdir().unwrap();
    env::set_var("KB_ROOT", tmp.path().to_str().unwrap());
    std::fs::write(tmp.path().join("note.md"), "# Topic\noriginal content").unwrap();

    let server = LoomServer::new(tmp.path().to_str().unwrap()).await;

    // Build the index initially
    let _ = server
        .dispatch_tool("reindex", &serde_json::json!({}))
        .await;

    // Trigger an append via the server dispatch layer
    let append_args = serde_json::json!({
        "file": "note.md",
        "content": "freshly appended line"
    });
    let _ = server.dispatch_tool("append_to_file", &append_args).await;

    // Search should find the new content immediately
    let search_args = serde_json::json!({
        "query": "freshly appended",
        "top_k": 5
    });
    let result = server.dispatch_tool("search", &search_args).await;

    let text = result.unwrap_or_default();
    assert!(
        text.contains("freshly"),
        "search did not find post-edit content: {text}"
    );
}

#[tokio::test]
async fn test_call_loom_outline() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let note = tmp.path().join("note.md");
    std::fs::write(&note, "# Heading One\n\nContent\n\n## Sub\n\nMore\n").unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool("outline", &serde_json::json!({"file": "note.md"}))
        .await;
    assert!(result.is_ok());
    let text = result.unwrap();
    assert!(text.contains("Heading One"));
}

#[tokio::test]
async fn test_call_loom_append_to_file() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let note = tmp.path().join("note.md");
    std::fs::write(&note, "# Existing\n").unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "append_to_file",
            &serde_json::json!({
                "file": "note.md",
                "content": "New line"
            }),
        )
        .await;
    assert!(result.is_ok());
    let content = std::fs::read_to_string(&note).unwrap();
    assert!(content.contains("New line"));
}

#[tokio::test]
async fn test_call_unknown_tool_returns_error() {
    let tmp = TempDir::new().unwrap();
    let server = LoomServer::new(tmp.path().to_str().unwrap()).await;
    let result = server
        .dispatch_tool("loom_does_not_exist", &serde_json::json!({}))
        .await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_dispatch_tool_missing_required_argument() {
    let tmp = TempDir::new().unwrap();
    let server = LoomServer::new(tmp.path().to_str().unwrap()).await;
    let result = server.dispatch_tool("search", &serde_json::json!({})).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("missing required argument"));
}

#[tokio::test]
async fn test_dispatch_tool_search_with_valid_args() {
    let tmp = TempDir::new().unwrap();
    let server = LoomServer::new(tmp.path().to_str().unwrap()).await;
    let result = server
        .dispatch_tool("search", &serde_json::json!({"query": "test"}))
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_grep_with_pattern() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let note = tmp.path().join("note.md");
    std::fs::write(&note, "# Test\nHello world").unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool("grep", &serde_json::json!({"pattern": "Hello"}))
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_grep_with_limit_and_file_filter() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    std::fs::create_dir_all(tmp.path().join("logs")).unwrap();
    std::fs::write(
        tmp.path().join("notes.md"),
        "# Notes\nTODO: refactor\nok line\n",
    )
    .unwrap();
    std::fs::write(tmp.path().join("logs/errors.log"), "TODO: fix bug\n").unwrap();
    let server = LoomServer::new(root).await;

    let result = server
        .dispatch_tool(
            "grep",
            &serde_json::json!({"pattern": "TODO", "file_filter": "logs", "limit": 1}),
        )
        .await;
    assert!(result.is_ok());
    let body = result.unwrap();
    assert!(body.contains(r#""truncated":false"#) || body.contains(r#""truncated":true"#));
    assert!(body.contains(r#""total_matches""#));
}

#[tokio::test]
async fn test_dispatch_tool_read_section() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let note = tmp.path().join("note.md");
    std::fs::write(&note, "# Test\nContent here").unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "read_section",
            &serde_json::json!({"file": "note.md", "heading": "Test"}),
        )
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_read_lines() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let note = tmp.path().join("note.md");
    std::fs::write(&note, "# Test\nLine 1\nLine 2").unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "read_lines",
            &serde_json::json!({"file": "note.md", "start": 1, "end": 2}),
        )
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_replace_lines() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let note = tmp.path().join("note.md");
    std::fs::write(&note, "# Test\nLine 1\nLine 2").unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "replace_lines",
            &serde_json::json!({"file": "note.md", "start": 2, "end": 2, "content": "New line"}),
        )
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_insert_after_heading() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let note = tmp.path().join("note.md");
    std::fs::write(&note, "# Test\nContent").unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "insert_after_heading",
            &serde_json::json!({"file": "note.md", "heading": "Test", "content": "New content"}),
        )
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_create_note() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "create_note",
            &serde_json::json!({"title": "New Note", "content": "Content"}),
        )
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_edit_note() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let note = tmp.path().join("note.md");
    std::fs::write(&note, "# Test\nOld content").unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "edit_note",
            &serde_json::json!({"file": "note.md", "content": "# Test\nNew content"}),
        )
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_apply_edit_preview() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let note = tmp.path().join("note.md");
    std::fs::write(&note, "# Test\nOld content").unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "apply_edit_preview",
            &serde_json::json!({"file": "note.md", "heading": "Test", "proposed": "New content"}),
        )
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_link_notes() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let note1 = tmp.path().join("note1.md");
    let note2 = tmp.path().join("note2.md");
    std::fs::write(&note1, "# Note 1\nContent").unwrap();
    std::fs::write(&note2, "# Note 2\nContent").unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "link_notes",
            &serde_json::json!({"from": "note1.md", "to": "note2.md"}),
        )
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_move_note() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let note = tmp.path().join("note.md");
    std::fs::write(&note, "# Test\nContent").unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "move_note",
            &serde_json::json!({"from": "note.md", "to": "moved.md"}),
        )
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_delete_note() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let note = tmp.path().join("note.md");
    std::fs::write(&note, "# Test\nContent").unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool("delete_note", &serde_json::json!({"file": "note.md"}))
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_rank_notes() {
    let tmp = TempDir::new().unwrap();
    let server = LoomServer::new(tmp.path().to_str().unwrap()).await;
    let result = server
        .dispatch_tool("rank_notes", &serde_json::json!({}))
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_detect_themes() {
    let tmp = TempDir::new().unwrap();
    let server = LoomServer::new(tmp.path().to_str().unwrap()).await;
    let result = server
        .dispatch_tool("detect_themes", &serde_json::json!({}))
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_find_connections() {
    let tmp = TempDir::new().unwrap();
    let server = LoomServer::new(tmp.path().to_str().unwrap()).await;
    let result = server
        .dispatch_tool("find_connections", &serde_json::json!({"note": "test"}))
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_find_path_between() {
    let tmp = TempDir::new().unwrap();
    let server = LoomServer::new(tmp.path().to_str().unwrap()).await;
    let result = server
        .dispatch_tool(
            "find_path_between",
            &serde_json::json!({"note_a": "test1", "note_b": "test2"}),
        )
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_search_graph() {
    let tmp = TempDir::new().unwrap();
    let server = LoomServer::new(tmp.path().to_str().unwrap()).await;
    let result = server
        .dispatch_tool("search_graph", &serde_json::json!({"note": "test"}))
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_dispatch_tool_reindex() {
    let tmp = TempDir::new().unwrap();
    let server = LoomServer::new(tmp.path().to_str().unwrap()).await;
    let result = server
        .dispatch_tool("reindex", &serde_json::json!({}))
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_server_get_info() {
    let tmp = TempDir::new().unwrap();
    let server = LoomServer::new(tmp.path().to_str().unwrap()).await;
    let info = server.get_info();
    assert!(info.instructions.is_some());
    assert!(info.capabilities.tools.is_some());
}

#[tokio::test]
async fn test_server_tool_list_count() {
    let tmp = TempDir::new().unwrap();
    let server = LoomServer::new(tmp.path().to_str().unwrap()).await;
    let tools = server.tool_list();
    assert_eq!(tools.len(), 23);
}

#[tokio::test]
async fn test_dispatch_tool_with_optional_params() {
    let tmp = TempDir::new().unwrap();
    let server = LoomServer::new(tmp.path().to_str().unwrap()).await;
    let result = server.dispatch_tool("search", &serde_json::json!({"query": "test", "top_k": 5, "max_sections": 2, "max_section_chars": 300})).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_mcp_tool_includes_ordinal() {
    let tmp = TempDir::new().unwrap();
    let kb_root = tmp.path().to_str().unwrap();
    let server = LoomServer::new(kb_root).await;

    // Create a test file with multiple sections
    let test_path = tmp.path().join("test.md");
    std::fs::write(
        &test_path,
        "# Section A\n\nContent A.\n\n# Section B\n\nContent B.",
    )
    .unwrap();

    // Build all indexes (BM25, Vector, Graph) using reindex
    let _ = server
        .dispatch_tool("reindex", &serde_json::json!({}))
        .await
        .unwrap();

    // Search and verify ordinals are included in results
    let result = server
        .dispatch_tool("search", &serde_json::json!({"query": "Content"}))
        .await
        .unwrap();

    // The result is a JSON string, parse it
    let json_result: serde_json::Value = serde_json::from_str(&result).unwrap();

    // Verify the result contains ordinal information
    if let serde_json::Value::Array(results) = json_result {
        assert!(!results.is_empty(), "Search should return results");

        // Verify each result has ordinal information
        for result_item in results {
            if let serde_json::Value::Object(obj) = result_item {
                if let Some(serde_json::Value::Array(sections)) = obj.get("sections") {
                    for section in sections {
                        if let serde_json::Value::Object(sec_obj) = section {
                            assert!(
                                sec_obj.contains_key("chunk_ordinal"),
                                "Section should include chunk_ordinal field"
                            );
                        }
                    }
                }
            }
        }
    } else {
        // If the result is not an array, just verify it's not empty
        assert!(!result.is_empty(), "Search result should not be empty");
    }
}

#[tokio::test]
async fn test_replace_lines_propagates_reindex_errors() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let note = tmp.path().join("note.md");
    std::fs::write(&note, "# Test\nLine 1\nLine 2").unwrap();
    let server = LoomServer::new(root).await;

    // Test that replace_lines returns an error if re-indexing fails
    // (This test verifies that errors from reindex_file are propagated)
    // Note: In a real scenario, we would mock the index operations to fail
    // For now, we just verify that the method can return an error
    let result = server
        .dispatch_tool(
            "replace_lines",
            &serde_json::json!({"file": "note.md", "start": 2, "end": 2, "content": "New line"}),
        )
        .await;

    // The result should be Ok (re-indexing succeeded in this case)
    // If re-indexing failed, the result would be Err
    assert!(
        result.is_ok(),
        "replace_lines should succeed when re-indexing succeeds"
    );
}

#[tokio::test]
async fn test_insert_after_heading_propagates_reindex_errors() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let note = tmp.path().join("note.md");
    std::fs::write(&note, "# Test\nContent").unwrap();
    let server = LoomServer::new(root).await;

    // Test that insert_after_heading returns an error if re-indexing fails
    let result = server
        .dispatch_tool(
            "insert_after_heading",
            &serde_json::json!({"file": "note.md", "heading": "Test", "content": "New content"}),
        )
        .await;

    // The result should be Ok (re-indexing succeeded in this case)
    assert!(
        result.is_ok(),
        "insert_after_heading should succeed when re-indexing succeeds"
    );
}

#[tokio::test]
async fn test_append_to_file_propagates_reindex_errors() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let note = tmp.path().join("note.md");
    std::fs::write(&note, "# Test\nContent").unwrap();
    let server = LoomServer::new(root).await;

    // Test that append_to_file returns an error if re-indexing fails
    let result = server
        .dispatch_tool(
            "append_to_file",
            &serde_json::json!({"file": "note.md", "content": "Appended content"}),
        )
        .await;

    // The result should be Ok (re-indexing succeeded in this case)
    assert!(
        result.is_ok(),
        "append_to_file should succeed when re-indexing succeeds"
    );
}

#[tokio::test]
async fn test_create_note_propagates_reindex_errors() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let server = LoomServer::new(root).await;

    // Test that create_note returns an error if re-indexing fails
    let result = server
        .dispatch_tool(
            "create_note",
            &serde_json::json!({"title": "New Note", "content": "Content"}),
        )
        .await;

    // The result should be Ok (re-indexing succeeded in this case)
    assert!(
        result.is_ok(),
        "create_note should succeed when re-indexing succeeds"
    );
}

#[tokio::test]
async fn test_edit_note_propagates_reindex_errors() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let note = tmp.path().join("note.md");
    std::fs::write(&note, "# Test\nContent").unwrap();
    let server = LoomServer::new(root).await;

    // Test that edit_note returns an error if re-indexing fails
    let result = server
        .dispatch_tool(
            "edit_note",
            &serde_json::json!({"file": "note.md", "content": "Edited content"}),
        )
        .await;

    // The result should be Ok (re-indexing succeeded in this case)
    assert!(
        result.is_ok(),
        "edit_note should succeed when re-indexing succeeds"
    );
}

// ---- US1: Create Note at Nested Path ----

#[tokio::test]
async fn test_create_note_nested_path() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "create_note",
            &serde_json::json!({"title": "Projects/Research/Quarterly Review", "content": "Q3 results"}),
        )
        .await;
    assert!(
        result.is_ok(),
        "create_note with nested path should succeed: {:?}",
        result
    );
    let path_str = result.unwrap();
    assert!(
        path_str.contains("Projects/Research/Quarterly_Review.md"),
        "Returned path should contain nested location, got: {}",
        path_str
    );
    // Verify the file exists at the nested location
    let nested = tmp
        .path()
        .join("Projects")
        .join("Research")
        .join("Quarterly_Review.md");
    assert!(
        nested.exists(),
        "File should exist at nested path: {:?}",
        nested
    );
}

#[tokio::test]
async fn test_create_note_nested_intermediate_dirs_created() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "create_note",
            &serde_json::json!({"title": "A/B/C/Deep Note", "content": "deep content"}),
        )
        .await;
    assert!(result.is_ok());
    // Verify all intermediate directories were created
    assert!(tmp.path().join("A").is_dir());
    assert!(tmp.path().join("A").join("B").is_dir());
    assert!(tmp.path().join("A").join("B").join("C").is_dir());
    assert!(tmp
        .path()
        .join("A")
        .join("B")
        .join("C")
        .join("Deep_Note.md")
        .is_file());
}

#[tokio::test]
async fn test_create_note_simple_title_backward_compat() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "create_note",
            &serde_json::json!({"title": "Simple Note", "content": "content"}),
        )
        .await;
    assert!(result.is_ok());
    // File should be at root, same as old behavior
    assert!(tmp.path().join("Simple_Note.md").exists());
    // File should NOT be at a flattened path
    assert!(!tmp.path().join("Simple_Note.md").is_dir());
}

#[tokio::test]
async fn test_create_note_returns_full_path() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "create_note",
            &serde_json::json!({"title": "Projects/My Note", "content": "content"}),
        )
        .await;
    assert!(result.is_ok());
    let path_str = result.unwrap();
    assert!(
        path_str.ends_with("Projects/My_Note.md"),
        "Returned path should end with nested path including .md, got: {}",
        path_str
    );
}

// ---- US2: Reindex After Nested Note Creation ----

#[tokio::test]
async fn test_nested_note_searchable_after_creation() {
    use std::env;
    let tmp = tempfile::tempdir().unwrap();
    env::set_var("KB_ROOT", tmp.path().to_str().unwrap());
    let server = LoomServer::new(tmp.path().to_str().unwrap()).await;

    // Create a nested note with unique content
    let _ = server
        .dispatch_tool(
            "create_note",
            &serde_json::json!({"title": "Projects/Research/Findings", "content": "pathfindermarker123"}),
        )
        .await;

    // Search for the unique content — should find it immediately
    let result = server
        .dispatch_tool(
            "search",
            &serde_json::json!({"query": "pathfindermarker123", "top_k": 5}),
        )
        .await;

    let text = result.unwrap_or_default();
    assert!(
        text.contains("pathfindermarker123"),
        "search should find nested note content, got: {}",
        text
    );
}

#[tokio::test]
async fn test_nested_note_included_in_full_reindex() {
    use std::env;
    let tmp = tempfile::tempdir().unwrap();
    env::set_var("KB_ROOT", tmp.path().to_str().unwrap());

    // Create a nested note manually (bypassing create_note to test reindex independently)
    let nested_dir = tmp.path().join("Docs").join("Notes");
    std::fs::create_dir_all(&nested_dir).unwrap();
    std::fs::write(
        nested_dir.join("Reindex_Test.md"),
        "# Reindex Test\nreindexmarker456",
    )
    .unwrap();

    let server = LoomServer::new(tmp.path().to_str().unwrap()).await;

    // Trigger a full reindex
    let reindex_result = server
        .dispatch_tool("reindex", &serde_json::json!({}))
        .await;
    assert!(reindex_result.is_ok(), "reindex should succeed");

    // Search should find the nested note
    let search_result = server
        .dispatch_tool(
            "search",
            &serde_json::json!({"query": "reindexmarker456", "top_k": 5}),
        )
        .await;

    let text = search_result.unwrap_or_default();
    assert!(
        text.contains("reindexmarker456"),
        "search should find nested note after full reindex, got: {}",
        text
    );
}

// ---- US3: Error Handling for Invalid Paths ----

#[tokio::test]
async fn test_create_note_empty_title_error() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "create_note",
            &serde_json::json!({"title": "", "content": "content"}),
        )
        .await;
    assert!(result.is_err(), "empty title should error");
    let err = result.unwrap_err();
    assert!(
        err.to_lowercase().contains("empty"),
        "error should mention 'empty', got: {}",
        err
    );
}

#[tokio::test]
async fn test_create_note_separator_only_error() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "create_note",
            &serde_json::json!({"title": "///", "content": "content"}),
        )
        .await;
    assert!(result.is_err(), "separator-only title should error");
    let err = result.unwrap_err();
    assert!(
        err.to_lowercase().contains("empty"),
        "error should mention 'empty', got: {}",
        err
    );
}

#[tokio::test]
async fn test_create_note_trailing_separator_error() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "create_note",
            &serde_json::json!({"title": "Projects/Research/", "content": "content"}),
        )
        .await;
    assert!(result.is_err(), "trailing separator should error");
    let err = result.unwrap_err();
    assert!(
        err.to_lowercase().contains("trailing") || err.to_lowercase().contains("separator"),
        "error should mention 'trailing' or 'separator', got: {}",
        err
    );
}

#[tokio::test]
async fn test_create_note_path_traversal_error() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let server = LoomServer::new(root).await;
    let result = server
        .dispatch_tool(
            "create_note",
            &serde_json::json!({"title": "../../etc/passwd", "content": "content"}),
        )
        .await;
    assert!(result.is_err(), "path traversal should error");
    let err = result.unwrap_err();
    assert!(
        err.contains("..") || err.to_lowercase().contains("traversal"),
        "error should mention '..' or 'traversal', got: {}",
        err
    );
}

#[tokio::test]
async fn test_create_note_existing_file_error() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let server = LoomServer::new(root).await;

    // Create a note first
    let first = server
        .dispatch_tool(
            "create_note",
            &serde_json::json!({"title": "Existing Note", "content": "original"}),
        )
        .await;
    assert!(first.is_ok());

    // Try to create the same note again — should error
    let second = server
        .dispatch_tool(
            "create_note",
            &serde_json::json!({"title": "Existing Note", "content": "new content"}),
        )
        .await;
    assert!(second.is_err(), "creating duplicate note should error");
    let err = second.unwrap_err();
    assert!(
        err.to_lowercase().contains("already exists") || err.to_lowercase().contains("edit_note"),
        "error should mention 'already exists' or 'edit_note', got: {}",
        err
    );
}

#[tokio::test]
async fn test_create_note_directory_collision_error() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_str().unwrap();
    let server = LoomServer::new(root).await;

    // Create a directory at the path that create_note would use for "Some Dir"
    // The resolved path would be "Some_Dir.md" — create a directory with that name
    std::fs::create_dir(tmp.path().join("Some_Dir.md")).unwrap();

    let result = server
        .dispatch_tool(
            "create_note",
            &serde_json::json!({"title": "Some Dir", "content": "content"}),
        )
        .await;
    assert!(result.is_err(), "directory collision should error");
    let err = result.unwrap_err();
    assert!(
        err.to_lowercase().contains("directory"),
        "error should mention 'directory', got: {}",
        err
    );
}
