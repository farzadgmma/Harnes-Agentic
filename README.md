# MNA Studio

MNA Studio is a local-first Model Studio and Agent Harness by **شرکت مبتکران نیک افزار**. It brings local GGUF model management and an OpenCode-style agent workspace into one browser application.

## Included in this first release

- Agent sessions with persistent local history, OpenAI-compatible tool calling, multi-step execution and human approval for non-read-only tools.
- GGUF scanning with split-shard grouping and llama.cpp runtime lifecycle/settings.
- OpenAI-compatible local endpoint connection for existing local model servers.
- MCP stdio server registration, import, connection, tool discovery and tool execution.
- Workspace explorer, settings, local logs and one-command launch scripts.

## Windows quick start

Requirements: Windows 10/11, Python 3.11+, and a compatible llama-server binary for local GGUF inference.

1. Clone this repository.
2. Open PowerShell in the repository folder.
3. Run: Set-ExecutionPolicy -Scope Process Bypass; .\Start-MNAStudio.ps1

The app opens at http://127.0.0.1:1234/. Stop it with .\Stop-MNAStudio.ps1.

The launcher creates a project-local Python environment and redirects pip cache and temporary files into data/ rather than the Windows user temp folder.

## First-run workflow

1. Open Models & Runtime and scan your GGUF model directory.
2. Set the llama-server executable path and runtime parameters.
3. Load the first shard of a split model (the file ending in -00001-of-*.gguf).
4. Add MCP servers or import an existing MCP JSON configuration in Tools & MCP.
5. Connect trusted servers, inspect the discovered tools and start an Agent session.

The browser control plane uses port 1234. The default model runtime uses port 1235. The application does not kill an unknown process that already owns a port.

## Current implementation boundary

The first runtime adapter supports GGUF through llama.cpp. Other local engines can be connected when they expose a loopback OpenAI-compatible API. Transformers/Safetensors lifecycle management, a full IDE-grade terminal and file editor, subagent orchestration, robust streaming, durable run tracing and a packaged installer remain roadmap work. They are not advertised as finished.

## Security and data

Configuration, MCP definitions, local sessions, logs and the generated runtime key live under data/ and are excluded from Git. MCP environment variables can contain secrets: never commit them. The server binds to 127.0.0.1 by default. Do not expose this first release to a LAN or public internet without authentication, CSRF/origin protection, scoped permissions and a security review.

See docs/ARCHITECTURE.md, docs/SECURITY.md and docs/ROADMAP.md.
