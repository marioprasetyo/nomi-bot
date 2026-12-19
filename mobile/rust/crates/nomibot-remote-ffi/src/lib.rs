use nomibot_core::{Command, CommandEnvelope, ConnectionState, CoreError, LiveFilter, SnapshotQuery};
use nomibot_remote_client::{
    EventSubscription, LiveSubscription, PairedHostInfo, RemoteClient, SecretStore,
};
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;
use tokio::runtime::Handle;
use tokio::sync::{oneshot, Mutex};

uniffi::setup_scaffolding!();

const BATCH_MAX_ITEMS: usize = 64;
const BATCH_TIMEOUT: Duration = Duration::from_millis(250);

#[uniffi::export(callback_interface)]
pub trait PlatformSecretStore: Send + Sync {
    fn read_secret(&self, key: String) -> Option<String>;
    fn write_secret(&self, key: String, value: String);
    fn delete_secret(&self, key: String);
}

struct SecretStoreAdapter {
    inner: Box<dyn PlatformSecretStore>,
}

impl SecretStore for SecretStoreAdapter {
    fn read(&self, key: &str) -> Option<String> {
        self.inner.read_secret(key.to_owned())
    }

    fn write(&self, key: &str, value: &str) {
        self.inner.write_secret(key.to_owned(), value.to_owned());
    }

    fn delete(&self, key: &str) {
        self.inner.delete_secret(key.to_owned());
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct RemoteConfigFfi {
    pub data_dir: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct CommandEnvelopeFfi {
    pub command_id: String,
    pub issued_at_ms: u64,
    pub host_id: Option<String>,
    pub command_json: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct CommandOutcomeFfi {
    pub command_id: String,
    pub committed_seq: u64,
    pub result_json: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct SnapshotResponseFfi {
    pub as_of_seq: u64,
    pub captured_at_ms: u64,
    pub data_json: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct EventBatchFfi {
    pub payloads_json: Vec<String>,
    pub closed: bool,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct LiveBatchFfi {
    pub payloads_json: Vec<String>,
    pub closed: bool,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct PairedHostInfoFfi {
    pub host_url: String,
    pub host_id: String,
    pub host_name: String,
    pub device_id: String,
}

impl From<PairedHostInfo> for PairedHostInfoFfi {
    fn from(info: PairedHostInfo) -> Self {
        Self {
            host_url: info.host_url,
            host_id: info.host_id,
            host_name: info.host_name,
            device_id: info.device_id,
        }
    }
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum RemoteErrorFfi {
    #[error("{reason}")]
    Engine {
        error_type: String,
        reason: String,
        retryable: bool,
    },
}

impl From<CoreError> for RemoteErrorFfi {
    fn from(err: CoreError) -> Self {
        let error_type = match &err {
            CoreError::Validation { .. } => "validation",
            CoreError::NotFound { .. } => "not_found",
            CoreError::PermissionDenied { .. } => "permission_denied",
            CoreError::Conflict { .. } => "conflict",
            CoreError::RateLimited { .. } => "rate_limited",
            CoreError::Transport { .. } => "transport",
            CoreError::Runtime { .. } => "runtime",
            CoreError::Lifecycle { .. } => "lifecycle",
            CoreError::PluginError { .. } => "plugin_error",
        };
        Self::Engine {
            error_type: error_type.to_owned(),
            reason: err.user_message().to_owned(),
            retryable: err.is_retryable(),
        }
    }
}

fn json_error(field: &str, err: serde_json::Error) -> RemoteErrorFfi {
    RemoteErrorFfi::from(CoreError::validation(
        Some(field),
        format!("Invalid {field} payload: {err}"),
    ))
}

fn format_connection_state(state: ConnectionState) -> String {
    match state {
        ConnectionState::Disconnected => "disconnected",
        ConnectionState::Connecting => "connecting",
        ConnectionState::Connected => "connected",
        ConnectionState::Reconnecting => "reconnecting",
        ConnectionState::AuthFailed => "auth_failed",
    }
    .to_owned()
}

async fn run_on_runtime_result<F, T>(handle: Handle, fut: F) -> Result<T, RemoteErrorFfi>
where
    F: Future<Output = Result<T, RemoteErrorFfi>> + Send + 'static,
    T: Send + 'static,
{
    let (tx, rx) = oneshot::channel();
    handle.spawn(async move {
        let _ = tx.send(fut.await);
    });
    rx.await.map_err(|_| RemoteErrorFfi::Engine {
        error_type: "runtime".to_owned(),
        reason: "Remote client runtime stopped unexpectedly.".to_owned(),
        retryable: false,
    })?
}

async fn run_on_runtime<F, T>(handle: Handle, fut: F, fallback: T) -> T
where
    F: Future<Output = T> + Send + 'static,
    T: Send + 'static,
{
    let (tx, rx) = oneshot::channel();
    handle.spawn(async move {
        let _ = tx.send(fut.await);
    });
    rx.await.unwrap_or(fallback)
}

#[derive(uniffi::Object)]
pub struct EventSubFfi {
    sub: Arc<Mutex<EventSubscription>>,
    handle: Handle,
}

#[uniffi::export]
impl EventSubFfi {
    pub async fn next_batch(&self) -> EventBatchFfi {
        let sub = self.sub.clone();
        run_on_runtime(
            self.handle.clone(),
            async move {
                let mut guard = sub.lock().await;
                let (items, closed) = guard.next_batch(BATCH_MAX_ITEMS, BATCH_TIMEOUT).await;
                let payloads_json = items
                    .into_iter()
                    .filter_map(|item| serde_json::to_string(&item).ok())
                    .collect();
                EventBatchFfi {
                    payloads_json,
                    closed,
                }
            },
            EventBatchFfi {
                payloads_json: Vec::new(),
                closed: true,
            },
        )
        .await
    }
}

#[derive(uniffi::Object)]
pub struct LiveSubFfi {
    sub: Arc<Mutex<LiveSubscription>>,
    handle: Handle,
}

#[uniffi::export]
impl LiveSubFfi {
    pub async fn next_batch(&self) -> LiveBatchFfi {
        let sub = self.sub.clone();
        run_on_runtime(
            self.handle.clone(),
            async move {
                let mut guard = sub.lock().await;
                let (items, closed) = guard.next_batch(BATCH_MAX_ITEMS, BATCH_TIMEOUT).await;
                let payloads_json = items
                    .into_iter()
                    .filter_map(|item| serde_json::to_string(&item).ok())
                    .collect();
                LiveBatchFfi {
                    payloads_json,
                    closed,
                }
            },
            LiveBatchFfi {
                payloads_json: Vec::new(),
                closed: true,
            },
        )
        .await
    }
}

#[derive(uniffi::Object)]
pub struct NomiBotRemoteEngineFfi {
    client: Arc<RemoteClient>,
}

#[uniffi::export]
impl NomiBotRemoteEngineFfi {
    #[uniffi::constructor]
    pub fn new(
        config: RemoteConfigFfi,
        secret_store: Box<dyn PlatformSecretStore>,
    ) -> Result<Arc<Self>, RemoteErrorFfi> {
        let adapter: Arc<dyn SecretStore> = Arc::new(SecretStoreAdapter {
            inner: secret_store,
        });
        let client = RemoteClient::new(&config.data_dir, adapter).map_err(RemoteErrorFfi::from)?;
        Ok(Arc::new(Self {
            client: Arc::new(client),
        }))
    }

    pub async fn pair(
        &self,
        host_url: String,
        pairing_code: String,
        device_name: String,
        platform: String,
    ) -> Result<PairedHostInfoFfi, RemoteErrorFfi> {
        let client = self.client.clone();
        let handle = client.runtime_handle();
        run_on_runtime_result(handle, async move {
            client
                .pair(&host_url, &pairing_code, &device_name, &platform)
                .await
                .map(PairedHostInfoFfi::from)
                .map_err(RemoteErrorFfi::from)
        })
        .await
    }

    pub async fn connect(&self) -> Result<(), RemoteErrorFfi> {
        let client = self.client.clone();
        let handle = client.runtime_handle();
        run_on_runtime_result(handle, async move {
            client.connect().await.map_err(RemoteErrorFfi::from)
        })
        .await
    }

    pub async fn disconnect(&self) {
        let client = self.client.clone();
        let handle = client.runtime_handle();
        run_on_runtime(
            handle,
            async move {
                client.disconnect().await;
            },
            (),
        )
        .await;
    }

    pub async fn unpair(&self) -> Result<(), RemoteErrorFfi> {
        let client = self.client.clone();
        let handle = client.runtime_handle();
        run_on_runtime_result(handle, async move {
            client.unpair().await.map_err(RemoteErrorFfi::from)
        })
        .await
    }

    pub async fn dispatch(
        &self,
        envelope: CommandEnvelopeFfi,
    ) -> Result<CommandOutcomeFfi, RemoteErrorFfi> {
        let command: Command = serde_json::from_str(&envelope.command_json)
            .map_err(|e| json_error("command_json", e))?;
        let env = CommandEnvelope {
            command_id: envelope.command_id,
            issued_at_ms: envelope.issued_at_ms,
            host_id: envelope.host_id,
            command,
        };
        let client = self.client.clone();
        let handle = client.runtime_handle();
        run_on_runtime_result(handle, async move {
            let outcome = client.dispatch(env).await.map_err(RemoteErrorFfi::from)?;
            let result_json = serde_json::to_string(&outcome.result)
                .map_err(|e| json_error("result_json", e))?;
            Ok(CommandOutcomeFfi {
                command_id: outcome.command_id,
                committed_seq: outcome.committed_seq,
                result_json,
            })
        })
        .await
    }

    pub async fn query(&self, query_json: String) -> Result<SnapshotResponseFfi, RemoteErrorFfi> {
        let query: SnapshotQuery =
            serde_json::from_str(&query_json).map_err(|e| json_error("query_json", e))?;
        let client = self.client.clone();
        let handle = client.runtime_handle();
        run_on_runtime_result(handle, async move {
            let resp = client.query(query).await.map_err(RemoteErrorFfi::from)?;
            let data_json =
                serde_json::to_string(&resp.data).map_err(|e| json_error("data_json", e))?;
            Ok(SnapshotResponseFfi {
                as_of_seq: resp.as_of_seq,
                captured_at_ms: resp.captured_at_ms,
                data_json,
            })
        })
        .await
    }

    pub fn connection_state(&self) -> String {
        format_connection_state(self.client.connection_state())
    }

    pub fn cached_host_info(&self) -> Option<PairedHostInfoFfi> {
        self.client
            .cached_host_info()
            .map(PairedHostInfoFfi::from)
    }

    pub fn subscribe_events(&self, after_seq: u64) -> Arc<EventSubFfi> {
        Arc::new(EventSubFfi {
            sub: Arc::new(Mutex::new(self.client.subscribe_events(after_seq))),
            handle: self.client.runtime_handle(),
        })
    }

    pub fn subscribe_live(&self, conversation_id: Option<String>) -> Arc<LiveSubFfi> {
        let filter = LiveFilter {
            conversation_id,
            include_logs: false,
        };
        Arc::new(LiveSubFfi {
            sub: Arc::new(Mutex::new(self.client.subscribe_live(filter))),
            handle: self.client.runtime_handle(),
        })
    }
}
