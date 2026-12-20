# ADR-004: Capability-driven runtime settings and truthful resource placement

- **Status:** Accepted
- **Date:** 2026-12-19

## Context

Different inference engines expose different load settings. GPU layer placement, host RAM, mmap-backed storage, page cache and KV-cache placement are not interchangeable concepts. A UI that presents arbitrary GPU/RAM/SSD percentages would misrepresent the underlying engine.

## Decision

The Studio uses a normalized load intent and an engine-specific adapter. The adapter discovers supported flags and maps only supported settings. The response records the requested setting, effective setting (when observable), status and explanation.

Resource planning separates:
- GPU tensor/layer and KV-cache placement;
- host weights, CPU experts, host KV cache and buffers;
- model file location and mmap/lazy reads;
- OS page cache and swap behavior.

A storage target is a path/cache policy, not a guaranteed percentage of weights resident on SSD. Estimates include confidence and warnings.

## Consequences

- The same UI can support multiple engines without pretending every engine supports every option.
- Resource planning is more honest and hardware-aware.
- Adapter contract tests are required for every supported engine version.
