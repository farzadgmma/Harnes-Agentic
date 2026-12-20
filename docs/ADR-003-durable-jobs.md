# ADR-003: Durable jobs instead of long-held chat requests

- **Status:** Accepted
- **Date:** 2026-12-19

## Context

A coding/research task may run for hours. A single HTTP request or in-memory asyncio task cannot provide reliable reconnect, pause, resume, approval persistence or crash recovery.

## Decision

Represent long work as a durable Job with:
- stable ID and owning project/session;
- goal, plan, active phase and progress;
- state machine and monotonic event sequence;
- worker lease and heartbeat;
- checkpoint and idempotency keys;
- pending approval record bound to exact tool arguments;
- bounded retry and runtime policies;
- structured result and artifact references.

The browser connects to a job by ID using SSE or WebSocket. On restart, expired leases are reconciled and jobs become recoverable/paused. Non-idempotent operations with uncertain completion are reconciled before retry; they are never blindly replayed.

## Consequences

- A user may close/reopen the browser without losing the job's state.
- A worker may resume a paused job on the same machine.
- A database migration and worker-supervision layer are required.
- Long-running work is no longer coupled to one chat request timeout.
