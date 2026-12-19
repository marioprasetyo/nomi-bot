use nomibot_agent::*;
use nomibot_core::*;
use nomibot_llm::{
    FakeLlmProvider, LlmContentBlock, LlmResponse, LocalHashEmbedding, StopReason,
};
use nomibot_plugins::{
    register_builtin_tools, register_default_context_providers, ContextRegistry, SkillEngine,
    ToolRegistry,
};
use nomibot_storage::Storage;
use serde_json::json;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tokio::sync::broadcast;

fn test_agent(ws: &str, perm: PermissionLevel) -> AgentProfile {
    AgentProfile {
        id: "a1".into(),
        name: "Atlas".into(),
        title: "Coordinator".into(),
        avatar_seed: "atlas".into(),
        accent_color: "#4F46E5".into(),
        system_soul: "You are Atlas.".into(),
        base_soul_id: None,
        workspace_dir: ws.to_owned(),
        runtime_kind: AgentRuntimeKind::Native,
        acp_flavor: None,
        acp_command: None,
        provider_id: "fake".into(),
        model_id: "fake-1".into(),
        permission_level: perm,
        pinned: false,
        hidden: false,
        uses_memory: true,
        max_tool_turns: 6,
        enabled_tools: vec![],
        enabled_mcp_servers: vec![],
        created_at_ms: 1,
        updated_at_ms: 1,
    }
}

fn setup_runtime(
    responses: Vec<LlmResponse>,
) -> (NativeEngineRuntime, Storage, broadcast::Receiver<LiveNotification>, tempfile::TempDir) {
    let tmp = tempfile::tempdir().unwrap();
    let storage = Storage::open_in_memory().unwrap();
    let tools = ToolRegistry::new();
    let skills = Arc::new(SkillEngine::new(storage.clone(), vec![]));
    register_builtin_tools(&tools, storage.clone(), skills.clone());
    let context = ContextRegistry::new();
    register_default_context_providers(&context, storage.clone());
    let (live_tx, live_rx) = broadcast::channel(64);
    let provider = Arc::new(FakeLlmProvider::new(responses));
    let embeddings = Arc::new(LocalHashEmbedding::default());
    let rt = NativeEngineRuntime::new(storage.clone(), provider, embeddings, tools, skills, context, live_tx);
    (rt, storage, live_rx, tmp)
}

#[tokio::test]
async fn native_engine_nudges_promises_work_and_runs_tool() {
    let responses = vec![
        // First response only promises work without calling a tool -> triggers nudge!
        LlmResponse {
            content: vec![LlmContentBlock::Text("I'll list the files right now.".into())],
            stop_reason: StopReason::EndTurn,
            input_tokens: 10,
            output_tokens: 5,
        },
        // Second response actually calls list_files
        LlmResponse {
            content: vec![LlmContentBlock::ToolUse {
                id: "c1".into(),
                name: "list_files".into(),
                input: json!({}),
            }],
            stop_reason: StopReason::ToolUse,
            input_tokens: 20,
            output_tokens: 8,
        },
        // Final response summarizes
        LlmResponse {
            content: vec![LlmContentBlock::Text("Directory is empty.".into())],
            stop_reason: StopReason::EndTurn,
            input_tokens: 30,
            output_tokens: 6,
        },
    ];
    let (rt, _, _, tmp) = setup_runtime(responses);
    let out = rt
        .run_turn(TurnInput {
            agent: test_agent(tmp.path().to_str().unwrap(), PermissionLevel::Confined),
            conversation_id: "a1".into(),
            thread_id: "t1".into(),
            user_text: "What files are here?".into(),
            skill_tags: vec![],
            context_refs: vec![],
            cancel_flag: Arc::new(AtomicBool::new(false)),
        })
        .await
        .unwrap();

    match out {
        TurnOutcome::Reply { text, blocks, .. } => {
            assert_eq!(text, "Directory is empty.");
            assert!(blocks.iter().any(|b| matches!(b, ContentBlock::ToolCall { name, .. } if name == "list_files")));
        }
        other => panic!("unexpected outcome: {other:?}"),
    }
}

#[tokio::test]
async fn native_engine_pauses_on_destructive_tool_for_approval() {
    let responses = vec![LlmResponse {
        content: vec![LlmContentBlock::ToolUse {
            id: "c1".into(),
            name: "run_command".into(),
            input: json!({"command": "echo hi"}),
        }],
        stop_reason: StopReason::ToolUse,
        input_tokens: 10,
        output_tokens: 5,
    }];
    let (rt, storage, _, tmp) = setup_runtime(responses);
    let out = rt
        .run_turn(TurnInput {
            agent: test_agent(tmp.path().to_str().unwrap(), PermissionLevel::Confined),
            conversation_id: "a1".into(),
            thread_id: "t1".into(),
            user_text: "Run echo".into(),
            skill_tags: vec![],
            context_refs: vec![],
            cancel_flag: Arc::new(AtomicBool::new(false)),
        })
        .await
        .unwrap();

    assert!(matches!(out, TurnOutcome::AwaitingApproval { ref tool_name, .. } if tool_name == "run_command"));
    assert_eq!(storage.count_pending_approvals(Some("a1")).unwrap(), 1);
}

#[tokio::test]
async fn native_engine_spawns_inline_subagent_and_streams_card() {
    let responses = vec![
        LlmResponse {
            content: vec![LlmContentBlock::ToolUse {
                id: "s1".into(),
                name: "spawn_subagent".into(),
                input: json!({"title": "Audit deps", "role": "Security", "prompt": "Check deps"}),
            }],
            stop_reason: StopReason::ToolUse,
            input_tokens: 10,
            output_tokens: 5,
        },
        // Sub-agent LLM reply
        LlmResponse {
            content: vec![LlmContentBlock::Text("All deps look clean.".into())],
            stop_reason: StopReason::EndTurn,
            input_tokens: 8,
            output_tokens: 4,
        },
        // Parent LLM final reply
        LlmResponse {
            content: vec![LlmContentBlock::Text("Sub-agent reports: all deps look clean.".into())],
            stop_reason: StopReason::EndTurn,
            input_tokens: 15,
            output_tokens: 7,
        },
    ];
    let (rt, _, mut live_rx, tmp) = setup_runtime(responses);
    let out = rt
        .run_turn(TurnInput {
            agent: test_agent(tmp.path().to_str().unwrap(), PermissionLevel::Confined),
            conversation_id: "a1".into(),
            thread_id: "t1".into(),
            user_text: "Audit dependencies".into(),
            skill_tags: vec![],
            context_refs: vec![],
            cancel_flag: Arc::new(AtomicBool::new(false)),
        })
        .await
        .unwrap();

    match out {
        TurnOutcome::Reply { blocks, .. } => {
            assert!(blocks.iter().any(|b| matches!(b, ContentBlock::SubagentCard { title, summary: Some(s), .. } if title == "Audit deps" && s.contains("clean"))));
        }
        other => panic!("unexpected: {other:?}"),
    }

    let mut saw_sub_update = false;
    while let Ok(ev) = live_rx.try_recv() {
        if matches!(ev, LiveNotification::SubagentUpdated { .. }) {
            saw_sub_update = true;
        }
    }
    assert!(saw_sub_update);
}

#[tokio::test]
async fn native_engine_handles_ask_user_card() {
    let responses = vec![LlmResponse {
        content: vec![LlmContentBlock::ToolUse {
            id: "q1".into(),
            name: "ask_user".into(),
            input: json!({"questions": [{"id": "env", "question": "Which target?", "options": ["staging", "prod"]}]}),
        }],
        stop_reason: StopReason::ToolUse,
        input_tokens: 10,
        output_tokens: 5,
    }];
    let (rt, _, _, tmp) = setup_runtime(responses);
    let out = rt
        .run_turn(TurnInput {
            agent: test_agent(tmp.path().to_str().unwrap(), PermissionLevel::Confined),
            conversation_id: "a1".into(),
            thread_id: "t1".into(),
            user_text: "Deploy now".into(),
            skill_tags: vec![],
            context_refs: vec![],
            cancel_flag: Arc::new(AtomicBool::new(false)),
        })
        .await
        .unwrap();
    assert!(matches!(out, TurnOutcome::AwaitingAnswer { ref questions, .. } if questions.len() == 1));
}

#[tokio::test]
async fn acp_cli_runtime_streams_json_rpc_and_subagent_updates() {
    let tmp = tempfile::tempdir().unwrap();
    let script = tmp.path().join("mock_acp.sh");
    std::fs::write(
        &script,
        r#"#!/bin/sh
read -r line
echo '{"jsonrpc":"2.0","method":"session/update","params":{"text":"Hello from "}}'
echo '{"jsonrpc":"2.0","method":"opencode/session/child_update","params":{"id":"sub-1","title":"Search repo","step":"grep Cargo.toml"}}'
echo '{"jsonrpc":"2.0","method":"session/update","params":{"text":"ACP!"}}'
echo '{"jsonrpc":"2.0","id":1,"result":{"text":"done"}}'
"#,
    )
    .unwrap();

    let (live_tx, _) = broadcast::channel(32);
    let rt = AcpCliRuntime::new(live_tx);
    let mut agent = test_agent(tmp.path().to_str().unwrap(), PermissionLevel::FullAccess);
    agent.runtime_kind = AgentRuntimeKind::AcpCli;
    agent.acp_command = Some(format!("sh {}", script.display()));

    let out = rt
        .run_turn(TurnInput {
            agent,
            conversation_id: "a1".into(),
            thread_id: "t1".into(),
            user_text: "hi".into(),
            skill_tags: vec![],
            context_refs: vec![],
            cancel_flag: Arc::new(AtomicBool::new(false)),
        })
        .await
        .unwrap();

    match out {
        TurnOutcome::Reply { text, blocks, .. } => {
            assert_eq!(text, "Hello from ACP!");
            assert!(blocks.iter().any(|b| matches!(b, ContentBlock::SubagentCard { title, .. } if title == "Search repo")));
        }
        other => panic!("unexpected: {other:?}"),
    }
}
