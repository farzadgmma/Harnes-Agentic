# Handoff

## Current state (2026-12-22)
- **Repository:** `E:\AI-Research\Harnes-Agentic`, branch `feature/model-studio-m6`; baseline `61f6719`. Delivery commit `9c5a464562c2` contains the M6/project work and is pushed to `origin/feature/model-studio-m6` with remote tip verified. `main` remains at `61f6719`; direct push to `main` is blocked by protected-branch policy and requires a PR/merge grant.
- **Working tree:** project work is committed and pushed on `feature/model-studio-m6`; no unrelated dirty project files remain (ignored build/runtime artifacts are excluded).
- **Final process observation:** PID 8656 was absent and no listener was present on `127.0.0.1:1235`; legacy Python control plane PID 24872 remained. No restart/replacement was attempted. Do not relaunch the model; live QA is blocked unless the user restores it.
- **Toolchain:** prepend `D:\DevTools\cargo\bin` to PATH (rustc/cargo 1.100.1).

## What is done and verified
- Stage 0 audit + full planning doc set (see `TASK-BOARD.md`).
- Rust core hardening M1–M5 and partial M6.1–M6.4: direct GGUF import/idempotence, presets, text/PDF/DOCX RAG and chat context integration, verified/resumable downloads; protected OpenAI models/chat/embeddings and minimal Text/Responses/Anthropic wrappers, cached model-list capability probe, and local stdio MCP with approval-bound `mcp_call` receipts.
- Latest evidence: configured `workit check test --full` passed fmt, strict clippy, 12 unit + 32 integration + 2 runtime-service tests, desktop build, Python compileall/51 pytest passes, docs validation and isolated renderer reproducibility. Evidence `0374587b-36c1-4042-a0e3-64ea90509fe3`.
- Current-source release build passed via Workit evidence `c85306f8-122d-41e7-b765-36d1a1182e9b`. `tools/qa/rust-core-e2e.ps1` was not run because its optional live chat needs the absent 1235 runtime. Details: `docs/RUST-CORE-IMPLEMENTATION-2026-12-21.md` and `docs/PLAN-M6-MODEL-STUDIO.md`.
- T-020 desktop + QA script token wiring done: `desktop/src/api.ts`, `desktop/src/App.tsx`, `desktop/src-tauri/src/main.rs` (`control_token` command); `npm run build` and `cargo check` (src-tauri) succeeded; `tools/qa/rust-core-e2e.ps1` rewritten for token/`decision`/array-events (not yet executed).
- T-021 git read-tool integration test done; `git_diff.path` confinement enforced by policy.
- M6 is still partial: generic/Ollama adapters, advanced protocol features beyond the minimal text/Responses/Anthropic wrappers, HTTP/OAuth MCP, source-code/OCR and other RAG formats beyond PDF/DOCX/HTML/Markdown, model.yaml overrides, runtime model load/unload, and mandatory SHA-256 policy remain open. Direct import, PDF/DOCX/HTML/Markdown extraction, chat preset/RAG context and OpenAI chat streaming are tested. Expected SHA-256 is optional, so complete integrity parity is not claimed.

## Important breaking change
- `/api/v1/*` and `/v1/*` require the control token (`Authorization: Bearer <token>`, `X-MNA-Control-Key`, or compatibility `x-api-key`). Token comes from `MNA_CORE_TOKEN` or is generated at `<data_dir>/control.token` (default `./data/control.token` relative to process cwd). `/health` stays public.
- Desktop API layer (`desktop/src/api.ts`) now sends the token: `VITE_MNA_CONTROL_TOKEN` env → `localStorage["mna.controlToken"]` (Settings tab) → Tauri `control_token` command reading `<data_dir>/control.token`. Legacy scripts must do the same.
- Data dir default is `./data` (repo-local when launched from `native`); DB file `studio-rust.sqlite3`; migration 0002 adds columns/tables (0001 unchanged).

## What is next
1. Close remaining M6 gaps: decide/implement mandatory SHA-256 or explicit unverified status, test other document formats, support generic runtime adapters and advanced compatibility features, and consider HTTP/OAuth MCP.
2. After any further source edits, rerun configured `workit check test` and the release build as needed.
3. Do not restart the missing model process. If the user restores it, recheck PID/port and then consider `tools/qa/rust-core-e2e.ps1` on an unoccupied port 1241 with disposable data and a read-only chat.
4. Continue M7 bilingual workbench and M8 CLI/Windows packaging; update parity report with measured evidence only. An independent live-verifier verdict is still outstanding/unavailable.

## Safety reminders
- Never bind tests to 1234/1235/1237/1240; use ephemeral ports and temp dirs.
- Never kill processes not owned by the test harness; shell hard-deny protects process termination.
- Never log or return tokens/keys; diagnostics and MCP config responses are redacted. MCP stdio environment values are currently persisted in SQLite, so do not put secrets there until a protected secret-store/reference path is added.
- Do not claim full parity or verified status without evidence (`docs/FINAL-PARITY-REPORT.md`).
- Legacy Python data import requires explicit cutover approval.
