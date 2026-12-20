# Architecture

## Runtime topology

Browser (127.0.0.1:1234) -> FastAPI control plane -> Agent orchestrator -> OpenAI-compatible chat endpoint -> llama.cpp runtime (127.0.0.1:1235).

The control plane also manages local configuration, sessions, logs, workspace metadata and separate stdio MCP processes.

## Modules
- app/main.py: HTTP API and static browser UI.
- app/config.py: persistent local settings and generated runtime API key.
- app/runtime.py: GGUF discovery, sharded file grouping and llama-server lifecycle.
- app/mcp_manager.py: MCP process lifecycle, initialization, tool discovery and invocation.
- app/agent.py: persistent chat sessions, tool-call loop and approval continuation.
- static/: web application.

## Extension boundaries
Model engines should implement discovery, load/unload, health and chat-completion transport behind a common adapter. MCP processes should remain independently managed. Before background tasks or subagents are introduced, add a durable run state machine and event journal.

Planned layers: workspace-scoped filesystem and terminal access; risk-based permissions; token budgeting and context summarization; streaming/tool progress; delegated subagents; execution trace viewer; additional runtime adapters for Ollama, LM Studio and Transformers.
