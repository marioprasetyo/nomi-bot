use nomibot_core::CoreError;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub const CURRENT_SCHEMA_VERSION: i32 = 1;

const MIGRATION_V1: &str = r#"
CREATE TABLE IF NOT EXISTS meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS domain_events (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp_ms INTEGER NOT NULL,
    payload_json TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS agents (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    title TEXT NOT NULL,
    avatar_seed TEXT NOT NULL,
    accent_color TEXT NOT NULL,
    system_soul TEXT NOT NULL,
    base_soul_id TEXT,
    workspace_dir TEXT NOT NULL,
    runtime_kind TEXT NOT NULL,
    acp_flavor TEXT,
    acp_command TEXT,
    provider_id TEXT NOT NULL,
    model_id TEXT NOT NULL,
    permission_level TEXT NOT NULL,
    pinned INTEGER NOT NULL DEFAULT 0,
    hidden INTEGER NOT NULL DEFAULT 0,
    uses_memory INTEGER NOT NULL DEFAULT 1,
    max_tool_turns INTEGER NOT NULL DEFAULT 12,
    enabled_tools_json TEXT NOT NULL DEFAULT '[]',
    enabled_mcp_servers_json TEXT NOT NULL DEFAULT '[]',
    created_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS threads (
    id TEXT PRIMARY KEY,
    agent_id TEXT NOT NULL,
    title TEXT NOT NULL,
    is_main INTEGER NOT NULL DEFAULT 0,
    parent_thread_id TEXT,
    branched_from_message_id TEXT,
    created_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_threads_agent ON threads(agent_id, updated_at_ms DESC);

CREATE TABLE IF NOT EXISTS messages (
    id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL,
    thread_id TEXT NOT NULL,
    role TEXT NOT NULL,
    sender_name TEXT NOT NULL,
    sender_agent_id TEXT,
    text TEXT NOT NULL,
    blocks_json TEXT NOT NULL DEFAULT '[]',
    created_at_ms INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_messages_conv ON messages(conversation_id, thread_id, created_at_ms ASC);

CREATE TABLE IF NOT EXISTS message_queue (
    id TEXT PRIMARY KEY,
    agent_id TEXT NOT NULL,
    conversation_id TEXT NOT NULL,
    thread_id TEXT NOT NULL,
    sender TEXT NOT NULL,
    preview TEXT NOT NULL,
    payload_json TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'queued',
    position INTEGER NOT NULL,
    created_at_ms INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_queue_agent ON message_queue(agent_id, status, position ASC);

CREATE TABLE IF NOT EXISTS approvals (
    request_id TEXT PRIMARY KEY,
    agent_id TEXT NOT NULL,
    conversation_id TEXT NOT NULL,
    thread_id TEXT NOT NULL,
    tool_name TEXT NOT NULL,
    summary TEXT NOT NULL,
    target_path TEXT,
    status TEXT NOT NULL DEFAULT 'pending',
    decision TEXT,
    created_at_ms INTEGER NOT NULL,
    resolved_at_ms INTEGER
);

CREATE TABLE IF NOT EXISTS delegations (
    id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL,
    from_agent_id TEXT NOT NULL,
    to_agent_id TEXT NOT NULL,
    task TEXT NOT NULL,
    fan_in_group_id TEXT,
    status TEXT NOT NULL DEFAULT 'pending',
    result TEXT,
    error TEXT,
    created_at_ms INTEGER NOT NULL,
    finished_at_ms INTEGER
);

CREATE TABLE IF NOT EXISTS channels (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    topic TEXT NOT NULL DEFAULT '',
    owner_agent_id TEXT,
    member_agent_ids_json TEXT NOT NULL DEFAULT '[]',
    archived INTEGER NOT NULL DEFAULT 0,
    created_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS memories (
    id TEXT PRIMARY KEY,
    content TEXT NOT NULL,
    kind TEXT NOT NULL,
    scope TEXT NOT NULL,
    scope_id TEXT,
    embedding BLOB,
    weight REAL NOT NULL DEFAULT 1.0,
    pinned INTEGER NOT NULL DEFAULT 0,
    archived INTEGER NOT NULL DEFAULT 0,
    created_at_ms INTEGER NOT NULL,
    last_used_at_ms INTEGER
);
CREATE INDEX IF NOT EXISTS idx_memories_scope ON memories(scope, scope_id, archived);

CREATE VIRTUAL TABLE IF NOT EXISTS memories_fts USING fts5(
    id UNINDEXED,
    content,
    kind
);

CREATE TABLE IF NOT EXISTS chat_episodes (
    id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL,
    thread_id TEXT NOT NULL,
    summary TEXT NOT NULL,
    up_to_message_id TEXT,
    created_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS file_ledger (
    id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL,
    path TEXT NOT NULL,
    action TEXT NOT NULL,
    note TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS providers (
    id TEXT PRIMARY KEY,
    label TEXT NOT NULL,
    kind TEXT NOT NULL,
    base_url TEXT NOT NULL,
    default_model TEXT NOT NULL,
    api_key_secret TEXT,
    api_key_inline TEXT,
    enabled INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS mcp_servers (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    transport TEXT NOT NULL,
    url TEXT,
    command TEXT,
    args_json TEXT NOT NULL DEFAULT '[]',
    cwd TEXT,
    env_keys_json TEXT NOT NULL DEFAULT '[]',
    headers_json TEXT NOT NULL DEFAULT '{}',
    bearer_secret_key TEXT,
    enabled INTEGER NOT NULL DEFAULT 1,
    discovered_tools INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS mcp_grants (
    id TEXT PRIMARY KEY,
    client_name TEXT NOT NULL,
    token_hash TEXT,
    preset TEXT NOT NULL,
    allowed_agent_ids_json TEXT NOT NULL DEFAULT '[]',
    allowed_workflow_ids_json TEXT NOT NULL DEFAULT '[]',
    daily_call_limit INTEGER NOT NULL DEFAULT 200,
    calls_used_today INTEGER NOT NULL DEFAULT 0,
    revoked INTEGER NOT NULL DEFAULT 0,
    created_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS custom_tools (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    manifest_json TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS skills (
    key TEXT PRIMARY KEY,
    slug TEXT NOT NULL,
    agent_id TEXT,
    source_root TEXT NOT NULL,
    skill_md TEXT NOT NULL,
    references_json TEXT NOT NULL DEFAULT '[]',
    sha256 TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS installed_plugins (
    slug TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    version TEXT NOT NULL,
    description TEXT NOT NULL,
    bundle_json TEXT NOT NULL,
    installed_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS context_providers (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1,
    priority INTEGER NOT NULL DEFAULT 100,
    token_budget INTEGER NOT NULL DEFAULT 1000,
    config_json TEXT NOT NULL DEFAULT '{}'
);

CREATE TABLE IF NOT EXISTS routines (
    id TEXT PRIMARY KEY,
    agent_id TEXT NOT NULL,
    name TEXT NOT NULL,
    prompt TEXT NOT NULL,
    trigger_kind TEXT NOT NULL,
    schedule TEXT NOT NULL,
    check_script TEXT,
    quiet_run INTEGER NOT NULL DEFAULT 0,
    enabled INTEGER NOT NULL DEFAULT 1,
    flow_targets_json TEXT NOT NULL DEFAULT '[]',
    last_run_at_ms INTEGER,
    last_status TEXT
);

CREATE TABLE IF NOT EXISTS routine_runs (
    id TEXT PRIMARY KEY,
    routine_id TEXT NOT NULL,
    status TEXT NOT NULL,
    check_triggered INTEGER NOT NULL DEFAULT 1,
    summary TEXT NOT NULL DEFAULT '',
    started_at_ms INTEGER NOT NULL,
    finished_at_ms INTEGER
);

CREATE TABLE IF NOT EXISTS follow_ups (
    id TEXT PRIMARY KEY,
    agent_id TEXT NOT NULL,
    thread_id TEXT,
    source_message_id TEXT,
    topic TEXT NOT NULL,
    title TEXT NOT NULL,
    detail TEXT NOT NULL,
    draft_reply TEXT,
    status TEXT NOT NULL DEFAULT 'open',
    pinned INTEGER NOT NULL DEFAULT 0,
    due_at_ms INTEGER,
    snoozed_until_ms INTEGER,
    created_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS workflows (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    revision INTEGER NOT NULL DEFAULT 1,
    graph_json TEXT NOT NULL,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS workflow_versions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    workflow_id TEXT NOT NULL,
    revision INTEGER NOT NULL,
    graph_json TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS workflow_runs (
    id TEXT PRIMARY KEY,
    workflow_id TEXT NOT NULL,
    status TEXT NOT NULL,
    current_node TEXT,
    output_json TEXT,
    started_at_ms INTEGER NOT NULL,
    finished_at_ms INTEGER
);

CREATE TABLE IF NOT EXISTS paired_devices (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    platform TEXT NOT NULL,
    token_hash TEXT NOT NULL,
    paired_at_ms INTEGER NOT NULL,
    last_seen_at_ms INTEGER NOT NULL,
    revoked INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS pairing_codes (
    code TEXT PRIMARY KEY,
    label TEXT,
    expires_at_ms INTEGER NOT NULL,
    used INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS always_allowed_tools (
    agent_id TEXT NOT NULL,
    tool_name TEXT NOT NULL,
    PRIMARY KEY (agent_id, tool_name)
);

CREATE TABLE IF NOT EXISTS scout_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    config_json TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS memory_backend_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    config_json TEXT NOT NULL
);
"#;

pub fn migrate(conn: &mut Connection) -> Result<(), CoreError> {
    let version: i32 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(|e| CoreError::runtime(format!("Could not read database version: {e}"), false))?;

    if version > CURRENT_SCHEMA_VERSION {
        return Err(CoreError::lifecycle(format!(
            "Database schema version {version} is newer than this app supports ({CURRENT_SCHEMA_VERSION})."
        )));
    }

    if version < 1 {
        let tx = conn
            .transaction()
            .map_err(|e| CoreError::runtime(format!("Could not start migration: {e}"), false))?;
        tx.execute_batch(MIGRATION_V1)
            .map_err(|e| CoreError::runtime(format!("Database migration failed: {e}"), false))?;
        tx.pragma_update(None, "user_version", 1)
            .map_err(|e| CoreError::runtime(format!("Could not update schema version: {e}"), false))?;
        tx.commit()
            .map_err(|e| CoreError::runtime(format!("Could not commit migration: {e}"), false))?;
    }

    Ok(())
}

#[derive(Clone)]
pub struct Storage {
    conn: Arc<Mutex<Connection>>,
    data_dir: PathBuf,
}

impl Storage {
    pub fn open_in_memory() -> Result<Self, CoreError> {
        let mut conn = Connection::open_in_memory()
            .map_err(|e| CoreError::runtime(format!("Failed to open in-memory database: {e}"), false))?;
        configure_connection(&conn)?;
        migrate(&mut conn)?;
        let data_dir = std::env::temp_dir().join(format!("nomibot-mem-{}", uuid::Uuid::new_v4()));
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            data_dir,
        })
    }

    pub fn open_at(data_dir: impl AsRef<Path>) -> Result<Self, CoreError> {
        let data_dir = data_dir.as_ref().to_path_buf();
        std::fs::create_dir_all(&data_dir)
            .map_err(|e| CoreError::runtime(format!("Could not create data folder: {e}"), false))?;
        let db_path = data_dir.join("nomibot.db");
        let mut conn = Connection::open(&db_path)
            .map_err(|e| CoreError::runtime(format!("Could not open database: {e}"), false))?;
        configure_connection(&conn)?;
        migrate(&mut conn)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            data_dir,
        })
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn with_conn<R>(&self, f: impl FnOnce(&Connection) -> Result<R, CoreError>) -> Result<R, CoreError> {
        let guard = self
            .conn
            .lock()
            .map_err(|_| CoreError::lifecycle("Database lock poisoned."))?;
        f(&guard)
    }

    pub fn with_conn_mut<R>(&self, f: impl FnOnce(&mut Connection) -> Result<R, CoreError>) -> Result<R, CoreError> {
        let mut guard = self
            .conn
            .lock()
            .map_err(|_| CoreError::lifecycle("Database lock poisoned."))?;
        f(&mut guard)
    }
}

fn configure_connection(conn: &Connection) -> Result<(), CoreError> {
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;",
    )
    .map_err(|e| CoreError::runtime(format!("Could not configure SQLite: {e}"), false))
}
