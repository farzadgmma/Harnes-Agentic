# Work Log

## 2026-12-21 — Stage 0 audit & Stage 1 planning
- Read mission pack (10 docs) in full.
- Audited repo state: branch `main` @ `61f6719`, dirty working tree (20 modified, 32 untracked), preserved.
- Verified environment: rustc/cargo 1.100.1 at `D:\DevTools\cargo\bin`; local llama.cpp on `127.0.0.1:1235` PID 8656 (do not touch); legacy Python control plane on `127.0.0.1:1234` PID 24872 (leave running).
- Reviewed existing Rust core (`native/mna-core/src/main.rs`, 927 lines; migration 0001) and prior audit docs.
- Created planning docs: `EXECUTION-MASTER-PLAN.md`, `ENGINEERING-OPPORTUNITY-BACKLOG.md`, `LM-STUDIO-FULL-FEATURE-MATRIX.md`, `OPENCODE-FULL-FEATURE-MATRIX.md`, `FEATURE-RESEARCH-SOURCES.md`, `FEATURE-PARITY-DECISIONS.md`, `RISK-REGISTER.md`, `DECISIONS.md`, `TASK-BOARD.md`, `IMPLEMENTATION-STATUS.md`, `WORK-LOG.md`, `HANDOFF.md`, `NEXT-AGENT-PROMPT.md`.
- Baseline `cargo test --workspace` (online) passed: 4 mna-core + 2 runtime-service tests.

## 2026-12-21 — Stage 2–4 Rust core hardening slice
- Refactored `native/mna-core` into library + binary with 15 domain modules; added `migrations/0002_platform_core.sql`.
- Added deps already present in lock (tokio-stream sync, futures-util, subtle, hex) and enabled reqwest `stream`; updated tokio features (sync, process, io-util).
- Implemented: config, problem+json errors, control-token auth + Origin allowlist, event ledger + SSE replay, sessions, jobs, approvals (single-use via receipts), policy engine + dry-run, built-in tools (fs/shell/git) with root confinement and receipts, direct tool execution API, runtime adapter trait + llama.cpp OpenAI adapter (streaming), non-stream + streaming chat, bounded persisted agent runner, durable worker (lease/heartbeat/checkpoint/recovery/retry), redacted diagnostics.
- Wrote `tests/integration.rs` (11 tests) with mock runtime on ephemeral ports; 8 unit tests in modules.
- Fixed clippy findings (`result_large_err` by boxing error fields, collapsible-if let-chains via `clippy --fix --allow-no-vcs`, `too_many_arguments` allow on `finalize_job`).
- Verification (measured): `cargo fmt --all -- --check` ok; `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test --workspace` 21 passed (8 unit + 11 integration + 2 sidecar); `cargo build -p mna-core` ok; PID 8656 `llama-server` still running after tests.
- Wrote `docs/RUST-CORE-IMPLEMENTATION-2026-12-21.md`, `docs/FINAL-PARITY-REPORT.md`; updated task board/status/risk/handoff/backlog/decisions.
- No commits, no pushes, no destructive git operations; existing dirty work preserved.

## 2026-12-21 — M6.1/M6.2 Model Studio API slices
- Integrated migration 0003 and the existing catalog, preset, and RAG modules into the protected Rust API; added idempotent built-in preset seeding and exercised GGUF scan/estimate/update/catalog-only delete, custom preset CRUD/immutability, text ingestion/deduplication, hybrid query provenance, and RAG path confinement.
- Added the persisted download manager to `AppState`, protected create/list/get/pause/resume/cancel routes, and startup recovery for interrupted downloads. Hardened redirects to keep HTTPS chains HTTPS and loopback HTTP chains loopback-only; validate `Content-Range` start/total, response length, checksum/size before atomic promotion; make task cleanup control-identity aware.
- Public API integration tests use temporary directories and ephemeral loopback HTTP/runtime fixtures. They prove successful verified promotion/catalog registration, bad-checksum cleanup, Range pause/resume, invalid 206/416 rejection, and stale-control safety.
- Measured: configured `workit check test --full` passed (evidence `95a383bb-472e-4235-9127-57dc922694a2`): fmt, strict clippy, 12 unit + 20 integration + 2 runtime-service tests, desktop build, Python compileall + 51 pytest passes, docs validation and isolated generated-doc reproducibility.
- Added `.workit/checks.json` plus Windows PowerShell wrappers. The docs renderer runs in an isolated temp copy and compares output hashes; it does not overwrite generated worktree files during checks.
- No live runtime/Python process was called or managed by these tests. M6.3 runtime compatibility and M6.4 MCP remain; M7/M8 and final release build/QA remain open. No commit or push.

## 2026-12-21 — M6.3 Compatibility and M6.4 stdio MCP
- Added protected OpenAI-compatible `/v1/models`, `/v1/chat/completions`, and `/v1/embeddings`; `x-api-key` is accepted as an alias for the per-install control token. Added a cached `/api/v1/runtime/capabilities` probe that lists models only and does not run inference.
- Added `native/mna-core/src/mcp.rs` for explicitly connected local stdio MCP servers: bounded JSON-RPC line size/timeouts, initialize/tools-list/tools-call, configuration redaction, and owned-child disconnect. Remote HTTP/OAuth MCP is not implemented.
- Added `mcp_call` as an ASK/exec tool and routed `/api/v1/mcp/tools/call` through the same approval-hash, single-use receipt and event path as built-in tools.
- Measured: configured `workit check test --full` passed (evidence `03cfa765-6e27-42de-ab98-0059c3eb6691`): fmt, strict clippy, 12 unit + 24 integration + 2 runtime-service tests, desktop build, Python compileall + 51 pytest passes, docs validation, isolated generated-doc reproducibility.
- Tests use ephemeral mock runtimes and a local stdio fixture; no live model/runtime or legacy Python control-plane process was called or managed. Open: required SHA-256 policy, direct model import, per-format RAG verification and chat preset/RAG integration, OpenAI-compatible streaming test, generic runtimes, HTTP/OAuth MCP, release rebuild/QA/PID check, M7/M8 and fresh reference research. No commit or push.

## 2026-12-21 — M6.5 final configured and release checks
- Final configured `workit check test --full` passed (evidence `9f0a218a-4515-4db5-8110-692b242d8fd8`): 12 unit + 24 integration + 2 runtime-service tests, desktop build, Python compileall/51 pytest passes and docs checks.
- Post-M6 `cargo build --release --workspace` passed (Workit evidence `be5c4165-b0bd-4188-837e-898859e6efb5`). The live E2E script was not run because the configured 1235 runtime was unavailable.
- Final read-only process check found PID 8656 absent/no listener on 1235 and legacy Python PID 24872 still present. No restart/replacement was attempted; live QA is blocked pending user restoration. No commit or push.

## 2026-12-21 — M6.1 direct import and PDF coverage
- Added public API integration tests for direct GGUF import/idempotence without copying and project-local PDF ingestion/query with source provenance.
- Latest configured `workit check test` passed (evidence `fa6c0786-ca0e-432b-9067-7eac245a5f80`): 12 unit + 26 integration + 2 runtime-service tests, fmt/strict clippy, desktop build, Python 51 tests, docs validation and isolated renderer reproducibility.
- No production source behavior, runtime process, or legacy Python process was changed or managed in this test-only slice. Remaining non-PDF formats, preset/RAG chat integration and other M6/M7/M8 gaps remain open.

## 2026-12-21 — M6.5 follow-up: DOCX, chat grounding, compatibility
- Added public API coverage for a local stored-entry DOCX fixture, proving extraction/query provenance; added chat preset settings plus bounded RAG context and source metadata for non-stream and streaming session chat.
- Added minimal protected `/v1/completions`, `/v1/messages`, and `/v1/responses` wrappers using the existing chat runtime adapter; OpenAI-compatible chat SSE now has a dedicated contract test.
- Measured: configured `workit check test --full` passed (evidence `3c22ea86-416c-4c69-bc88-d772cf0e83a6`): fmt, strict clippy, 12 unit + 31 integration + 2 runtime-service tests, desktop build, Python compileall + 51 pytest passes, docs validation and isolated generated-doc reproducibility.
- Current-source release build passed via Workit evidence `c85306f8-122d-41e7-b765-36d1a1182e9b`. Final process check still found PID 8656 absent/no 1235 listener; do not restart the model; live QA is blocked. No commit or push.

## 2026-12-22 — M6.5 HTML/Markdown RAG verification
- Added public API coverage for project-local HTML and Markdown ingestion/query with source-path provenance; this test-only slice did not change production source.
- Measured: configured `workit check test --full` passed (evidence `58f411e9-0987-4862-82ee-2a4e1e303089`): 12 unit + 32 integration + 2 runtime-service tests, desktop build, Python 51 tests, docs validation and isolated renderer reproducibility.
- Current release artifact remains valid (release evidence `c85306f8-122d-41e7-b765-36d1a1182e9b`) because no production code changed afterward. Final process observation remains PID 8656 absent/no listener, Python PID 24872 present; no restart, live QA blocked.
- Final configured `workit check test --full` on the docs-updated tree passed (evidence `0374587b-36c1-4042-a0e3-64ea90509fe3`): 12 unit + 32 integration + 2 runtime-service tests, desktop build, Python 51 tests, docs validation and isolated renderer reproducibility.

## 2026-12-22 — Git commit and GitHub synchronization
- Staged and committed all project work (excluding ignored build/runtime artifacts and the untracked `docs.zip` archive) as `9c5a464562c2` (`feat: deliver M6 Model Studio slices and project baseline`, 133 files).
- Pushed `feature/model-studio-m6` to `origin/feature/model-studio-m6` with upstream tracking; Workit verified the remote tip. `main` remains at `61f6719`: direct push to protected `main` was rejected and requires a PR/merge grant.
- Full parity and live-runtime QA remain open/blocked as documented; committing and pushing does not change the parity verdict.

## 2026-12-22 — Evidence matrix and mandatory download SHA-256
- Added `tools/docs/data_evidence.py` mapping all 146 backlog IDs to explicit evidence statuses and validated repo code/test references; `tools/docs/render.py` and `validate_docs.py` now generate and validate `docs/delivery/EVIDENCE-MATRIX.md` and `docs/delivery/evidence-matrix.csv`.
- Hardened model downloads: `POST /api/v1/downloads` now requires a valid 64-character hex `expected_sha256` (missing/blank/malformed rejected with `validation_error` before persistence), and promotion refuses legacy rows without a digest. Existing range-resume tests now pass a valid digest; a new integration test covers missing/empty checksum rejection.
- Updated risk register (R-020 mitigated), feature matrix (LMS-006 integration-tested), implementation status, M6 plan, task board, handoff, parity report, next-agent prompt, and opportunity backlog.
- Measured: configured `workit check test --full` passed (evidence `200dfd66-8be9-4136-bceb-768d911b1677`): 12 unit + 33 integration + 2 runtime-service tests (47 total), desktop build, Python compileall/51 pytest passes, docs validation (90 requirements/146 tasks/7 milestones/146 evidence entries) and isolated renderer reproducibility.
- Current-source `cargo build --release --workspace` passed via Workit evidence `c3b8e769-403f-448a-8e9e-5b142a3bbbe9`. Final process observation remains PID 8656 absent/no listener, Python PID 24872 present; no restart, live QA blocked.
