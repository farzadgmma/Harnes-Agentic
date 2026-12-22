# MNA Studio — Algorithm Reference

This document describes the algorithms that define the target behavior of MNA Studio. It deliberately distinguishes algorithm specifications from currently integrated code. See the implementation matrix at the end.

## 1. Virtual Project Context (VPC)

### Objective

Provide a project-scale knowledge pool that can greatly exceed the selected model's context window. The VPC is external, persistent and searchable. It is not a prompt and is not copied wholesale into model input.

Let:
- (C_m): model's native context capacity;
- (C_r): runtime-accepted context capacity;
- (C_p): provider/API input capacity, if applicable;
- (C_e = \min(C_m,C_r,C_p)): effective capacity, ignoring unknown limits only with an explicit uncertainty marker;
- (O): output reservation;
- (G): framing/tokenizer safety margin;
- (W = C_e - O - G): maximum safe working-input budget;
- (V): the total external project corpus, which has no requirement to fit inside (C_e).

A project corpus with an estimated 20M tokens may be processed through repeated retrieval and execution cycles by an 8K model, but the model never receives all 20M tokens at once.

### Data layers

1. **Canonical ledger:** original conversation messages, tool calls/results, approval decisions, source snapshots, diffs, logs and artifacts. Append-only or immutable-versioned.
2. **Structured execution state:** objective, acceptance criteria, plan, current step, changes, tests, blockers, assumptions, pending approvals and next action.
3. **Hierarchical summaries:** turn, phase, task, module and project summaries with source ranges and file hashes.
4. **Memory index:** working, episodic, semantic, procedural, decision, constraint and artifact memories.
5. **Retrieval indexes:** exact identifier/lexical index, optional vector index, code dependency graph and metadata filters.

Compaction may create or replace a derived summary version, but never deletes the canonical ledger.

## 2. Model-adaptive context budgeting

Every request is built against the currently active runtime capability report. Never hard-code 8K or 512K as a product-wide assumption.

### Effective capacity

Discover, in order:
1. model metadata or declared native maximum;
2. actual load configuration accepted by the runtime;
3. server/provider input limit and output cap;
4. tokenizer identity and counting mode.

The planner records the source and confidence for each number. An unsupported 512K request must be rejected or visibly capped; a UI value alone is not evidence of a 512K window.

### Adaptive allocation algorithm

The planner starts with protected content and then allocates remaining tokens to task-dependent evidence.

Protected categories:
- platform/system/security instructions;
- explicit user constraints and project rules;
- current user request;
- pending approval and active side-effect identity.

Flexible categories:
- current plan and execution state;
- tool definitions required by the current operation;
- pinned/decision memory;
- retrieved code/source evidence;
- hierarchical summaries;
- recent complete turns.

Pseudocode:

~~~text
capacity = resolve_effective_context_capabilities(runtime, model, provider)
budget = capacity.input_limit - output_reserve - tokenizer_margin - template_margin

protected = assemble_protected_instructions_and_constraints()
if exact_or_conservative_tokens(protected) > budget:
    return CONTEXT_BUDGET_BLOCKED(protected_size, budget)

task = classify_task(goal, active_step)
tools = select_minimal_tool_schemas(task.required_capabilities)
state = load_verified_execution_state(project, session, job)
memory = retrieve_pinned_and_decision_memory(task, state)
evidence = hybrid_retrieve(task, state, memory)
history = select_recent_complete_turn_groups(session.transcript)

pack = allocate_by_marginal_utility(
    budget,
    protected,
    state,
    tools,
    memory,
    evidence,
    history,
    task_specific_weights(task)
)

while estimate_tokens(pack) > budget:
    pack = remove_lowest_value_flexible_item(pack)
    # Never remove protected items or split tool call/result groups.

validate_provenance(pack)
validate_active_goal_and_next_step(pack)
return pack
~~~

A code-edit task gives more budget to source code, symbols, tests and diffs. A planning task gives more to architecture and decision memory. A tool-heavy step reduces tool schema count and reserves more room for tool results. The allocator is not a fixed percentage split.

### Token estimation hierarchy

1. Exact tokenizer for the selected model/template.
2. Provider/server reported prompt usage for a previous request.
3. Known family tokenizer adapter, with compatibility check.
4. Conservative UTF-8 byte heuristic, labelled as an estimate.

Never expose an approximate token count as exact. Account for role framing, tool schema serialization and chat-template tokens where the server provides evidence.

## 3. Hybrid retrieval and evidence ranking

Retrieval is the bridge between a small model window and a large project corpus.

### Candidate generation

- Exact lookups for file paths, symbol names, URLs, hashes, issue IDs, stack traces and command names.
- Lexical search (SQLite FTS5 initially) for source code and documentation.
- Optional embedding/vector search for semantic similarity.
- Dependency expansion for imports, references, call sites, tests and related modules.
- Structured filters for project, branch, file type, source version, recency and job/session scope.

### Evidence scoring

A candidate item receives a normalized score:

~~~text
score(item, task) =
    w_semantic * semantic_relevance
  + w_lexical  * identifier_and_term_match
  + w_authority * source_authority
  + w_freshness * source_freshness
  + w_verified  * verification_level
  + w_recency   * recency
  + w_dependency * dependency_proximity
  + w_task      * active_step_alignment
  - w_stale     * staleness_penalty
  - w_duplicate * redundancy_penalty
~~~

Weights depend on task type. Exact symbol/path match outranks semantic similarity for source edits. A current source file outranks an old summary. A test result with a timestamp and exit code outranks an unverified assistant statement.

### Provenance requirements

Every retrieved excerpt includes:
- project and source ID;
- path or artifact URI;
- line range or event range;
- content hash/version;
- retrieval reason and score;
- source verification status.

The agent should reopen the current source before modifying it. Summaries guide retrieval; they are not a substitute for the source.

## 4. Adaptive compaction algorithm

Compaction is not deletion. It is versioned transformation of the model-facing working set.

### Trigger policy

Trigger based on:
- predicted input overflow on the next request;
- budget usage crossing a model-specific threshold;
- oversized tool output;
- phase completion or checkpoint;
- source change invalidating a prior summary;
- provider context-length error;
- explicit user request;
- idle-time maintenance.

Different models and tasks use different triggers. A 512K model should not compact at an 8K token threshold simply because that was the default for a small model.

### Compaction transaction

1. Freeze a source snapshot: transcript/event range, state version and file hashes.
2. Identify completed turns/phases and large artifact bodies.
3. Extract verifiable facts into structured state records.
4. Generate a proposed summary with required fields.
5. Verify summary references and preserve exact paths, hashes, decisions and test status.
6. Detect changes that occurred while summarization was running.
7. Persist a new immutable summary version linked to its source snapshot.
8. Rebuild the prompt projection from canonical sources and the latest valid summary.
9. Measure again; compact or retrieve further only if the resulting pack still exceeds budget.

### Compaction quality gate

The summary is rejected if it loses:
- active objective or acceptance criteria;
- protected user/project constraints;
- current task step and next action;
- uncommitted file changes and their hashes;
- failed attempts that affect the current diagnosis;
- test/build status and evidence;
- open blockers and unresolved questions;
- pending approvals or uncertain non-idempotent operations;
- source references for critical facts.

### Artifact externalization

A large tool result is stored outside the prompt with:
- content hash;
- path/object ID;
- tool execution ID;
- timestamp;
- bounded preview;
- extraction/index metadata.

The model sees a short artifact descriptor and retrieves exact slices when necessary. This retains auditability while controlling prompt cost.

### Hierarchical recomposition

For a new request, build from:
- project-level stable architecture summary;
- relevant module summary;
- active job checkpoint;
- session/phase summary;
- exact recent turns;
- freshly retrieved source evidence.

Do not repeatedly summarize a summary without consulting the canonical sources. That creates semantic drift.

## 5. Memory consolidation and contradiction handling

Memory is not a single vector database.

Memory records are classified as working, episodic, semantic, procedural, decision, constraint or artifact memory.

Each item stores:
- scope (global/project/session/job);
- source/provenance;
- source hash and version;
- confidence and verification level;
- importance and recency;
- created/updated/last-confirmed timestamps;
- status (active, stale, superseded, disputed, archived);
- links to conflicting or superseding items.

Consolidation rules:
- merge only semantically equivalent facts with compatible provenance;
- preserve contradictions as separate claims with source and time;
- mark old facts superseded when a newer verified source replaces them;
- never rewrite explicit user constraints into model-generated interpretation;
- require source revalidation before promoting inferred memory to verified memory;
- allow users to pin, edit, reject or delete memory items.

## 6. Durable agent loop

Long tasks are represented as durable Jobs, not one long HTTP request.

### Agent step cycle

1. Claim a job under a lease.
2. Load task state, constraints, plan and last checkpoint.
3. Select one bounded step with explicit completion criteria.
4. Construct a model-specific context pack.
5. Request a plan/action from the model.
6. Parse and validate structured tool calls.
7. Evaluate policy and require approval where needed.
8. Execute the tool through a bounded adapter.
9. Store full execution receipt and artifact references.
10. Verify actual side effects using fresh observations.
11. Update the plan/state ledger and write a checkpoint.
12. Compact/retrieve as needed, then continue or wait.

The loop is an explicit state machine, not recursive in-memory function calls.

### Job states

مجموعه‌ی stateها، transitionهای قانونی، stateهای Step، recovery و approval binding فقط در STATE-MACHINES.md تعریف می‌شود. این مرجع الگوریتمی از همان ماشین استفاده می‌کند و state enum موازی ایجاد نمی‌کند.

Turn status یک projection از Job state به‌علاوه‌ی activity phase جاری است؛ activityهایی مانند prefill، generating، tool output و verification نباید به‌عنوان state پایدار Job ذخیره یا با terminal state اشتباه گرفته شوند.

### Side-effect safety and idempotency

For each tool call:
- create a stable execution ID and argument hash;
- bind approval to that exact hash and a defined expiry;
- persist execution intent before calling the external side effect;
- persist the receipt/result after completion;
- reconcile incomplete executions after a crash.

Never blindly retry a non-idempotent operation whose completion is unknown. Observe the target state first, then decide whether retry is safe.

## 7. Multi-agent and delegation strategy

Subagents are bounded workers, not uncontrolled copies of the parent prompt.

Every child task declares:
- goal and acceptance criteria;
- parent job and dependency IDs;
- allowed project/file scope;
- tool capability grants;
- model/runtime profile;
- context and token budget;
- wall-clock and step budget;
- output schema and artifact destination.

The orchestrator dispatches independent tasks concurrently, collects structured results, verifies them and merges only non-conflicting changes. File ownership/worktree isolation is required for parallel edits to avoid write races.

A child cannot expand its permission scope. Parent approval is not inherited for new side effects unless explicitly granted by policy.

## 8. Runtime resource planning

The planner separates:
- GPU/VRAM: offloaded layers/tensors, GPU KV cache and scratch buffers;
- host RAM: CPU tensors, CPU MoE experts, host KV cache, batch buffers and process memory;
- storage: model files, mmap-backed reads, lazy tensor data, caches and temporary files;
- OS page cache and pagefile/swap.

A storage path is not an arbitrary memory pool. mmap and lazy loading influence file-backed access and residency; Windows controls page cache and paging behavior. Do not present SSD as a percentage of tensor allocation.

Resource estimates use model metadata, quantization/file size, layer count, KV dimensions, context slots, cache types and backend device reports. Estimates are confidence-labelled and must include backend overhead/headroom. Actual runtime logs and telemetry are authoritative.

## 9. Observability and evaluation

Every request, retrieval pack, compaction, job transition, model load and tool execution receives trace/correlation IDs.

Measure:
- effective context and prompt token usage;
- retrieval candidates, recall and selected evidence;
- summary source coverage and stale-summary rate;
- compaction latency and preserved-fact score;
- model prefill/generation latency;
- tool execution latency and result sizes;
- job recovery and duplicate-side-effect rate;
- resource estimate error vs measured usage;
- task completion and test/regression results.

### Evaluation matrix

Run context tests at 8K, 16K, 32K, 128K and 512K only where the selected model/runtime supports them. Test Persian/English/code, large repositories, multiple phases, tool-heavy workflows, conflicting project decisions and process restarts.

A system is not considered production-grade merely because the prompt fits. It must retrieve correct sources, preserve state, verify changes and resume safely.

## 10. Implementation status

### Implemented foundation
- context budget primitive and conservative UTF-8 estimate;
- complete-turn selection helper;
- job state transition contract;
- initial SQLite WAL schema for projects, sessions, messages, summaries, memory, jobs, events, checkpoints, approvals, model/runtime records, tool executions and audit events;
- initial runtime capability discovery and resource estimates.

### Not yet integrated end-to-end
- VPC repositories and source/artifact indexing;
- tokenizer registry and exact per-model counting;
- hybrid lexical/vector retrieval and reranking;
- quality-gated compaction in the live Agent loop;
- background compaction scheduler;
- durable worker with leases/heartbeats/recovery;
- persistent approvals and side-effect reconciliation;
- subagent scheduler and isolated worktrees;
- streaming job events and context-inspector UI.

The implementation must be promoted from “foundation” to “complete” only after the corresponding integration and recovery tests pass.
