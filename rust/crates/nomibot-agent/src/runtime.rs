use async_trait::async_trait;
use nomibot_core::*;
use serde_json::{json, Value};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::sync::broadcast;

#[derive(Debug, Clone)]
pub struct TurnInput {
    pub agent: AgentProfile,
    pub conversation_id: String,
    pub thread_id: String,
    pub user_text: String,
    pub skill_tags: Vec<String>,
    pub context_refs: Vec<ContextRef>,
    pub cancel_flag: Arc<AtomicBool>,
}

#[derive(Debug, Clone)]
pub enum TurnOutcome {
    Reply {
        text: String,
        blocks: Vec<ContentBlock>,
        input_tokens: u32,
        output_tokens: u32,
    },
    AwaitingApproval {
        request_id: String,
        tool_name: String,
        summary: String,
        target_path: Option<String>,
        blocks: Vec<ContentBlock>,
    },
    AwaitingAnswer {
        request_id: String,
        questions: Vec<AskQuestionItem>,
        blocks: Vec<ContentBlock>,
    },
    HandOff {
        target_agent_id: String,
        task: String,
    },
    Cancelled,
}

#[async_trait]
pub trait AgentRuntime: Send + Sync {
    async fn run_turn(&self, input: TurnInput) -> Result<TurnOutcome, CoreError>;
}

/// External ACP / CLI subprocess runtime (Claude Code, Codex, Gemini CLI, OpenCode, Cursor, Cline, Grok, custom ACP).
///
/// Speaks newline-delimited JSON-RPC over stdio (`initialize`, `session/new`, `session/prompt`),
/// folding streaming `session/update` and child sub-agent updates into unified `LiveNotification` events.
pub struct AcpCliRuntime {
    live_tx: broadcast::Sender<LiveNotification>,
}

impl AcpCliRuntime {
    pub fn new(live_tx: broadcast::Sender<LiveNotification>) -> Self {
        Self { live_tx }
    }

    pub fn default_command_for(flavor: AcpFlavor) -> (&'static str, &'static [&'static str]) {
        match flavor {
            AcpFlavor::ClaudeCode => ("claude", &["--acp"]),
            AcpFlavor::Codex => ("codex", &["app-server"]),
            AcpFlavor::GeminiCli => ("gemini", &["--acp"]),
            AcpFlavor::OpenCode => ("opencode", &["acp"]),
            AcpFlavor::Cursor => ("cursor-agent", &["acp"]),
            AcpFlavor::Cline => ("cline", &["--acp"]),
            AcpFlavor::Grok => ("grok", &["--acp"]),
            AcpFlavor::Generic => ("sh", &[]),
        }
    }
}

#[async_trait]
impl AgentRuntime for AcpCliRuntime {
    async fn run_turn(&self, input: TurnInput) -> Result<TurnOutcome, CoreError> {
        let flavor = input.agent.acp_flavor.unwrap_or(AcpFlavor::Generic);
        let (default_bin, default_args) = Self::default_command_for(flavor);

        let (bin, args): (String, Vec<String>) = if let Some(custom) = input.agent.acp_command.as_deref().filter(|s| !s.trim().is_empty()) {
            let parts: Vec<&str> = custom.split_whitespace().collect();
            (
                parts[0].to_owned(),
                parts[1..].iter().map(|s| (*s).to_owned()).collect(),
            )
        } else {
            (default_bin.to_owned(), default_args.iter().map(|s| (*s).to_owned()).collect())
        };

        let _ = std::fs::create_dir_all(&input.agent.workspace_dir);
        let _ = self.live_tx.send(LiveNotification::AgentPhaseChanged {
            agent_id: input.agent.id.clone(),
            conversation_id: input.conversation_id.clone(),
            thread_id: input.thread_id.clone(),
            phase: AgentPhase::Thinking,
            detail: Some(format!("ACP ({bin})")),
        });

        let mut child = Command::new(&bin)
            .args(&args)
            .current_dir(&input.agent.workspace_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| CoreError::runtime(format!("Could not start ACP CLI '{bin}': {e}"), false))?;

        let mut stdin = child.stdin.take().ok_or_else(|| CoreError::runtime("Missing ACP stdin", false))?;
        let stdout = child.stdout.take().ok_or_else(|| CoreError::runtime("Missing ACP stdout", false))?;
        let mut reader = BufReader::new(stdout).lines();

        let prompt_req = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "session/prompt",
            "params": {
                "cwd": input.agent.workspace_dir,
                "prompt": input.user_text,
                "model": input.agent.model_id,
            }
        });
        let line = format!("{prompt_req}\n");
        stdin
            .write_all(line.as_bytes())
            .await
            .map_err(|e| CoreError::runtime(format!("Failed writing to ACP CLI: {e}"), false))?;
        stdin.flush().await.ok();

        let mut collected_text = String::new();
        let mut blocks = Vec::new();

        while let Ok(Some(raw)) = reader.next_line().await {
            if input.cancel_flag.load(Ordering::Relaxed) {
                let _ = child.kill().await;
                let _ = self.live_tx.send(LiveNotification::AgentPhaseChanged {
                    agent_id: input.agent.id.clone(),
                    conversation_id: input.conversation_id.clone(),
                    thread_id: input.thread_id.clone(),
                    phase: AgentPhase::Stopped,
                    detail: None,
                });
                return Ok(TurnOutcome::Cancelled);
            }

            let Ok(msg) = serde_json::from_str::<Value>(&raw) else {
                // Plain stdout fallback for simple CLI scripts
                if !raw.trim().is_empty() {
                    collected_text.push_str(&raw);
                    collected_text.push('\n');
                }
                continue;
            };

            if let Some(method) = msg.get("method").and_then(Value::as_str) {
                let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));
                match method {
                    "session/update" => {
                        if let Some(delta) = params.get("text").and_then(Value::as_str) {
                            collected_text.push_str(delta);
                            let _ = self.live_tx.send(LiveNotification::TextDelta {
                                agent_id: input.agent.id.clone(),
                                conversation_id: input.conversation_id.clone(),
                                thread_id: input.thread_id.clone(),
                                delta: delta.to_owned(),
                            });
                        }
                    }
                    "opencode/session/child_update" | "turn/subagents/updated" => {
                        let sub_id = params.get("id").and_then(Value::as_str).unwrap_or("sub").to_owned();
                        let title = params.get("title").and_then(Value::as_str).unwrap_or("Sub-agent").to_owned();
                        let step_text = params.get("step").and_then(Value::as_str).map(str::to_owned);
                        let step = step_text.map(|t| SubagentStep {
                            id: uuid::Uuid::new_v4().to_string(),
                            kind: SubagentStepKind::Tool,
                            text: t,
                        });
                        let _ = self.live_tx.send(LiveNotification::SubagentUpdated {
                            conversation_id: input.conversation_id.clone(),
                            thread_id: input.thread_id.clone(),
                            subagent_id: sub_id.clone(),
                            title: title.clone(),
                            status: "running".into(),
                            step: step.clone(),
                            summary: None,
                        });
                        blocks.push(ContentBlock::SubagentCard {
                            subagent_id: sub_id,
                            title,
                            role: None,
                            status: SubagentStatus::Completed,
                            steps: step.into_iter().collect(),
                            summary: None,
                        });
                    }
                    _ => {}
                }
            } else if msg.get("id").is_some() {
                if let Some(err) = msg.get("error") {
                    let _ = child.kill().await;
                    return Err(CoreError::runtime(format!("ACP agent error: {err}"), false));
                }
                if let Some(txt) = msg
                    .get("result")
                    .and_then(|r| r.get("text"))
                    .and_then(Value::as_str)
                {
                    if collected_text.is_empty() {
                        collected_text = txt.to_owned();
                    }
                }
                break;
            }
        }

        let _ = child.kill().await;
        let _ = self.live_tx.send(LiveNotification::AgentPhaseChanged {
            agent_id: input.agent.id.clone(),
            conversation_id: input.conversation_id.clone(),
            thread_id: input.thread_id.clone(),
            phase: AgentPhase::Idle,
            detail: None,
        });

        Ok(TurnOutcome::Reply {
            text: collected_text.trim().to_owned(),
            blocks,
            input_tokens: 0,
            output_tokens: 0,
        })
    }
}
