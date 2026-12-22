# Architecture & Engineering Decisions

Lightweight ADR log for MNA Studio planning/implementation. Detailed historical ADRs: `docs/ADR-001..005`.

## DEC-001 — Rust modular monolith for the control plane
- **Date:** 2026-12-21
- **Status:** Accepted
- **Context:** Existing Rust core is a single `main.rs` prototype; Python legacy is the working control plane; user explicitly wants professional Rust architecture.
- **Decision:** Build `native/mna-core` as a library crate + thin `main.rs`, organized by domain modules, with SQLite WAL via SQLx, Axum 0.8, Tokio. Worker runs in-process as a Tokio task behind an executor trait.
- **Alternatives:** Extend Python (rejected for target), microservices (rejected operational cost), separate worker binary (deferred; extractable later).
- **Consequences:** Clear boundaries and testability; single binary; need careful shutdown/lease handling.

## DEC-002 — Per-install control token authentication
- **Date:** 2026-12-21
- **Status:** Accepted
- **Context:** Rust core had only loopback + CORS; loopback is reachable by any local process and browser CSRF via simple requests.
- **Decision:** On startup load `MNA_CORE_TOKEN` or `data_dir/control.token` (generate 32 random bytes hex if absent, restrict permissions where possible). Require `Authorization: Bearer <token>` or `X-MNA-Control-Key` on `/api/v1/*` except `/health` (liveness) — `/api/v1/system/health` also requires auth. Constant-time compare via `subtle`. Validate `Origin` when present against configured allowed origins. Token never returned in any response or log.
- **Alternatives:** OS-level named pipe/IPC only (later), mTLS (overkill for local).
- **Consequences:** Clients/UI need token provisioning; legacy Python unaffected.

## DEC-003 — Persist events before broadcast; SSE replay via sequence
- **Date:** 2026-12-21
- **Status:** Accepted
- **Decision:** Every domain event is inserted in the same SQLite transaction as its state change, then broadcast on a `tokio::sync::broadcast` channel. SSE endpoint streams replay from DB (`Last-Event-ID` or `after_seq`) then live events, deduping by seq. SSE event `id` is the DB `seq`.
- **Consequences:** Reconnect never re-executes actions; slow consumers can always recover from DB.

## DEC-004 — Approval and execution receipts
- **Date:** 2026-12-21
- **Status:** Accepted
- **Decision:** Approvals bind `sha256(canonical arguments JSON)` + schema hash + workspace scope + expiry + single-use. On execution, the executor recomputes the hash of the actual args; mismatch refuses. Successful/failed executions write `tool_receipts` rows with args hash, result summary, exit code, timestamps.
- **Consequences:** Auditability and replay resistance; receipts table needed in migration 0002.

## DEC-005 — Policy engine (default-deny, ordered rules)
- **Date:** 2026-12-21
- **Status:** Accepted
- **Decision:** Evaluate `(tool, action, canonical target/args)` against ordered rules with decisions ALLOW/ASK/DENY; first match wins; default DENY for unknown tools; hard-deny rules for escape attempts and destructive commands. `POST /api/v1/policy/evaluate` dry-runs. Paths canonicalized under project root; symlink escapes rejected. Shell commands classified (read-only vs mutating) and always ASK unless an explicit allow rule exists.
- **Consequences:** Predictable, testable security; policy persisted/configurable later.

## DEC-006 — Durable job worker: lease, heartbeat, checkpoint, recovery
- **Date:** 2026-12-21
- **Status:** Accepted
- **Decision:** Jobs gain `lease_owner`, `lease_expires_at`, `heartbeat_at`, `checkpoint_json`, `max_attempts`, `next_run_at`. Worker claims queued or expired-lease running jobs atomically, renews heartbeat, checkpoints after each agent step, marks interrupted jobs on startup recovery. Retries bounded by `max_attempts`; uncertain side effects are not blindly retried — job moves to `paused`/`failed` requiring reconciliation unless the step is idempotent.
- **Consequences:** Restart recovery testable; no duplicate tool executions.

## DEC-007 — Bounded persisted agent runner
- **Date:** 2026-12-21
- **Status:** Accepted
- **Decision:** Agent job input declares goal, session, optional tools list, `max_steps` (default 12, hard cap 50). Each step: load context → call runtime adapter → parse either final answer or tool calls → policy/approval gate → execute → append events/receipts → checkpoint. If approval required, job becomes `paused` with pending approval; decision resumes/aborts. Model outputs are untrusted; only validated tool-call JSON is acted on.
- **Consequences:** Supports long multi-step tasks with crash safety; requires strict parsing.

## DEC-008 — Runtime gateway adapter trait
- **Date:** 2026-12-21
- **Status:** Accepted
- **Decision:** `RuntimeAdapter` trait with `list_models`, `chat` (non-streaming) and `chat_stream` (streaming). Initial impl `LlamaCppOpenAiAdapter` calls configured OpenAI-compatible base URL (default `http://127.0.0.1:1235/v1`) with optional bearer key from file. Never spawns or kills inference processes.
- **Consequences:** Future Ollama/vLLM/generic adapters without domain changes.

## DEC-009 — Error contract
- **Date:** 2026-12-21
- **Status:** Accepted
- **Decision:** Errors return `application/problem+json` with `type`, `title`, `status`, `detail`, `code`, `trace_id`, `retryable`, optional `details`/`field_errors`. Keep compatibility fields where prior tests expect status codes only.
- **Consequences:** Consistent client handling.

## DEC-010 — Storage roots / no C: fallback
- **Date:** 2026-12-21
- **Status:** Accepted
- **Decision:** Data dir from `MNA_DATA_DIR` (default `./data` relative to process cwd, i.e., repo-local when launched there). Never silently write to C:. Missing/unwritable configured dir fails fast with actionable error.

## DEC-011 — Approval single-use enforced through execution receipts
- **Date:** 2026-12-21
- **Status:** Accepted
- **Context:** The approvals table CHECK constraint allows only `pending/approved/rejected/expired`; a decision can only be made once, but an approved approval ID could otherwise be replayed for multiple direct tool executions.
- **Decision:** Before executing with an `approval_id`, `tools::execute_with_policy` checks `tool_receipts` for any prior `succeeded/failed/uncertain` receipt with that approval ID and refuses with `409 approval_already_used`. Agent resume remains idempotent by checking the per-step receipt (`job_id`, `step_key`) first.
- **Consequences:** Single-use without changing migration 0001; receipts are the source of truth for "used".

## DEC-012 — Agent model protocol: plain JSON tool/final objects
- **Date:** 2026-12-21
- **Status:** Accepted
- **Context:** Local llama.cpp models/templates vary in native tool-calling support; the existing local Qwen chat template may not emit OpenAI tool_calls reliably.
- **Decision:** Agent prompts instruct the model to reply with only `{"tool":"<name>","arguments":{...}}` or `{"final":"<answer>"}`. Parser tolerates fenced/embedded JSON; plain prose is treated as final. Tool outputs are wrapped as untrusted user-role messages and truncated to 12k chars.
- **Consequences:** Works across models; weaker models may need prompt tuning. Native OpenAI tool_calls can be added as an additional parser branch later.

## DEC-013 — Control-token auth is mandatory on `/api/v1/*`
- **Date:** 2026-12-21
- **Status:** Accepted
- **Context:** Prior Rust core allowed unauthenticated loopback API access; `tools/qa/rust-core-e2e.ps1` and the desktop UI did not send credentials.
- **Decision:** `/health` remains public; every `/api/v1/*` route requires `Authorization: Bearer` or `X-MNA-Control-Key`. Browser requests with an `Origin` header must match `MNA_ALLOWED_ORIGINS` (defaults include localhost:1420 and Tauri origins).
- **Consequences:** Breaking change for existing scripts/UI until token support is added (tracked as T-020). Legacy Python 1234 unaffected.
