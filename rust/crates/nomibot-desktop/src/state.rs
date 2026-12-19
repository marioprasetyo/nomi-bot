use nomibot_core::*;
use nomibot_engine::{EngineConfig, EngineGatewayAdapter, NomiBotEngine};
use nomibot_host_gateway::{build_gateway_router, GatewayState};
use nomibot_plugins::InMemorySecretStore;
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::runtime::Runtime;
use tokio::sync::broadcast;

use crate::auth::{
    current_time_ms, AuthFlowState, AuthLocale, AuthSession, AuthStep, AUTH_LOCALE_META_KEY,
    AUTH_SESSION_META_KEY,
};
use crate::ds::shapes::{resolve_agent_look, AgentShapeName, AgentTone};
use crate::ds::tokens::CrewId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavPage {
    Home,
    Chats,
    Channels,
    Scout,
    Workflows,
    Plugins,
    Host,
    DesignSystem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailTab {
    Crew,
    Studio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrewFilter {
    All,
    Unread,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComposerMode {
    Chat,
    Plan,
    Acp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginTab {
    Providers,
    Tools,
    Mcp,
    Skills,
    Context,
    Memory,
}

pub struct DesktopAppState {
    pub runtime: Arc<Runtime>,
    pub engine: Arc<NomiBotEngine>,
    pub gateway_addr: String,

    pub auth: AuthFlowState,
    pub last_auth_countdown_sec: Option<u64>,

    pub active_page: NavPage,
    pub rail_open: bool,
    pub rail_tab: RailTab,
    pub crew_filter: CrewFilter,
    pub composer_mode: ComposerMode,
    pub active_plugin_tab: PluginTab,
    pub showcase_filter: String,
    pub inspector_open: bool,
    pub dark_mode: bool,

    pub command_palette_open: bool,
    pub command_query: String,
    pub new_crew_dialog_open: bool,
    pub new_crew_runtime: AgentRuntimeKind,
    pub new_crew_shape: AgentShapeName,
    pub new_crew_tone: AgentTone,

    pub selected_agent_id: String,
    pub selected_channel_id: Option<String>,
    pub selected_thread_id: Option<String>,

    pub overview: Option<WorkspaceOverviewSnapshot>,
    pub conversation: Option<ConversationSnapshot>,
    pub scout: Option<ScoutDashboardSnapshot>,
    pub workflows: Option<WorkflowListSnapshot>,
    pub plugins: Option<PluginsStudioSnapshot>,
    pub memory: Option<MemoryExplorerSnapshot>,
    pub host_status: Option<HostStatusSnapshot>,

    pub streaming_draft: String,
    pub streaming_thinking: String,
    pub status_banner: Option<String>,
    pub toast_message: Option<String>,
    pub sidebar_search: String,
    pub expanded_reasoning: HashSet<String>,
    pub last_mcp_grant_token: Option<String>,
    pub event_rx: broadcast::Receiver<DomainEventEnvelope>,
    pub live_rx: broadcast::Receiver<LiveNotification>,
}

impl DesktopAppState {
    pub fn boot() -> Self {
        let runtime = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .thread_name("nomibot-engine")
                .build()
                .expect("failed to build Tokio runtime"),
        );

        let cfg = EngineConfig::default_desktop();
        let secrets = InMemorySecretStore::new();
        let engine = NomiBotEngine::open(cfg.clone(), secrets).expect("failed to open NomiBot engine");

        let gw_engine = engine.clone();
        let listen_addr = cfg.listen_addr.clone();
        let gateway_addr = runtime.block_on(async move {
            let listener = match tokio::net::TcpListener::bind(&listen_addr).await {
                Ok(l) => l,
                Err(_) => tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind gateway"),
            };
            let addr = listener.local_addr().expect("local_addr").to_string();
            let state = GatewayState {
                storage: gw_engine.storage.clone(),
                engine: Arc::new(EngineGatewayAdapter(gw_engine.clone())),
                mcp_server: gw_engine.mcp_server.clone(),
            };
            tokio::spawn(async move {
                let _ = axum::serve(listener, build_gateway_router(state)).await;
            });
            addr
        });

        Self::init_with_engine(runtime, engine, gateway_addr)
    }

    fn init_with_engine(
        runtime: Arc<Runtime>,
        engine: Arc<NomiBotEngine>,
        gateway_addr: String,
    ) -> Self {
        let saved_locale = engine
            .storage
            .get_meta(AUTH_LOCALE_META_KEY)
            .ok()
            .flatten()
            .map(|raw| AuthLocale::parse(&raw))
            .unwrap_or(AuthLocale::En);
        let saved_session = engine
            .storage
            .get_meta(AUTH_SESSION_META_KEY)
            .ok()
            .flatten()
            .and_then(|raw| serde_json::from_str::<AuthSession>(&raw).ok());
        let auth = AuthFlowState::new(saved_session, saved_locale);

        let event_rx = engine.subscribe_events_rx();
        let live_rx = engine.subscribe_live_rx();

        let mut app = Self {
            runtime,
            engine,
            gateway_addr,
            auth,
            last_auth_countdown_sec: None,
            active_page: NavPage::Home,
            rail_open: true,
            rail_tab: RailTab::Crew,
            crew_filter: CrewFilter::All,
            composer_mode: ComposerMode::Chat,
            active_plugin_tab: PluginTab::Tools,
            showcase_filter: "All".into(),
            inspector_open: false,
            dark_mode: true,
            command_palette_open: false,
            command_query: String::new(),
            new_crew_dialog_open: false,
            new_crew_runtime: AgentRuntimeKind::Native,
            new_crew_shape: AgentShapeName::Cookie6,
            new_crew_tone: AgentTone::Tide,
            selected_agent_id: "atlas".into(),
            selected_channel_id: Some("launch-room".into()),
            selected_thread_id: None,
            overview: None,
            conversation: None,
            scout: None,
            workflows: None,
            plugins: None,
            memory: None,
            host_status: None,
            streaming_draft: String::new(),
            streaming_thinking: String::new(),
            status_banner: None,
            toast_message: None,
            sidebar_search: String::new(),
            expanded_reasoning: HashSet::new(),
            last_mcp_grant_token: None,
            event_rx,
            live_rx,
        };
        app.refresh_all();
        app
    }

    #[cfg(test)]
    pub fn boot_for_test() -> Self {
        let runtime = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .thread_name("nomibot-desktop-test")
                .build()
                .expect("failed to build Tokio test runtime"),
        );
        let tmp = std::env::temp_dir().join(format!("nomibot-desktop-test-{}", uuid::Uuid::new_v4()));
        let cfg = EngineConfig {
            host_id: "host-desktop-test".into(),
            host_name: "Desktop Test Host".into(),
            data_dir: tmp,
            listen_addr: "127.0.0.1:0".into(),
        };
        let provider = Arc::new(nomibot_llm::FakeLlmProvider::from_texts(["Test reply from Nomi!"]));
        let engine = NomiBotEngine::open_in_memory_with_provider(cfg, provider)
            .expect("failed to open in-memory NomiBot engine");
        Self::init_with_engine(runtime, engine, "127.0.0.1:0".into())
    }

    #[cfg(test)]
    pub fn boot_for_test_at(data_dir: &std::path::Path) -> Self {
        let runtime = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .thread_name("nomibot-desktop-test")
                .build()
                .expect("failed to build Tokio test runtime"),
        );
        let cfg = EngineConfig {
            host_id: "host-desktop-test".into(),
            host_name: "Desktop Test Host".into(),
            data_dir: data_dir.to_path_buf(),
            listen_addr: "127.0.0.1:0".into(),
        };
        let engine = NomiBotEngine::open(cfg, InMemorySecretStore::new())
            .expect("failed to open persistent NomiBot engine");
        Self::init_with_engine(runtime, engine, "127.0.0.1:0".into())
    }

    pub fn persist_auth_session(&self) {
        match &self.auth.session {
            Some(session) => {
                if let Ok(json) = serde_json::to_string(session) {
                    let _ = self.engine.storage.set_meta(AUTH_SESSION_META_KEY, &json);
                }
            }
            None => {
                let _ = self.engine.storage.delete_meta(AUTH_SESSION_META_KEY);
            }
        }
    }

    pub fn persist_auth_locale(&self) {
        let _ = self
            .engine
            .storage
            .set_meta(AUTH_LOCALE_META_KEY, self.auth.locale.as_str());
    }

    pub fn drain_streams(&mut self) -> bool {
        let mut dirty = false;
        let mut auth_tick = false;

        if !self.auth.is_authenticated() && self.auth.step == AuthStep::VerifyCode {
            let secs = self.auth.resend_seconds_remaining(current_time_ms());
            if self.last_auth_countdown_sec != Some(secs) {
                self.last_auth_countdown_sec = Some(secs);
                auth_tick = true;
            }
        }

        while let Ok(env) = self.event_rx.try_recv() {
            dirty = true;
            if matches!(env.event, DomainEvent::MessagePosted { .. }) {
                self.streaming_draft.clear();
                self.streaming_thinking.clear();
            }
        }
        while let Ok(note) = self.live_rx.try_recv() {
            dirty = true;
            match note {
                LiveNotification::TextDelta {
                    conversation_id,
                    delta,
                    ..
                } => {
                    if self.active_conversation_id() == conversation_id {
                        self.streaming_draft.push_str(&delta);
                    }
                }
                LiveNotification::ThinkingDelta {
                    conversation_id,
                    delta,
                    ..
                } => {
                    if self.active_conversation_id() == conversation_id {
                        self.streaming_thinking.push_str(&delta);
                    }
                }
                LiveNotification::FollowUpAlert { title, .. } => {
                    self.status_banner = Some(format!("Scout: {title}"));
                }
                _ => {}
            }
        }
        if dirty {
            self.refresh_all();
        }
        dirty || auth_tick
    }

    pub fn active_conversation_id(&self) -> String {
        if self.active_page == NavPage::Channels {
            self.selected_channel_id
                .clone()
                .unwrap_or_else(|| "launch-room".into())
        } else {
            self.selected_agent_id.clone()
        }
    }

    pub fn refresh_all(&mut self) {
        if let Ok(r) = self.engine.query_snapshot(SnapshotQuery::WorkspaceOverview) {
            if let SnapshotData::WorkspaceOverview(s) = r.data {
                if !s.agents.iter().any(|a| a.agent.id == self.selected_agent_id) {
                    if let Some(first) = s.agents.first() {
                        self.selected_agent_id = first.agent.id.clone();
                    }
                }
                if self.selected_channel_id.is_none() {
                    self.selected_channel_id = s.channels.first().map(|c| c.id.clone());
                }
                self.overview = Some(s);
            }
        }
        let conv_id = self.active_conversation_id();
        if let Ok(r) = self.engine.query_snapshot(SnapshotQuery::Conversation {
            conversation_id: conv_id,
            thread_id: if self.active_page == NavPage::Channels {
                None
            } else {
                self.selected_thread_id.clone()
            },
            limit: Some(120),
        }) {
            if let SnapshotData::Conversation(c) = r.data {
                self.conversation = Some(c);
            }
        }
        if let Ok(r) = self.engine.query_snapshot(SnapshotQuery::ScoutDashboard) {
            if let SnapshotData::ScoutDashboard(s) = r.data {
                self.scout = Some(s);
            }
        }
        if let Ok(r) = self.engine.query_snapshot(SnapshotQuery::WorkflowList) {
            if let SnapshotData::WorkflowList(w) = r.data {
                self.workflows = Some(w);
            }
        }
        if let Ok(r) = self.engine.query_snapshot(SnapshotQuery::PluginsStudio) {
            if let SnapshotData::PluginsStudio(p) = r.data {
                self.plugins = Some(p);
            }
        }
        if let Ok(r) = self.engine.query_snapshot(SnapshotQuery::MemoryExplorer {
            query: None,
            scope_id: None,
        }) {
            if let SnapshotData::MemoryExplorer(m) = r.data {
                self.memory = Some(m);
            }
        }
        if let Ok(r) = self.engine.query_snapshot(SnapshotQuery::HostStatus) {
            if let SnapshotData::HostStatus(mut h) = r.data {
                h.listen_addr = self.gateway_addr.clone();
                self.host_status = Some(h);
            }
        }
    }

    pub fn dispatch(&mut self, command: Command) -> Result<CommandOutcome, CoreError> {
        let env = CommandEnvelope {
            command_id: uuid::Uuid::new_v4().to_string(),
            issued_at_ms: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0),
            host_id: Some(self.engine.config.host_id.clone()),
            command,
        };
        let eng = self.engine.clone();
        let res = self.runtime.block_on(async move { eng.dispatch_command(env).await });
        match &res {
            Ok(_) => self.status_banner = None,
            Err(e) => self.status_banner = Some(e.user_message().to_owned()),
        }
        self.refresh_all();
        res
    }

    pub fn send_chat_message(&mut self, text: String) {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return;
        }
        if self.active_page == NavPage::Home {
            self.active_page = NavPage::Chats;
        }
        let target = if self.active_page == NavPage::Channels {
            ConversationTarget::Channel {
                channel_id: self
                    .selected_channel_id
                    .clone()
                    .unwrap_or_else(|| "launch-room".into()),
            }
        } else {
            ConversationTarget::Agent {
                agent_id: self.selected_agent_id.clone(),
                thread_id: self.selected_thread_id.clone(),
            }
        };
        let _ = self.dispatch(Command::SendMessage {
            target,
            text: trimmed.to_owned(),
            attachments: vec![],
            skill_tags: extract_skill_tags(trimmed),
            context_refs: vec![],
        });
    }

    pub fn create_crew_member(
        &mut self,
        name: &str,
        title: &str,
        runtime_kind: AgentRuntimeKind,
        shape: AgentShapeName,
        tone: AgentTone,
    ) {
        let clean_name = if name.trim().is_empty() {
            shape.label().to_owned()
        } else {
            name.trim().to_owned()
        };
        let clean_title = if title.trim().is_empty() {
            if runtime_kind == AgentRuntimeKind::AcpCli {
                "External ACP CLI".to_owned()
            } else {
                "Custom Specialist".to_owned()
            }
        } else {
            title.trim().to_owned()
        };
        let avatar_seed = format!("{}:{}", shape.slug(), tone.slug());
        if let Ok(out) = self.dispatch(Command::CreateAgent {
            draft: AgentDraft {
                name: clean_name.clone(),
                title: clean_title,
                avatar_seed,
                accent_color: tone.body_hex().to_owned(),
                system_soul: format!(
                    "You are {clean_name}, a calm local-first NomiBot crew member. Break work into clear steps, use tools directly, and keep replies concise."
                ),
                base_soul_id: None,
                workspace_dir: None,
                runtime_kind,
                acp_flavor: (runtime_kind == AgentRuntimeKind::AcpCli)
                    .then_some(AcpFlavor::ClaudeCode),
                acp_command: None,
                provider_id: Some("ollama".into()),
                model_id: Some("llama3.2".into()),
                permission_level: PermissionLevel::Confined,
                uses_memory: true,
                enabled_tools: vec![],
                enabled_mcp_servers: vec![],
            },
        }) {
            if let CommandResult::Created { id } = out.result {
                self.selected_agent_id = id;
                self.selected_thread_id = None;
                self.active_page = NavPage::Chats;
                self.new_crew_dialog_open = false;
                self.toast_message = Some(format!("Added {clean_name} to your crew"));
                self.refresh_all();
            }
        }
    }

    pub fn create_sample_workflow(&mut self) {
        let agent_id = self.selected_agent_id.clone();
        let count = self
            .workflows
            .as_ref()
            .map(|w| w.workflows.len() + 1)
            .unwrap_or(1);
        let wf_id = uuid::Uuid::new_v4().to_string();
        let t_id = format!("n-trigger-{count}");
        let a_id = format!("n-agent-{count}");
        let o_id = format!("n-out-{count}");
        let graph = WorkflowGraph {
            id: wf_id,
            name: format!("Daily Digest {count}"),
            description: "Summarizes workspace updates and posts a concise briefing.".into(),
            revision: 1,
            nodes: vec![
                WorkflowNode {
                    id: t_id.clone(),
                    label: "Manual Trigger".into(),
                    kind: WorkflowNodeKind::Trigger,
                    agent_id: None,
                    prompt: None,
                    condition_expr: None,
                    config: json!({}),
                    x: 80.0,
                    y: 120.0,
                },
                WorkflowNode {
                    id: a_id.clone(),
                    label: "Summarize Changes".into(),
                    kind: WorkflowNodeKind::Agent,
                    agent_id: Some(agent_id),
                    prompt: Some("Summarize today's highlights in three crisp bullets.".into()),
                    condition_expr: None,
                    config: json!({}),
                    x: 320.0,
                    y: 120.0,
                },
                WorkflowNode {
                    id: o_id.clone(),
                    label: "Post Summary".into(),
                    kind: WorkflowNodeKind::Output,
                    agent_id: None,
                    prompt: None,
                    condition_expr: None,
                    config: json!({}),
                    x: 560.0,
                    y: 120.0,
                },
            ],
            edges: vec![
                WorkflowEdge {
                    id: format!("e1-{count}"),
                    from_node: t_id,
                    to_node: a_id.clone(),
                    branch: None,
                },
                WorkflowEdge {
                    id: format!("e2-{count}"),
                    from_node: a_id,
                    to_node: o_id,
                    branch: None,
                },
            ],
            max_loop_iterations: 3,
        };
        if self
            .dispatch(Command::SaveWorkflow {
                graph,
                expected_revision: None,
            })
            .is_ok()
        {
            self.toast_message = Some(format!("Saved workflow Daily Digest {count}"));
        }
    }

    pub fn filtered_agents(&self) -> Vec<AgentStatusSummary> {
        let q = self.sidebar_search.trim().to_lowercase();
        let Some(ov) = &self.overview else {
            return Vec::new();
        };
        ov.agents
            .iter()
            .filter(|a| {
                let matches_query = q.is_empty()
                    || a.agent.name.to_lowercase().contains(&q)
                    || a.agent.title.to_lowercase().contains(&q)
                    || a.agent.model_id.to_lowercase().contains(&q);
                let matches_filter = match self.crew_filter {
                    CrewFilter::All => true,
                    CrewFilter::Unread => {
                        a.pending_approvals > 0
                            || matches!(
                                a.phase,
                                AgentPhase::WaitingApproval | AgentPhase::WaitingAnswer
                            )
                            || a.queued_count > 0
                    }
                };
                matches_query && matches_filter
            })
            .cloned()
            .collect()
    }

    pub fn filtered_channels(&self) -> Vec<ChannelView> {
        let q = self.sidebar_search.trim().to_lowercase();
        let Some(ov) = &self.overview else {
            return Vec::new();
        };
        ov.channels
            .iter()
            .filter(|c| q.is_empty() || c.name.to_lowercase().contains(&q))
            .cloned()
            .collect()
    }

    pub fn needs_you_count(&self) -> u32 {
        let Some(ov) = &self.overview else {
            return 0;
        };
        let agent_needs: u32 = ov
            .agents
            .iter()
            .filter(|a| {
                a.pending_approvals > 0
                    || matches!(
                        a.phase,
                        AgentPhase::WaitingApproval | AgentPhase::WaitingAnswer
                    )
            })
            .count() as u32;
        agent_needs + ov.scout_today_count
    }

    pub fn toggle_reasoning(&mut self, block_key: String) {
        if !self.expanded_reasoning.remove(&block_key) {
            self.expanded_reasoning.insert(block_key);
        }
    }

    pub fn create_sample_http_tool(&mut self, name: &str, url: &str) {
        if name.trim().is_empty() || url.trim().is_empty() {
            self.status_banner = Some("Enter both a tool name and an endpoint URL.".into());
            return;
        }
        let _ = self.dispatch(Command::UpsertCustomTool {
            manifest: CustomToolManifest {
                id: uuid::Uuid::new_v4().to_string(),
                name: name.trim().to_owned(),
                description: format!("Declarative HTTP tool calling {url}"),
                kind: CustomToolKind::Http,
                input_schema: json!({"type":"object","properties":{"query":{"type":"string"}}}),
                read_only: true,
                destructive: false,
                method: Some("GET".into()),
                url_template: Some(url.trim().to_owned()),
                headers: HashMap::new(),
                body_template: None,
                output_pointer: None,
                wasm_path: None,
                wasm_export: None,
                command: None,
                args: vec![],
                enabled: true,
            },
        });
        self.toast_message = Some(format!("Added tool {}", name.trim()));
    }

    pub fn create_mcp_grant(&mut self, client_name: &str) {
        if let Ok(out) = self.dispatch(Command::UpsertMcpServerGrant {
            grant: IncomingMcpGrant {
                id: uuid::Uuid::new_v4().to_string(),
                client_name: client_name.to_owned(),
                token_hash: None,
                preset: McpGrantPreset::RequestWork,
                allowed_agent_ids: vec![self.selected_agent_id.clone()],
                allowed_workflow_ids: vec![],
                daily_call_limit: 200,
                calls_used_today: 0,
                revoked: false,
                created_at_ms: 0,
            },
        }) {
            if let CommandResult::ExportedJson { payload } = out.result {
                self.last_mcp_grant_token = payload
                    .get("token")
                    .and_then(|v| v.as_str())
                    .map(str::to_owned);
                self.toast_message = Some("Created MCP bearer token".into());
            }
        }
    }

    pub fn selected_agent(&self) -> Option<&AgentStatusSummary> {
        self.overview
            .as_ref()?
            .agents
            .iter()
            .find(|a| a.agent.id == self.selected_agent_id)
    }

    pub fn selected_crew_id(&self) -> CrewId {
        self.selected_agent()
            .map(|a| CrewId::from_agent(&a.agent.id, &a.agent.avatar_seed))
            .unwrap_or(CrewId::Nomi)
    }

    pub fn selected_agent_look(&self) -> (AgentShapeName, AgentTone) {
        self.selected_agent()
            .map(|a| resolve_agent_look(&a.agent.id, &a.agent.avatar_seed))
            .unwrap_or((AgentShapeName::Cookie9, AgentTone::Glow))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_seeds_starter_agents_channels_and_snapshots() {
        let state = DesktopAppState::boot_for_test();
        let overview = state.overview.as_ref().expect("overview snapshot");
        assert_eq!(overview.agents.len(), 3);
        assert_eq!(overview.channels.len(), 1);
        assert!(state.conversation.is_some());
        assert!(state.scout.is_some());
        assert!(state.workflows.is_some());
        assert!(state.plugins.is_some());
        assert!(state.memory.is_some());
        assert!(state.host_status.is_some());
        assert_eq!(state.selected_agent_id, "atlas");
        assert_eq!(state.selected_crew_id(), CrewId::Nomi);
    }

    #[test]
    fn auth_session_and_locale_persist_across_restarts() {
        let dir = tempfile::tempdir().expect("tempdir");

        // Sign in with Email OTP and switch locale to Indonesian.
        {
            let mut state = DesktopAppState::boot_for_test_at(dir.path());
            assert!(!state.auth.is_authenticated());
            assert_eq!(state.auth.locale, AuthLocale::En);

            let now = current_time_ms();
            let code = state
                .auth
                .request_code("budi@warungkopi.id", now)
                .expect("request code");
            assert!(state.auth.paste_otp_text(&code));
            state.auth.verify_code(now + 1000).expect("verify code");
            state.auth.toggle_locale();
            state.persist_auth_session();
            state.persist_auth_locale();
        }

        // Reboot against the same SQLite directory and verify restoration.
        {
            let mut state = DesktopAppState::boot_for_test_at(dir.path());
            assert!(state.auth.is_authenticated());
            assert_eq!(
                state.auth.session.as_ref().map(|s| s.email.as_str()),
                Some("budi@warungkopi.id")
            );
            assert_eq!(state.auth.locale, AuthLocale::Id);

            // Sign out and persist removal.
            state.auth.sign_out();
            state.persist_auth_session();
        }

        // Reboot again and confirm signed-out state with locale retained.
        {
            let state = DesktopAppState::boot_for_test_at(dir.path());
            assert!(!state.auth.is_authenticated());
            assert_eq!(state.auth.locale, AuthLocale::Id);
        }
    }

    #[test]
    fn drain_streams_ticks_auth_resend_countdown_on_verify_step() {
        let mut state = DesktopAppState::boot_for_test();
        let now = current_time_ms();
        state
            .auth
            .request_code("sari@warungkopi.id", now)
            .expect("request code");
        assert!(!state.auth.is_authenticated());
        assert_eq!(state.auth.step, AuthStep::VerifyCode);
        state.last_auth_countdown_sec = None;

        // First drain observes initial remaining seconds and flags dirty.
        assert!(state.drain_streams());
        let first_sec = state.last_auth_countdown_sec;
        assert!(first_sec.is_some());

        // Simulating a stale previous second triggers another repaint tick.
        state.last_auth_countdown_sec = first_sec.map(|s| s.saturating_add(5));
        assert!(state.drain_streams());
    }

    #[test]
    fn filtered_agents_and_channels_respect_search_and_unread_filter() {
        let mut state = DesktopAppState::boot_for_test();
        assert_eq!(state.filtered_agents().len(), 3);
        assert_eq!(state.filtered_channels().len(), 1);

        state.sidebar_search = "forge".into();
        let hits = state.filtered_agents();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].agent.id, "forge");
        assert!(state.filtered_channels().is_empty());

        state.sidebar_search = "launch".into();
        assert_eq!(state.filtered_channels().len(), 1);

        state.sidebar_search.clear();
        state.crew_filter = CrewFilter::Unread;
        assert!(state.filtered_agents().is_empty());
        assert_eq!(state.needs_you_count(), 0);
    }

    #[test]
    fn create_crew_member_creates_native_and_acp_agents_and_selects_them() {
        let mut state = DesktopAppState::boot_for_test();
        state.create_crew_member(
            "Koda",
            "",
            AgentRuntimeKind::Native,
            AgentShapeName::Cookie6,
            AgentTone::Tide,
        );
        let koda = state.selected_agent().expect("koda selected");
        assert_eq!(koda.agent.name, "Koda");
        assert_eq!(koda.agent.title, "Custom Specialist");
        assert_eq!(koda.agent.runtime_kind, AgentRuntimeKind::Native);
        assert_eq!(state.active_page, NavPage::Chats);
        assert_eq!(
            state.selected_agent_look(),
            (AgentShapeName::Cookie6, AgentTone::Tide)
        );
        assert!(state.toast_message.as_deref().unwrap().contains("Koda"));

        state.create_crew_member(
            "",
            "",
            AgentRuntimeKind::AcpCli,
            AgentShapeName::Clover4,
            AgentTone::Bloom,
        );
        let acp = state.selected_agent().expect("acp agent selected");
        assert_eq!(acp.agent.name, AgentShapeName::Clover4.label());
        assert_eq!(acp.agent.title, "External ACP CLI");
        assert_eq!(acp.agent.runtime_kind, AgentRuntimeKind::AcpCli);
    }

    #[test]
    fn create_sample_workflow_saves_dag_and_sets_toast() {
        let mut state = DesktopAppState::boot_for_test();
        let before = state
            .workflows
            .as_ref()
            .map(|w| w.workflows.len())
            .unwrap_or(0);
        state.create_sample_workflow();
        let after = state
            .workflows
            .as_ref()
            .map(|w| w.workflows.len())
            .unwrap_or(0);
        assert_eq!(after, before + 1);
        assert!(state
            .toast_message
            .as_deref()
            .unwrap()
            .contains("Daily Digest"));
    }

    #[test]
    fn create_sample_http_tool_validates_inputs_and_registers_tool() {
        let mut state = DesktopAppState::boot_for_test();
        state.create_sample_http_tool("", "https://example.com");
        assert!(state.status_banner.is_some());

        let before = state
            .plugins
            .as_ref()
            .map(|p| p.custom_tools.len())
            .unwrap_or(0);
        state.create_sample_http_tool("fetch_ip", "https://api.example.com/ip?q={query}");
        let after = state
            .plugins
            .as_ref()
            .map(|p| p.custom_tools.len())
            .unwrap_or(0);
        assert_eq!(after, before + 1);
        assert_eq!(state.toast_message.as_deref(), Some("Added tool fetch_ip"));
    }

    #[test]
    fn create_mcp_grant_issues_bearer_token() {
        let mut state = DesktopAppState::boot_for_test();
        assert!(state.last_mcp_grant_token.is_none());
        state.create_mcp_grant("Test Client");
        assert!(state.last_mcp_grant_token.as_ref().is_some_and(|t| !t.is_empty()));
        assert_eq!(
            state.toast_message.as_deref(),
            Some("Created MCP bearer token")
        );
    }

    #[test]
    fn toggle_reasoning_and_active_conversation_id_switch_cleanly() {
        let mut state = DesktopAppState::boot_for_test();
        state.toggle_reasoning("msg-1:0".into());
        assert!(state.expanded_reasoning.contains("msg-1:0"));
        state.toggle_reasoning("msg-1:0".into());
        assert!(!state.expanded_reasoning.contains("msg-1:0"));

        state.active_page = NavPage::Chats;
        assert_eq!(state.active_conversation_id(), "atlas");
        state.active_page = NavPage::Channels;
        assert_eq!(state.active_conversation_id(), "launch-room");
    }

    #[test]
    fn send_chat_message_ignores_blank_and_transitions_home_to_chats() {
        let mut state = DesktopAppState::boot_for_test();
        assert_eq!(state.active_page, NavPage::Home);

        state.send_chat_message("   \n\t ".into());
        assert_eq!(state.active_page, NavPage::Home);

        state.send_chat_message("Hello Atlas".into());
        assert_eq!(state.active_page, NavPage::Chats);
        let conv = state.conversation.as_ref().expect("conversation snapshot");
        assert!(conv.messages.iter().any(|m| m.text == "Hello Atlas"));
    }
}
