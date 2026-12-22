---
title: "MNA Studio — Requirements and Traceability"
doc_id: DOC-REQUIREMENTS
doc_type: delivery
status: Active
owner: "شرکت مبتکران نیک افزار"
lang: fa
version: 1.0.0
last_reviewed: 2026-12-19
generated: true
generator: tools/docs/render.py
---

# MNA Studio — Requirements and Traceability
> Generated from `tools/docs/data_reqs.py` and `tools/docs/data_tasks.py`. Do not edit generated tables manually.
**تعداد:** 90 نیازمندی؛ Must=47، Should=39، Could=4.
## قواعد
- هر requirement یک شناسه پایدار، منبع و روش verification دارد.
- `Must/Should/Could` اولویت محصول است؛ P0/P1/P2 اولویت اجرای task است و این دو یک مفهوم نیستند.
- هیچ requirement با بسته‌شدن تسک بدون evidence satisfied نمی‌شود.
- وضعیت هر task فقط در Issue tracker ثبت می‌شود؛ این سند وضعیت اجرایی را cache نمی‌کند.

## Model Studio

| ID | Priority | Requirement | Source | Verification | Tasks |
|---|---|---|---|---|---|
| `REQ-MDL-01` | Must | The system shall discover local GGUF models, group sharded files into one logical model and detect incomplete shards, duplicate identities and inaccessible paths without loading model weights. | PLATFORM-ARCHITECTURE §6.1; MODEL-STUDIO-TECHNICAL §2 | Test | `MNA-MDL-003` |
| `REQ-MDL-02` | Must | Model metadata (architecture, layer count, dimensions, KV heads, expert metadata, quantization) shall be read without reading tensor payloads; unreadable or missing metadata shall be reported as unknown, never guessed. | ROADMAP Phase 1; PLATFORM-ARCHITECTURE §6.1 | Test | `MNA-MDL-002` |
| `REQ-MDL-03` | Must | Every requested runtime setting shall be resolved to exactly one of applied, accepted, capped, unsupported, ignored or failed, with an explanation and the requested and effective values when observable. | ADR-004; PLATFORM-ARCHITECTURE §6.2; VIRTUAL-CONTEXT-ARCHITECTURE §2 | Test | `MNA-MDL-005` |
| `REQ-MDL-04` | Must | Load options shall be offered only when the installed engine's discovered capabilities support them; unsupported options shall be displayed disabled with the reason. | ADR-004; MODEL-STUDIO-TECHNICAL §6 | Test | `MNA-MDL-001`, `MNA-MDL-006` |
| `REQ-MDL-05` | Must | Resource estimates shall state assumptions, confidence and warnings and shall keep VRAM, host RAM, mmap/page cache, storage and pagefile distinct; no control shall present SSD as a percentage of model weights. | ADR-004; MODEL-STUDIO-TECHNICAL §3, §5 | Inspection | `MNA-MDL-004`, `MNA-MDL-011`, `MNA-MDL-012` |
| `REQ-MDL-06` | Should | A failed load shall produce a typed diagnostic naming the rejected argument or resource constraint, and a preflight check shall run before launch with rollback on failure. | MODEL-STUDIO-TECHNICAL §2; ROADMAP Phase 1 | Test | `MNA-MDL-009` |
| `REQ-MDL-07` | Should | Profiles (global, per-model, per-engine, per-hardware, per-task) shall store normalized load intent and shall be re-validated against current hardware and engine capabilities before launch. | MODEL-STUDIO-TECHNICAL §7 | Test | `MNA-MDL-007` |
| `REQ-MDL-08` | Should | Runtime telemetry shall report process RSS/private bytes, observable device memory and paging pressure; metrics that are not available shall be reported as unavailable, never as zero or a synthetic percentage. | EXECUTION-PLAN §20; CH-09 | Test | `MNA-CHAT-009`, `MNA-MDL-008` |
| `REQ-MDL-09` | Could | Adapters for LM Studio, Ollama and generic OpenAI-compatible endpoints shall implement the same runtime-adapter contract as llama.cpp. | ROADMAP Phase 1; PLATFORM-ARCHITECTURE §6.2 | Test | `MNA-MDL-010` |
| `REQ-MDL-10` | Should | A control-plane restart shall not unload an active model runtime; model status shall be shown independently from API status. | CH-11 | Test | `MNA-CHAT-011` |

## Chat and Harness

| ID | Priority | Requirement | Source | Verification | Tasks |
|---|---|---|---|---|---|
| `REQ-CHAT-01` | Must | Each session shall persist its selected model and runtime; a turn whose model or runtime cannot be resolved shall be rejected with a typed error. | CH-01; CHAT-STREAMING §5.1 | Test | `MNA-BASE-006`, `MNA-CHAT-001` |
| `REQ-CHAT-02` | Must | Assistant output shall stream to the UI as token deltas; stopping a generation shall cancel only the inference request and never terminate the runtime process. | CH-08, CH-09; CHAT-STREAMING §7 | Test | `MNA-CHAT-003`, `MNA-CHAT-008`, `MNA-CHAT-009` |
| `REQ-CHAT-03` | Must | A turn shall continue through model → tool → result → model cycles until a valid stop condition, a step/time budget limit or a required approval; a response containing tool calls is not the end of a turn. | CHAT-STREAMING §3.1 | Test | `MNA-CHAT-005`, `MNA-CHAT-007`, `MNA-CHAT-012` |
| `REQ-CHAT-04` | Must | The UI shall show a live activity timeline (tool request, approval, command, stdout/stderr, exit code, result) that is separate from the assistant message and keeps a correlation ID per tool call. | CH-10 | Demonstration | `MNA-CHAT-010`, `MNA-EVT-004` |
| `REQ-CHAT-05` | Must | Raw hidden reasoning, internal prompts and secrets shall never be emitted to the UI, logs or events; progress text shall be labelled with its source (harness-generated or model-provided summary). | CH-10; CHAT-STREAMING §8 | Test | `MNA-CHAT-010` |
| `REQ-CHAT-06` | Must | Reasoning-effort and thinking controls shall be shown only when the selected model/adapter reports support, with real minimum, maximum and default values; requested and effective values shall be stored in the trace. | CH-02 | Test | `MNA-CHAT-002` |
| `REQ-CHAT-07` | Should | Runtime load shall be shown as explicit lifecycle states; a numeric percentage shall be shown only if the engine reports one; Ready shall be declared only after a real health and identity check. | CH-11 | Test | `MNA-CHAT-011` |
| `REQ-CHAT-08` | Should | Harness modes (Chat, Ask, Plan, Build, Debug, Review) shall be bound to policy; read-only modes shall neither advertise nor execute write-capable tools. | CH-04 | Test | `MNA-CHAT-004` |

## Durable Jobs

| ID | Priority | Requirement | Source | Verification | Tasks |
|---|---|---|---|---|---|
| `REQ-JOB-01` | Must | Long-running work shall be a durable Job with a stable ID, independent of the browser connection and of any single HTTP request. | ADR-003 | Test | `MNA-CHAT-007`, `MNA-JOB-001`, `MNA-JOB-002` |
| `REQ-JOB-02` | Must | A state change and its event shall be persisted in one transaction with a monotonic per-job sequence, and important events shall be persisted before they are broadcast. | CHAT-STREAMING §4.4; PLATFORM-ARCHITECTURE §6.6 | Test | `MNA-EVT-001`, `MNA-EVT-003` |
| `REQ-JOB-03` | Must | After a process restart, expired worker leases shall be reconciled and affected jobs shall become recoverable without losing completed actions. | ADR-003; ROADMAP Phase 2 DoD | Test | `MNA-JOB-003`, `MNA-JOB-006` |
| `REQ-JOB-04` | Must | A non-idempotent tool execution whose completion is unknown shall be reconciled against observed state before any retry; it shall never be blindly replayed. | ADR-003; ALGORITHM-REFERENCE §6 | Test | `MNA-JOB-005` |
| `REQ-JOB-05` | Must | Pause and cancel shall take effect at safe boundaries, and a browser disconnect shall not cancel or pause a job. | ALGORITHM-REFERENCE §6; CHAT-STREAMING §7 | Test | `MNA-JOB-004` |
| `REQ-JOB-06` | Must | A client shall be able to resume an event stream with Last-Event-ID without losing events; replay shall be idempotent and shall not re-execute side effects; duplicates shall be removable by event_id. | CH-08; CHAT-STREAMING §4.4 | Test | `MNA-CHAT-008`, `MNA-EVT-002`, `MNA-EVT-004` |
| `REQ-JOB-07` | Should | The system shall enforce job concurrency limits and resource-aware admission control. | ROADMAP Phase 2 | Test | `MNA-JOB-007` |
| `REQ-JOB-08` | Should | Duplicate submission of the same turn shall be neutralized with an idempotency key. | CH-07 | Test | `MNA-JOB-009` |

## Context Fabric

| ID | Priority | Requirement | Source | Verification | Tasks |
|---|---|---|---|---|---|
| `REQ-CTX-01` | Must | Compaction shall never delete the canonical transcript or artifacts; it shall produce derived, versioned summaries that record source range, file hashes, policy version, model/tokenizer and validation result. | ADR-002; AGENT-RUNTIME-AND-MEMORY §6 | Test | `MNA-CTX-005` |
| `REQ-CTX-02` | Must | Every prompt shall be built against the effective context capability and shall not intentionally exceed its budget; protected content (system/security policy, explicit user constraints, current request, pending approval state) shall never be dropped, and if it alone exceeds the budget the request shall fail with a visible diagnostic. | ALGORITHM-REFERENCE §2; VIRTUAL-CONTEXT-ARCHITECTURE §5 | Test | `MNA-CTX-002` |
| `REQ-CTX-03` | Must | Token counts shall be labelled by source (exact tokenizer, provider usage, family adapter, conservative estimate); an estimate shall never be presented as exact. | ADR-002; PLATFORM-ARCHITECTURE §7.2 | Test | `MNA-CTX-001` |
| `REQ-CTX-04` | Must | Retrieved evidence shall carry source path, line range and content hash; summaries and indexes shall be invalidated when their sources change. | ALGORITHM-REFERENCE §3; AGENT-RUNTIME-AND-MEMORY §6 | Test | `MNA-CTX-003`, `MNA-CTX-004`, `MNA-CTX-010` |
| `REQ-CTX-05` | Must | Compaction shall preserve the active goal, user constraints, pending approvals, modified paths and hashes, test results, next action and tool-call/result pairs, and shall fail closed on an empty or invalid summary. | PLATFORM-ARCHITECTURE §7.3; AGENT-RUNTIME-AND-MEMORY §6 | Test | `MNA-CTX-005` |
| `REQ-CTX-06` | Should | A context inspector shall show per-category token usage, and the project corpus size shall be displayed separately from the model context window. | AGENT-RUNTIME-AND-MEMORY §4; VIRTUAL-CONTEXT-ARCHITECTURE §9 | Demonstration | `MNA-CTX-008` |
| `REQ-CTX-07` | Should | Memory planes (working, episodic, semantic, procedural, decision, constraint, artifact) shall be independently searchable and governed, each item carrying provenance. | AGENT-RUNTIME-AND-MEMORY §3 | Test | `MNA-CTX-007` |
| `REQ-CTX-08` | Should | Large tool output and logs shall be stored as artifacts; the prompt shall receive a bounded preview and an artifact reference. | PLATFORM-ARCHITECTURE §7.3 | Test | `MNA-ARC-009`, `MNA-CTX-006`, `MNA-EVT-006` |
| `REQ-CTX-09` | Should | A stress and regression suite for 8K, 16K and 32K windows shall prove that multi-hour sessions on an 8K model never intentionally exceed the prompt budget. | ROADMAP Phase 3 DoD | Test | `MNA-CTX-009` |

## Agent Orchestration

| ID | Priority | Requirement | Source | Verification | Tasks |
|---|---|---|---|---|---|
| `REQ-AGT-01` | Must | The agent loop shall be an explicit persisted state machine with maximum step and time budgets, not recursive in-memory calls. | PLATFORM-ARCHITECTURE §6.4; ALGORITHM-REFERENCE §6 | Test | `MNA-AGT-005`, `MNA-CHAT-007` |
| `REQ-AGT-02` | Should | The agent shall produce a plan/task graph with acceptance criteria and shall expose live progress. | ROADMAP Phase 4; EXECUTION-PLAN §10.2 | Demonstration | `MNA-AGT-001` |
| `REQ-AGT-03` | Should | Subagents shall receive bounded task contracts (scope, allowed tools, budgets, deadline, output schema) and shall not be able to elevate their own permissions. | AGENT-RUNTIME-AND-MEMORY §9 | Test | `MNA-AGT-002` |
| `REQ-AGT-04` | Should | Concurrent source edits shall use separate worktrees or explicit file ownership. | AGENT-RUNTIME-AND-MEMORY §9 | Test | `MNA-AGT-004` |
| `REQ-AGT-05` | Should | Before declaring completion the agent shall verify results against acceptance criteria, diffs and test output. | CHAT-STREAMING §3.1; EXECUTION-PLAN §10.4 | Test | `MNA-AGT-003` |

## Tools and MCP

| ID | Priority | Requirement | Source | Verification | Tasks |
|---|---|---|---|---|---|
| `REQ-TOOL-01` | Must | Each MCP server shall have an independently supervised lifecycle with startup timeout, health check, stderr capture and bounded retry; its state shall be shown truthfully in the UI. | EXECUTION-PLAN §6.3, P0-05 | Test | `MNA-TOOL-003`, `MNA-TOOL-004`, `MNA-TOOL-005` |
| `REQ-TOOL-02` | Must | Tool arguments shall be validated against the tool schema before execution; tool availability, authorization and approval shall be separate concerns. | AGENT-RUNTIME-AND-MEMORY §8 | Test | `MNA-TOOL-001`, `MNA-TOOL-006` |
| `REQ-TOOL-03` | Should | Terminal, process-control, filesystem-write, network, browser and administration scopes shall be independently configurable, and every execution shall have time, output-size and process-tree limits. | PLATFORM-ARCHITECTURE §13; EXECUTION-PLAN §6.2 | Test | `MNA-TOOL-007`, `MNA-TOOL-008` |
| `REQ-TOOL-04` | Should | Tool schemas shall be selected per task and loaded lazily so that connected tools do not exhaust the context budget. | CREATIVE-ENGINEERING-ECOSYSTEM §3.3 | Test | `MNA-TOOL-009` |
| `REQ-TOOL-05` | Must | The initial engineering pack shall provide project-scoped filesystem read/write, Windows terminal execution, Git status/diff and bounded build/test runners, all through policy-checked tools with receipts and evidence. | EXECUTION-PLAN §6, §10; CREATIVE-ENGINEERING-ECOSYSTEM §4 | Test | `MNA-TOOL-010`, `MNA-TOOL-011`, `MNA-TOOL-012`, `MNA-TOOL-013` |

## Security

| ID | Priority | Requirement | Source | Verification | Tasks |
|---|---|---|---|---|---|
| `REQ-SEC-01` | Must | The HTTP listener shall bind to loopback by default and shall refuse a non-loopback bind unless authentication is enabled. | SECURITY; PLATFORM-ARCHITECTURE §13 | Test | `MNA-SEC-002`, `MNA-SEC-009` |
| `REQ-SEC-02` | Must | State-changing requests shall validate Host and Origin and shall be protected against CSRF and DNS-rebinding. | PLATFORM-ARCHITECTURE §13 | Test | `MNA-SEC-001` |
| `REQ-SEC-03` | Must | An approval shall be bound to the exact server, tool, canonical argument hash, scope, session, turn and expiry, shall be single-use, and shall be invalidated by any change of arguments. | CHAT-STREAMING §8; EXECUTION-PLAN §2 | Test | `MNA-JOB-005`, `MNA-QA-003`, `MNA-SEC-007`, `MNA-TOOL-002` |
| `REQ-SEC-04` | Must | Automatic approval shall never rely solely on server-supplied tool annotations. | SECURITY (Limitations: annotations are hints, not proof) | Test | `MNA-SEC-003` |
| `REQ-SEC-05` | Must | Secrets shall be redacted from API responses, logs, events, prompts and diagnostic exports. | PLATFORM-ARCHITECTURE §11, §13 | Test | `MNA-SEC-004` |
| `REQ-SEC-06` | Must | Workspace paths shall be resolved and validated; path traversal and symlink escapes shall be blocked. | PLATFORM-ARCHITECTURE §13 | Test | `MNA-QA-003`, `MNA-SEC-005` |
| `REQ-SEC-07` | Must | Tool output, file content and model output shall be treated as untrusted data and shall not be able to change policy or trigger a tool without the normal approval path. | CHAT-STREAMING §8 | Test | `MNA-SEC-006`, `MNA-SEC-009` |
| `REQ-SEC-08` | Should | Policy changes, approval decisions, extension installs and runtime lifecycle events shall be recorded in an append-only, tamper-evident audit log. | PLATFORM-ARCHITECTURE §13; SECURITY | Test | `MNA-SEC-008` |
| `REQ-SEC-09` | Should | Each release shall include a dependency and license scan and an SBOM. | PRODUCT-EXECUTION-SPEC §10.2 | Inspection | `MNA-SEC-010` |
| `REQ-SEC-10` | Could | Before unrestricted shell, filesystem, browser or network access is enabled, tool execution shall run under OS-level isolation. | SECURITY | Analysis | `MNA-SEC-011` |

## Operations

| ID | Priority | Requirement | Source | Verification | Tasks |
|---|---|---|---|---|---|
| `REQ-OPS-01` | Must | Data, cache, temp, log and artifact roots shall be configurable, shall not default silently to drive C:, and free space shall be checked before heavy operations. | EXECUTION-PLAN §2; PLATFORM-ARCHITECTURE §11 | Test | `MNA-ARC-009`, `MNA-OPS-007` |
| `REQ-OPS-02` | Must | Database backups shall use the SQLite online backup mechanism (never a raw copy of a live WAL database) and every backup procedure shall be proven by a verified restore. | PLATFORM-ARCHITECTURE §11; EXECUTION-PLAN §4.2 | Test | `MNA-BASE-002`, `MNA-OPS-004` |
| `REQ-OPS-03` | Should | A `doctor` command shall collect version, listener, runtime, hardware, storage, MCP, schema and recent-failure diagnostics into a redacted, exportable report. | PRODUCT-EXECUTION-SPEC §10.3 | Test | `MNA-OPS-002` |
| `REQ-OPS-04` | Should | A clean Windows machine shall be installable with one documented command, and a second machine shall be able to restore a project backup. | PRODUCT-EXECUTION-SPEC §9; ROADMAP Phase 5 DoD | Demonstration | `MNA-OPS-003`, `MNA-REL-004` |
| `REQ-OPS-05` | Should | Updates shall be safe and reversible (rollback). | PRODUCT-EXECUTION-SPEC §10.2 | Test | `MNA-OPS-005` |
| `REQ-OPS-06` | Should | Every request, tool call, approval, compaction, job transition and runtime lifecycle event shall carry a trace ID; logs shall be structured and redacted. | PLATFORM-ARCHITECTURE §2 | Test | `MNA-EVT-005`, `MNA-OPS-006` |

## Architecture and API

| ID | Priority | Requirement | Source | Verification | Tasks |
|---|---|---|---|---|---|
| `REQ-ARC-01` | Must | New API surface shall be versioned under /api/v1; legacy routes shall remain during a migration window with explicit deprecation signalling. | PLATFORM-ARCHITECTURE §10; EXECUTION-PLAN §21 | Test | `MNA-ARC-001`, `MNA-ARC-003` |
| `REQ-ARC-02` | Must | All endpoints shall return errors through one typed error contract with stable machine-readable codes. | ROADMAP Phase 0 | Test | `MNA-ARC-002` |
| `REQ-ARC-03` | Must | No API shall write data without a transaction boundary; schema upgrades shall be tested including backup and rollback. | ROADMAP Phase 0 DoD | Test | `MNA-ARC-004`, `MNA-ARC-006`, `MNA-ARC-007`, `MNA-ARC-008` |
| `REQ-ARC-04` | Should | Domain import boundaries shall be enforced automatically in CI. | ROADMAP Phase 0; ADR-001 | Test | `MNA-ARC-005` |
| `REQ-ARC-05` | Must | The running API shall report its build identity (version, commit, schema version) so that a mismatch between running process and source is detectable. | EXECUTION-PLAN §3, P0-02 | Test | `MNA-BASE-001`, `MNA-BASE-004`, `MNA-BASE-005` |

## Documentation

| ID | Priority | Requirement | Source | Verification | Tasks |
|---|---|---|---|---|---|
| `REQ-DOC-01` | Must | Every document shall carry machine-readable metadata and a lifecycle status, and no feature shall be described as operational unless its maturity label is `verified` with linked evidence. | EXECUTION-PLAN §3.2; PRODUCT-EXECUTION-SPEC §12 | Inspection | `MNA-DOC-001`, `MNA-DOC-002`, `MNA-DOC-003`, `MNA-DOC-004`, `MNA-DOC-005`, `MNA-DOC-006`, `MNA-DOC-007`, `MNA-DOC-008`, `MNA-DOC-009`, `MNA-DOC-010` |

## Quality

| ID | Priority | Requirement | Source | Verification | Tasks |
|---|---|---|---|---|---|
| `REQ-QA-01` | Must | Every task shall close with evidence (command, exit code, logs or screenshots) and an honest status; unavailable evidence means the task is not verified. | EXECUTION-PLAN §17 | Inspection | `MNA-BASE-001`, `MNA-BASE-003`, `MNA-BASE-006`, `MNA-BASE-007`, `MNA-CHAT-012`, `MNA-DOC-003`, `MNA-OPS-001`, `MNA-QA-001`, `MNA-QA-005`, `MNA-REL-003` |
| `REQ-QA-02` | Must | Every supported runtime adapter and engine version shall pass the shared adapter contract test suite. | ADR-004; ROADMAP Phase 1 DoD | Test | `MNA-MDL-001`, `MNA-QA-002` |

## User Interface

| ID | Priority | Requirement | Source | Verification | Tasks |
|---|---|---|---|---|---|
| `REQ-UI-01` | Should | The UI shall have end-to-end tests and screenshot acceptance at 1920×1080 and smaller viewports, with keyboard access to core flows. | CH-06; ROADMAP Phase 4 | Test | `MNA-CHAT-006`, `MNA-UI-001`, `MNA-UI-003`, `MNA-UI-004`, `MNA-UI-005`, `MNA-UI-006`, `MNA-UI-007` |
| `REQ-UI-02` | Should | No important setting shall be configurable only through a raw JSON file. | CH-06 | Inspection | `MNA-BASE-007`, `MNA-CHAT-006`, `MNA-MDL-006` |
| `REQ-UI-03` | Should | Chat and agent surfaces shall infer text direction per message and composer input, render Persian/Arabic content right-to-left and preserve Latin identifiers, code and structured arguments as left-to-right. | CH-12; UI RTL QA | Test | `MNA-UI-008` |

## Creative Engineering

| ID | Priority | Requirement | Source | Verification | Tasks |
|---|---|---|---|---|---|
| `REQ-CE-01` | Could | Each creative or engineering integration shall have a manifest and shall be certified (version, capabilities, permissions, smoke test, failure behaviour, evidence) before it is labelled supported. | CREATIVE-ENGINEERING-ECOSYSTEM §10; EXECUTION-PLAN §27 | Test | `MNA-CE-000`, `MNA-CE-001`, `MNA-CE-002`, `MNA-CE-003`, `MNA-CE-004`, `MNA-CE-005`, `MNA-CE-006`, `MNA-CE-007`, `MNA-CE-008`, `MNA-CE-009`, `MNA-CE-010`, `MNA-CE-011`, `MNA-CE-012`, `MNA-CE-013`, `MNA-CE-014`, `MNA-CE-015`, `MNA-CE-016`, `MNA-CE-017` |
| `REQ-CE-02` | Should | A certified Blender vertical slice shall support application/version discovery, read-only scene inspection, typed reversible edits, explicit approval for arbitrary scripting, save-copy/undo and render artifact verification. | CREATIVE-ENGINEERING-ECOSYSTEM §5.1; EXECUTION-PLAN §27 | Demonstration | `MNA-CE-002` |
| `REQ-CE-03` | Could | Adobe video, compositing, audio, game-engine and advanced DCC connectors shall be delivered as optional, version-pinned and independently certified integration packs. | CREATIVE-ENGINEERING-ECOSYSTEM §§5–6, 10 | Test | `MNA-CE-003`, `MNA-CE-004`, `MNA-CE-005`, `MNA-CE-010`, `MNA-CE-011`, `MNA-CE-012`, `MNA-CE-013`, `MNA-CE-014`, `MNA-CE-015`, `MNA-CE-016`, `MNA-CE-017` |

## Release

| ID | Priority | Requirement | Source | Verification | Tasks |
|---|---|---|---|---|---|
| `REQ-REL-01` | Must | A license shall be selected after an ownership and dependency review before any public release. | EXECUTION-PLAN §19, §23 | Inspection | `MNA-REL-001` |
| `REQ-REL-02` | Should | Installers shall be signed and an update channel shall exist. | ROADMAP Phase 5 | Inspection | `MNA-REL-002` |

## Non-functional requirements

| ID | Priority | Requirement | Source | Verification | Tasks |
|---|---|---|---|---|---|
| `NFR-REL-01` | Must | Fault injection: after a hard kill of the worker or API process at any job transition, 100 % of injected cases shall end in a recoverable state within lease TTL plus reaper interval and shall resume without duplicate side effects. [proposed target] | ADR-003; ROADMAP Phase 2 DoD | Test | `MNA-JOB-006`, `MNA-JOB-008` |
| `NFR-REL-02` | Must | No acknowledged event or approval shall be lost after a process crash or OS-level power loss (requires synchronous=FULL for the system-of-record database). [proposed target] | ADR-005 (proposed) | Test | `MNA-EVT-001`, `MNA-JOB-008` |
| `NFR-PERF-01` | Should | On loopback, the median delay between an event commit and its delivery to a connected SSE client shall be below 200 ms excluding model time. [proposed; measure at M0] | CHAT-STREAMING §2 | Test | `MNA-QA-004` |
| `NFR-PERF-02` | Should | While a model is loading, the control-plane health endpoint shall answer with p95 below 250 ms. [proposed; measure at M0] | PLATFORM-ARCHITECTURE §14 | Test | `MNA-QA-004` |
| `NFR-PERF-03` | Should | The control plane and UI shall be ready without loading a model; the cold-start budget shall be measured at M0 and then enforced as a regression gate. | PLATFORM-ARCHITECTURE §14 | Test | `MNA-QA-004` |
| `NFR-SCAL-01` | Should | Event and artifact storage growth shall be bounded by a retention policy; payloads larger than a configurable threshold (proposed 64 KiB) shall be stored as artifacts. | CHAT-STREAMING §4.4 | Test | `MNA-EVT-005`, `MNA-EVT-006` |
| `NFR-CTX-01` | Must | Prompt-budget violations in the stress suite shall be zero; the error between estimated and provider-reported prompt tokens shall be measured and published per model family. | ROADMAP Phase 3 DoD; ADR-002 | Test | `MNA-CTX-009` |
| `NFR-SEC-01` | Must | An automated canary-secret test shall find zero secrets in logs, events, API responses and diagnostic bundles. | PLATFORM-ARCHITECTURE §13 | Test | `MNA-QA-003`, `MNA-SEC-004` |
| `NFR-PORT-01` | Should | No machine-specific absolute path shall be part of the product contract; installation on a clean machine shall need one documented command per OS. | PLATFORM-ARCHITECTURE §2, §14 | Demonstration | `MNA-OPS-003` |
| `NFR-USAB-01` | Should | Core flows shall meet WCAG 2.2 level AA. [proposed target] | EXECUTION-PLAN §11.4 | Inspection | `MNA-UI-002`, `MNA-UI-008` |
| `NFR-MAINT-01` | Should | Import-boundary violations shall be zero, and domain-layer line coverage shall be at least 80 % for jobs, context and policy domains. [proposed target] | ROADMAP Phase 0 | Test | `MNA-ARC-005` |
| `NFR-OBS-01` | Should | 100 % of tool executions shall be linkable to a session, job, approval and trace ID. | PLATFORM-ARCHITECTURE §14 | Test | `MNA-CHAT-005`, `MNA-OPS-006`, `MNA-TOOL-008` |
| `NFR-RES-01` | Should | Stop-condition thresholds (minimum free RAM, VRAM, disk headroom) shall be configurable with defaults measured at M0; a breached threshold shall stop the task and report. | EXECUTION-PLAN §18 | Test | `MNA-AGT-005`, `MNA-JOB-007`, `MNA-MDL-009` |
