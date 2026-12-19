use nomibot_core::*;
use serde_json::json;
use std::collections::HashMap;

fn make_follow_up(
    id: &str,
    agent_id: &str,
    topic: FollowUpTopic,
    pinned: bool,
    due_at_ms: Option<u64>,
    snoozed_until_ms: Option<u64>,
    updated_at_ms: u64,
) -> FollowUpItem {
    FollowUpItem {
        id: id.into(),
        agent_id: agent_id.into(),
        thread_id: None,
        source_message_id: None,
        topic,
        title: format!("Item {id}"),
        detail: "Detail".into(),
        draft_reply: None,
        status: FollowUpStatus::Open,
        pinned,
        due_at_ms,
        snoozed_until_ms,
        created_at_ms: 1,
        updated_at_ms,
    }
}

#[test]
fn command_envelope_requires_id_and_valid_payload() {
    let empty_id = CommandEnvelope {
        command_id: "  ".into(),
        issued_at_ms: 1,
        host_id: None,
        command: Command::GeneratePairingToken { label: None },
    };
    assert!(empty_id.validate().is_err());

    let empty_msg = CommandEnvelope {
        command_id: "c1".into(),
        issued_at_ms: 1,
        host_id: None,
        command: Command::SendMessage {
            target: ConversationTarget::Agent { agent_id: "a1".into(), thread_id: None },
            text: "   ".into(),
            attachments: vec![],
            skill_tags: vec![],
            context_refs: vec![],
        },
    };
    assert!(empty_msg.validate().is_err());

    let valid_bundle_without_ack = Command::InstallPluginBundle {
        bundle: PluginBundleManifest {
            slug: "my-plugin".into(),
            name: "My Plugin".into(),
            version: "1.0.0".into(),
            description: "desc".into(),
            tools: vec![],
            mcp_servers: vec![],
            skills: vec![],
            routines: vec![],
        },
        grant_preview_ack: false,
    };
    assert!(matches!(valid_bundle_without_ack.validate(), Err(CoreError::PermissionDenied { .. })));
}

#[test]
fn command_json_roundtrip_preserves_shape() {
    let env = CommandEnvelope {
        command_id: "cmd-42".into(),
        issued_at_ms: 1_700_000_000_000,
        host_id: Some("host-1".into()),
        command: Command::CreateAgent {
            draft: AgentDraft {
                name: "Atlas".into(),
                title: "Launch coordinator".into(),
                avatar_seed: "atlas".into(),
                accent_color: "#4F46E5".into(),
                system_soul: "Be concise and thorough.".into(),
                base_soul_id: None,
                workspace_dir: None,
                runtime_kind: AgentRuntimeKind::Native,
                acp_flavor: None,
                acp_command: None,
                provider_id: Some("anthropic".into()),
                model_id: Some("claude-sonnet-4".into()),
                permission_level: PermissionLevel::Confined,
                uses_memory: true,
                enabled_tools: vec![],
                enabled_mcp_servers: vec![],
            },
        },
    };
    let raw = serde_json::to_string(&env).unwrap();
    let decoded: CommandEnvelope = serde_json::from_str(&raw).unwrap();
    assert_eq!(env, decoded);
    assert!(decoded.validate().is_ok());
}

#[test]
fn permission_matrix_respects_level_and_annotations() {
    assert_eq!(
        evaluate_tool_permission(PermissionLevel::FullAccess, false, true, false),
        ToolPermissionOutcome::Allow
    );
    assert_eq!(
        evaluate_tool_permission(PermissionLevel::Confined, false, false, false),
        ToolPermissionOutcome::Allow
    );
    assert_eq!(
        evaluate_tool_permission(PermissionLevel::Confined, false, true, false),
        ToolPermissionOutcome::AskUser
    );
    assert_eq!(
        evaluate_tool_permission(PermissionLevel::Ask, true, false, false),
        ToolPermissionOutcome::Allow
    );
    assert_eq!(
        evaluate_tool_permission(PermissionLevel::Ask, false, false, false),
        ToolPermissionOutcome::AskUser
    );
    assert_eq!(
        evaluate_tool_permission(PermissionLevel::Ask, false, false, true),
        ToolPermissionOutcome::Allow
    );
    assert_eq!(
        evaluate_tool_permission(PermissionLevel::Ask, false, true, true),
        ToolPermissionOutcome::AskUser
    );
}

#[test]
fn scout_today_ranking_orders_pinned_imminent_overdue_and_diversifies() {
    let now = 1_000_000_000;
    let items = vec![
        make_follow_up("idea", "a1", FollowUpTopic::Ideas, false, None, None, 900),
        make_follow_up("overdue", "a1", FollowUpTopic::Deadlines, false, Some(now - 5_000), None, 500),
        make_follow_up("imminent1", "a1", FollowUpTopic::Deadlines, false, Some(now + 10_000), None, 600),
        make_follow_up("imminent2", "a1", FollowUpTopic::Deadlines, false, Some(now + 20_000), None, 650),
        make_follow_up("reply_a2", "a2", FollowUpTopic::Replies, false, None, None, 700),
        make_follow_up("pinned", "a3", FollowUpTopic::NextSteps, true, None, None, 100),
        make_follow_up("snoozed", "a4", FollowUpTopic::Deadlines, true, Some(now + 1_000), Some(now + 99_999), 999),
    ];

    let today = rank_scout_today(&items, now, 3);
    let ids: Vec<&str> = today.iter().map(|i| i.id.as_str()).collect();
    assert_eq!(ids, vec!["pinned", "imminent1", "reply_a2"]);
}

#[test]
fn compaction_preserves_kept_tools_and_is_idempotent() {
    let mut messages = vec![
        CompactionMessage {
            role: CompactionRole::Assistant,
            content: vec![CompactionBlock::ToolUse {
                id: "skill-1".into(),
                name: "read_skill".into(),
                input: json!({}),
            }],
        },
        CompactionMessage {
            role: CompactionRole::User,
            content: vec![CompactionBlock::ToolResult {
                tool_use_id: "skill-1".into(),
                content: "rule ".repeat(1_000),
                is_error: false,
            }],
        },
        CompactionMessage {
            role: CompactionRole::Assistant,
            content: vec![CompactionBlock::ToolUse {
                id: "file-1".into(),
                name: "write_file".into(),
                input: json!({ "path": "a.rs", "content": "let x = 1;\n".repeat(200) }),
            }],
        },
        CompactionMessage {
            role: CompactionRole::User,
            content: vec![CompactionBlock::ToolResult {
                tool_use_id: "file-1".into(),
                content: "x".repeat(4_000),
                is_error: false,
            }],
        },
    ];
    for i in 0..4 {
        messages.push(CompactionMessage {
            role: CompactionRole::Assistant,
            content: vec![CompactionBlock::ToolUse {
                id: format!("r-{i}"),
                name: "read_file".into(),
                input: json!({}),
            }],
        });
        messages.push(CompactionMessage {
            role: CompactionRole::User,
            content: vec![CompactionBlock::ToolResult {
                tool_use_id: format!("r-{i}"),
                content: "ok".into(),
                is_error: false,
            }],
        });
    }

    let trimmed = compact_tool_results(&mut messages, 1_000, 4);
    assert!(trimmed >= 2);
    // read_skill kept whole
    if let CompactionBlock::ToolResult { content, .. } = &messages[1].content[0] {
        assert_eq!(content.len(), 5_000);
    } else {
        panic!("expected tool result");
    }
    // Idempotent second pass keeps prompt cache prefix stable
    let snapshot = messages.clone();
    assert_eq!(compact_tool_results(&mut messages, 1_000, 4), 0);
    assert_eq!(snapshot, messages);
}

#[test]
fn context_budget_stops_after_ineffective_compactions() {
    let mut budget = ContextBudgetState::new(10_000);
    budget.used_tokens = 8_500;
    assert!(budget.should_compact());
    budget.record_compaction_result(8_500, 8_200, 100);
    assert_eq!(budget.ineffective_compactions, 1);
    assert!(budget.should_compact());
    budget.record_compaction_result(8_200, 8_000, 200);
    assert_eq!(budget.ineffective_compactions, 2);
    assert!(!budget.should_compact());
}

#[test]
fn workflow_graph_validation_enforces_condition_branches() {
    let bad = WorkflowGraph {
        id: "wf-1".into(),
        name: "Deploy".into(),
        description: "".into(),
        revision: 1,
        nodes: vec![
            WorkflowNode {
                id: "n1".into(),
                label: "Start".into(),
                kind: WorkflowNodeKind::Trigger,
                agent_id: None,
                prompt: None,
                condition_expr: None,
                config: json!({}),
                x: 0.0,
                y: 0.0,
            },
            WorkflowNode {
                id: "n2".into(),
                label: "Run".into(),
                kind: WorkflowNodeKind::Agent,
                agent_id: Some("a1".into()),
                prompt: Some("go".into()),
                condition_expr: None,
                config: json!({}),
                x: 100.0,
                y: 0.0,
            },
        ],
        edges: vec![WorkflowEdge {
            id: "e1".into(),
            from_node: "n1".into(),
            to_node: "n2".into(),
            branch: Some("yes".into()),
        }],
        max_loop_iterations: 3,
    };
    assert!(validate_workflow_graph(&bad).is_err());

    let mut good = bad;
    good.edges[0].branch = None;
    assert!(validate_workflow_graph(&good).is_ok());
}

#[test]
fn secret_detection_masking_and_deep_links() {
    let leaked = "token is sk-ant-api03-1234567890abcdefghijklmnop";
    assert!(contains_probable_secret(leaked));
    assert!(!mask_secrets_in_text(leaked).contains("1234567890"));
    assert!(mask_secrets_in_text(leaked).contains("[REDACTED]"));

    assert_eq!(
        parse_deep_link("nomibot://plugins/github-tools?ref=home"),
        Some(DeepLink::Plugin { slug: "github-tools".into() })
    );
    assert_eq!(
        parse_deep_link("nomibot://join/ABCD-1234"),
        Some(DeepLink::PairHost { token: "ABCD-1234".into() })
    );
    assert_eq!(parse_deep_link("https://example.com"), None);
}

#[test]
fn reducer_helpers_work_deterministically() {
    assert_eq!(extract_skill_tags("Use $code-review and $docs_writer! $code-review"), vec!["code-review", "docs_writer"]);
    assert!(!should_retrieve_memories("ok"));
    assert!(should_retrieve_memories("why?"));
    assert!(is_within_alert_window(10, 9, 19));
    assert!(!is_within_alert_window(22, 9, 19));
    assert!(is_within_alert_window(23, 22, 6));
    assert!(promises_work("I'll check the logs right now."));
    assert!(!promises_work("Done, here is the summary."));
    assert!(is_read_only_sql("SELECT * FROM notes LIMIT 10;"));
    assert!(!is_read_only_sql("DELETE FROM notes"));
    assert!(!is_read_only_sql("SELECT 1; DROP TABLE notes"));

    let tool = CustomToolManifest {
        id: "t1".into(),
        name: "fetch_weather".into(),
        description: "Fetch weather JSON".into(),
        kind: CustomToolKind::Http,
        input_schema: json!({"type": "object"}),
        read_only: true,
        destructive: false,
        method: Some("GET".into()),
        url_template: Some("https://api.example.com/weather?q={city}".into()),
        headers: HashMap::new(),
        body_template: None,
        output_pointer: None,
        wasm_path: None,
        wasm_export: None,
        command: None,
        args: vec![],
        enabled: true,
    };
    assert!(validate_custom_tool(&tool).is_ok());
}
