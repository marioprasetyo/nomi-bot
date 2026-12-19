use nomibot_core::CoreError;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

pub const CACHE_DB_FILENAME: &str = "nomibot_remote_cache.db";

const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS cached_snapshots (
    query_key TEXT PRIMARY KEY,
    payload_json TEXT NOT NULL,
    as_of_seq INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS outbox (
    id TEXT PRIMARY KEY,
    command_json TEXT NOT NULL,
    status TEXT NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0,
    last_error TEXT,
    created_at_ms INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_outbox_status_created ON outbox(status, created_at_ms);

CREATE TABLE IF NOT EXISTS meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
"#;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachedSnapshot {
    pub query_key: String,
    pub payload_json: String,
    pub as_of_seq: u64,
    pub updated_at_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutboxEntry {
    pub id: String,
    pub command_json: String,
    pub status: String,
    pub attempts: u32,
    pub last_error: Option<String>,
    pub created_at_ms: u64,
}

pub struct RemoteCacheStore {
    conn: Mutex<Connection>,
}

impl RemoteCacheStore {
    pub fn open(data_dir: &Path) -> Result<Self, CoreError> {
        std::fs::create_dir_all(data_dir).map_err(|e| {
            CoreError::runtime(format!("Failed to create cache directory: {e}"), false)
        })?;
        let db_path = data_dir.join(CACHE_DB_FILENAME);
        let conn = Connection::open(&db_path).map_err(|e| {
            CoreError::runtime(format!("Failed to open cache database: {e}"), false)
        })?;
        Self::init(conn, true)
    }

    pub fn open_in_memory() -> Result<Self, CoreError> {
        let conn = Connection::open_in_memory().map_err(|e| {
            CoreError::runtime(format!("Failed to open in-memory cache database: {e}"), false)
        })?;
        Self::init(conn, false)
    }

    fn init(conn: Connection, wal: bool) -> Result<Self, CoreError> {
        conn.busy_timeout(Duration::from_secs(5)).map_err(|e| {
            CoreError::runtime(format!("Failed to configure cache busy timeout: {e}"), false)
        })?;
        if wal {
            let _ = conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;");
        }
        conn.execute_batch(SCHEMA_SQL).map_err(|e| {
            CoreError::runtime(format!("Failed to initialize cache schema: {e}"), false)
        })?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn save_snapshot(
        &self,
        query_key: &str,
        payload_json: &str,
        as_of_seq: u64,
        updated_at_ms: u64,
    ) -> Result<(), CoreError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO cached_snapshots (query_key, payload_json, as_of_seq, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(query_key) DO UPDATE SET
                 payload_json = excluded.payload_json,
                 as_of_seq = excluded.as_of_seq,
                 updated_at_ms = excluded.updated_at_ms",
            params![query_key, payload_json, as_of_seq as i64, updated_at_ms as i64],
        )
        .map_err(|e| CoreError::runtime(format!("Failed to save cached snapshot: {e}"), false))?;
        Ok(())
    }

    pub fn load_snapshot(&self, query_key: &str) -> Result<Option<CachedSnapshot>, CoreError> {
        let conn = self.lock()?;
        let row = conn
            .query_row(
                "SELECT query_key, payload_json, as_of_seq, updated_at_ms
                 FROM cached_snapshots
                 WHERE query_key = ?1",
                params![query_key],
                |r| {
                    Ok(CachedSnapshot {
                        query_key: r.get(0)?,
                        payload_json: r.get(1)?,
                        as_of_seq: r.get::<_, i64>(2)? as u64,
                        updated_at_ms: r.get::<_, i64>(3)? as u64,
                    })
                },
            )
            .optional()
            .map_err(|e| {
                CoreError::runtime(format!("Failed to load cached snapshot: {e}"), false)
            })?;
        Ok(row)
    }

    pub fn enqueue_outbox(
        &self,
        id: &str,
        command_json: &str,
        created_at_ms: u64,
    ) -> Result<(), CoreError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO outbox (id, command_json, status, attempts, last_error, created_at_ms)
             VALUES (?1, ?2, 'pending', 0, NULL, ?3)
             ON CONFLICT(id) DO NOTHING",
            params![id, command_json, created_at_ms as i64],
        )
        .map_err(|e| CoreError::runtime(format!("Failed to enqueue outbox command: {e}"), false))?;
        Ok(())
    }

    pub fn list_pending_outbox(&self) -> Result<Vec<OutboxEntry>, CoreError> {
        let conn = self.lock()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, command_json, status, attempts, last_error, created_at_ms
                 FROM outbox
                 WHERE status = 'pending'
                 ORDER BY created_at_ms ASC, rowid ASC",
            )
            .map_err(|e| CoreError::runtime(format!("Failed to query outbox: {e}"), false))?;
        let rows = stmt
            .query_map([], |r| {
                Ok(OutboxEntry {
                    id: r.get(0)?,
                    command_json: r.get(1)?,
                    status: r.get(2)?,
                    attempts: r.get::<_, i64>(3)? as u32,
                    last_error: r.get(4)?,
                    created_at_ms: r.get::<_, i64>(5)? as u64,
                })
            })
            .map_err(|e| CoreError::runtime(format!("Failed to map outbox rows: {e}"), false))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(
                row.map_err(|e| {
                    CoreError::runtime(format!("Failed to read outbox row: {e}"), false)
                })?,
            );
        }
        Ok(out)
    }

    pub fn get_outbox_entry(&self, id: &str) -> Result<Option<OutboxEntry>, CoreError> {
        let conn = self.lock()?;
        conn.query_row(
            "SELECT id, command_json, status, attempts, last_error, created_at_ms
             FROM outbox
             WHERE id = ?1",
            params![id],
            |r| {
                Ok(OutboxEntry {
                    id: r.get(0)?,
                    command_json: r.get(1)?,
                    status: r.get(2)?,
                    attempts: r.get::<_, i64>(3)? as u32,
                    last_error: r.get(4)?,
                    created_at_ms: r.get::<_, i64>(5)? as u64,
                })
            },
        )
        .optional()
        .map_err(|e| CoreError::runtime(format!("Failed to read outbox entry: {e}"), false))
    }

    pub fn mark_outbox_sent(&self, id: &str) -> Result<(), CoreError> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE outbox SET status = 'sent', last_error = NULL WHERE id = ?1",
            params![id],
        )
        .map_err(|e| CoreError::runtime(format!("Failed to mark outbox sent: {e}"), false))?;
        Ok(())
    }

    pub fn mark_outbox_failed(&self, id: &str, error: &str) -> Result<(), CoreError> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE outbox SET attempts = attempts + 1, last_error = ?2 WHERE id = ?1",
            params![id, error],
        )
        .map_err(|e| CoreError::runtime(format!("Failed to mark outbox failed: {e}"), false))?;
        Ok(())
    }

    pub fn mark_outbox_permanent_failure(&self, id: &str, error: &str) -> Result<(), CoreError> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE outbox SET status = 'failed', attempts = attempts + 1, last_error = ?2 WHERE id = ?1",
            params![id, error],
        )
        .map_err(|e| {
            CoreError::runtime(format!("Failed to mark outbox permanent failure: {e}"), false)
        })?;
        Ok(())
    }

    pub fn set_meta(&self, key: &str, value: &str) -> Result<(), CoreError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO meta (key, value)
             VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )
        .map_err(|e| CoreError::runtime(format!("Failed to write cache meta: {e}"), false))?;
        Ok(())
    }

    pub fn get_meta(&self, key: &str) -> Result<Option<String>, CoreError> {
        let conn = self.lock()?;
        conn.query_row(
            "SELECT value FROM meta WHERE key = ?1",
            params![key],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| CoreError::runtime(format!("Failed to read cache meta: {e}"), false))
    }

    pub fn clear_all(&self) -> Result<(), CoreError> {
        let conn = self.lock()?;
        conn.execute_batch(
            "DELETE FROM cached_snapshots;
             DELETE FROM outbox;
             DELETE FROM meta;",
        )
        .map_err(|e| CoreError::runtime(format!("Failed to clear cache database: {e}"), false))?;
        Ok(())
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, CoreError> {
        self.conn
            .lock()
            .map_err(|_| CoreError::runtime("Cache database lock poisoned.", false))
    }
}
