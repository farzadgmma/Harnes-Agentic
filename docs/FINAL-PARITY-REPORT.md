# MNA Studio — Interim Parity & Verification Report

- **Date:** 2026-12-22
- **Repository state:** branch `feature/model-studio-m6` based on `main` @ `61f6719`; project work committed as `9c5a464562c2` and pushed to `origin/feature/model-studio-m6` with remote tip verified. `main` remains at `61f6719` because protected-branch policy requires a PR/merge grant.
- **Verdict:** **NOT AT FULL PARITY.** M1–M5 core hardening and partial M6.1–M6.4 Model Studio API slices are covered by configured checks. Remaining Model Studio protocols/integration, remote MCP, full Workbench parity, packaging, localization, and live-reference research remain open.

## 1. Verified this session (measured)

| Area | Evidence |
|---|---|
| Configured verification | `workit check test --full` passed; evidence `200dfd66-8be9-4136-bceb-768d911b1677`, task `4f331373-74a8-4426-adeb-551f5ce2655d` |
| Rust format/lint/tests | fmt and strict Clippy passed; workspace tests: 12 unit + 33 integration + 2 runtime-service = **47 passed** |
| Desktop frontend | TypeScript/Vite production build passed (`npm run build`); this does not constitute a full UI journey or packaged Tauri build |
| Python/docs | Python compileall and pytest **51 passed** (5 deprecation warnings); docs validation (90 requirements/146 tasks/7 milestones) and isolated render reproducibility passed |
| M6.1 catalog/presets/RAG | Protected model scan/estimate/update/catalog-only-delete and idempotent direct GGUF import without copying; preset CRUD and chat preset settings; text RAG dedup/query, project-local PDF/DOCX/HTML/Markdown extraction, provenance, chat context/source responses pass API integration tests. Source-code/OCR and other document formats and citation-quality evaluation remain open |
| M6.2 downloads | Required SHA-256/size checked promotion and catalog registration (missing/blank digests rejected, legacy unverified rows refuse promotion), checksum-failure cleanup, partial pause/Range resume, invalid 206/416 range rejection, and identity-aware control cleanup passed tests |
| M1–M5 auth/jobs/agent/chat | Existing auth, diagnostics, event replay, policy/approval receipts, bounded agent, worker recovery, and mock streaming/non-streaming chat tests remain green |
| Release build | Current-source `cargo build --release --workspace` passed (Workit evidence `c3b8e769-403f-448a-8e9e-5b142a3bbbe9`) |
| Process safety | Final read-only check found PID 8656 absent and no listener on 1235; Python PID 24872 remained. No restart/replacement was attempted. Live-runtime QA is blocked until the user restores the runtime |

Details: `docs/RUST-CORE-IMPLEMENTATION-2026-12-21.md`.

## 2. Inherited prior evidence (not re-run during M6 verification)

- Prior live Rust chat against Qwen on 1235 (`MNA-RUST-CORE-OK`) — 2026-12-20 evidence only; not repeated during M6 to avoid disturbing the running model.
- A current-source post-M6 release build passed (Workit evidence `c3b8e769-403f-448a-8e9e-5b142a3bbbe9`); production source has not changed since that build.
- Tauri shell `cargo check` passed during T-020 token wiring; no bundle/installer or clean-machine build was run. The current configured check builds the React/Vite frontend only.

## 3. Not verified / not implemented

| Area | Status |
|---|---|
| M6.3 runtime capability and compatible API | PARTIAL / INTEGRATION_TESTED: protected `/v1/models`, chat JSON/SSE, embeddings, minimal text completions/Responses/Anthropic Messages wrappers, `x-api-key` control-token alias, and cached model-list capability probe pass against a mock runtime. Generic/Ollama adapters, tool calling, multimodal and broader protocol parity remain open |
| M6.4 Rust MCP manager | PARTIAL / INTEGRATION_TESTED: local stdio connect/list/call/disconnect passes; `mcp_call` uses explicit ASK approval, canonical argument binding, receipts and replay rejection. HTTP/OAuth transport is not implemented. MCP environment values are persisted in SQLite and redacted in responses; do not store secrets there until a protected reference mechanism exists |
| Remaining M6 Model Studio | IN_PROGRESS: source-code/OCR and other RAG formats beyond PDF/DOCX/HTML/Markdown, model.yaml overrides, generic runtimes, MCP HTTP/OAuth, and runtime model load/unload remain |
| OpenCode feature parity (skills, commands, plugins, subagents/worktrees, context inspector, browser/web tools, TUI, ACP) | NOT_STARTED except durable core/agent subset |
| React/Tauri workbench connected to Rust core + token | PARTIAL: control-token bridge and API type/build updates exist; no full feature journey or packaged Tauri acceptance |
| Bilingual en-US/fa-IR RTL UI | NOT_STARTED in the desktop workbench |
| Windows installer/updater/uninstaller + clean-machine tests | NOT_STARTED |
| Legacy Python session import | BLOCKED on explicit cutover approval |
| Live LM Studio / OpenCode documentation snapshots | NOT_CAPTURED (sources marked unverified) |
| Live Rust runtime QA / final inference PID stability | BLOCKED: PID 8656 and port 1235 were absent at final recheck; no attempt was made to restart the process |
| Independent high-risk live-verifier verdict | OUTSTANDING / unavailable; configured tests are not an independent live verdict |

## 4. Next gate to reach

Rebuild the release from the final M6 source, close remaining M6 protocol/integration gaps (source-code/OCR RAG, model.yaml overrides, generic runtimes, MCP HTTP/OAuth, runtime load/unload). Obtain user-restored runtime availability before any live QA (never relaunch it autonomously); then complete M7 bilingual workbench and M8 CLI/Windows packaging/clean-machine acceptance. Do not claim parity before those gates, independent verification, and fresh LM Studio/OpenCode research snapshots are complete.
