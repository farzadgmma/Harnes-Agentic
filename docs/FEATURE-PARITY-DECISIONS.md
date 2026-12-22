# Feature Parity Decisions

Each decision explains whether MNA Studio matches the reference feature, differs deliberately, or defers it.

| Decision ID | Feature area | Reference behavior | MNA decision | Rationale |
|---|---|---|---|---|
| PD-001 | Local inference process ownership | LM Studio owns and manages its model process | **EQUIVALENT_DIFFERENT_DESIGN** — MNA keeps inference as an externally managed process; the control plane never kills or restarts unowned processes | Preserves user's running local model; aligns with ADR-005 and safety rules |
| PD-002 | Control-plane authentication | LM Studio local server optional API key | **EQUIVALENT_DIFFERENT_DESIGN** — MNA requires a per-install control token by default on loopback, constant-time check, token never in diagnostics | Loopback + CORS is not auth; prior audit found missing auth |
| PD-003 | Model loading parameters | LM Studio applies settings and reports load status | **EQUIVALENT_DIFFERENT_DESIGN** — MNA returns typed capability results (APPLIED / ACCEPTED_EFFECTIVE_UNKNOWN / UNSUPPORTED / IGNORED_WITH_REASON / FAILED) | Avoid false claims that a parameter took effect |
| PD-004 | Durable agent jobs | OpenCode sessions persist and resume | **REQUIRED** — MNA adds lease, heartbeat, checkpoint, crash recovery and bounded retries in SQLite | Long-running local tasks must survive crashes without duplicate side effects |
| PD-005 | Approval binding | OpenCode permission engine with ask/allow/deny | **REQUIRED** — MNA binds approvals to canonical arguments hash, scope, expiry, single-use, and persists execution receipts | Prevent approval replay and argument substitution |
| PD-006 | Event stream | OpenCode streams session events; reconnect supported | **REQUIRED** — MNA persists events before broadcast and replays from `Last-Event-ID`/`after_seq` | Reliable UI reconnection without re-execution |
| PD-007 | Default-deny policy | OpenCode permissions with configured rules | **REQUIRED** — MNA ordered ALLOW/ASK/DENY, default-deny for tools, hard-deny non-overridable | Server-side security |
| PD-008 | Multiple runtime engines | LM Studio supports llama.cpp/MLX + others | **OPTIONAL_EXTENSION** — MNA ships verified llama.cpp/OpenAI-compatible adapter; others via adapter trait after capability matrix | Avoid unsupported claims; Windows AMD baseline is llama.cpp Vulkan |
| PD-009 | Remote device link (LM Link) | LM Studio links remote devices | **DEFERRED** — disabled until explicit secure remote design + user authorization | Security boundary and local-first default |
| PD-010 | Document RAG | LM Studio document chat | **REQUIRED (later milestone)** — local FTS5 + embeddings with citations and provenance | High user value; not in current slice |
| PD-011 | MCP client | Both support MCP tools | **REQUIRED** — Python supervisor exists; Rust supervisor planned with permission gating | Avoid dual authority; migrate cleanly |
| PD-012 | Shell execution sandbox | OpenCode runs shell commands | **PLATFORM_SPECIFIC** — MNA uses owned child processes with timeout/output caps and process-identity checks; does not claim OS sandbox | Windows host has no built-in portable sandbox; honesty required |
| PD-013 | Multi-language UI | LM Studio/OpenCode support localization | **REQUIRED** — en-US and fa-IR with RTL, persisted language preference | Explicit product requirement |
| PD-014 | Subagent worktrees | OpenCode supports subagents | **REQUIRED (later)** — isolated worktree per subagent with budget and parent reconciliation | Prevents conflicting edits |
| PD-015 | Model downloads | LM Studio downloads models | **REQUIRED (later)** — resumable download jobs, checksums, atomic promotion | Avoid corrupt model library |
| PD-016 | CLI/headless | LM Studio `lms`/`llmster`, OpenCode CLI | **REQUIRED (later)** — Rust CLI talking to control plane | Automation and scriptability |
| PD-017 | Error contract | Vendor-specific | **EQUIVALENT_DIFFERENT_DESIGN** — RFC 9457 `application/problem+json` with `code`, `trace_id`, `retryable`, `details` | Interoperable and testable |
| PD-018 | Legacy Python control plane | — | **KEEP as rollback** — port 1234 remains until cutover approved | Non-destructive migration |
