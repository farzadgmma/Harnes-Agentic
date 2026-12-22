# MNA Studio

**A local-first AI Engineering Platform by شرکت مبتکران نیک افزار**

MNA Studio brings local model operations and agentic software engineering into one browser-based workbench. It is being built for developers who want to run local models, control inference resources, connect tools through MCP, and delegate large repository tasks to an agent harness that maintains durable project knowledge beyond the model's immediate context window.

**Repository:** https://github.com/farzadgmma/Harnes-Agentic
**Visibility:** Public
**Primary platform:** Windows 10/11, with a portable Linux path
**Current native inference adapter:** llama.cpp / GGUF
**Control-plane default:** http://127.0.0.1:1234/

[Architecture](docs/PLATFORM-ARCHITECTURE.md) · [Virtual Context](docs/VIRTUAL-CONTEXT-ARCHITECTURE.md) · [Algorithms](docs/ALGORITHM-REFERENCE.md) · [Agent Runtime & Memory](docs/AGENT-RUNTIME-AND-MEMORY.md) · [Model Studio](docs/MODEL-STUDIO-TECHNICAL.md) · [Roadmap](docs/ROADMAP.md) · [Execution Plan](docs/EXECUTION-PLAN.md) · [Product & Harness Specification](docs/PRODUCT-EXECUTION-SPEC.md) · [Creative & Engineering Ecosystem](docs/CREATIVE-ENGINEERING-ECOSYSTEM.md) · [Canonical State Machines](docs/STATE-MACHINES.md) · [API Contract](docs/API-CONTRACT.md) · [Requirements](docs/requirements/REQUIREMENTS.md) · [Task Backlog](docs/delivery/BACKLOG.md) · [Delivery Milestones](docs/DELIVERY-MILESTONES.md) · [Documentation Governance](docs/DOCUMENTATION-GOVERNANCE.md) · [DeepSeek V4.1 Flash Research](docs/research/DEEPSEEK-V4.1-FLASH.md) · [Live Chat & Execution Trace](docs/CHAT-STREAMING-AND-EXECUTION-TRACE.md)

> **Architecture principle:** Model Context Window is not Harness Memory Capacity. An 8K-context model may work against a very large external project knowledge pool by repeatedly retrieving bounded, source-grounded working sets. The model does not receive millions of tokens in one prompt; the harness preserves, indexes, retrieves, verifies and compacts project knowledge across many steps.

---

## 1. Product vision

MNA Studio is not intended to be another chat frontend or a thin wrapper around a model server. Its goal is to provide a portable AI engineering environment with five integrated capabilities:

1. **Model Studio:** discover models, inspect metadata, configure runtime parameters, estimate memory placement, launch and monitor inference engines.
2. **Agent Workbench:** work with a model as a project-aware agent using plans, tools, approvals, files, terminal/browser integrations and execution traces.
3. **Virtual Context Fabric:** preserve a project-scale knowledge pool that is independent of the active model's context window.
4. **Durable Execution:** turn long tasks into jobs with checkpoints, recoverable state, tool receipts and safe continuation.
5. **Platform & Extensions:** manage MCP servers, runtime adapters, permissions, project environments, extensions and diagnostics.

The Studio UI and Agent Workbench share the same model, policy, context, project and execution services. They are not separate applications with duplicated state.

## 2. Context window vs. Virtual Project Context

MNA Studio separates three capacities:

| Concept | Meaning |
|---|---|
| **Model Context Window** | Maximum context/input length accepted for one inference request by the model, runtime and provider. Examples: 8K, 32K, 128K or 512K, only when actually supported. |
| **Working Context Budget** | The bounded portion of that window available to one request after system instructions, project rules, tool schemas, framing, output reservation and safety margin. |
| **Virtual Project Context** | The full external corpus of project files, messages, tool events, artifacts, logs, plans, rules, summaries, decisions and memories available to the harness across an entire project or job. |

A large project may have a virtual corpus equivalent to millions of tokens while an 8K model is active. The harness selects a relevant working set for each step, executes tools, records verified results, updates project state and builds the next working set.

This is **not** a claim that an 8K model reads or reasons over 20M tokens simultaneously. The model's local reasoning window remains bounded. The harness supplies long-term continuity through external persistence, retrieval, verification and context reconstruction.

Compaction never means deleting canonical history. Summaries are derived navigation structures. Source files, original messages, tool receipts, decisions and artifacts remain the source of truth.

Read: [Virtual Context Architecture](docs/VIRTUAL-CONTEXT-ARCHITECTURE.md).

## 3. Product workspaces

### Studio

- Model library and model metadata.
- GGUF multipart/shard grouping.
- Hardware and runtime capability discovery.
- Model loading profiles and runtime lifecycle.
- Context length, parallel slots, GPU layers and device split.
- CPU threads, batch and micro-batch controls.
- KV cache formats and offload options.
- CPU MoE, expert cache and memory behavior.
- mmap/lazy loading and storage-aware configuration.
- Resource estimates with confidence and limitations.
- Native Rust hardware inventory for CPU/RAM/disks and llama.cpp backend VRAM.
- Auto-fit/manual GPU layer controls, a visible placement estimate and a local OpenAI-compatible API panel for clients such as OpenCode.
- Runtime status, logs and diagnostics.

The UI must distinguish GPU/VRAM, host RAM, SSD-backed model files, OS page cache and pagefile/swap. SSD is not an arbitrary percentage-based model-memory pool. mmap and lazy loading influence file-backed access; the operating system controls actual page residency.

### Agent Workbench

Target capabilities:

- project-aware sessions and repository instructions;
- task plans, dependency graphs and progress timeline;
- streaming model output and tool-call events;
- tool execution, approval and result inspection;
- context and memory inspector;
- project/session/job memory;
- file explorer, diff/patch viewer and artifacts;
- terminal, process and browser integrations;
- durable jobs with pause, resume, cancel and recovery;
- bounded subagents with scoped permissions and budgets.

### Platform Administration

- MCP server registry and lifecycle.
- Runtime and tool adapter configuration.
- Permission policies and approval requirements.
- Project roots and data/storage locations.
- Secret references and environment settings.
- Audit events, diagnostics and backup/restore.
- Extension installation and compatibility.

## 4. Architecture

The initial deployment is a **modular monolith** with explicit domain boundaries. It is easier to install and operate on a personal workstation than a cluster of microservices, while its contracts allow workers, model hosts and tool hosts to be extracted into separate processes later.

Core domains:

| Domain | Responsibility |
|---|---|
| Identity & Policy | Permission scopes, policy evaluation and approvals |
| Model Catalog | Model files, shards, formats and metadata |
| Hardware Inventory | CPU, RAM, GPU, VRAM, disks and telemetry |
| Resource Planner | Placement plans, estimates, constraints and headroom |
| Runtime Gateway | Runtime adapters, load/unload, capabilities and health |
| Workspace & Projects | Project roots, instructions, files and artifacts |
| Agent Orchestration | Plans, tool loops, delegation and task state |
| Context Engine | Token budgets, prompt assembly, retrieval and compaction |
| Memory & Knowledge | Project, session, decision and procedural memory |
| Tool Registry | MCP discovery, tool schemas and capabilities |
| Execution Service | Bounded file, terminal, process and browser adapters |
| Durable Jobs | Leases, heartbeats, checkpoints, retries and recovery |
| Observability | Traces, metrics, logs and audit |
| Extension Platform | Versioned plugin manifests and adapter contracts |

See [Platform Architecture](docs/PLATFORM-ARCHITECTURE.md) and the architecture decision records in docs/.

## 5. Algorithmic foundations

The detailed designs are documented in [Algorithm Reference](docs/ALGORITHM-REFERENCE.md).

### 5.1 Adaptive Context Budgeting

The context pack is assembled against the effective limit reported by the selected runtime/model, not a hard-coded window size.

~~~text
effective_input_limit =
    min(model_native_limit, runtime_accepted_limit, provider_input_limit_if_known)

working_input_budget =
    effective_input_limit - output_reserve - safety_margin - template_margin
~~~

Protected instructions and explicit user constraints are preserved first. The flexible budget is then allocated according to task type across current state, tool schemas, memory, retrieved evidence, summaries and complete recent turns.

### 5.2 Hybrid Retrieval

Candidate evidence is gathered through exact identifier search, lexical search, optional vector search, code dependency expansion and metadata filters. Ranking considers semantic relevance, exact symbol/path matches, source authority, freshness, verification level, dependency proximity and task alignment.

Retrieved evidence must include source paths, line ranges, hashes and retrieval reasons. A summary is not a substitute for reopening the current source before an edit.

### 5.3 Hierarchical, Source-Grounded Compaction

Compaction is triggered by model-specific budget pressure, large tool outputs, task phase boundaries, checkpoints, source changes or provider overflow.

The process snapshots source ranges and file hashes, extracts structured facts, creates a proposed summary, validates critical state and references, checks for concurrent source changes, and saves an immutable summary version. The original transcript and artifacts remain untouched.

### 5.4 Multi-Plane Memory

Memory is split into working, episodic, semantic/project, procedural, decision, constraint and artifact memory.

Each memory item tracks scope, provenance, confidence, verification, recency, importance and supersession state. Contradictory claims remain separate until resolved from authoritative sources.

### 5.5 Durable Agent Execution

A long-running task is a durable job, not one HTTP request held open for hours. The orchestrator persists state transitions, leases, heartbeats, checkpoints, tool receipts and approvals. After a restart, the next worker reconstructs the working context from durable records.

Non-idempotent operations with uncertain completion are reconciled before retry. The system must not blindly replay a possibly completed side effect.

### 5.6 Resource-Aware Model Loading

The resource planner treats weight placement, KV cache, batch buffers, CPU MoE, mmap/lazy reads, host memory, page cache and paging pressure as separate contributors. Estimates are confidence-labelled. Runtime logs and measured telemetry are the evidence for actual placement.

## 6. Runtime settings

The llama.cpp adapter foundation maps a broad set of settings, subject to the installed binary's supported flags:

- Context size and parallel slots.
- GPU layers and automatic fit.
- Device selection, split mode and tensor split.
- CPU threads and batch-processing threads.
- Logical batch and physical micro-batch.
- Flash Attention and operation offload.
- K/V cache data types and KV cache placement.
- CPU MoE, CPU FFN, expert cache and CPU cache share.
- Load mode, mmap/lazy mode and warm-up.
- RoPE scaling and frequency parameters.
- LoRA adapters.
- Context shift, keep tokens, metrics and slot monitoring.

Different engines expose different capabilities. MNA Studio must report unsupported or ignored options explicitly rather than pretending every backend implements every control.

## 7. Current implementation status

This repository contains a working prototype and foundational platform modules. It is not yet a complete OpenCode/LM Studio replacement.

### Implemented foundations

- FastAPI local control plane and browser UI.
- GGUF scanning and multipart shard grouping.
- Core GGUF metadata reader.
- llama.cpp runtime launch/configuration foundation.
- Runtime executable capability and device discovery.
- Preliminary memory estimates with explicit heuristic warnings.
- MCP process management and bundled Windows PowerShell MCP.
- Tool approval foundation.
- Runtime/tool platform contracts.
- Initial Context Budget planner and complete-turn selection helper.
- Job state transition contract.
- SQLite WAL schema foundation for projects, sessions, messages, memory, jobs, events, checkpoints, approvals, model/runtime records, tool executions and audit.
- Architecture decision records and platform roadmap.

### In progress / not yet end-to-end

- Durable SQLite repositories replacing JSON session persistence.
- Full Virtual Context source/artifact indexing.
- Exact tokenizer adapter registry and hybrid retrieval.
- Hierarchical compaction integrated into every live Agent request.
- Quality-gated background compaction and stale summary invalidation.
- Durable job worker with lease, heartbeat and restart recovery.
- Persistent approvals and non-idempotent side-effect reconciliation.
- Subagent scheduling, scoped worktrees and parallel task graph.
- Streaming Agent UI and context/memory inspector.
- Full Studio load wizard and live hardware telemetry.
- IDE-grade file/diff/terminal workbench.
- Multi-runtime adapter certification and extension SDK.

Use [Roadmap](docs/ROADMAP.md) for phase definitions and acceptance criteria. A feature is not considered complete because its data model or specification exists; it must pass integration and recovery tests.

## 8. Security model

MNA Studio is local-first and binds to loopback by default.

Important boundaries:
- Connected MCP servers are not automatically trusted.
- MCP processes inherit the current OS user's permissions unless run in a separate isolation boundary.
- Terminal, file write, process-control, network, browser and administrative scopes are distinct.
- Non-read-only tools require explicit approval by default.
- Approvals must be bound to the exact arguments and expire.
- Tool execution is bounded by time, output size and concurrency limits.
- Secrets must never be committed or returned by public configuration APIs.
- LAN or internet exposure requires authentication, CSRF/Origin validation, access control and a security review.

A public GitHub repository does not imply that a local MNA Studio instance is exposed publicly.

## 9. Quick start

Requirements:
- Windows 10/11 or a supported Linux environment.
- Python 3.11+.
- Node.js 20+ for npm-based MCP servers.
- A compatible llama-server executable for native GGUF inference.

Windows:

~~~powershell
git clone https://github.com/farzadgmma/Harnes-Agentic.git
cd Harnes-Agentic
Set-ExecutionPolicy -Scope Process Bypass
.\Start-MNAStudio.ps1
~~~

The application opens at http://127.0.0.1:1234/. The control plane and model runtime use separate ports. The launcher keeps Python/npm/Playwright caches under the configurable project data directory rather than silently filling the system drive.

See the repository's Windows MCP example and the first-run notes in the documentation before enabling tool servers.

The current Start-MNAStudio.ps1 creates the project virtual environment when needed, installs the Python requirements and launches the local UI. The complete clean-machine bootstrap/doctor flow, optional MCP dependency validation, engine discovery and tested one-command release installer are still being completed; see the execution plan before treating this as a finished installer.

## 10. Repository map

~~~text
app/
  domains/
    context/       Context budget and context-engine primitives
    jobs/          Durable job state model
  platform/
    contracts.py   Runtime/tool adapter contracts
    database.py    SQLite WAL schema and initialization
  runtime.py       llama.cpp runtime and GGUF metadata foundation
  main.py          Local platform API
  mcp_manager.py   MCP lifecycle and tool registry
mcp/
  windows_powershell/
docs/
  PLATFORM-ARCHITECTURE.md
  VIRTUAL-CONTEXT-ARCHITECTURE.md
  ALGORITHM-REFERENCE.md
  AGENT-RUNTIME-AND-MEMORY.md
  MODEL-STUDIO-TECHNICAL.md
  ROADMAP.md
  ADR-*.md
examples/
tests/
static/
Start-MNAStudio.ps1
Stop-MNAStudio.ps1
~~~

## 11. Development and tests

~~~powershell
.\.venv\Scripts\python.exe -m compileall -q app tests
.\.venv\Scripts\python.exe -m pytest -q
~~~

The current automated suite covers smoke behavior, permission/secret handling, context budget primitives, complete-turn selection, job transitions, SQLite initialization and GGUF metadata parsing. End-to-end long-running recovery and full UI parity are not yet covered.

## 12. Portability

The repository is intended to be cloned to another workstation and bootstrapped with one command. Machine-specific paths, model roots, runtime executables, API credentials, hardware limits and MCP environment values belong in local configuration, not in source control.

A saved model profile is a normalized intent. On another machine, it must be revalidated against the new runtime version, device inventory and available memory before launch.

## 13. Roadmap

1. Architecture correctness, API versioning and migrations.
2. Studio-grade model lifecycle and resource planning.
3. Durable Agent jobs and crash recovery.
4. Virtual Context, retrieval, memory and adaptive compaction.
5. OpenCode-class project workbench and subagents.
6. Enterprise extension platform and optional remote workers.

## 14. License and project status

The repository is public. A license has not yet been selected; public visibility alone does not grant permission to redistribute or use the code under an open-source license. A license should be added after the project owner selects the intended terms.

MNA Studio is an actively evolving engineering project. The documentation separates implemented foundations from target architecture so contributors can see precisely what is available today and what still requires implementation.


## 15. Detailed execution documentation

- [Master Execution Plan](docs/EXECUTION-PLAN.md): implementation order, P0/P1/P2 tasks, dependencies, acceptance criteria, stop conditions and Definition of Done.
- [Product & Harness Specification](docs/PRODUCT-EXECUTION-SPEC.md): detailed Model Studio, local API server, Chat/Agent Workbench, model selection, reasoning effort, tools, approvals, context and performance engineering requirements.
- [Creative & Engineering Ecosystem](docs/CREATIVE-ENGINEERING-ECOSYSTEM.md): application catalog, coding tools, 3D, video, VFX, audio, adapters, security and certification requirements.

These files define the target and the work to complete. They do not mean every listed feature is already implemented or verified.

## 16. Creative & Engineering Tool Ecosystem

MNA Studio is designed to connect software engineering tools and professional creative applications through a common connector registry and task-aware Tool Broker.

The target ecosystem covers:
- software engineering: filesystem, terminals, Git, GitHub/GitLab, LSP/DAP, build/test, browser, Docker, databases and CI/CD;
- 3D/CAD and real-time: Blender, Cinema 4D, Maya, 3ds Max, Houdini, Unreal Engine, Unity and CAD/asset tools;
- video/VFX/audio: After Effects, Premiere Pro, DaVinci Resolve, Nuke/Fusion, OBS, FFmpeg, OpenTimelineIO and audio automation.

Not every application has a vendor-native MCP. Connectors may use official MCP, community MCP, MNA adapters over documented APIs/SDKs/CLIs, or standard file interchange. The registry must report the actual integration type and version status.

See [Creative & Engineering Tool Ecosystem](docs/CREATIVE-ENGINEERING-ECOSYSTEM.md) for the application catalog, adapter contracts, security model, cross-application workflows and certification plan.
