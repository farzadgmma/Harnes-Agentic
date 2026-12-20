# ADR-001: Modular monolith as the first deployment architecture

- **Status:** Accepted
- **Date:** 2026-12-19
- **Decision owners:** MNA Studio maintainers

## Context

MNA Studio must be portable and useful on a single Windows workstation, sometimes with constrained RAM, storage and GPU memory. Starting with independent microservices would add operational complexity, ports, deployments, IPC and memory overhead before there is evidence that process separation is required.

## Decision

Use a modular monolith with explicit domain boundaries and versioned internal contracts. Keep runtime engines, MCP servers and long-running workers behind interfaces. Initially, the API and worker may share a Python process, but jobs and events must be persisted so workers can be split into separate processes later.

## Consequences

- Easier one-command setup and local troubleshooting.
- Lower memory and operational cost.
- Domain code must avoid importing other domains' internal implementation details.
- Database/repository and event contracts are designed for process separation.
- Extract a worker/runtime host only when load, crash isolation or multi-machine operation requires it.
