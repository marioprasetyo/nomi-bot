use crate::error::CoreError;
use crate::model::{
    AgentDraft, AgentPatch, ApprovalDecision, AttachmentRef, ContextRef, ConversationTarget,
    FollowUpAction, IncomingMcpGrant, McpServerConfig, MemoryBackendConfig, MemoryDraft,
    ProviderConfig, QueueAction, RoutineSpec, ScoutConfigPatch, StopScope,
};
use crate::plugin_manifest::{
    contains_probable_secret, is_valid_slug, validate_custom_tool, validate_plugin_bundle,
    CustomToolManifest, PluginBundleManifest, SkillRef,
};
use crate::workflow_graph::{validate_workflow_graph, WorkflowGraph};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

pub const MAX_MESSAGE_LEN: usize = 32_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandEnvelope {
    pub command_id: String,
    pub issued_at_ms: u64,
    pub host_id: Option<String>,
    pub command: Command,
}

impl CommandEnvelope {
    pub fn validate(&self) -> Result<(), CoreError> {
        if self.command_id.trim().is_empty() {
            return Err(CoreError::validation(Some("command_id"), "Command ID is required."));
        }
        self.command.validate()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandOutcome {
    pub command_id: String,
    pub committed_seq: u64,
    pub result: CommandResult,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CommandResult {
    Ack,
    Created { id: String },
    MessageQueued { message_id: String, queue_item_id: String, thread_id: String },
    PairingCode { code: String, expires_at_ms: u64 },
    TableQuery { columns: Vec<String>, rows: Vec<Value>, truncated: bool },
    WorkflowStarted { run_id: String },
    RoutineTriggered { run_id: String },
    ExportedJson { payload: Value },
    Compacted { before_tokens: u32, after_tokens: u32 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    // Agents & Crew
    CreateAgent { draft: AgentDraft },
    UpdateAgent { agent_id: String, patch: AgentPatch },
    DeleteAgent { agent_id: String },
    ImportAgentTemplate { template_json: String },
    ExportAgentTemplate { agent_id: String },

    // Chat, Threads, Queue & Approvals
    SendMessage {
        target: ConversationTarget,
        text: String,
        #[serde(default)]
        attachments: Vec<AttachmentRef>,
        #[serde(default)]
        skill_tags: Vec<String>,
        #[serde(default)]
        context_refs: Vec<ContextRef>,
    },
    CreateThread { agent_id: String, title: String },
    BranchThread { agent_id: String, from_message_id: String, title: Option<String> },
    QueueControl { agent_id: String, item_id: Option<String>, action: QueueAction },
    StopAgent { scope: StopScope },
    ResolveApproval { request_id: String, decision: ApprovalDecision },
    AnswerPrompt { request_id: String, answers: HashMap<String, Vec<String>> },
    CompactContext { agent_id: String, thread_id: Option<String> },

    // Shared Channels
    CreateChannel { name: String, topic: String, member_agent_ids: Vec<String> },
    UpdateChannel { channel_id: String, name: Option<String>, topic: Option<String>, member_agent_ids: Option<Vec<String>>, archived: Option<bool> },
    ReassignChannelOwner { channel_id: String, agent_id: String },

    // The Scout
    UpdateScoutConfig { patch: ScoutConfigPatch },
    ActOnFollowUp { item_id: String, action: FollowUpAction },
    UpsertRoutine { routine: RoutineSpec },
    DeleteRoutine { routine_id: String },
    RunRoutineNow { routine_id: String, payload: Option<String> },
    SaveWorkflow { graph: WorkflowGraph, expected_revision: Option<u64> },
    DeleteWorkflow { workflow_id: String },
    RunWorkflow { workflow_id: String, input: Value },

    // Pluggability (Providers, MCP, Tools, Skills, Context, Memory, Bundles)
    UpsertProvider { provider: ProviderConfig },
    DeleteProvider { provider_id: String },
    UpsertMcpServer { config: McpServerConfig },
    DeleteMcpServer { server_id: String },
    UpsertCustomTool { manifest: CustomToolManifest },
    DeleteCustomTool { tool_id: String },
    InstallSkill { slug: String, skill_md: String, #[serde(default)] references: Vec<SkillRef>, #[serde(default)] agent_id: Option<String> },
    ToggleSkill { slug: String, agent_id: Option<String>, enabled: bool },
    DeleteSkill { slug: String, agent_id: Option<String> },
    InstallPluginBundle { bundle: PluginBundleManifest, grant_preview_ack: bool },
    UninstallPluginBundle { slug: String },
    UpsertMcpServerGrant { grant: IncomingMcpGrant },
    RevokeMcpServerGrant { grant_id: String },
    UpsertMemory { draft: MemoryDraft },
    DeleteMemory { memory_id: String },
    ConfigureMemoryBackend { config: MemoryBackendConfig },
    ConfigureContextProvider { provider_id: String, enabled: bool, priority: Option<u32>, token_budget: Option<u32>, config: Option<Value> },

    // Host Pairing & Agent Tables
    GeneratePairingToken { label: Option<String> },
    RevokePairedDevice { device_id: String },
    QueryAgentTable { agent_id: String, sql: String },
    AcceptSkillSuggestion { message_id: String, slug: String, skill_md: String },
}

impl Command {
    pub fn validate(&self) -> Result<(), CoreError> {
        match self {
            Self::CreateAgent { draft } => {
                if draft.name.trim().is_empty() {
                    return Err(CoreError::validation(Some("name"), "Agent name is required."));
                }
                if draft.name.chars().count() > 64 {
                    return Err(CoreError::validation(Some("name"), "Agent name must be 64 characters or fewer."));
                }
                Ok(())
            }
            Self::UpdateAgent { agent_id, patch } => {
                require_non_empty("agent_id", agent_id)?;
                if let Some(name) = &patch.name {
                    if name.trim().is_empty() {
                        return Err(CoreError::validation(Some("name"), "Agent name cannot be empty."));
                    }
                }
                Ok(())
            }
            Self::DeleteAgent { agent_id } => require_non_empty("agent_id", agent_id),
            Self::ImportAgentTemplate { template_json } => {
                if template_json.trim().is_empty() {
                    return Err(CoreError::validation(Some("template_json"), "Template content is empty."));
                }
                Ok(())
            }
            Self::ExportAgentTemplate { agent_id } => require_non_empty("agent_id", agent_id),
            Self::SendMessage { text, attachments, .. } => {
                if text.trim().is_empty() && attachments.is_empty() {
                    return Err(CoreError::validation(Some("text"), "Write a message or attach a file."));
                }
                if text.chars().count() > MAX_MESSAGE_LEN {
                    return Err(CoreError::validation(
                        Some("text"),
                        format!("Message must be {MAX_MESSAGE_LEN} characters or fewer."),
                    ));
                }
                Ok(())
            }
            Self::CreateThread { agent_id, title } => {
                require_non_empty("agent_id", agent_id)?;
                require_non_empty("title", title)
            }
            Self::BranchThread { agent_id, from_message_id, .. } => {
                require_non_empty("agent_id", agent_id)?;
                require_non_empty("from_message_id", from_message_id)
            }
            Self::QueueControl { agent_id, .. } => require_non_empty("agent_id", agent_id),
            Self::StopAgent { .. } => Ok(()),
            Self::ResolveApproval { request_id, .. } => require_non_empty("request_id", request_id),
            Self::AnswerPrompt { request_id, answers } => {
                require_non_empty("request_id", request_id)?;
                if answers.is_empty() {
                    return Err(CoreError::validation(Some("answers"), "Provide at least one answer."));
                }
                Ok(())
            }
            Self::CompactContext { agent_id, .. } => require_non_empty("agent_id", agent_id),
            Self::CreateChannel { name, member_agent_ids, .. } => {
                require_non_empty("name", name)?;
                if member_agent_ids.is_empty() {
                    return Err(CoreError::validation(
                        Some("member_agent_ids"),
                        "Select at least one agent for the channel.",
                    ));
                }
                Ok(())
            }
            Self::UpdateChannel { channel_id, .. } => require_non_empty("channel_id", channel_id),
            Self::ReassignChannelOwner { channel_id, agent_id } => {
                require_non_empty("channel_id", channel_id)?;
                require_non_empty("agent_id", agent_id)
            }
            Self::UpdateScoutConfig { patch } => {
                if let Some(h) = patch.alert_window_start_hour {
                    if h > 23 {
                        return Err(CoreError::validation(Some("alert_window_start_hour"), "Hour must be 0-23."));
                    }
                }
                if let Some(h) = patch.alert_window_end_hour {
                    if h > 23 {
                        return Err(CoreError::validation(Some("alert_window_end_hour"), "Hour must be 0-23."));
                    }
                }
                if let Some(cap) = patch.daily_review_cap {
                    if cap == 0 || cap > 200 {
                        return Err(CoreError::validation(Some("daily_review_cap"), "Daily review cap must be 1-200."));
                    }
                }
                Ok(())
            }
            Self::ActOnFollowUp { item_id, .. } => require_non_empty("item_id", item_id),
            Self::UpsertRoutine { routine } => {
                require_non_empty("agent_id", &routine.agent_id)?;
                require_non_empty("name", &routine.name)?;
                require_non_empty("prompt", &routine.prompt)
            }
            Self::DeleteRoutine { routine_id } => require_non_empty("routine_id", routine_id),
            Self::RunRoutineNow { routine_id, .. } => require_non_empty("routine_id", routine_id),
            Self::SaveWorkflow { graph, .. } => validate_workflow_graph(graph),
            Self::DeleteWorkflow { workflow_id } => require_non_empty("workflow_id", workflow_id),
            Self::RunWorkflow { workflow_id, .. } => require_non_empty("workflow_id", workflow_id),
            Self::UpsertProvider { provider } => {
                require_non_empty("id", &provider.id)?;
                require_non_empty("label", &provider.label)?;
                require_non_empty("default_model", &provider.default_model)
            }
            Self::DeleteProvider { provider_id } => require_non_empty("provider_id", provider_id),
            Self::UpsertMcpServer { config } => {
                require_non_empty("name", &config.name)?;
                match config.transport {
                    crate::model::McpTransport::Http => {
                        let url = config.url.as_deref().unwrap_or("").trim();
                        if !(url.starts_with("https://") || url.starts_with("http://")) {
                            return Err(CoreError::validation(
                                Some("url"),
                                "HTTP MCP server requires an http:// or https:// URL.",
                            ));
                        }
                    }
                    crate::model::McpTransport::Stdio => {
                        if config.command.as_deref().unwrap_or("").trim().is_empty() {
                            return Err(CoreError::validation(
                                Some("command"),
                                "Stdio MCP server requires a command.",
                            ));
                        }
                    }
                }
                Ok(())
            }
            Self::DeleteMcpServer { server_id } => require_non_empty("server_id", server_id),
            Self::UpsertCustomTool { manifest } => validate_custom_tool(manifest),
            Self::DeleteCustomTool { tool_id } => require_non_empty("tool_id", tool_id),
            Self::InstallSkill { slug, skill_md, .. } => {
                if !is_valid_slug(slug) {
                    return Err(CoreError::validation(Some("slug"), "Invalid skill slug."));
                }
                if skill_md.trim().is_empty() {
                    return Err(CoreError::validation(Some("skill_md"), "SKILL.md content is required."));
                }
                if contains_probable_secret(skill_md) {
                    return Err(CoreError::validation(
                        Some("skill_md"),
                        "SKILL.md appears to contain a secret key. Move secrets to the secret store.",
                    ));
                }
                Ok(())
            }
            Self::ToggleSkill { slug, .. } | Self::DeleteSkill { slug, .. } => require_non_empty("slug", slug),
            Self::InstallPluginBundle { bundle, grant_preview_ack } => {
                if !grant_preview_ack {
                    return Err(CoreError::permission_denied(
                        "Review and confirm plugin permissions before installing.",
                    ));
                }
                validate_plugin_bundle(bundle)
            }
            Self::UninstallPluginBundle { slug } => require_non_empty("slug", slug),
            Self::UpsertMcpServerGrant { grant } => require_non_empty("client_name", &grant.client_name),
            Self::RevokeMcpServerGrant { grant_id } => require_non_empty("grant_id", grant_id),
            Self::UpsertMemory { draft } => {
                require_non_empty("content", &draft.content)?;
                if draft.content.chars().count() > 2_000 {
                    return Err(CoreError::validation(Some("content"), "Memory must be 2,000 characters or fewer."));
                }
                Ok(())
            }
            Self::DeleteMemory { memory_id } => require_non_empty("memory_id", memory_id),
            Self::ConfigureMemoryBackend { config } => {
                if !(0.0..=1.0).contains(&config.min_similarity) {
                    return Err(CoreError::validation(Some("min_similarity"), "Minimum similarity must be 0.0-1.0."));
                }
                if config.token_budget < 100 || config.token_budget > 16_000 {
                    return Err(CoreError::validation(Some("token_budget"), "Token budget must be 100-16,000."));
                }
                Ok(())
            }
            Self::ConfigureContextProvider { provider_id, .. } => require_non_empty("provider_id", provider_id),
            Self::GeneratePairingToken { .. } => Ok(()),
            Self::RevokePairedDevice { device_id } => require_non_empty("device_id", device_id),
            Self::QueryAgentTable { agent_id, sql } => {
                require_non_empty("agent_id", agent_id)?;
                require_non_empty("sql", sql)
            }
            Self::AcceptSkillSuggestion { message_id, slug, skill_md } => {
                require_non_empty("message_id", message_id)?;
                if !is_valid_slug(slug) {
                    return Err(CoreError::validation(Some("slug"), "Invalid skill slug."));
                }
                require_non_empty("skill_md", skill_md)
            }
        }
    }
}

fn require_non_empty(field: &str, value: &str) -> Result<(), CoreError> {
    if value.trim().is_empty() {
        Err(CoreError::validation(Some(field), format!("{field} is required.")))
    } else {
        Ok(())
    }
}
