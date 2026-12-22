---
title: "MNA Studio — Canonical State Machines"
doc_id: DOC-STATE-MACHINES
doc_type: architecture
status: Target
owner: "شرکت مبتکران نیک افزار"
lang: en
version: 1.0.0
last_reviewed: 2026-12-19
related:
  - ADR-003-durable-jobs.md
  - CHAT-STREAMING-AND-EXECUTION-TRACE.md
  - API-CONTRACT.md
  - delivery/MILESTONES.md
---

# MNA Studio — Canonical State Machines

> **Authority:** This is the single normative state model for Job, Step, Approval and event sequencing. Other documents may describe user-visible projections but must not introduce a competing durable state set.
> **Status:** Target contract; the complete persistent worker and recovery implementation is not yet verified.

## 1. Design rules

1. Job is the durable unit of work. It outlives a browser tab and any one HTTP request.
2. Turn and Step are child execution records. A Turn is not a second independent long-running job state machine.
3. State transitions are server-owned, validated and persisted transactionally with their event.
4. A worker lease/heartbeat is metadata attached to a Job, not an additional user-visible state.
5. Browser disconnect does not pause, cancel or fail a Job.
6. A tool side effect is never retried merely because its response was lost. First reconcile its execution intent/receipt against the observed target state.
7. Every state and event has a stable schema version and correlation identifiers.

## 2. Canonical Job states

| State | Meaning | Allowed next states |
|---|---|---|
| `queued` | Accepted and waiting for a worker/capacity | `running`, `cancelled` |
| `running` | A worker owns a valid lease and is executing bounded steps | `waiting_approval`, `pausing`, `completed`, `failed`, `cancelling`, `recoverable` |
| `waiting_approval` | A specific side effect is blocked on a valid approval decision | `running`, `cancelling`, `cancelled`, `recoverable` |
| `pausing` | Pause requested; current bounded operation is reaching a safe boundary | `paused`, `failed`, `recoverable` |
| `paused` | Safe checkpoint persisted; no worker may execute the next step | `queued`, `cancelled` |
| `recoverable` | Lease expired or worker stopped; incomplete operations are being reconciled | `queued`, `failed`, `cancelled` |
| `cancelling` | Cancellation requested; active adapter is being stopped/reconciled | `cancelled`, `failed`, `recoverable` |
| `completed` | All acceptance criteria have passed and final evidence is persisted | terminal |
| `failed` | Job cannot proceed under the current attempt/policy | `queued` only through an explicit retry action and policy check |
| `cancelled` | Cancellation completed and resulting side effects are reconciled | terminal |

`completed`, `failed` and `cancelled` are terminal for that attempt. An explicit retry creates a new attempt linked to the original Job; it does not erase the failed attempt or blindly replay side effects.

## 3. Transition invariants

- `queued → running` requires an atomic worker claim and lease.
- Only one unexpired lease may own a Job at a time.
- Every `running` worker emits heartbeats. A lease reaper marks an expired Job `recoverable`; it does not immediately run the last tool again.
- `running → waiting_approval` persists the exact pending approval before notifying the UI.
- `waiting_approval → running` requires an accepted, unused, unexpired approval whose binding still matches the exact server, tool, schema hash, canonical argument hash, project/session scope and turn.
- `running → pausing → paused` occurs only at a safe boundary after the active tool is complete or reconciled.
- `running → cancelling → cancelled` must capture the outcome of the active operation. Cancellation of inference must not terminate the model runtime process.
- `running → completed` requires verification against the Job's acceptance criteria, not merely a model statement that work is finished.
- `failed → queued` requires an explicit retry decision and a new attempt identity.

## 4. Step states

A Step is a bounded unit within a Job.

| State | Meaning |
|---|---|
| `pending` | Planned, not yet claimed |
| `running` | Currently executing |
| `waiting_approval` | Requires an approval before execution continues |
| `succeeded` | Verification passed and receipt/evidence persisted |
| `failed` | A known failure occurred |
| `unknown_outcome` | External effect may have occurred, but completion is not known; reconcile before retry |
| `skipped` | Explicitly skipped with reason |
| `cancelled` | Cancelled before/at a safe boundary |

A Step may not be marked `succeeded` from an exit code alone when its acceptance criterion requires inspecting the resulting file, process, scene, render or other side effect.

## 5. Turn lifecycle is a projection, not a competing Job machine

The UI may display the following turn phases, but they are derived from Job/Step transitions and model/runtime events:

`accepted → resolving → context_building → queued → prefill → generating → planning → tool_proposed → waiting_approval → tool_running → reconciling → context_updating → verifying → completed`

`failed`, `cancelled` and `paused` are mapped from the owning Job. `model_loading`, `warming` and `runtime_ready` belong to the Runtime lifecycle, not to the Turn state machine. `prefill` and `generating` are inference phases. `tool_streaming` is execution telemetry attached to a Step.

A Turn may contain multiple inference rounds and multiple tool Steps. A tool call does not end the Turn. The orchestrator continues until an explicit stop condition, a required approval, a budget limit, cancellation or verified completion.

## 6. Approval states and binding

Approval states: `pending`, `approved`, `rejected`, `expired`, `consumed`, `revoked`.

An approval binds to:

- Job, Turn, Step, session and project IDs;
- connector/server identity and version;
- tool name and tool schema hash;
- canonical argument hash;
- permission scope and risk class;
- approver identity and decision timestamp;
- expiry and single-use nonce.

Any change to the arguments, scope, connector identity or schema invalidates the approval. A rejection never executes the operation. Server-supplied MCP annotations are hints, not authorization evidence.

## 7. Tool side-effect protocol

`proposed → validated → policy_checked → approval_pending (when required) → intent_persisted → executing → receipt_persisted → side_effect_reconciled → verified`

For an uncertain completion, state becomes `unknown_outcome`. The next worker inspects the target system using a fresh read and records `reconciled_complete`, `reconciled_not_applied` or `requires_operator`. Only `reconciled_not_applied` may be eligible for a retry, subject to idempotency policy.

## 8. Durable event contract

Each durable event has:

- `event_id` (globally unique), `job_id`, `sequence` (monotonic within Job);
- optional `turn_id`, `step_id`, `approval_id`, `tool_call_id`;
- `trace_id`, `schema_version`, `type`, `source`;
- `occurred_at` UTC timestamp;
- structured payload and redaction/provenance metadata.

The Job state mutation and its `job.state_changed` event are committed in one database transaction. Important events are persisted before SSE broadcast. Client replay deduplicates by `event_id` and preserves `sequence` ordering. Large stdout/stderr payloads are stored as artifacts; the event carries a bounded preview and artifact offset/reference.

## 9. Restart and recovery algorithm

1. On worker startup, inspect leases and heartbeat timestamps.
2. Expired leases transition the owning Job to `recoverable` transactionally.
3. Reconcile any Step with an `intent_persisted` record but no terminal receipt.
4. Preserve all completed receipts, approvals, transcript events and artifact references.
5. Rebuild the next Working Context Pack from canonical records and verified checkpoints.
6. Requeue only safe-to-resume work; require operator review for ambiguous external effects.
7. Emit recovery events and allow the UI to reconnect by Job ID and Last-Event-ID.

The phrase “multi-hour durable execution” is permitted only after crash/restart fault-injection tests, lease expiry tests, approval recovery and duplicate-side-effect prevention pass.

## 10. Related decisions

- `ADR-003-durable-jobs.md` — durable Job over long-held HTTP request.
- `API-CONTRACT.md` — API, event streaming and compatibility.
- `CHAT-STREAMING-AND-EXECUTION-TRACE.md` — user-facing phases and timeline.
- `EXECUTION-PLAN.md` / `delivery/MILESTONES.md` — implementation sequence and release gates.
