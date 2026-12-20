# MNA Studio — Virtual Context Fabric and Adaptive Context Engineering

**Status:** Architecture specification
**Principle:** The model's context window is not the harness's memory capacity.

## 1. Non-negotiable distinction

MNA Studio exposes three independent concepts:

1. **Model Context Window (MCW):** the maximum input/context length the selected model and runtime actually accept for one inference request. Examples may include 8K, 32K, 128K or 512K. The effective limit is discovered and validated for the specific model, runtime adapter, provider input limit and selected load configuration.
2. **Working Context Budget (WCB):** the subset of that window that the Context Engine allocates for one request. It is smaller than the effective input limit because system/project instructions, tool definitions, prompt framing, output reservation and safety margin consume tokens.
3. **Virtual Project Context (VPC):** the complete external knowledge and execution corpus available to the harness across an entire project/session/job. This includes canonical messages, tool events, source files, diffs, artifacts, logs, plans, project rules, summaries, memories and indexes. Its size is independent of the model's per-request context window. A UI may describe a corpus as equivalent to 20M tokens, but this is a searchable external corpus, not a claim that the model sees 20M tokens in one prompt.

A model with an 8K window can work on a very large project because the harness retrieves relevant evidence, executes bounded steps, persists outcomes and reconstructs the next request. It cannot reason over every item in a 20M-token corpus simultaneously. Retrieval and verification are core correctness mechanisms, not optional optimizations.

## 2. Runtime truth and context discovery

The Context Engine must not infer the active model window from a user-entered number alone.

For each RuntimeInstance, store:
- model's declared/native context capability, when known from trustworthy metadata;
- user-requested context length;
- runtime-accepted/effective context length;
- provider/API input limit, when separately reported;
- output token limit;
- tokenizer identity/version and counting confidence;
- runtime adapter ID/version;
- context settings timestamp and source evidence.

The effective input limit is the smallest applicable supported limit. If a user requests 512K but the model, runtime build, architecture metadata, provider or available memory cannot support it, MNA Studio must reject or cap the request explicitly and show the exact reason. Never silently pretend the window is 512K.

The Runtime Gateway returns a typed capability and effective-configuration report. UI status values are: requested, accepted, applied, unsupported, capped, ignored or failed. Runtime logs and provider usage are retained as evidence.

## 3. Virtual Context Fabric

The VPC is a persistent, multi-level, queryable knowledge fabric, not one giant prompt string.

### 3.1 Canonical source layer

Immutable or versioned source-of-truth records:
- complete session transcript and message parts;
- model/tool request and response payloads with secrets redacted;
- tool execution receipts and approval decisions;
- project files, source snapshots, diffs and line-range references;
- terminal/browser output, build logs, test results and generated artifacts;
- plans, task state transitions and checkpoints.

Canonical source records are never deleted or overwritten by compaction. Retention policies may archive or prune data only through explicit user policy and with backup/audit.

### 3.2 Structured state layer

Fast, queryable records that describe the current state:
- task objective, acceptance criteria and non-goals;
- current plan, dependency graph, active step and next action;
- files inspected/changed, hashes and dirty worktree state;
- decisions, constraints and rejected alternatives;
- known errors, failed attempts and verified test evidence;
- open questions, blockers, risks and pending approvals;
- runtime/tool configuration and environment assumptions.

State updates are event-sourced or transactionally recorded. The state ledger is not generated only from a model summary; important changes must be grounded in execution events and artifacts.

### 3.3 Hierarchical summaries

Build layered summaries with provenance:
- turn summary;
- session/phase summary;
- task/job checkpoint;
- module/package summary;
- project architecture summary;
- repository map and dependency overview.

Every summary records source event IDs/ranges, file paths, source hashes, model/tokenizer used, creation time, compaction policy version and validation status. Summaries are derived hints, not authoritative copies of source code or tool receipts.

### 3.4 Memory classes

Keep distinct, independently manageable memory types:
- **Working memory:** current request, current step, relevant latest results.
- **Episodic memory:** what happened in a session/job, in chronological order.
- **Semantic memory:** stable facts about project architecture, code conventions, APIs and domain concepts.
- **Procedural memory:** verified workflows, build/test commands and operating procedures.
- **Decision memory:** accepted decisions, reasons, rejected approaches and consequences.
- **Constraint memory:** explicit user constraints, safety rules, file/system boundaries and non-goals.
- **Artifact memory:** descriptors, hashes, locations and retrieval metadata for large outputs.

Memory items include provenance, confidence, scope, recency, importance, source hashes and lifecycle state. User-authored instructions cannot be demoted by an automatically generated summary.

## 4. Retrieval and working-set construction

For every model request, build a task-specific Working Set instead of attaching the whole VPC.

Retrieval pipeline:
1. Parse the active goal and current step into query facets.
2. Identify hard constraints, protected instructions, pending approvals and required artifacts.
3. Resolve exact identifiers first: file paths, symbols, URLs, issue IDs, command names, hashes and error strings.
4. Retrieve project/session memory using lexical search (SQLite FTS5 or equivalent).
5. Optionally add vector retrieval, reranking or graph expansion when an embedding/reranker adapter is available.
6. Expand through code dependencies, imports, call sites, tests, related files and task dependencies.
7. Rank evidence by relevance, authority, source freshness, verification level, recency and task importance.
8. Deduplicate equivalent evidence while preserving competing versions and provenance.
9. Materialize small snippets with path, line range, source hash and retrieval reason.
10. Build the final prompt pack under the actual WCB using the correct model tokenizer or a labelled conservative estimate.

Retrieval must use exact source references. A summary that says “authentication is in auth.py” is not enough; the model should receive the relevant current lines from that file when editing it.

Use a hybrid approach:
- lexical/identifier search is authoritative for exact code symbols and errors;
- vector search helps discover semantically related material but is not the only retrieval path;
- dependency graph expands code context;
- reranking chooses among candidate evidence;
- source files and command outputs remain the verification layer.

## 5. Adaptive Working Context Budget

For each request:

~~~text
effective_input_limit = min(model_native_limit, runtime_effective_limit, provider_input_limit_if_known)
working_input_budget = effective_input_limit - output_reserve - safety_margin
~~~

Then allocate the input budget dynamically across:
- immutable system/security instructions;
- user and project constraints;
- current goal and active plan;
- structured state ledger;
- pinned memory and decision memory;
- tool schemas actually needed for this step;
- retrieved source evidence;
- recent complete turns;
- relevant summaries.

Allocation is task-dependent. A code-edit request needs more source/test evidence; a planning request needs more architecture/decision memory; a tool-heavy step needs smaller tool outputs and a larger action/result reserve. Do not reserve an arbitrary fixed percentage for every category.

Hard constraints:
- Never discard the current user request, system/security policy, explicit user constraints, pending approval state or active operation identity.
- Keep assistant tool-call and matching tool-result records atomic.
- Do not split structured tool-call JSON or code blocks when selecting recent history.
- Preserve exact recent turns where possible.
- If protected content alone exceeds the budget, fail with a visible diagnostic and request a smaller scope; do not silently remove protected content.
- Keep a margin for tokenizer mismatch, chat template overhead and provider-specific framing.
- Treat output budget separately from input budget.

## 6. Adaptive compaction engine

Compaction is a scheduled maintenance operation on the VPC and a prompt projection operation. It is not just “summarize old chat and delete messages”.

### 6.1 Triggers

Trigger compaction based on measured/estimated input usage and operational events:
- before the next prompt would exceed the safe Working Context Budget;
- after unusually large tool output or file ingestion;
- at task phase/checkpoint boundaries;
- after a successful code change/test milestone;
- when the model/provider reports context overflow;
- when the user explicitly requests compaction;
- in background when idle and a future context threshold is likely to be reached.

Use model-specific thresholds. A fixed token count is not portable between 8K and 512K models.

### 6.2 Compaction operations

- Store large outputs as artifacts and replace prompt text with a short descriptor plus exact reference.
- Summarize completed phases and retain active/recent turns.
- Extract verified state changes into structured records.
- Build or refresh module/project summaries after source changes.
- Mark stale summaries invalid when referenced source hashes change.
- Preserve decisions, constraints, acceptance criteria, pending actions and failed-attempt history.
- Keep alternative or contradictory facts separate with provenance rather than flattening them into one possibly false statement.
- Reconstruct the prompt from canonical data after compaction, not by repeatedly summarizing the previous summary alone.

### 6.3 Background compaction

Background compaction may create draft summaries while a job continues, but must not race with uncommitted project changes or alter the active context without validation.

A compaction transaction:
1. snapshot source event range and file hashes;
2. generate proposed summary/state updates;
3. validate required fields and references;
4. check whether source state changed during summarization;
5. if changed, mark stale and retry against a new snapshot;
6. persist a new immutable summary version;
7. leave canonical records unchanged.

### 6.4 Compaction quality gates

Before accepting a compacted working set, validate that it preserves:
- active objective and acceptance criteria;
- explicit user constraints and project rules;
- decisions and their rationale;
- changed file paths and artifact hashes;
- test/build results and their status;
- pending approvals and non-idempotent operation status;
- current plan step, blockers and next action;
- references to exact source evidence.

If a critical fact has no source reference, mark it unverified and retrieve the source again. Summaries are never allowed to convert an uncertain claim into a verified fact.

## 7. Small-window agent strategy

A model with 8K tokens should operate with a small, carefully assembled per-turn context and a large external memory fabric.

The agent loop:
1. Load the durable task state and active plan.
2. Select one bounded subtask.
3. Retrieve only the relevant source, project memory, instructions and tools.
4. Build a prompt with explicit context budget and output reserve.
5. Ask the model to plan or perform the bounded action.
6. Validate proposed tool calls and apply policy/approval.
7. Execute tools and store full outputs/artifacts outside the prompt.
8. Verify effects using fresh filesystem/process/test evidence.
9. Update structured state, decisions, project memory and task progress.
10. Compact/retrieve again before the next step.

A model does not need to remember the whole repository in its KV cache to work on a repository. The harness must keep reliable external state and repeatedly supply relevant evidence. This can make large tasks feasible with small-window models, but does not guarantee the same reasoning quality or global awareness as a truly large-context capable model. Correctness depends on retrieval coverage, task decomposition, source verification and test feedback.

## 8. Large-window model strategy

For 128K/512K/1M-class windows:
- allow larger Working Sets when the runtime actually accepts the window and the resource planner approves memory headroom;
- expand recent history and cross-module evidence when beneficial;
- still retain source-of-truth artifacts and summaries;
- keep tool outputs bounded and references resolvable;
- avoid filling the entire window by default, because large prompts increase prefill cost and can dilute relevance;
- compact on a ratio/threshold adapted to the runtime and task, not only when the hard limit is reached.

A large window is an available capacity, not a mandate to stuff every project file into the prompt.

## 9. Task-scale context vs model context

The UI must display two different views.

### Model Context panel
- native/effective model window;
- runtime-requested and runtime-accepted context;
- input tokens used;
- output tokens reserved/used;
- tool schema cost;
- estimated vs exact token count;
- safety margin;
- next compaction threshold.

### Project Memory panel
- total indexed files and source artifacts;
- total canonical events/messages;
- approximate VPC size in tokens/bytes;
- number of session/module/project summaries;
- memory classes and pinned constraints;
- searchable/retrievable corpus status;
- stale/failed index counts;
- provenance coverage.

Never call VPC the model's “20M context window”. Label it Virtual Project Context or Project Knowledge Pool.

## 10. Long-running job integration

The VPC is scoped to Project, Session and Job:
- Project memory survives sessions.
- Session memory preserves conversational/decision continuity.
- Job memory preserves plan, progress, exact active step, tool receipts, checkpoints and recovery state.
- Worker checkpoints reference source artifacts and context pack version.
- On restart, restore from durable job state and rebuild the next Working Set from the VPC. Do not depend on in-memory prompt history.
- A task can run for hours only when Durable Jobs, leases, heartbeats, bounded retries, idempotency reconciliation and pause/resume are implemented and tested.

## 11. Model/engine abstraction

The Context Engine depends on model capabilities, not engine-specific flags:
- max_context_tokens
- effective_input_tokens
- max_output_tokens
- tokenizer_id
- token_counting_mode (exact/provider/estimated)
- supports_native_compaction
- supports_prompt_cache
- supports_streaming
- supports_tool_calling
- tool_schema_limit or estimated schema budget

The runtime adapter reports actual capabilities and applied limits. The Context Engine chooses a policy from the effective values. Different engines may use different chat templates and tokenizers, so token counts must be tied to the selected model/runtime.

## 12. Evaluation and testing

Build an evaluation suite across 8K, 16K, 32K, 128K and 512K contexts where supported.

Test corpora:
- multilingual Persian/English and code;
- repositories with large numbers of files;
- sessions with long tool outputs and repeated failures;
- projects with conflicting/updated architecture decisions;
- compaction across many task phases;
- restart and recovery while waiting for approval;
- changed source files after summary creation;
- exact code retrieval after several compaction cycles.

Metrics:
- prompt overflow rate;
- source retrieval recall at relevant file/symbol level;
- unsupported-claim rate;
- summary fact preservation;
- stale summary detection rate;
- task completion and regression-test pass rate;
- tool execution replay/duplication rate;
- token/prefill cost and wall-clock duration;
- context construction latency.

Do not optimize solely for the smallest prompt. The target is correctness and useful task completion at a reasonable compute cost.

## 13. Implementation sequence

1. Extend model/runtime capability metadata to distinguish native, requested and effective context limits.
2. Introduce canonical event/artifact storage and stable source references.
3. Implement structured task/project state and memory records.
4. Add lexical retrieval and exact source materialization.
5. Add Context Pack builder with tokenizer-aware budget and provenance.
6. Add hierarchical summaries and compaction quality gates.
7. Integrate Context Pack into every Agent request and tool cycle.
8. Add durable Job checkpoints and recovery from the VPC.
9. Add optional embeddings/reranking as pluggable retrieval accelerators.
10. Build context diagnostics and cross-window evaluation suite.

## 14. Claims policy

MNA Studio may claim:
- “8K model can work on a large project using external memory and retrieval” only after end-to-end tests demonstrate it.
- “20M-token Virtual Project Context” only when the indexed corpus/storage actually reaches and searches that scale.
- “No context loss” only if referring to preservation of canonical source records, not semantic compression.
- “Long-running task recovery” only after restart, lease-expiry and idempotency tests pass.

It must never claim:
- that an 8K model receives or reasons over 20M tokens simultaneously;
- that summaries are lossless;
- that a configured 512K context was accepted without runtime evidence;
- that more prompt tokens always improve answer quality.
