# MNA Studio — Execution Master Plan

- **Status:** Active (Stage 0/1 complete; Stage 2+ in progress)
- **Research baseline:** 2026-12-21
- **Repository:** `https://github.com/farzadgmma/Harnes-Agentic`
- **Verified local path:** `E:\AI-Research\Harnes-Agentic`
- **Branch / HEAD:** `main` @ `61f671990f9e688bfc42ed54cc11e1dd43f7a241deb0d544e35294cda254794b` (dirty working tree with preserved prior work; see `docs/HANDOFF.md`)
- **Mission pack:** `E:\AI-Research\MNA-Studio-Execution-Pack\MNA-Studio-Execution-Pack\`

## 1. Product definition

MNA Studio is a local-first AI engineering platform with two integrated areas:

1. **Model Studio** — model discovery/download/import, local inventory, runtime lifecycle, capability-aware loading, chat, RAG, MCP, presets, OpenAI/Anthropic-compatible APIs, CLI/headless.
2. **Agent Workbench** — durable, project-aware agent execution: sessions, jobs, tools, terminal, file editing/diff, Git/worktrees, browser, MCP, skills, commands, plugins, permissions, context/memory, recovery.

**Explicit non-goals (v1):** cloud accounts or hosted model hub as a dependency; distributed microservices; claiming universal model/GPU support; pretending process execution is a sandbox; replacing the running inference process on the user's machine without explicit cutover.

## 2. Runtime safety constraints observed

| Item | Observed state | Policy |
|---|---|---|
| Local inference | llama.cpp server on `127.0.0.1:1235` (PID 8656 at audit) | **Never stop, restart or reconfigure.** Rust core only calls its OpenAI-compatible API. |
| Legacy Python control plane | `127.0.0.1:1234` (PID 24872) | Preserved as rollback during migration; no cutover without reviewed plan. |
| Rust toolchain | `D:\DevTools\cargo\bin` (rustc/cargo 1.100.1) | Not on default PATH; invoke with explicit PATH prefix. |
| Rust core | `native/mna-core`, default listen `127.0.0.1:1240` | Development/migration target; isolated tests use temp DB and ephemeral port. |
| Uncommitted work | 20 modified + 32 untracked paths at audit | Preserve; do not reset/stash/overwrite. |

## 3. Repository baseline and current architecture

- `app/` — Python 3.12 FastAPI legacy control plane: `main.py` routes, `runtime.py` llama.cpp lifecycle and GGUF discovery, `mcp_manager.py` stdio MCP lifecycle, `agent.py` chat/tool loop with approvals, `streaming.py`, `security.py`, `config.py`; `static/` vanilla HTML/CSS/JS UI.
- `native/runtime-service/` — Rust (Axum/Tokio/sysinfo) read-only hardware/telemetry sidecar on `127.0.0.1:1237`.
- `native/mna-core/` — first Rust control-plane slice (single `main.rs`, SQLite WAL via SQLx): sessions, append-only events, jobs, approvals, request/response chat to llama.cpp. No auth, no streaming, no worker, no tools.
- `desktop/` — React + TypeScript + Vite + Tauri 2 scaffold; builds, not yet packaged with sidecar.
- `mcp/windows_powershell/` — local MCP server; `tools/` build/CI/QA scripts; `docs/` extensive prior planning/audit documents.

## 4. Defects, gaps and security issues (baseline)

1. **No authentication on Rust Core** — loopback + CORS is not authentication. → Fix: per-install control token, constant-time check, Origin validation, no secrets in responses.
2. **Monolithic `main.rs`** — no domain boundaries. → Fix: modular crate (`lib.rs` + domain modules).
3. **No SSE/streaming or event replay** — chat is request/response; events only polled. → Fix: persisted-before-broadcast events + SSE with `Last-Event-ID`/`after_seq`.
4. **No durable worker** — jobs are rows with manual transitions. → Fix: worker loop with leases, heartbeat, checkpoints, crash recovery, bounded retry.
5. **Approval persistence is not execution** — no policy engine, tool registry or receipts. → Fix: ordered ALLOW/ASK/DENY policy, canonical path confinement, built-in tools with immutable argument binding and receipts.
6. **No agent loop** — no bounded model→tool→result state machine. → Fix: persisted agent job runner with step budget, tool-call parsing, approval gate, event trace.
7. **Python legacy data not migrated** — JSON sessions remain in legacy store.
8. **Tauri packaging incomplete** — no sidecar, installer, signing, updater.
9. **Local model compatibility** — only OpenAI-compatible llama.cpp path verified; other adapters not implemented.

## 5. Target architecture (selected)

**Modular monolith in Rust** (`mna-core`), SQLite WAL, with the inference engine as an external managed process (unchanged).

```
axum HTTP/SSE API  ──►  auth middleware (token, origin)
   │
   ├─ system / diagnostics
   ├─ sessions + events (append-only, SSE replay)
   ├─ chat (streaming adapter → llama.cpp /v1/chat/completions)
   ├─ jobs (state machine + durable worker: lease, heartbeat, checkpoint)
   ├─ approvals (immutable argument hash, expiry, single-use)
   ├─ policy (ordered ALLOW/ASK/DENY, canonical path confinement, command classes)
   ├─ tools (registry + built-in fs/shell/git tools, receipts)
   ├─ agent runner (bounded model→tool loop persisted as events/checkpoints)
   └─ runtime gateway (adapter trait; llama.cpp OpenAI-compatible impl)
SQLite WAL: sessions, events, jobs, approvals, tool_receipts, checkpoints, ...
```

**Alternatives considered:**
- *Keep Python FastAPI and extend it*: fastest feature parity but contradicts the user's explicit Rust direction and retains GIL/process-model weaknesses for durable workers. Rejected as target; kept as rollback.
- *Microservices per domain*: operational burden without measured need. Rejected.
- *Single-file Rust core*: unmaintainable beyond prototype. Rejected.
- *Separate worker binary*: better isolation but adds packaging complexity now; worker runs as a Tokio task in-process behind a `JobExecutor` trait so it can be extracted later without schema change. Selected for now.

## 6. Persistence design

- SQLite WAL, `busy_timeout`, foreign keys, versioned SQLx migrations.
- `0001_durable_core.sql`: sessions, jobs, approvals, events (existing; preserved).
- `0002_platform_core.sql`: job leases/heartbeat/checkpoint columns, checkpoints table, tool_receipts table, policy/audit metadata, schema additions needed by worker/agent.
- Events are append-only; sequence is the SQLite rowid (`seq`) and drives SSE `id`/replay. Canonical transcript is never deleted by compaction.

## 7. Security model (implemented slice)

- Loopback default bind; explicit config required otherwise.
- Per-install control token (`MNA_CORE_TOKEN` or generated `control.token` in data dir, 0600 where supported). `Authorization: Bearer` or `X-MNA-Control-Key`. Constant-time comparison.
- Origin validation on mutating browser requests (allow configured Tauri/dev origins); no wildcard CORS.
- Request body limit, timeouts, structured error contract.
- Tool execution: canonicalized project-root confinement, symlink escape checks, default-deny, approvals bound to canonical args hash + expiry + single-use, receipts persisted.
- Never terminate unowned processes. Shell tool executes only approved commands with timeout/output caps and returns exit code.

## 8. Milestones and dependency order

| Milestone | Scope | Exit criteria |
|---|---|---|
| M0 Audit & plan | This document set | Docs consistent, no source changes during audit |
| M1 Rust core foundation | Modular crate, auth, error contract, SSE events, tests | `cargo test` green; auth enforced; SSE replay verified |
| M2 Durable jobs & worker | Leases, heartbeat, checkpoints, recovery, bounded retries | Restart recovery test passes; no duplicate completed side effects |
| M3 Tools, policy, approvals | Registry, fs/shell/git tools, policy engine, receipts | Policy/path/approval tests pass; approved tool executes; changed args rejected |
| M4 Agent runner | Bounded model→tool loop, approvals, checkpoints, events | Mock-model integration test with >12 steps; approval pause/resume |
| M5 Streaming chat | SSE token stream from llama.cpp, persistence, cancel | Contract test with mock runtime; live smoke on 1235 (read-only call) |
| M6 Model Studio parity | Catalog/download/runtime adapters/UI | Per-matrix verification |
| M7 Workbench UX/i18n | React workbench, en-US/fa-IR RTL, onboarding | Bilingual journey tests |
| M8 Packaging | Sidecar, installer, updater, rollback | Clean-machine tests |

## 9. Original MNA opportunities (see `ENGINEERING-OPPORTUNITY-BACKLOG.md`)

Selected for near-term implementation: local control-token auth, SSE replayable event ledger, argument-bound approval receipts, single-file/zero-config single-user onboarding defaults, "model process is never owned by control-plane restart" invariant, policy simulator (`POST /api/v1/policy/evaluate` dry-run), diagnostic redaction.

Deferred: multi-device link, plugin marketplace, team RBAC, remote providers, browser automation, embeddings/RAG, OCR.

## 10. Acceptance and release gates

- All Rust unit/integration tests pass (`cargo test --workspace`).
- `cargo clippy --workspace --all-targets -- -D warnings` passes.
- Live llama.cpp on 1235 remains same PID before/after tests; isolated tests never bind 1234/1235.
- Python legacy suite remains green (unchanged by Rust work).
- No secrets, model files or databases committed.

## 11. Current status

See `docs/IMPLEMENTATION-STATUS.md`, `docs/TASK-BOARD.md`, `docs/WORK-LOG.md`, `docs/HANDOFF.md`.
