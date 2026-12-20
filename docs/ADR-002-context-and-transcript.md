# ADR-002: Canonical transcript plus compacted model context

- **Status:** Accepted
- **Date:** 2026-12-19

## Context

Small local models may have context windows as low as 8K tokens. Long coding sessions can accumulate large tool outputs, logs, code and repeated instructions. Deleting older messages destroys provenance and makes work hard to resume.

## Decision

Store the canonical transcript and tool/event records durably. Build a separate model-facing context projection with:
- fixed platform instructions;
- project and user constraints;
- durable project memory;
- hierarchical session summary;
- retrieved evidence with source paths and line ranges;
- recent complete turns;
- selected tool definitions;
- explicit output reservation and safety margin.

Compaction is a derived operation. It never deletes the transcript. Compaction records the source event range, summary version, model used, token estimate/usage, timestamp and validation results.

Token counts use the exact tokenizer where available, provider usage when returned, and conservative labelled estimates otherwise. Never claim a heuristic estimate is exact.

## Consequences

- Sessions remain auditable and resumable.
- Summary generation consumes model tokens and may be lossy; recent exact turns and artifacts must remain accessible.
- Project memory needs explicit provenance and lifecycle controls.
- Compaction requires tests that ensure tool-call/result pairs, current goal, pending approvals and constraints survive.
