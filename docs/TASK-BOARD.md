# Task Board

Columns: TODO / IN_PROGRESS / DONE / BLOCKED. Updated at each milestone.

## Rust core hardening slice (M1–M5) — COMPLETE (2026-12-21)

| ID | Task | Status | Evidence |
|---|---|---|---|
| T-001 | Modularize `native/mna-core` into lib + domain modules | DONE | `src/lib.rs` + 15 modules; `cargo build -p mna-core` ok |
| T-002 | Problem+json error type + trace ids | DONE | `error.rs`; integration auth test checks content-type/code/trace_id |
| T-003 | Config module (data dir, listen, runtime URL, token, origins) | DONE | `config.rs`; diagnostics test |
| T-004 | Auth middleware: token file/env, constant-time compare, origin check | DONE | `auth.rs`; integration test 1 (401/403/200, X-MNA-Control-Key) |
| T-005 | Event ledger + SSE (Last-Event-ID replay) | DONE | `events.rs`; integration test 2 (replay, Last-Event-ID, job filter) |
| T-006 | Migration 0002 (leases/checkpoints/receipts/policies/projects) | DONE | `migrations/0002_platform_core.sql`; diagnostics schema_version 2 |
| T-007 | Durable worker: claim, heartbeat, checkpoint, recovery, bounded retries | DONE | `worker.rs`; recovery test (expired lease, job.recovered, attempts=2) |
| T-008 | Policy engine + dry-run endpoint | DONE | `policy.rs`, `/api/v1/policy/evaluate`; unit + integration tests |
| T-009 | Tool registry + fs tools + receipts | DONE | `tools.rs`; approval-bound fs_write test, receipts list |
| T-010 | Shell tool (owned child, timeout, output cap) | DONE | `tools.rs`; approved shell test; hard-deny test |
| T-011 | Git read tools | DONE | `git_status`, `git_diff`, `git_log` + `git_diff.path` confinement; integration test in temp git repo (T-021) |
| T-012 | Runtime adapter trait + llama.cpp OpenAI adapter | DONE | `runtime.rs`; mock runtime integration tests + runtime status |
| T-013 | Streaming chat SSE + persisted messages | DONE | `chat.rs`; streaming test (deltas, done, usage, persistence) |
| T-014 | Agent runner (bounded, approvals, checkpoints, receipts) | DONE | `agent.rs`; pause/resume, 13-step, budget, recovery tests |
| T-015 | Redacted diagnostics | DONE | `/api/v1/system/diagnostics`; token absence asserted |
| T-016 | Unit + integration tests | DONE | Latest configured check: 12 unit + 33 integration + 2 runtime-service tests |
| T-017 | fmt + clippy -D warnings + workspace tests | DONE | Latest configured `workit check test` evidence `200dfd66-8be9-4136-bceb-768d911b1677`; fmt, strict clippy and all 47 Rust tests passed |
| T-018 | Verify inference PID unchanged; no test binds 1234/1235 | BLOCKED | Final read-only check found PID 8656 absent and no listener on 1235; Python PID 24872 remains. No restart or replacement attempted; live QA blocked |

## Next milestones

| ID | Task | Status | Notes |
|---|---|---|---|
| T-020 | Wire React/Tauri desktop + legacy `tools/qa/rust-core-e2e.ps1` to control token | DONE | `desktop/src/api.ts` (token resolution + 401 retry + new shapes), `App.tsx` token form, `src-tauri/main.rs` `control_token` command; `npm run build` ok, `cargo check` ok; QA script rewritten (not yet run — needs release binary + live 1235) |
| T-021 | Git read tool integration test in a temp git repo | DONE | `git_read_tools_report_status_diff_and_log_inside_project_root`; policy blocks `git_diff.path` escape (403) |
| T-022 | M6 Model Studio catalog/download/import/presets/RAG | IN_PROGRESS | Direct GGUF import/idempotence; text/PDF/DOCX/HTML/Markdown RAG extraction/provenance; chat preset+RAG context/sources; protected compatibility APIs; and downloads with mandatory caller-provided SHA-256 (missing/blank rejected, legacy unverified rows refuse promotion) pass tests. Other file formats and broader parity remain |
| T-023 | Rust MCP supervisor (stdio/HTTP) with permission gating | IN_PROGRESS | Local stdio connect/list/call, explicit approval binding, receipts and disconnect pass; HTTP transport/OAuth not implemented |
| T-024 | M6 runtime adapters (Ollama/generic OpenAI) + capability registry | IN_PROGRESS | llama.cpp models/chat/embeddings, cached model-list capability probe, OpenAI chat SSE and minimal text/Responses/Anthropic wrappers pass mock tests; generic/Ollama adapters and broader protocol parity remain |
| T-025 | M7 bilingual (en-US/fa-IR RTL) workbench | TODO | |
| T-026 | M8 CLI + Windows packaging/installer/updater | TODO | |
| T-027 | Legacy Python session import | BLOCKED | Requires explicit cutover approval |
| T-028 | Live parity research snapshots (LM Studio/OpenCode docs) | TODO | Mark unverified until captured |
| T-029 | Release build (`cargo build --release --workspace`) | DONE | Current-source release build passed via Workit evidence `c3b8e769-403f-448a-8e9e-5b142a3bbbe9`; live QA remains blocked by missing 1235 runtime |
| T-030 | Commit and push completed project work to GitHub | DONE | Delivery commit `9c5a464562c2` on `feature/model-studio-m6` pushed to `origin/feature/model-studio-m6`; remote tip verified. `main` direct push is protected; merge requires PR/grant |
| T-031 | Convert 146-task backlog to evidence matrix | DONE | `tools/docs/data_evidence.py` + generated `docs/delivery/EVIDENCE-MATRIX.md`/`evidence-matrix.csv`; all 146 IDs validated with statuses and code/test refs |
| T-032 | Enforce mandatory SHA-256 for model downloads (R-020) | DONE | `native/mna-core/src/downloads.rs` rejects missing/blank/malformed `expected_sha256` and refuses unverified legacy promotion; integration tests cover rejection and verified promotion |
