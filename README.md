# NomiBot

Standalone, local-first multi-agent workspace powered by a command-driven Rust engine, native **GPUI** desktop app (macOS, Windows, Linux), headless self-hosted daemon, and **Compose Multiplatform** remote-control mobile app (iOS & Android).

## Architecture

- **Pure Deterministic Core (`rust/crates/nomibot-core`)**: Zero I/O, zero async. Defines commands, events, snapshots, content blocks, context compaction, Scout ranking, workflow graph validation, and plugin manifest validation.
- **Local Storage (`rust/crates/nomibot-storage`)**: Bundled SQLite (WAL mode) with FTS5 + vector BLOB cosine similarity (RRF hybrid search), ordered migrations, crash-safe FIFO queue, and sandboxed per-agent SQLite tables.
- **LLM & Embeddings (`rust/crates/nomibot-llm`)**: Multi-provider streaming (Anthropic, OpenAI-compatible including Ollama/LM Studio/OpenRouter/DeepSeek, Gemini, and scripted fake provider for tests).
- **Pluggable Substrate (`rust/crates/nomibot-plugins`)**: Unified tool registry (Declarative HTTP, sandboxed WASM via `wasmi`, confined scripts, built-ins), MCP client (Streamable HTTP + `stdio`) and scoped MCP server, Agent Skills (`SKILL.md`, 4-root discovery, lockfile, packs), pluggable context providers, pluggable memory backends, and plugin bundles.
- **Agent Engine (`rust/crates/nomibot-agent`)**: Resilient streaming turn loop, external ACP CLI runtime adapter, inline ephemeral sub-agents, named crew delegation with fan-out/fan-in, supervisor stop, shared channels, and FIFO queue.
- **The Scout (`rust/crates/nomibot-scout`)**: Proactive follow-up watcher (Today/All Open/History, alert window, daily budget), routines with zero-LLM check scripts and quiet runs, workflow DAG runner, and background memory/episode/skill curator.
- **Host Gateway & Daemon (`rust/crates/nomibot-host-gateway`, `rust/crates/nomibot-daemon`)**: Authenticated HTTP/WebSocket remote control gateway, strict `127.0.0.1` loopback automation API, and incoming scoped MCP server endpoint.
- **Native Desktop (`rust/crates/nomibot-desktop`)**: Pure Rust `gpui` + `gpui-component` 4-region desktop workspace embedding the engine and host gateway in-process.
- **Mobile Remote Control (`mobile/rust/crates/nomibot-remote-client`, `mobile/rust/crates/nomibot-remote-ffi`, `mobile/`)**: Standalone Rust remote SDK workspace (SQLite projection cache + offline outbox + auto-reconnecting WS + UniFFI bridge) paired with a Compose Multiplatform Android & iOS app. It shares only `nomibot-core` wire types via path dependency.

## Quick Commands

```bash
# Desktop & engine checks & tests
cd rust
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# Mobile remote SDK checks & tests
cd mobile/rust
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# Run desktop app
cargo run -p nomibot-desktop

# Run headless daemon
cargo run -p nomibot-daemon -- --data-dir ./nomibot-data --bind 127.0.0.1:7420 --print-pairing-code
```

## License

NomiBot is licensed under the **PolyForm Noncommercial License 1.0.0** — see [LICENSE](LICENSE) for full terms.

It is source-available and free for personal, educational, and noncommercial use. Commercial use requires a separate commercial license from Trian Damai (`@triandamai`).
