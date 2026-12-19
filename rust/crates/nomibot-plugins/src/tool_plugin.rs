use async_trait::async_trait;
use nomibot_core::ContentBlock;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
    pub read_only: bool,
    pub destructive: bool,
    pub source: String,
}

#[derive(Debug, Clone)]
pub struct ToolContext {
    pub agent_id: String,
    pub agent_name: String,
    pub conversation_id: String,
    pub thread_id: String,
    pub workspace_dir: PathBuf,
    pub confined: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolOutcome {
    pub text: String,
    pub block: Option<ContentBlock>,
    pub is_error: bool,
}

impl ToolOutcome {
    pub fn ok(text: impl Into<String>) -> Self {
        Self { text: text.into(), block: None, is_error: false }
    }

    pub fn ok_with_block(text: impl Into<String>, block: ContentBlock) -> Self {
        Self { text: text.into(), block: Some(block), is_error: false }
    }

    pub fn err(text: impl Into<String>) -> Self {
        Self { text: text.into(), block: None, is_error: true }
    }
}

#[async_trait]
pub trait ToolPlugin: Send + Sync {
    fn spec(&self) -> ToolSpec;
    async fn execute(&self, ctx: &ToolContext, input: Value) -> ToolOutcome;
}

#[derive(Clone, Default)]
pub struct ToolRegistry {
    tools: Arc<RwLock<HashMap<String, Arc<dyn ToolPlugin>>>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&self, tool: Arc<dyn ToolPlugin>) {
        let name = tool.spec().name;
        if let Ok(mut guard) = self.tools.write() {
            guard.insert(name, tool);
        }
    }

    pub fn unregister(&self, name: &str) {
        if let Ok(mut guard) = self.tools.write() {
            guard.remove(name);
        }
    }

    pub fn clear_by_source(&self, source_prefix: &str) {
        if let Ok(mut guard) = self.tools.write() {
            guard.retain(|_, t| !t.spec().source.starts_with(source_prefix));
        }
    }

    pub fn get(&self, name: &str) -> Option<Arc<dyn ToolPlugin>> {
        self.tools.read().ok()?.get(name).cloned()
    }

    pub fn list_specs(&self) -> Vec<ToolSpec> {
        let mut out: Vec<ToolSpec> = self
            .tools
            .read()
            .map(|g| g.values().map(|t| t.spec()).collect())
            .unwrap_or_default();
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    }

    pub fn search(&self, query: &str) -> Vec<ToolSpec> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return self.list_specs();
        }
        self.list_specs()
            .into_iter()
            .filter(|s| s.name.to_lowercase().contains(&q) || s.description.to_lowercase().contains(&q))
            .collect()
    }

    pub async fn execute(&self, name: &str, ctx: &ToolContext, input: Value) -> ToolOutcome {
        let Some(tool) = self.get(name) else {
            return ToolOutcome::err(format!("Unknown tool '{name}'. Use find_tools to discover available tools."));
        };
        tool.execute(ctx, input).await
    }
}
