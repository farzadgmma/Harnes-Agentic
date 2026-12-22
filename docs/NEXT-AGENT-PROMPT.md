# Next Agent Prompt

You are continuing MNA Studio development in `E:\AI-Research\Harnes-Agentic` (Windows, PowerShell, branch `feature/model-studio-m6`, work committed and pushed to `origin/feature/model-studio-m6`; `main` remains at `61f6719`). Read `docs/HANDOFF.md`, `docs/EXECUTION-MASTER-PLAN.md`, `docs/TASK-BOARD.md`, `docs/DECISIONS.md`, `docs/RISK-REGISTER.md`, `docs/RUST-CORE-IMPLEMENTATION-2026-12-21.md`, `docs/FINAL-PARITY-REPORT.md` first.

Critical constraints:
- At the final read-only recheck, PID 8656 was absent and no listener was present on `127.0.0.1:1235`; legacy Python control plane PID 24872 remained. No restart/replacement was attempted. Do NOT start or relaunch the model; live-runtime QA is blocked unless the user restores it.
- Rust toolchain is at `D:\DevTools\cargo\bin` (rustc/cargo 1.100.1); prepend it to PATH.
- `/api/v1/*` and `/v1/*` on the Rust core require a control token (`MNA_CORE_TOKEN` or `<data_dir>/control.token`), accepted as Bearer, `X-MNA-Control-Key`, or `x-api-key`. Never print/log tokens; diagnostics are redacted and tested.
- Do not claim features complete without reproducible evidence. Update `docs/WORK-LOG.md`, `docs/IMPLEMENTATION-STATUS.md`, `docs/TASK-BOARD.md`, `docs/HANDOFF.md` at each milestone.
- Continue autonomously; ask only for authorization for destructive/irreversible actions, external publication, spending, private data egress, system installs, or permission widening.

Next steps:
1. T-020/T-021 are done. M6.1–M6.4 are partially integration-tested: direct GGUF import, text/PDF/DOCX RAG, chat preset/RAG context and sources, downloads, OpenAI models/chat SSE/embeddings, minimal text-completion/Responses/Anthropic wrappers, cached capabilities, and local stdio MCP approval/receipts.
2. Close M6 gaps: decide/implement mandatory SHA-256 or explicit unverified state; test source-code/OCR and other RAG formats beyond PDF/DOCX/HTML/Markdown; complete model.yaml/runtime load-unload decisions; add generic/OpenAI and Ollama adapters, advanced protocol features, and MCP HTTP/OAuth only when their security contract is verified.
3. Latest full configured `workit check test` passed (12 unit + 32 integration + 2 runtime-service tests; 46 Rust tests), evidence `0374587b-36c1-4042-a0e3-64ea90509fe3`. The current-source release build passed, evidence `c85306f8-122d-41e7-b765-36d1a1182e9b`.
4. Do not restart the missing model. If the user restores it, recheck PID/port and only then consider the QA script's read-only 1235 chat. Final PID recheck currently blocks live QA.
5. High-risk independent live verification remains outstanding/unavailable. Keep parity explicitly partial; continue M7 bilingual workbench, M8 CLI/Windows packaging/installer/updater and fresh LM Studio/OpenCode research.
6. Work is committed as `9c5a464562c2` and pushed to `origin/feature/model-studio-m6` (remote tip verified); `main` is protected and not merged. If context runs low, produce a precise handoff.
