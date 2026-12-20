# MNA Studio — Platform Architecture

**Product:** MNA Studio
**Organization:** شرکت مبتکران نیک افزار
**Repository:** farzadgmma/Harnes-Agentic
**Architecture status:** Target architecture v1.0
**Implementation strategy:** Modular monolith first; extract processes only when operational evidence justifies it.

## 1. Product thesis

MNA Studio is a local-first AI engineering platform, not merely a model launcher or chat client. It combines model lifecycle management, an agentic development environment, durable task execution, context engineering, project knowledge, tool integration, and operational governance.

The product has two primary workspaces:

1. **Studio** — model library, hardware inventory, runtime profiles, load planning, memory placement, evaluation settings, and runtime telemetry.
2. **Agent Workbench** — project-aware coding/research sessions, tool execution, plans, subagents, context and memory controls, approvals, long-running jobs, and traces.

Both are views over the same platform services. They must not implement separate model, permission, or session logic.

## 2. Architecture principles

- **Local-first, portable by contract:** all paths, processes and devices are discovered at runtime; no machine-specific absolute path is part of the product contract.
- **Modular monolith first:** domain boundaries are strict, deployment units remain simple for local users.
- **Capability-driven adapters:** a UI control is shown as supported, unsupported, or unavailable based on the selected engine's discovered capabilities.
- **Evidence over assumptions:** estimates are visibly estimates; actual runtime metrics and engine-accepted settings are recorded separately.
- **Durable work:** sessions, jobs, tool calls, approvals, checkpoints and audit events survive app restarts.
- **Append-only execution history:** context compaction changes the model-facing projection, never the canonical transcript or audit record.
- **Least privilege:** read, write, terminal, network, process and administrative permissions are independent scopes.
- **Human control:** risky operations require approval, with exact command/tool, arguments, project scope and reason visible.
- **Observable by default:** every model request, tool call, approval, compaction, job transition and runtime lifecycle event has a trace ID.
- **Versioned contracts:** API, plugin, runtime adapter, memory and job schemas have explicit versions and migration paths.
- **Graceful degradation:** missing GPU, tokenizer, network, embedding service or optional MCP must not make the rest of Studio unusable.

## 3. System context

    flowchart LR
      U[User] --> UI[MNA Studio Web UI]
      UI --> API[Local Platform API]
      API --> IAM[Policy and Approval]
      API --> CATALOG[Model Catalog]
      API --> ORCH[Agent Orchestrator]
      API --> JOBS[Durable Job Runtime]
      API --> WS[Workspace and Project Service]
      API --> OBS[Observability]
      CATALOG --> PLAN[Resource Planner]
      PLAN --> RUNTIME[Runtime Gateway]
      RUNTIME --> LCPP[llama.cpp]
      RUNTIME --> LM[LM Studio]
      RUNTIME --> OLL[Ollama]
      RUNTIME --> OPENAI[OpenAI-compatible APIs]
      ORCH --> CTX[Context Engine]
      ORCH --> TOOLS[Tool Registry]
      CTX --> MEM[Memory and Retrieval]
      TOOLS --> MCP[MCP Adapters]
      TOOLS --> BUILTIN[Built-in Tool Adapters]
      JOBS --> ORCH
      JOBS --> DB[(SQLite WAL)]
      API --> DB
      OBS --> DB
      MCP --> OS[Operating System / Workspace Sandbox]
      WS --> FS[Project Files]

## 4. Deployment topology

### Single-machine mode (initial target)

- Web UI: browser, served by local API.
- Control plane: one FastAPI process bound to loopback.
- Persistence: SQLite database in WAL mode; blob/artifact directory on a user-selected data drive.
- Job worker: logically separate worker service, initially hosted by the same process but using durable leases and restart recovery.
- Model runtime: child process or external local endpoint, never conflated with the web server.
- MCP processes: supervised adapter processes, one lifecycle per configured server.
- Browser automation: isolated browser profile by default; explicit opt-in for persistent user profile.
- Secrets: local secret store abstraction; never returned by public configuration APIs.

### Future multi-machine mode

The same interfaces may be deployed as separate processes:
- API/control plane
- Job worker(s)
- Model runtime host(s)
- Tool/MCP host(s)
- Optional embedding/index service

A worker claims a job lease from shared durable storage, reports heartbeats and emits events. Runtime hosts register capabilities and health. Remote execution is opt-in, authenticated and scoped. No component assumes shared local filesystem access.

## 5. Domain boundaries

| Domain | Owns | Must not own |
|---|---|---|
| Identity & Policy | local profiles, permission scopes, approval decisions, capability grants | model inference or project file contents |
| Model Catalog | model files, shards, metadata, checksums, formats, source and per-model defaults | process lifecycle |
| Hardware Inventory | CPU/RAM/GPU/VRAM/disk inventory, free capacity, telemetry snapshots | model load commands |
| Resource Planner | memory estimates, placement plan, constraints, warnings, fit strategy | executing processes |
| Runtime Gateway | runtime adapter selection, start/stop/reload, health, actual config, metrics | UI state |
| Workspace & Projects | roots, project metadata, instructions, file indexes, worktrees, artifacts | model provider details |
| Agent Orchestration | turns, plans, tool-call loop, delegation, stop/pause/resume | low-level OS process creation |
| Context Engine | token budgets, prompt assembly, compaction, retrieval and context provenance | canonical session ownership |
| Memory & Knowledge | pinned facts, project memory, episodic summaries, retrieval indexes | raw approval decisions |
| Tool Registry | built-in tools, MCP discovery, capability declarations, schema validation | deciding user authorization |
| Execution Service | process/container/browser/file adapters, bounded outputs and execution receipts | choosing the agent's plan |
| Durable Jobs | job lifecycle, leases, heartbeats, checkpoints, retry and recovery | direct model API semantics |
| Observability | traces, events, timings, counters, redacted logs | secrets or unredacted tool credentials |
| Extension Platform | plugin manifests, versioning, compatibility, installation lifecycle | arbitrary permission escalation |

## 6. Core components

### 6.1 Model Catalog

Responsibilities:
- scan configured roots without loading model weights;
- group split GGUF files into one logical model;
- read GGUF metadata safely, including architecture, layer count, dimensions, KV heads, expert metadata, quantization and tokenizer hints where available;
- detect incomplete shards, duplicate model identities, inaccessible paths and model size;
- attach per-model load profiles and tags;
- support future model formats through format inspectors.

A model record is not a model runtime. Several runtime instances may use the same catalog record with different contexts or profiles, subject to available memory.

### 6.2 Runtime Gateway and adapters

Initial adapter: llama.cpp server. Planned adapters: LM Studio, Ollama, vLLM, MLX (platform-specific), and generic OpenAI-compatible endpoints.

Each adapter implements a stable contract:
- discover capabilities and version;
- inspect devices;
- validate a requested load configuration;
- estimate resources (or explicitly report no estimator);
- load/unload/reload;
- return effective configuration;
- expose health, loaded-model state, queue state and metrics;
- map engine-specific errors into typed platform errors.

The adapter must not silently discard settings. Every requested setting receives one of:
- **applied** — confirmed by runtime response/log;
- **accepted** — accepted by engine but no effective value returned;
- **unsupported** — engine has no corresponding capability;
- **ignored** — adapter intentionally omitted it with a reason;
- **failed** — engine rejected it.

### 6.3 Resource Planner

The planner produces a placement plan; the runtime adapter executes it.

It distinguishes:
- **GPU/VRAM:** model tensor/layer placement, GPU KV cache, scratch/work buffers and backend reserve.
- **CPU/RAM:** host-resident weights, CPU MoE experts, host KV cache, prompt batch buffers, process overhead and OS memory.
- **SSD/storage:** model file location, mmap-backed file pages, lazy on-demand tensor reads, temporary files, model cache and optional conversion/staging.
- **OS page cache:** memory that Windows manages for mapped files; not an independent fixed pool controlled like VRAM.
- **Swap/pagefile:** OS fallback; not a performance strategy and should be monitored as a risk.

The UI must never represent SSD as an arbitrary percentage of model memory. mmap maps file-backed pages; it does not guarantee that every requested tensor stays on SSD or that the OS will not cache pages in RAM.

Planner output includes:
- model bytes and architecture metadata;
- selected context and parallel slots;
- estimated KV cache from dimensions and K/V cache data types;
- estimated GPU weight share from layer/tensor settings;
- CPU and storage behavior;
- headroom and confidence band;
- known unknowns, backend-specific limitations and warnings.

The estimate is advisory. Runtime logs, adapter-reported effective config and OS telemetry are the evidence of actual placement.

### 6.4 Agent Orchestrator

Responsibilities:
- accept a user goal and create a durable task plan;
- invoke the model with a context projection and selected tools;
- validate tool call schemas;
- ask Policy Engine for permission;
- execute approved tools through Execution Service;
- capture bounded tool output and artifact references;
- feed verified results into the next model turn;
- maintain job state, retries, stop/pause boundaries, recovery and progress;
- delegate work to subagents through explicit scoped tasks.

Do not use recursive Python calls as the long-running agent loop. Use a state machine with persisted transitions and an explicit maximum step/time budget.

### 6.5 Context Engine and Memory

Context Engine builds a model-specific view from:
1. system and platform instructions;
2. project instructions and scoped user constraints;
3. current task goal and active plan;
4. pinned user context;
5. durable project memory;
6. compacted session summary;
7. retrieved file/code snippets with provenance;
8. recent complete turns and tool exchanges;
9. tool schemas selected for the current task;
10. reserved response tokens and safety margin.

The canonical transcript stays intact. Compaction is a derived projection and is reversible by inspecting the event/transcript archive.

### 6.6 Durable Job Runtime

A task is a durable entity independent from the browser tab:
- queued → running → waiting_approval / pausing / paused → running → completed / failed / cancelled;
- stores plan, progress, active step, event sequence, tool receipts, checkpoint and lease;
- heartbeats while executing;
- resumes from saved state after app/worker restart;
- requires idempotency keys for operations that may be retried;
- never repeats a non-idempotent tool call if its completion status is unknown; reconcile first.

Long-running work is not implemented as one HTTP request held open for hours. UI subscribes to a durable job event stream (SSE or WebSocket) and can reconnect by job ID.

## 7. Context engineering for small-context models

### 7.1 Budget equation

For context capacity C:
- S: system/developer instructions
- P: project/user instructions
- T: tool definitions
- M: durable memory and session summary
- R: retrieved evidence
- H: recent history and current task
- O: reserved output tokens
- G: safety/estimation margin

The hard constraint is:

    S + P + T + M + R + H + O + G <= C

A default policy may reserve roughly 15–25% for output, tool results and estimation margin, but must be configurable by model and workload. It must not assume an 8K model can safely accept 8K input tokens.

### 7.2 Token counting

Priority:
1. exact model tokenizer supplied by runtime/provider;
2. server-reported prompt usage;
3. known tokenizer adapter for the model family;
4. conservative multilingual byte-based estimate with a visible confidence label.

Never describe a byte heuristic as an exact token count. The Persian/English/mixed-code case requires conservative fallback.

### 7.3 Hierarchical compaction

- Turn-level: group assistant/tool exchanges atomically; never split a tool call from its result.
- Recent-window preservation: keep the latest complete turns, not merely arbitrary message tail fragments.
- Session summary: objective, decisions, current state, important paths, exact identifiers, completed work, failed attempts, blockers and next actions.
- Project memory: persistent facts, decisions, constraints and architectural conventions with timestamps and provenance.
- Artifact memory: summarize large files/logs; keep source references and hashes, not entire blobs in prompt.
- Retrieval: select small, relevant file/code snippets by lexical search first; optional vector search later.
- Tool output: retain a bounded preview plus artifact reference and full output stored outside prompt.
- Compaction chain: each summary points to the previous summary and source event range, enabling audit and re-compaction.
- Compaction guard: preserve active task, uncommitted changes, approvals, open questions, and user constraints. Fail closed if compaction produces an empty or invalid summary.

### 7.4 Compaction triggers

Trigger when:
- estimated prompt usage exceeds a configured fraction of model context;
- provider returns context-length error;
- a job reaches a checkpoint or phase boundary;
- tool output threatens to exceed budget;
- user explicitly requests compact.

After compaction, rebuild and validate the actual payload estimate before sending. If still too large, reduce retrieved evidence and tool set progressively; never silently drop the current request or security instructions.

## 8. Studio UX information architecture

### Studio
- Overview and hardware dashboard
- Model Library
- Model detail / metadata / quantization
- Load Configuration drawer with Basic / Performance / Memory / Advanced tabs
- Resource Planner and before-load estimate
- Runtime Instances and live logs
- Per-model defaults and named load profiles
- Engine Manager and capability compatibility

### Agent Workbench
- Project selector and workspace scope
- Session list, tabs and searchable history
- Plan / task tree / progress timeline
- Chat with streaming token output
- Tool call timeline with arguments, approvals and results
- Context inspector: token budget by category, pinned context, summary and compaction history
- Memory browser with provenance, edit/pin/archive actions
- File explorer, diff viewer and artifact browser
- Terminal and process panel with explicit permission scopes
- Job monitor: pause, resume, cancel, reconnect and recover

### Platform Administration
- MCP and extension catalog
- Tool permissions and approval policy
- Runtime and model profiles
- Secrets and environment configuration
- Storage locations and retention policies
- Audit and diagnostic export
- Backup, restore and schema migration status

## 9. Data model (logical)

Core entities:
- Project, WorkspaceRoot, FileArtifact, ArtifactVersion
- ModelArtifact, ModelShard, ModelMetadata, ModelLoadProfile
- HardwareDevice, ResourceSnapshot, LoadPlan, RuntimeInstance
- AgentSession, Message, MessagePart, SessionSummary, MemoryItem
- Job, JobStep, JobLease, JobCheckpoint, JobEvent
- Tool, ToolServer, ToolExecution, ToolApproval, PermissionGrant
- Trace, Span, MetricSample, AuditEvent
- Extension, ExtensionVersion, ExtensionInstall

Every entity has stable UUID, created/updated timestamps, schema version and owning scope. Events include correlation/trace ID. Secrets are referenced by IDs, never duplicated into ordinary settings payloads.

## 10. API surface (versioned)

- /api/v1/system/* — hardware and diagnostics
- /api/v1/models/* — catalog, metadata, estimates, profiles
- /api/v1/runtimes/* — capabilities, instances, lifecycle and telemetry
- /api/v1/projects/* — workspace and project settings
- /api/v1/sessions/* — session CRUD, messages, context settings
- /api/v1/jobs/* — create, inspect, pause, resume, cancel, approvals and events
- /api/v1/context/* — budget preview, compaction, memory and retrieval
- /api/v1/tools/* — registry, MCP servers, tools and execution receipts
- /api/v1/policies/* — permissions, grants and approval policy
- /api/v1/extensions/* — plugin lifecycle and compatibility
- /api/v1/observability/* — traces, metrics, logs and diagnostic bundles

The existing /api/* endpoints remain compatibility routes during migration; new UI code uses /api/v1/*.

## 11. Storage and migrations

- SQLite WAL for local transactional data and job/event persistence.
- Foreign keys enabled; explicit schema migrations with forward/backward compatibility rules.
- Full conversation transcript and job events stored durably.
- Large outputs, logs, model files and project artifacts stored as files/blobs with DB metadata, hashes and retention settings.
- Database backup uses SQLite online backup API; no raw copy of a live WAL database.
- Data root is configurable and can live on D:/E:/H:/I:, not implicitly on C:.
- Secrets are redacted from API, logs, event payloads and diagnostic exports.

A future server deployment may replace repository interfaces with PostgreSQL/object storage without rewriting domain services.

## 12. Extension and adapter contracts

Each extension declares:
- manifest version and extension ID;
- name, publisher, version and supported platform;
- required platform API range;
- capabilities requested (filesystem, process, network, browser, model, memory);
- entry point and health check;
- tool schemas and annotations;
- configuration schema and secret references;
- data migration and uninstall behavior.

Extensions are disabled by default until policy grants required capabilities. A plugin manifest never grants permissions by itself.

## 13. Security boundaries

- Bind loopback by default and validate Host/Origin/CSRF for state-changing requests.
- Require explicit auth before LAN or remote exposure.
- Separate read, write, terminal, process-control, browser, network and admin scopes.
- Resolve and validate workspace paths; protect against traversal and symlink escapes.
- Execute project tools in a workspace-scoped sandbox where available. Desktop Commander and raw PowerShell are not automatically sandboxed.
- Limit tool time, output bytes, process trees and concurrent executions.
- Store tool-call idempotency and execution receipts.
- Approval is bound to exact arguments and expires on argument changes.
- redact API keys and MCP environment secrets in every outward path.
- Audit policy changes, approval decisions, extension installs and model runtime lifecycle.

## 14. Quality attributes and non-functional targets

| Area | Initial target |
|---|---|
| Startup | UI and control plane ready without loading a model |
| Portability | one documented bootstrap command per OS |
| Reliability | jobs recover to paused/recoverable state after clean or unexpected restart |
| Context safety | never send payload above configured budget intentionally |
| Traceability | every tool execution linked to session, job, approval and trace |
| Resource safety | preflight estimate and headroom warning before load |
| Responsiveness | UI remains usable while model loading or long jobs run |
| Storage | configurable data root; no silent model or cache downloads to C: |
| Extensibility | engine and tool integrations follow versioned contracts |
| Testing | domain unit tests, adapter contract tests, API integration and UI E2E |

## 15. Delivery phases

### Phase 0 — Architecture and correctness
- freeze domain boundaries and ADRs;
- repair runtime settings and capability discovery;
- add API versioning and typed error model;
- add architecture tests and compatibility routes.

### Phase 1 — Studio-grade model lifecycle
- model catalog metadata and per-model profiles;
- capability-driven load form;
- resource planner with explicit estimate confidence;
- GPU layers, split/device, CPU MoE, KV cache, context, batch and storage mode;
- actual load configuration, logs and runtime resource telemetry.

### Phase 2 — Durable agent core
- SQLite schema and migrations;
- append-only messages/events and job state machine;
- worker leases, heartbeats, pause/resume/cancel/recovery;
- tool execution receipts and persistent approvals;
- streaming events to UI.

### Phase 3 — Context and knowledge
- tokenizer adapters and budget service;
- hierarchical summaries and compact chain;
- pinned context and project memory;
- artifact/file retrieval with provenance;
- tool-result summarization and compaction tests for 8K/16K/32K contexts.

### Phase 4 — OpenCode-class workbench
- project explorer, diffs, terminal/process UI;
- plans and task tree;
- subagents with scoped permissions and budgets;
- multiple jobs and sessions;
- robust streaming and trace visualizer.

### Phase 5 — Enterprise platform layer
- plugin SDK and marketplace/catalog;
- multi-runtime and multi-host worker routing;
- backup/restore and admin diagnostics;
- signed installers, upgrade and rollback;
- optional remote/team deployment, auth and role-based policy.

## 16. Current implementation boundary

The repository currently contains a FastAPI modular prototype, a vanilla browser UI, JSON session/config persistence, one llama.cpp runtime adapter and MCP subprocess management. The current test suite is a small smoke/security baseline. The architecture above is the target system, not a claim that all modules are implemented.

The transition is incremental: keep the existing launcher and running model stable, add versioned APIs and durable storage, then migrate one vertical slice at a time.
