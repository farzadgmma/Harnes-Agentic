# OpenCode Full Feature Matrix (Agent Workbench)

Status values: NOT_STARTED / DESIGNED / IN_PROGRESS / IMPLEMENTED / INTEGRATION_TESTED / VERIFIED / BLOCKED / NOT_APPLICABLE.
Scope: REQUIRED / EQUIVALENT_DIFFERENT_DESIGN / PLATFORM_SPECIFIC / OPTIONAL_EXTENSION / DEFERRED / NOT_APPLICABLE / BLOCKED.

Baseline: Python agent (`app/agent.py`) with MCP tool approvals; Rust core slice (sessions/events/jobs/approvals, no tools/worker/agent loop).

| ID | Feature | Scope | Status | Evidence / gap | Target |
|---|---|---|---|---|---|
| OC-001 | Desktop app surface (Tauri 2) | REQUIRED | IN_PROGRESS | `desktop/` builds (`--no-bundle`); not wired to Rust core | M7/M8 |
| OC-002 | Web UI surface | REQUIRED | IMPLEMENTED (legacy) | `static/` served by Python 1234 | M7 |
| OC-003 | TUI surface | OPTIONAL_EXTENSION | DEFERRED | — | Post-v1 |
| OC-004 | CLI surface | REQUIRED | NOT_STARTED | — | M8 |
| OC-005 | HTTP API + SSE | REQUIRED | IN_PROGRESS | Rust core REST routes; SSE missing | M1 |
| OC-006 | SDK / automation surface | OPTIONAL_EXTENSION | NOT_STARTED | — | M8 |
| OC-007 | ACP (agent client protocol) | OPTIONAL_EXTENSION | DEFERRED | — | Post-v1 |
| OC-008 | Background/mini mode | OPTIONAL_EXTENSION | DEFERRED | — | Post-v1 |
| OC-009 | Project/workspace model with roots | REQUIRED | DESIGNED | Policy needs project root confinement | M3 |
| OC-010 | `AGENTS.md` instruction loading with nested precedence | REQUIRED | NOT_STARTED | — | M4 |
| OC-011 | Workspace trust model | REQUIRED | DESIGNED | Part of policy engine | M3 |
| OC-012 | Durable sessions with persisted events | REQUIRED | IMPLEMENTED | Rust `sessions`/`events` tables, 4 tests | M1 |
| OC-013 | Session branching/forking | REQUIRED | NOT_STARTED | — | M4 |
| OC-014 | Queued prompts and steering | REQUIRED | NOT_STARTED | — | M4 |
| OC-015 | Reconnect from sequence number | REQUIRED | NOT_STARTED | SSE replay planned M1 | M1 |
| OC-016 | Session titles (auto/manual) | REQUIRED | IMPLEMENTED (manual title) | `create_session` title; no auto-title | M4 |
| OC-017 | Agent profiles + orchestrator state machine | REQUIRED | DESIGNED | Persisted state machine planned | M4 |
| OC-018 | Subagents with isolated context | REQUIRED | NOT_STARTED | MNA-OPP-012 | M6 |
| OC-019 | Subagent worktree isolation | REQUIRED | NOT_STARTED | — | M6 |
| OC-020 | Durable jobs table + transitions | REQUIRED | IMPLEMENTED | `jobs` + restricted transitions + version conflict | M2 |
| OC-021 | Durable worker loop with leases | REQUIRED | NOT_STARTED | Planned M2 | M2 |
| OC-022 | Heartbeat + stale lease reclaim | REQUIRED | NOT_STARTED | Planned M2 | M2 |
| OC-023 | Checkpoints and crash recovery | REQUIRED | NOT_STARTED | Planned M2 | M2 |
| OC-024 | Admission control / concurrency limits | REQUIRED | NOT_STARTED | — | M2 |
| OC-025 | Idempotency keys / reconciliation for uncertain side effects | REQUIRED | DESIGNED | Receipts M3; reconcile M2 | M2/M3 |
| OC-026 | Bounded retries with backoff | REQUIRED | NOT_STARTED | — | M2 |
| OC-027 | File tools: read/list/glob/grep | REQUIRED | NOT_STARTED | Planned M3 | M3 |
| OC-028 | File tools: write/edit/patch (with diff) | REQUIRED | NOT_STARTED | Planned M3 | M3 |
| OC-029 | File tools: copy/move/delete (guarded) | REQUIRED | NOT_STARTED | Delete requires policy ASK | M3 |
| OC-030 | Shell tool PowerShell/cmd/bash with streaming/cancel/limits | REQUIRED | NOT_STARTED | MNA-OPP-015 planned M3 | M3 |
| OC-031 | Git tools (status/diff/log/branch) | REQUIRED | NOT_STARTED | Planned M3 | M3 |
| OC-032 | Git worktree/snapshot/undo/redo | REQUIRED | NOT_STARTED | — | M6 |
| OC-033 | Web fetch/search tool | REQUIRED | NOT_STARTED | Deferred pending egress policy | M6 |
| OC-034 | Browser automation tool | REQUIRED | NOT_STARTED | MNA-OPP-016 | M6 |
| OC-035 | Ask/question tool | REQUIRED | NOT_STARTED | — | M4 |
| OC-036 | Skill tool + `SKILL.md` discovery | REQUIRED | NOT_STARTED | — | M6 |
| OC-037 | Subagent tool | REQUIRED | NOT_STARTED | — | M6 |
| OC-038 | Session/artifact tools | OPTIONAL_EXTENSION | NOT_STARTED | — | M6 |
| OC-039 | Attachments | REQUIRED | NOT_STARTED | — | M6 |
| OC-040 | Context assembly with budgets | REQUIRED | DESIGNED | `docs/VIRTUAL-CONTEXT-ARCHITECTURE.md` | M4 |
| OC-041 | Canonical transcript preserved across compaction | REQUIRED | DESIGNED | Non-negotiable rule | M4 |
| OC-042 | Compaction with stale-summary invalidation | REQUIRED | NOT_STARTED | — | M4 |
| OC-043 | Context inspector / provenance | OPTIONAL_EXTENSION | DEFERRED | MNA-OPP-018 | Post-M4 |
| OC-044 | Tokenizer registry / token accounting | REQUIRED | NOT_STARTED | Use usage from runtime first | M4 |
| OC-045 | MCP stdio client with lifecycle | REQUIRED | IMPLEMENTED (Python) | `app/mcp_manager.py` | Port M3+ |
| OC-046 | MCP HTTP transport + OAuth | REQUIRED | NOT_STARTED | — | M6 |
| OC-047 | MCP tools/resources/prompts + permissions + diagnostics | REQUIRED | IN_PROGRESS (Python tools) | Resources/prompts not verified | M3/M6 |
| OC-048 | Skills (`SKILL.md`) | REQUIRED | NOT_STARTED | — | M6 |
| OC-049 | Commands (slash/custom) | REQUIRED | NOT_STARTED | — | M6 |
| OC-050 | Plugins | REQUIRED | NOT_STARTED | — | M6 |
| OC-051 | Permission engine ordered ALLOW/ASK/DENY, default-deny | REQUIRED | NOT_STARTED | Python has per-call approval only | M3 |
| OC-052 | Hard-deny rules immutable by agent | REQUIRED | DESIGNED | Policy engine M3 | M3 |
| OC-053 | Immutable approval binding (args hash, expiry, single-use) | REQUIRED | IMPLEMENTED | Rust `approvals` table + decide checks; tested | M3 |
| OC-054 | Server-side enforcement | REQUIRED | DESIGNED | Rust core M3 | M3 |
| OC-055 | Audit log + redaction | REQUIRED | DESIGNED | Events + redacted diagnostics | M1/M3 |
| OC-056 | Prompt-injection resistance (tool output treated as untrusted) | REQUIRED | DESIGNED | Documented in system prompt + tool wrapper | M3/M4 |
| OC-057 | Providers/model routing capability-gated | REQUIRED | DESIGNED | Runtime gateway adapter | M4/M6 |
| OC-058 | Streaming execution trace UI | REQUIRED | NOT_STARTED | SSE events M1 + UI M7 | M7 |
| OC-059 | Command palette / keybindings / themes | OPTIONAL_EXTENSION | NOT_STARTED | — | M7 |
| OC-060 | Config layering (global/project/env) | REQUIRED | DESIGNED | `MNA_*` env only currently | M2 |
| OC-061 | File watchers/formatters/references | OPTIONAL_EXTENSION | DEFERRED | — | Post-v1 |
| OC-062 | Automation/cron triggers | OPTIONAL_EXTENSION | DEFERRED | — | Post-v1 |
| OC-063 | No unbounded recursive tool loop (step budget) | REQUIRED | NOT_STARTED | Agent runner M4 | M4 |
| OC-064 | No duplicate side effects after crash/restart | REQUIRED | DESIGNED | Checkpoints + receipts + reconciliation | M2/M3 |
| OC-065 | Acceptance scenario >12 tool interactions + restart | REQUIRED | NOT_STARTED | Integration test planned M4 | M4 |
| OC-066 | Bilingual UI en-US/fa-IR RTL | REQUIRED | NOT_STARTED | — | M7 |
| OC-067 | Onboarding / local model first-run | REQUIRED | IN_PROGRESS (legacy) | Python UI has flow | M7 |
