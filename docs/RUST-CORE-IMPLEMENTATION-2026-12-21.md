# Rust Core Hardening Slice — Implementation Report (2026-12-21)

## Scope delivered

Refactored `native/mna-core` from a single 927-line `main.rs` into a modular library + binary crate (`src/lib.rs` + 15 domain modules, migration `0002_platform_core.sql`), implementing the Stage 2–4 hardening slice while keeping the running inference process untouched.

### Modules (`native/mna-core/src/`)

| Module | Responsibility |
|---|---|
| `config.rs` | Env/file config, data dir (no C: fallback), runtime URL/key file, project root, allowed origins, control token load/generate (`data_dir/control.token`) |
| `error.rs` | RFC 9457 `application/problem+json` with `code`, `trace_id`, `retryable`, `details`, `field_errors` |
| `db.rs` | SQLite WAL pool (`foreign_keys`, `busy_timeout`), migrations, schema version/counts |
| `auth.rs` | Middleware: Origin allowlist, `Authorization: Bearer` / `X-MNA-Control-Key`, SHA-256 + constant-time comparison |
| `events.rs` | Append-only event ledger, broadcast bus, SSE replay with `Last-Event-ID`/`after_seq`, dedup by seq |
| `sessions.rs` | Session CRUD, event list/stream, title/status patch |
| `jobs.rs` | Job create/list/get, restricted transitions with optimistic version, cancel, job event stream, `finalize_job` |
| `approvals.rs` | Approval create/list/get/decide; argument-hash binding, expiry, single-use decision; resumes/aborts paused agent jobs |
| `policy.rs` | Ordered policy: hard-deny (destructive shell, path escape) → allow read-only tools → ask write/shell → default deny; canonical JSON args hashing; project-root confinement incl. symlinks and non-existent paths |
| `tools.rs` | Built-in tools: `fs_list`, `fs_read`, `fs_grep`, `fs_write`, `shell_run` (owned child, timeout, output cap, kill-on-timeout), `git_status`, `git_diff`, `git_log`; receipts with idempotency key; approval single-use enforcement |
| `tools_api.rs` | `POST /api/v1/tools/execute` direct execution with policy/approval binding |
| `runtime.rs` | `RuntimeAdapter` trait + `LlamaCppAdapter` (OpenAI-compatible, non-stream + SSE stream, optional bearer key, no process management) |
| `chat.rs` | Non-stream `/chat` (existing contract preserved) + `/chat/stream` SSE deltas with persisted assistant message and `turn.completed` |
| `agent.rs` | Bounded persisted agent runner: checkpoint per step, JSON tool/final protocol, policy gate, approval pause/resume, receipt idempotency, step budget, cancellation |
| `worker.rs` | Durable worker loop: claim queued/expired-lease jobs, lease + heartbeat, recovery event, bounded retry with backoff, unsupported-kind failure |
| `system.rs` | Health, database status, redacted diagnostics, runtime status, policy dry-run, tools list, receipts list, global events JSON/SSE |

### Migration `0002_platform_core.sql`

Adds to `jobs`: `kind`, `lease_owner`, `lease_expires_at`, `heartbeat_at`, `checkpoint_json`, `max_attempts`, `next_run_at`, `cancel_requested`. New tables: `job_checkpoints`, `tool_receipts` (unique partial index on `(job_id, step_key)` for idempotency), `policies`, `projects`.

### New/changed API behavior

- All `/api/v1/*` routes now require the control token; `/health` remains public liveness.
- Browser requests with a disallowed `Origin` get 403 `origin_not_allowed`.
- New routes: session PATCH, session/job/global SSE streams, `/jobs/{id}/cancel`, `/approvals` list, `/approvals/{id}` get, `/policy/evaluate`, `/tools`, `/tools/execute`, `/receipts`, `/events`, `/events/stream`.
- `POST /api/v1/sessions/{id}/chat` response shape preserved (`ChatReply`).
- `GET /api/v1/sessions/{id}` returns `{session, events}`.

### Agent protocol (local-model friendly)

The agent uses a plain JSON response protocol so it works with models/templates without native tool-calling support:
- Tool call: `{"tool":"<name>","arguments":{...}}`
- Final: `{"final":"<answer>"}`
- Fenced/embedded JSON is tolerated; plain prose is treated as a final answer.
- Tool outputs are labeled untrusted and truncated to 12k chars in context.

### Security properties implemented

- No tool execution without policy ALLOW or a valid, unexpired, argument-hash-matching, unused approval.
- Approvals are single-use (enforced via receipts) and replay of a decision is rejected.
- File tools are confined to `project_root` via canonicalization; `..`, absolute outside paths, and symlink escapes are denied (hard-deny).
- Shell hard-denies process termination (`Stop-Process`, `taskkill`, `kill`), shutdown, disk/registry/account/policy changes, recursive deletes, and dynamic code execution. This specifically protects the running local inference process.
- Control token and runtime key are never returned by diagnostics; tests assert token absence.
- Request body limit 4 MB; no unbounded agent loop (`max_steps` default 12, clamp 1..50).

## Verification evidence (measured this session, 2026-12-21)

Toolchain: `D:\DevTools\cargo\bin` (rustc/cargo 1.100.1), workspace `native`.

| Check | Command | Result |
|---|---|---|
| Format | `cargo fmt --all -- --check` | pass |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` | pass (no warnings) |
| Tests | `cargo test --workspace` | pass: 8 mna-core unit + 11 integration + 2 runtime-service = 21 tests |
| Build | `cargo build -p mna-core` | pass (debug binary `native/target/debug/mna-core.exe`) |
| Inference safety | `Get-Process -Id 8656` after tests | PID 8656 `llama-server`, start time 12/20/2026 4:10:22 AM unchanged |

Integration tests use ephemeral loopback ports and a mock OpenAI-compatible runtime; they never bind 1234/1235/1237/1240 and never manage external processes.

### Integration tests (`tests/integration.rs`)

1. Auth token required, Origin allowlist, diagnostics redaction, schema v2.
2. Session events + SSE replay + `Last-Event-ID` skip + job-filtered global stream.
3. Job transition guards, optimistic version conflict, terminal cancel rejection.
4. Policy dry-run, approval-bound `fs_write`, wrong-hash rejection, replay rejection, tampered-args rejection, single-use approval, hard-denied shell receipt.
5. Approved shell command executes with bounded output and exit code.
6. Agent job pauses for approval, resumes once, events/trace complete, mock called twice.
7. Agent runs 13 tool interactions (>12) then final answer with 13 receipts.
8. Agent step budget enforced (max_steps=2 → `step_budget_exceeded`).
9. Worker recovers expired lease from a dead worker and reuses the pre-existing receipt without re-running the approved write (no duplicate side effect).
10. Streaming chat emits deltas/done, persists messages and usage, sends `stream:true`.
11. Non-stream chat contract + runtime status.

## Not done / open

- Live chat smoke against the running 1235 model was not re-run this session (intentional to avoid disturbing the user's running model; prior 2026-12-20 evidence exists).
- `tools/qa/rust-core-e2e.ps1` and the Tauri/React UI do not yet send the control token; they must be updated before cutover.
- MCP Rust supervisor, model catalog/download/RAG, M6+ features, packaging remain open (see `TASK-BOARD.md`).
- Legacy Python data migration requires explicit cutover approval.
