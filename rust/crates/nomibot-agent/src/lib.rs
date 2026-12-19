//! NomiBot Agent Engine:
//! - `NativeEngineRuntime` (embedded Nomi-style streaming tool loop)
//! - `AcpCliRuntime` (external ACP/CLI agents: Claude Code, Codex, Gemini CLI, OpenCode, Cursor, Cline, Grok)
//! - Inline ephemeral sub-agents, named crew handoffs, approvals, plans, and todos.

pub mod native_engine;
pub mod runtime;

pub use native_engine::{make_assistant_message, NativeEngineRuntime};
pub use runtime::{
    build_cli_invocation, detect_cli_subscriptions, parse_cli_stream_line, resolve_binary_path,
    subscription_specs, AcpCliRuntime, AgentRuntime, CliInvocation, CliProtocol, CliStreamEvent,
    CliSubscriptionSpec, CliSubscriptionStatus, TurnInput, TurnOutcome,
};
