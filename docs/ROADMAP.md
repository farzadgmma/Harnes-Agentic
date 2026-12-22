# MNA Studio Roadmap

This roadmap tracks implementation, not aspiration. A phase is complete only when its code, tests, documentation and runtime evidence exist.

## Product scope

MNA Studio is a Local AI Engineering Platform by شرکت مبتکران نیک افزار. Its scope includes:
- Model Studio and model/runtime lifecycle.
- Hardware discovery and resource planning.
- Project-aware agent workbench.
- Context engineering and persistent project memory.
- Durable multi-hour task execution.
- MCP/tool adapters, permissions and approvals.
- Workspace, artifact, terminal and browser integration.
- Observability, diagnostics, backup and extension platform.
- Optional future remote worker hosts and team administration.

## Canonical delivery order

The only authoritative release sequence is DELIVERY-MILESTONES.md, with detailed exit criteria in delivery/MILESTONES.md. The legacy roadmap phase numbers map as follows:

| Legacy roadmap phase | Canonical milestone | Rule |
|---|---|---|
| Phase 0 — Architecture and correctness | M0 and M1 | Baseline/governance first, then secure local core |
| Phase 1 — Studio-grade model lifecycle | M3 | Full Model Studio follows the usable Alpha harness |
| Phase 2 — Durable Agent Core | M2 | Durable job/event core is required for Live Agent Alpha |
| Phase 3 — Context and Knowledge Engine | M4 | Integrated Context Fabric after durable execution |
| Phase 4 — OpenCode-class Agent Workbench | M2 and M5 | minimal selector/stream/tool trace in M2; full Workbench in M5 |
| Phase 5 — Enterprise platform layer | M6 | packaging, lifecycle, governance and extended connectors |

The model/runtime selector, capability-based Effort control, streaming and minimal coding tool pack are M2 deliverables; they must not be deferred until the full M5 UI. See DELIVERY-MILESTONES.md for exact scope.

## Current baseline (2026-12-19)

### Verified
- FastAPI local control plane and vanilla browser UI.
- llama.cpp GGUF model discovery with sharded model grouping.
- llama.cpp runtime launch with core load parameters.
- Runtime settings expansion for GPU layers, device/split mode, fit, CPU MoE, KV cache, mmap/lazy mode, context, batching, RoPE, LoRA, metrics and slots.
- llama.cpp capability discovery via executable help and device listing.
- GGUF metadata reader for core architecture dimensions.
- Initial resource estimates with explicit heuristic warnings.
- Context budget planner for 8K and larger context windows.
- Complete-turn selection helper for context projection.
- Durable job state transition contract.
- SQLite WAL database schema v1 and migrations bootstrap helper.
- Platform adapter contracts for runtimes and tools.
- Historical baseline on 2026-12-19: 12 automated tests passed and compileall passed. This is not a current post-change test result; rerun evidence is recorded per implementation task.

### Not yet implemented end-to-end
- SQLite-backed repositories for all current JSON session/config data.
- Durable job worker, lease/heartbeat, persistent approvals and restart resume.
- Context Engine integrated into the actual Agent request pipeline.
- Model-specific tokenizer adapters and source-backed hierarchical compaction.
- Project-scoped memory and retrieval.
- Subagents and parallel orchestration.
- Streaming agent tokens and tool lifecycle events to the UI.
- Full Studio load wizard and resource planning experience.
- Runtime telemetry panels and effective-config comparison.
- React/TypeScript component architecture, accessible design system and UI E2E.
- Sandboxed execution, role-scoped permission management and signed installers.

## Phase 0 — Architecture and correctness (maps to M0–M1)

**Status: In progress**

- [x] Domain boundaries and target architecture documentation.
- [x] ADR-001 modular monolith decision.
- [x] ADR-002 canonical transcript/context projection decision.
- [x] ADR-003 durable job model decision.
- [x] ADR-004 capability-driven runtime resource model.
- [x] Runtime capabilities and device discovery foundation.
- [x] SQLite schema v1 foundation.
- [x] Context budget and job state primitives.
- [ ] Introduce versioned API routers and typed error contracts.
- [ ] Add migration rollback/backup and repository contract tests.
- [ ] Add architecture import-boundary checks.

**Definition of Done:** no new API writes data without a transaction boundary; schema upgrades are tested; runtime options are capability-checked; every displayed resource number has a source and confidence label.

## Phase 1 — Studio-grade model lifecycle (maps to M3)

**Status: Foundation started**

- [x] GGUF sharded model discovery.
- [x] Read core architecture metadata without reading model tensor payloads.
- [x] Discover installed llama.cpp server capabilities and devices.
- [x] Add resource estimate endpoint and key load-planning parameters.
- [ ] Validate real GGUF metadata across multiple model architectures and metadata versions.
- [ ] Implement adapter interface with llama.cpp implementation.
- [ ] Add LM Studio and Ollama adapters via their local APIs.
- [ ] Per-model profiles and global named profiles.
- [ ] Resource planner with confidence bands and hardware headroom.
- [ ] UI load wizard: Basic, Performance, Memory, Advanced.
- [ ] Actual versus requested setting comparison.
- [ ] Runtime memory, CPU, GPU and storage telemetry.
- [ ] Safe preflight warning and launch rollback on failed load.

**Definition of Done:** select model → inspect metadata → configure → estimate → load → show accepted/effective config → monitor → unload; all behavior is tested on at least two runtime adapters.

## Phase 2 — Durable Agent Core (pulled forward to M2)

**Status: Design and state primitives started**

- [x] Job state machine definition.
- [x] Relational schema for jobs, steps, events, leases, checkpoints and approvals.
- [ ] SQLite repositories and transaction boundaries.
- [ ] Durable job creation and worker claim.
- [ ] Heartbeats, worker lease expiry and restart recovery.
- [ ] Safe-boundary pause and cancellation.
- [ ] Persistent approval records bound to immutable tool arguments.
- [ ] Tool execution receipts, idempotency keys and reconciliation.
- [ ] SSE/WebSocket event stream and reconnect by job ID.
- [ ] Agent loop refactor from recursive requests to explicit state machine.
- [ ] Job concurrency limits and resource admission control.

**Definition of Done:** run an agent task, close the browser, restart the web process, reconnect by job ID, and continue without losing completed actions or replaying uncertain side effects.

## Phase 3 — Context and Knowledge Engine (maps to M4)

**Status: budget primitive started**

- [x] Context budget allocation by category.
- [x] Conservative UTF-8 token estimator with explicit confidence label.
- [x] Complete-turn selection helper.
- [x] Summary and memory storage tables.
- [ ] Exact tokenizer adapter registry.
- [ ] Prompt assembly with model-specific limits and output reservation.
- [ ] Hierarchical session and project compaction.
- [ ] Compaction provenance, versions and source event ranges.
- [ ] File/code retrieval with path and line-range provenance.
- [ ] Tool output artifact storage and adaptive truncation/summarization.
- [ ] Pinned context, project rules and durable memory browser.
- [ ] Context inspector with per-category token usage.
- [ ] 8K/16K/32K stress and regression suite.

**Definition of Done:** repeated multi-hour project sessions on an 8K model never intentionally exceed the prompt budget; compacted work remains auditable; critical constraints, pending approvals, active goal, paths and next steps survive compaction tests.

## Phase 4 — OpenCode-class Agent Workbench (M2 thin slice; full scope M5)

- [ ] Project-centric session model and instructions.
- [ ] Plan/task tree and live progress timeline.
- [ ] Streaming chat and structured reasoning/tool-call timeline.
- [ ] File explorer, code viewer, diff and patch review.
- [ ] Integrated terminal and process supervisor.
- [ ] Subagent lifecycle with scoped tools, model and context budgets.
- [ ] Concurrent task orchestration and dependency graph.
- [ ] Recoverable browser and terminal tasks.
- [ ] Persistent run history and reproducible diagnostics.
- [ ] UI E2E, keyboard access, responsive layouts and accessibility review.

**Definition of Done:** the user can assign a repository task, observe planning and tool actions, approve risky actions, inspect diffs, pause/resume, and recover after app restart.

## Phase 5 — Enterprise platform layer (maps to M6)

- [ ] Extension SDK and versioned manifest schema.
- [ ] Plugin install/upgrade/rollback lifecycle.
- [ ] Runtime and tool adapter certification suite.
- [ ] Authenticated remote worker hosts.
- [ ] Policy profiles and role-based access.
- [ ] Audit export and diagnostics bundle.
- [ ] Backup/restore and retention controls.
- [ ] Signed Windows/Linux installers and update channel.
- [ ] Optional team deployment backed by PostgreSQL/object storage.

**Definition of Done:** install on a clean second machine from the repository, bootstrap with one command, select a model and runtime profile, import MCP extensions, restore a project backup, and run a secured agent job with a complete audit trail.

## Engineering rules

1. Keep one source of truth per domain.
2. Do not couple the UI directly to llama.cpp command-line flags; map platform load intent through adapters.
3. No synthetic percentage for SSD offload. Distinguish VRAM, host RAM, mapped file/page cache and swap.
4. Never compact by deleting canonical history.
5. Never retry a non-idempotent tool with uncertain completion without reconciliation.
6. Never hide unsupported runtime settings; show the reason.
7. Never say a job is durable until restart recovery tests pass.
8. Never say OpenCode parity is achieved until functional parity is demonstrated with E2E evidence.
9. Keep all machine-specific caches and generated data under the configurable data root.
10. Run tests and inspect git diff before commit or push.
