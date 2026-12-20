# Roadmap

## P0 · First local release
- [x] Branded browser control plane and navigation.
- [x] GGUF discovery and sharded model grouping.
- [x] llama.cpp process manager and core runtime tuning.
- [x] OpenAI-compatible local endpoint configuration.
- [x] MCP stdio registration, import, tool discovery and invocation.
- [x] Persistent agent sessions and gated tool-call loop.
- [x] Workspace overview, local settings and one-command launcher.
- [ ] Windows end-to-end validation with live inference, MCP and approval response.
- [ ] Complete API and frontend regression tests.

## P1 · Production-grade harness
- [ ] Durable run state, event journal, cancel/retry/resume.
- [ ] Workspace-scoped filesystem and terminal capabilities.
- [ ] Risk-based approval profiles and audit export.
- [ ] Context-window budgeting, compaction, summarization and retrieval.
- [ ] Token streaming and tool progress events.
- [ ] Plans, subagents, concurrency limits and delegation.
- [ ] Browser session controls, domain policy and downloads.
- [ ] Runtime adapter interface for Ollama, LM Studio and Transformers.
- [ ] Process manager/tray and upgrade/migration flow.

## P2 · Distribution
- [ ] Signed installers and versioned release artifacts.
- [ ] Cross-platform CI and release packaging.
- [ ] Optional LAN auth (disabled by default).
- [ ] Verified MCP catalog with publisher/trust metadata.
