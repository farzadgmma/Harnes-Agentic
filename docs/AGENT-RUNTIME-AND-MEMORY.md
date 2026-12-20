# Agent Runtime, Memory Fabric and Long-Running Work

## 1. Purpose

The Agent Workbench is designed for project-scale engineering and research. Its memory capacity is not tied to the selected model's context window. The model sees a bounded Working Context Pack for each decision; the harness maintains the complete Virtual Project Context externally.

An 8K-window model may be used for a large repository when the harness can reliably retrieve the correct files, decisions, tests and recent execution state. It does not mean the model sees millions of tokens simultaneously or that compression preserves every detail semantically.

## 2. Agent execution architecture

The execution path is:

1. User goal and project scope.
2. Durable job creation.
3. Plan generation with acceptance criteria.
4. Task decomposition and dependency graph.
5. Context Pack assembly.
6. Model inference and structured action proposal.
7. Tool-schema validation and policy evaluation.
8. Approval when required.
9. Bounded tool execution.
10. Artifact capture and side-effect verification.
11. Durable state update and checkpoint.
12. Re-retrieval/compaction and next step.

The model is a planner/reasoner. The harness is responsible for persistence, permission, execution, verification, memory and recovery.

## 3. Memory planes

### Working memory
Only the current objective, active subtask, next action, recent observations and selected source evidence. This plane is rebuilt on every inference request.

### Episodic memory
Chronological record of what happened: user messages, plans, model decisions, tool calls, approvals, tool receipts, errors, retries and results.

### Semantic project memory
Verified architecture, module responsibilities, code conventions, domain terms, API contracts and project facts. Every fact links to source files/line ranges or verified tool events.

### Procedural memory
Known-good command sequences, build/test workflows, operational procedures and recovery recipes. Each procedure records the environment/version in which it was verified.

### Decision memory
Accepted architectural/design decisions, rationale, alternatives, consequences and superseding decisions.

### Constraint memory
User constraints, non-goals, safety boundaries, filesystem restrictions, dependency and performance requirements. User-authored constraints have precedence over model-generated summaries.

### Artifact memory
Large files, logs, screenshots, diffs, test outputs, generated assets and external references. The model sees a concise descriptor and retrieves exact portions as needed.

These planes are independently searchable and governed. Do not combine all memory into one opaque vector database.

## 4. Virtual Project Context (VPC)

The VPC is the complete searchable project corpus:
- canonical session and job history;
- project sources and file versions;
- tool executions and outputs;
- test/build evidence;
- plan/checkpoint history;
- structured state and memory items;
- hierarchical summaries and indexes.

VPC size is independent from Model Context Window. The UI should present:
- model-native/effective input window;
- actual current prompt usage and reserved output;
- project corpus size in bytes and token-equivalent estimate;
- indexed source count and coverage;
- summary/memory counts;
- stale index and provenance coverage.

Never label a 20M-token project corpus as a 20M model context window.

## 5. Context Pack builder

The pack builder takes a task query and a model capability report. It:
- preserves system/security instructions and explicit user constraints;
- loads the structured job state and active plan;
- selects required tool schemas rather than sending every connected tool;
- retrieves exact identifiers and relevant source snippets;
- expands code dependencies and test references;
- attaches memory and summaries with provenance;
- selects recent complete interaction groups;
- reserves output and template/tokenizer margin;
- validates the resulting prompt against the effective input budget.

The exact tokenizer is preferred. Server-reported usage and known family tokenizers are alternatives. UTF-8 estimation is a conservative fallback with an explicit “estimated” label.

## 6. Adaptive compaction

Compaction triggers before an upcoming request risks overflow, after oversized tool output, at phase/checkpoint boundaries, after important source changes, on provider overflow, or by user request.

Compaction creates derived, versioned summaries. It never deletes the canonical transcript or artifact. Each compacted record stores the source range, file hashes, compaction policy version, creation time, model/tokenizer and validation result.

The quality gate protects:
- current objective and acceptance criteria;
- user constraints and project instructions;
- key decisions and rationale;
- modified file paths/hashes;
- test results and exact exit status;
- failures relevant to current diagnosis;
- pending approval and uncertain external side effects;
- current task phase and next action;
- resolvable source references.

If a source changes, dependent summaries become stale and must be refreshed. Summaries are navigational hints, not source truth.

## 7. Long-running jobs

A job is durable and independent from the browser page or one model HTTP request. It owns:
- a stable ID;
- project/session scope;
- objective, plan and task graph;
- active phase and progress;
- job state and event sequence;
- worker lease and heartbeat;
- checkpoint/context-pack version;
- tool execution receipts and approvals;
- outputs and artifacts.

The browser subscribes by job ID using an event stream and may disconnect/reconnect. The worker checkpoints after meaningful steps. On restart, an expired lease is reconciled and the job returns to a recoverable state. The next worker reconstructs the Working Context Pack from persisted state and evidence.

A multi-hour task is only truly supported when restart/recovery, idempotency, pending approval, bounded retries and duplicate-side-effect prevention have passed integration tests.

## 8. Tool governance

Tool availability, capability and approval are separate concerns:
- Registry discovers tool schemas and annotations.
- Policy Engine decides whether this session/job is allowed to invoke a capability.
- Approval binds the user decision to the exact arguments and scope.
- Execution Service invokes the adapter under time/output/process limits.
- Receipt storage captures the result and effect verification.
- Agent Orchestrator decides what to do next.

A connected MCP is not automatically trusted. MCP processes inherit OS permissions unless isolated. Terminal, write, process-control, network, browser and administration scopes must be independently configurable.

## 9. Subagents

Subagents receive explicit bounded task contracts:
- objective and acceptance criteria;
- allowed project directories;
- read/write and network capability grants;
- allowed tools;
- context and model budget;
- deadline, step limit and output schema;
- artifact/output location.

Independent tasks may run in parallel. Concurrent source edits require separate worktrees or file ownership. Parent orchestrator verifies subagent outputs and resolves conflicts; children cannot self-elevate permissions.

## 10. Current implementation boundary

The repository contains early foundations: budget planning, complete-turn selection, job state transitions, SQLite schema and MCP execution approval foundations. The complete VPC, live Agent compaction, persistent Worker, recovery loop, subagent scheduler and streaming workbench are not yet integrated. See docs/ROADMAP.md for delivery gates.
