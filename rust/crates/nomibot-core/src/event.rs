use crate::content_blocks::SubagentStep;
use crate::model::AgentPhase;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DomainEventEnvelope {
    pub seq: u64,
    pub timestamp_ms: u64,
    pub event: DomainEvent,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DomainEvent {
    AgentCreated { agent_id: String, name: String },
    AgentUpdated { agent_id: String },
    AgentDeleted { agent_id: String },
    MessagePosted { conversation_id: String, thread_id: String, message_id: String },
    QueueUpdated { agent_id: String },
    ApprovalRequested { request_id: String, agent_id: String, conversation_id: String, tool_name: String },
    ApprovalResolved { request_id: String, decision: String },
    PromptRequested { request_id: String, agent_id: String, conversation_id: String },
    ChannelUpdated { channel_id: String },
    ScoutConfigUpdated,
    FollowUpChanged { item_id: String },
    RoutineUpdated { routine_id: String },
    RoutineRunFinished { run_id: String, routine_id: String, status: String },
    WorkflowUpdated { workflow_id: String, revision: u64 },
    WorkflowRunUpdated { run_id: String, workflow_id: String, status: String },
    PluginsChanged { area: String },
    MemoryChanged,
    ContextCompacted { agent_id: String, thread_id: String, before_tokens: u32, after_tokens: u32 },
    PairingChanged,
    ResyncRequired { reason: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Reconnecting,
    AuthFailed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LiveNotification {
    AgentPhaseChanged {
        agent_id: String,
        conversation_id: String,
        thread_id: String,
        phase: AgentPhase,
        detail: Option<String>,
    },
    TextDelta {
        agent_id: String,
        conversation_id: String,
        thread_id: String,
        delta: String,
    },
    ThinkingDelta {
        agent_id: String,
        conversation_id: String,
        thread_id: String,
        delta: String,
    },
    SubagentUpdated {
        conversation_id: String,
        thread_id: String,
        subagent_id: String,
        title: String,
        status: String,
        step: Option<SubagentStep>,
        summary: Option<String>,
    },
    ContextUsageUpdated {
        agent_id: String,
        thread_id: String,
        used_tokens: u32,
        context_window: u32,
    },
    FollowUpAlert {
        item_id: String,
        title: String,
        agent_id: String,
    },
    ConnectionChanged {
        state: ConnectionState,
        error: Option<String>,
    },
    Log {
        level: String,
        target: String,
        message: String,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveFilter {
    pub conversation_id: Option<String>,
    pub include_logs: bool,
}
