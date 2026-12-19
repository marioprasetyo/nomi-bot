use nomibot_core::*;
use nomibot_storage::*;

#[test]
fn migrations_are_idempotent_and_refuse_newer_schema() {
    let storage = Storage::open_in_memory().unwrap();
    storage
        .with_conn_mut(|conn| {
            migrate(conn)?;
            let v: i32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
            assert_eq!(v, CURRENT_SCHEMA_VERSION);
            conn.pragma_update(None, "user_version", CURRENT_SCHEMA_VERSION + 5).unwrap();
            assert!(matches!(migrate(conn), Err(CoreError::Lifecycle { .. })));
            Ok(())
        })
        .unwrap();
}

#[test]
fn fifo_queue_and_crash_recovery() {
    let s = Storage::open_in_memory().unwrap();
    let q1 = s.enqueue_item("a1", "a1", "t1", "user", "first", "{}").unwrap();
    let q2 = s.enqueue_item("a1", "a1", "t1", "user", "second", "{}").unwrap();

    let (claimed, _, _, _) = s.claim_next_queued("a1").unwrap().unwrap();
    assert_eq!(claimed, q1.id);

    // Simulate crash while running -> recovery puts q1 back in queued order
    assert_eq!(s.recover_stale_queue().unwrap(), 1);
    let list = s.list_queue("a1").unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].id, q1.id);
    assert_eq!(list[1].id, q2.id);

    s.pause_or_resume_queue("a1", true).unwrap();
    assert!(s.claim_next_queued("a1").unwrap().is_none());
    s.pause_or_resume_queue("a1", false).unwrap();
    assert_eq!(s.claim_next_queued("a1").unwrap().unwrap().0, q1.id);
}

#[test]
fn hybrid_memory_search_combines_vector_and_fts5() {
    let s = Storage::open_in_memory().unwrap();
    let m1 = MemoryItem {
        id: "m1".into(),
        content: "Prefers Rust and GPUI for desktop apps".into(),
        kind: MemoryKind::Preference,
        scope: MemoryScopeKind::GlobalUser,
        scope_id: None,
        weight: 2.0,
        pinned: true,
        archived: false,
        created_at_ms: 1,
        last_used_at_ms: None,
    };
    let m2 = MemoryItem {
        id: "m2".into(),
        content: "Uses PostgreSQL for production billing".into(),
        kind: MemoryKind::Fact,
        scope: MemoryScopeKind::GlobalUser,
        scope_id: None,
        weight: 1.0,
        pinned: false,
        archived: false,
        created_at_ms: 2,
        last_used_at_ms: None,
    };
    s.upsert_memory(&m1, Some(&[0.9, 0.1, 0.0])).unwrap();
    s.upsert_memory(&m2, Some(&[0.0, 0.1, 0.9])).unwrap();

    let hits = s
        .search_memories_hybrid("Rust GPUI", Some(&[1.0, 0.0, 0.0]), None, 0.2, 5)
        .unwrap();
    assert!(!hits.is_empty());
    assert_eq!(hits[0].id, "m1");
}

#[test]
fn workflow_revision_conflict_detection_works() {
    let s = Storage::open_in_memory().unwrap();
    let wf = WorkflowGraph {
        id: "wf1".into(),
        name: "Release".into(),
        description: "".into(),
        revision: 0,
        nodes: vec![WorkflowNode {
            id: "n1".into(),
            label: "Trigger".into(),
            kind: WorkflowNodeKind::Trigger,
            agent_id: None,
            prompt: None,
            condition_expr: None,
            config: serde_json::json!({}),
            x: 0.0,
            y: 0.0,
        }],
        edges: vec![],
        max_loop_iterations: 2,
    };
    let v1 = s.save_workflow(&wf, None).unwrap();
    assert_eq!(v1.revision, 1);
    assert!(matches!(s.save_workflow(&wf, Some(99)), Err(CoreError::Conflict { current_revision: Some(1), .. })));
    let v2 = s.save_workflow(&wf, Some(1)).unwrap();
    assert_eq!(v2.revision, 2);
}

#[test]
fn agent_table_sandbox_enforces_read_only_and_masks_secrets() {
    let tmp = tempfile::tempdir().unwrap();
    AgentTableSandbox::execute_write(
        tmp.path(),
        "agent-1",
        "CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT)",
    )
    .unwrap();
    AgentTableSandbox::execute_write(
        tmp.path(),
        "agent-1",
        "INSERT INTO notes (body) VALUES ('leak sk-ant-api03-1234567890abcdefghij')",
    )
    .unwrap();

    let tables = AgentTableSandbox::list_tables(tmp.path(), "agent-1").unwrap();
    assert_eq!(tables, vec![("notes".into(), 1)]);

    assert!(AgentTableSandbox::query_read_only(tmp.path(), "agent-1", "DROP TABLE notes").is_err());
    let (cols, rows, truncated) =
        AgentTableSandbox::query_read_only(tmp.path(), "agent-1", "SELECT id, body FROM notes").unwrap();
    assert_eq!(cols, vec!["id", "body"]);
    assert!(!truncated);
    assert!(rows[0]["body"].as_str().unwrap().contains("[REDACTED]"));
}

#[test]
fn pairing_codes_and_device_tokens_work_once_and_revoke() {
    let s = Storage::open_in_memory().unwrap();
    s.create_pairing_code("PAIR-1234", Some("Phone"), 5000).unwrap();
    assert!(s.consume_pairing_code("PAIR-1234", 1000).unwrap());
    assert!(!s.consume_pairing_code("PAIR-1234", 1000).unwrap());

    let dev = s.insert_paired_device("d1", "iPhone", "ios", "secret-tok").unwrap();
    assert_eq!(s.verify_device_token("secret-tok").unwrap(), Some(dev.id.clone()));
    s.revoke_paired_device(&dev.id).unwrap();
    assert_eq!(s.verify_device_token("secret-tok").unwrap(), None);
}

#[test]
fn meta_key_value_round_trip_and_delete() {
    let s = Storage::open_in_memory().unwrap();
    assert_eq!(s.get_meta("auth.locale").unwrap(), None);

    s.set_meta("auth.locale", "en").unwrap();
    assert_eq!(s.get_meta("auth.locale").unwrap(), Some("en".into()));

    s.set_meta("auth.locale", "id").unwrap();
    assert_eq!(s.get_meta("auth.locale").unwrap(), Some("id".into()));

    s.delete_meta("auth.locale").unwrap();
    assert_eq!(s.get_meta("auth.locale").unwrap(), None);
}
