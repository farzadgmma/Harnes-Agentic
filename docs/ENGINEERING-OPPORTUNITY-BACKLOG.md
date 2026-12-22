# MNA Studio — Engineering Opportunity Backlog

Living register of original MNA Studio improvements beyond LM Studio / OpenCode parity. IDs are stable.

| ID | Opportunity | Evidence / problem | Proposed outcome | Status | Priority | Related |
|---|---|---|---|---|---|---|
| MNA-OPP-001 | Local control-plane authentication by default | Audit: Rust Core relied on loopback + CORS only; CORS is not auth | Per-install control token (env or generated file), constant-time comparison, `Authorization`/`X-MNA-Control-Key`, never returned by diagnostics | ACCEPTED (implementing) | P0 | MNA-SEC-001 |
| MNA-OPP-002 | Replayable append-only event ledger with SSE cursors | Polling only; reconnect loses position; no `Last-Event-ID` | Persist before broadcast; SSE `id` = event seq; `Last-Event-ID`/`after_seq` replay without re-executing side effects | ACCEPTED (implementing) | P0 | MNA-EVT-001 |
| MNA-OPP-003 | Argument-bound approval receipts | Approvals existed but no execution receipt or binding to actual executed args | Approval binds canonical args hash + scope + expiry + single-use; execution writes receipt with same hash; mismatch refuses | ACCEPTED (implementing) | P0 | MNA-SEC-002 |
| MNA-OPP-004 | Policy dry-run / explain endpoint | Users and agents cannot predict whether an action will ask/deny | `POST /api/v1/policy/evaluate` returns decision, matched rule, reason without executing | ACCEPTED | P1 | MNA-SEC-003 |
| MNA-OPP-005 | Control plane never owns the inference process | Historical risk of killing model process on restart | Runtime gateway is API-only; no process termination capability for unowned PIDs; tests assert 1235 PID stability | ACCEPTED | P0 | MNA-RT-001 |
| MNA-OPP-006 | Durable agent runner with persisted checkpoints | Recursive tool loops are fragile and unbounded | Explicit state machine persisted per step; step budget, approval pause/resume, crash recovery from checkpoint | ACCEPTED (implementing) | P0 | MNA-AGENT-001 |
| MNA-OPP-007 | Structured redacted diagnostics bundle | Support/debug requires logs but risks leaking secrets | Redacted diagnostics endpoint + local bundle export excluding tokens/keys/prompt bodies | ACCEPTED | P1 | MNA-OBS-001 |
| MNA-OPP-008 | Capability-gated load parameter result codes | "Accepted" flags are not proof of effect | Typed result: APPLIED / ACCEPTED_EFFECTIVE_UNKNOWN / UNSUPPORTED / IGNORED_WITH_REASON / FAILED with evidence source | ACCEPTED (design) | P1 | MNA-RT-002 |
| MNA-OPP-009 | Offline-first local model compatibility matrix | Claims of universal support are false | Tested tuple matrix OS×backend×runtime×architecture×format×quantization | DEFERRED | P2 | MNA-RT-003 |
| MNA-OPP-010 | Migration importer from Python JSON sessions to SQLite | Legacy data stranded after cutover | Idempotent importer with dry-run, counts, rollback backup | DEFERRED (until cutover approved) | P2 | MNA-DB-002 |
| MNA-OPP-011 | Multi-runtime adapter contract | Only llama.cpp OpenAI path verified | Adapter trait + capability registry; Ollama/generic OpenAI/MLX later | INVESTIGATE | P2 | MNA-RT-004 |
| MNA-OPP-012 | Worktree-isolated subagents | Parallel edits conflict | Subagent scheduler with own worktree, scope, budget, parent reconciliation | DEFERRED | P2 | MNA-AGENT-002 |
| MNA-OPP-013 | Bilingual (en-US/fa-IR) workbench with RTL | Legacy UI is partial | Translation catalogs, `dir` switching without state loss, mixed-direction handling | DEFERRED to M7 | P2 | MNA-UI-001 |
| MNA-OPP-014 | Portable storage roots with no silent C: fallback | User storage constraint | Configurable roots validated at startup; actionable error instead of fallback | ACCEPTED (config) | P1 | MNA-INST-001 |
| MNA-OPP-015 | Bounded shell tool with process identity | Process leaks / killing unrelated processes | Spawn owned child, timeout, output cap, kill only owned child, redact env secrets | ACCEPTED (implementing) | P0 | MNA-TOOL-002 |
| MNA-OPP-016 | Browser automation as isolated, origin-policy tool | Not covered by parity docs fully | Explicit origin allowlist, session isolation, approval for side-effecting actions | DEFERRED | P3 | MNA-TOOL-004 |
| MNA-OPP-017 | Model download integrity + atomic promotion | Partial downloads corrupt library | Temp location, validator/resume, checksum verify, atomic rename, persisted jobs | DONE | P2 | MNA-CAT-001 |
| MNA-OPP-018 | Context inspector with provenance | Token budgets opaque | Show assembled context segments, sources, hashes, budgets | DEFERRED | P2 | MNA-CTX-001 |
| MNA-OPP-019 | Backup/restore verification | Metadata-only backup exists | SQLite online backup + verify + documented restore drill | DEFERRED | P2 | MNA-DB-003 |
| MNA-OPP-020 | Clean single-command local start with health wait | Start scripts exist but no Rust core packaging | `Start-MNAStudio` waits for health, opens UI only after readiness, preserves inference PID | ACCEPTED (later) | P2 | MNA-INST-002 |

## Decision notes

- Items marked ACCEPTED (implementing) are being implemented in the current Rust core slice (see `TASK-BOARD.md`).
- Deferred items require explicit scheduling and have no partial placeholder claims.

## Status update — 2026-12-21

| ID | Updated status | Evidence |
|---|---|---|
| MNA-OPP-001 | VERIFIED (tests) | Auth middleware + integration test (401/403/200, header token); token redaction test |
| MNA-OPP-002 | VERIFIED (tests) | SSE replay/Last-Event-ID/job filter integration test; events persisted before broadcast |
| MNA-OPP-003 | VERIFIED (tests) | Approval hash binding, tamper rejection, replay rejection, single-use via receipts, receipts list |
| MNA-OPP-004 | VERIFIED (tests) | `/api/v1/policy/evaluate` allow/ask/deny/hard-deny integration test |
| MNA-OPP-005 | VERIFIED (design; prior measurement historical) | Rust core has no process management; PID 8656 was alive after M1–M5 tests but absent at final recheck; no restart attempted; shell hard-deny blocks Stop-Process/taskkill |
| MNA-OPP-006 | VERIFIED (tests) | Agent pause/resume, 13-step run, budget, expired-lease recovery with idempotent receipt |
| MNA-OPP-007 | VERIFIED (tests) | Redacted diagnostics endpoint; token absence asserted |
| MNA-OPP-008 | DESIGNED | Typed load results deferred with runtime lifecycle |
| MNA-OPP-014 | IMPLEMENTED (config) | `MNA_DATA_DIR` / `MNA_PROJECT_ROOT` fail-fast resolution; no C: fallback |
| MNA-OPP-015 | VERIFIED (tests) | Approved shell tool with timeout/output caps/exit code; destructive hard-deny test |
| MNA-OPP-009..013, 016, 018..020 | UNCHANGED | Deferred / later milestones |
| MNA-OPP-017 | VERIFIED (tests) | Loopback tests cover required-hash validation (missing/blank rejected), expected-hash success/mismatch cleanup, atomic promotion/catalog registration, pause/resume Range, redirect policy, invalid Content-Range rejection and stale-control cleanup. Configured check evidence `200dfd66-8be9-4136-bceb-768d911b1677`; release evidence `c3b8e769-403f-448a-8e9e-5b142a3bbbe9`. |
