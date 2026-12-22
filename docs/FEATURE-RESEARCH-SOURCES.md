# Feature Research Sources

Research method: local repository audit (2026-12-21) + prior repository research documents + public product documentation knowledge. Live web verification was not performed in this environment pass; items relying on external docs are marked **[unverified]** and must be re-checked before claiming parity.

## Local evidence sources

| Source | Used for |
|---|---|
| `docs/IMPLEMENTATION-BASELINE-2026-12-19.md` | Python 0.2.0 security baseline, endpoints, runtime authority, verified behaviors |
| `docs/QA-REPORT-2026-12-20.md` | Test counts (51 Python), MCP tool registry (56 tools), known limitations |
| `docs/CODE-AUDIT-2026-12-20.md` | Rust core open blockers and verified migration checks |
| `docs/MIGRATION-PYTHON-TO-RUST-REACT-TAURI.md` | Target stack and live migration evidence |
| `docs/API-CONTRACT.md` | Target route/error/event contracts |
| `docs/ADR-005-native-hardware-and-persistent-local-api.md` | Hardware sidecar boundaries, inference process invariants |
| `docs/PLATFORM-ARCHITECTURE.md`, `docs/ALGORITHM-REFERENCE.md`, `docs/STATE-MACHINES.md` | Domain architecture, job/session state machines |
| `docs/PRODUCT-EXECUTION-SPEC.md`, `docs/EXECUTION-PLAN.md`, `docs/ROADMAP.md`, `docs/delivery/` | Product requirements and backlog |
| `native/mna-core/src/main.rs`, `native/mna-core/migrations/0001_durable_core.sql` | Actual implemented Rust core |
| `app/runtime.py`, `app/mcp_manager.py`, `app/agent.py`, `app/main.py` | Legacy control-plane capabilities |

## Reference product sources (benchmarks)

- **LM Studio** — public product documentation for local model discovery/loading, OpenAI-compatible server, `lms` CLI, headless mode, model downloads, presets, document chat, LM Link, MCP. **[unverified — refresh from lmstudio.ai/docs before parity claim]**
- **OpenCode** — public documentation and repository for sessions, agents/subagents, tools, permissions, MCP, skills, commands, plugins, providers, TUI/desktop/HTTP API/SDK/ACP. **[unverified — refresh before parity claim]**
- **llama.cpp / llama-server** — OpenAI-compatible endpoint behavior, `--parallel`, context/KV flags, reasoning effort chat template kwargs. Verified locally by running server on 1235 (no restart).
- **OpenAI API** — Chat Completions, Responses, Embeddings, tools, structured outputs. **[unverified for exact parity details]**
- **Anthropic Messages API** — message format compatibility. **[unverified]**
- **Model Context Protocol** — stdio/HTTP transports, tools/resources/prompts, OAuth. **[unverified]**
- **RFC 9457** — Problem Details for HTTP APIs.
- **SQLite WAL** — persistence and backup semantics.

## Research gaps / to do

1. Capture live LM Studio / OpenCode docs snapshots into `docs/research/` with dates and URLs before claiming parity rows as VERIFIED.
2. Benchmark llama.cpp streaming/cancel behavior against local 1235 (read-only request) — must not restart process.
3. Verify Windows installer/uninstaller expectations against Tauri 2 sidecar docs.
