# MNA Studio

**MNA Studio** is a local-first AI Engineering Platform by **شرکت مبتکران نیک افزار**. It is designed to unify local model management, project-aware agentic development, durable work execution, context engineering, MCP integrations and operational controls in one browser application.

## Product workspaces

- **Studio:** model library, runtime engines, hardware discovery, resource estimation, load profiles and runtime telemetry.
- **Agent Workbench:** projects, agent sessions, plans, tools, approvals, context and memory, long-running jobs, files and execution history.
- **Platform Administration:** MCP/extensions, permission policy, secrets, storage, diagnostics, migrations and backup.

## Architecture

The target architecture is documented in:
- docs/PLATFORM-ARCHITECTURE.md
- docs/ADR-001-modular-monolith.md
- docs/ADR-002-context-and-transcript.md
- docs/ADR-003-durable-jobs.md
- docs/ADR-004-runtime-resource-model.md
- docs/ROADMAP.md

The first deployment is a modular monolith with strict domain boundaries. Runtime engines, MCP servers and future worker processes are adapter-based. This keeps one-command local installation practical while preserving a path to multi-machine execution.

## Current implementation

The repository currently includes:
- FastAPI local control plane and browser UI.
- GGUF model scanning and split-shard grouping.
- llama.cpp runtime manager and device/capability discovery.
- Runtime load configuration for context, GPU layers, multi-device split, fit, CPU MoE, KV-cache formats/placement, mmap/lazy mode, batch, RoPE, LoRA and operational flags.
- Preliminary resource estimator and actual host/device discovery.
- MCP process manager and bundled Windows PowerShell MCP.
- Initial platform contracts, Context Budget planner, Job state machine and SQLite WAL schema.
- Automated smoke, security, context, job-state, database and GGUF parser tests.

Not every target capability is integrated end-to-end yet. In particular, durable jobs, SQLite-backed Agent repositories, hierarchical compaction in the live Agent loop, subagents, streaming UI and complete OpenCode-class IDE interactions remain in progress. See ROADMAP.md for verified status.

## Windows quick start

Requirements: Windows 10/11, Python 3.11+, Node.js 20+ for npm-based MCP servers, and a compatible llama-server.exe for local GGUF inference.

1. Clone this repository.
2. Open PowerShell in the repository folder.
3. Run:

~~~powershell
Set-ExecutionPolicy -Scope Process Bypass
.\Start-MNAStudio.ps1
~~~

The browser opens at **http://127.0.0.1:1234/**. Stop the web application with .\Stop-MNAStudio.ps1.

The launcher creates a project-local Python environment. Python temporary files, pip cache, npm cache and Playwright browser downloads are redirected into the configurable data root rather than the Windows user temp folder.

## Runtime memory semantics

MNA Studio distinguishes:
- GPU/VRAM tensor and KV-cache placement.
- CPU/RAM-resident tensors, MoE experts, host KV cache and buffers.
- SSD model-file location and mmap/lazy tensor reads.
- OS-managed page cache and pagefile/swap.

SSD is not presented as a freely divisible pool of model memory. mmap is file-backed mapping, not a guarantee that model pages remain exclusively on SSD. Estimates carry confidence and warnings; runtime telemetry and engine logs are the evidence of actual placement.

## Security and data

Configuration, MCP definitions, sessions, logs, generated runtime keys, browser downloads and SQLite data belong under a configurable data root and must be excluded from Git. MCP environment variables can contain secrets: never commit them.

The web server binds to 127.0.0.1 by default. Do not expose it to a LAN or public internet without authentication, CSRF/Origin protection, scoped permissions and a security review.

MCP servers inherit the current OS user's permissions; they are not automatically sandboxed. Keep non-read-only tool approval enabled and only connect MCP servers you trust.
