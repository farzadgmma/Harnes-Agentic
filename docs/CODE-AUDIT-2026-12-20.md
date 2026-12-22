# Code Audit and Verification Report
**Date:** 2026-12-20
**Repository:** Harnes-Agentic
**Scope:** Rust migration slice, hardware telemetry service, React/Tauri desktop shell, local build and QA scripts.

## Executive result

The audited migration slice builds in Release and passes formatting, strict Clippy, Rust unit tests, Python regression tests, and an isolated live API end-to-end test. The end-to-end test exercised the actual local Qwen runtime and verified SQLite persistence after a Core restart. The existing Python API, active Rust Core, hardware service, and Qwen process were not stopped or replaced.

This is not a declaration that the full Python-to-Rust product migration is complete. Production cutover remains blocked by security and parity gaps listed below.

## Files reviewed

The new/changed migration files were read in full during this audit:

- native/mna-core/src/main.rs
- native/mna-core/migrations/0001_durable_core.sql
- native/mna-core/Cargo.toml
- native/runtime-service/src/main.rs
- native/runtime-service/Cargo.toml
- native/Cargo.toml
- desktop/src/api.ts
- desktop/src/App.tsx
- desktop/src/main.tsx
- desktop/src/styles.css
- desktop/package.json
- desktop/vite.config.ts
- desktop/src-tauri/src/main.rs
- desktop/src-tauri/Cargo.toml
- desktop/src-tauri/tauri.conf.json
- tools/Start-MNA-RustCore.ps1
- tools/build-desktop.ps1
- tools/qa/rust-core-e2e.ps1
- tools/ci.ps1

The legacy Python application was regression-tested in this pass (51 tests), but the pre-existing broad Python/static/docs working-tree changes were not all manually re-reviewed line-by-line as part of this migration-specific audit. Their provenance and prior work remain in the working tree and were not reset.

## Findings and changes

### Fixed

1. Session/Job/Approval and Event atomicity. Parent records and their corresponding audit events now commit or roll back together through SQLx transactions. A regression test proves the Session and Event are both absent after rollback.
2. Approval expiry and replay race. Decision updates now include pending-state, argument-hash and non-expired predicates. Expiry state and its event are written transactionally. Concurrent/replayed decisions return conflict.
3. Hidden database failures. The database status endpoint no longer reports fabricated zero counts when a query fails; it propagates an HTTP 500.
4. Unknown Session event query. The events endpoint now returns 404 for a missing Session rather than an indistinguishable empty event list.
5. Unbounded prompt history. Chat requests now include at most the latest 40 user/assistant events.
6. Session reload in the UI. Selecting an existing Session loads its persisted messages. A request sequence guard prevents a late response from replacing a more recent selection.
7. Tauri process ownership. The desktop shell reuses a healthy existing Core and only terminates a Core child that it started itself. This is developer-local process management, not yet a packaged sidecar.
8. Hardware service lint and parsing. Fixed the newline separator in llama-server device output and resolved all strict Clippy findings in the hardware service: redundant trim, cache type complexity, collapsible conditional, unnecessary cast.
9. Build reproducibility. Added tools/build-desktop.ps1 to build the Rust Core Release binary and the Tauri desktop shell in order. Generated Tauri schemas and TypeScript incremental metadata are ignored by Git.

### Still open / release blockers

- Local Core API authentication: the Rust Core currently relies on loopback binding and CORS; there is no independent per-install control token on API requests. CORS is not authentication. Do not expose the Core beyond loopback or distribute this build as a secured product until authenticated local requests and secret lifecycle are implemented and tested.
- MCP runtime parity: no Rust MCP process supervisor, server lifecycle manager, schema-aware tool registry, router, cancellation, or approved-tool execution path is connected yet. Approval persistence is not the same as executing an approved tool.
- Streaming: chat is request/response (stream=false); SSE/token streaming and reconnectable stream cursors are not implemented.
- Durable workers: Job records/state transitions exist, but no worker queue, lease, heartbeat, checkpoint, retry scheduler, or crash recovery loop exists.
- Legacy data migration: existing Python session/history data has not been imported into the new SQLite store.
- Agent context parity: retriever, context fabric/inspector, compaction, subagents and multi-runtime orchestration are not migrated.
- Tauri packaging: the current build uses --no-bundle. Tauri does not yet package the Core as an external sidecar, and installer signing, update channel and uninstall/data-retention behavior are not complete.
- GUI verification and final design: the Tauri EXE was built but not launched for visual smoke testing. The final workspace layout/theme remains intentionally unfinalized pending the reference image requested earlier.
- Python warnings: the Python regression suite reports four FastAPI on_event deprecation warnings. Tests pass; the legacy lifecycle refactor was kept out of this migration-specific patch.

## Verification evidence

| Check | Result |
|---|---|
| cargo fmt --all -- --check | PASS |
| cargo clippy --workspace --all-targets -- -D warnings | PASS, zero warnings |
| Rust unit tests | PASS: 6 total (4 Core, 2 hardware service) |
| Python regression suite | PASS: 51 passed, 4 deprecation warnings |
| TypeScript + Vite production build | PASS |
| Rust Core Release build | PASS |
| Tauri Release build (--no-bundle) | PASS |
| Isolated live API E2E | PASS |
| git diff --check | PASS; only Git LF/CRLF conversion notices were printed |

### Isolated E2E details

The E2E script used loopback port 1241 and a unique temporary data directory, separate from the active Core database. It:

1. started the Release Core;
2. created a Session;
3. created a Job and moved it from queued to running;
4. created and approved an Approval;
5. attempted replay and verified HTTP 409;
6. sent a real chat request through the Rust Core to the active Qwen endpoint;
7. verified 8 persisted events;
8. restarted the Core against the same temporary database and verified Session, Job, Approval and Event persistence.

Observed model ID was the active Qwen GGUF model path; the response ended with finish_reason=stop. The E2E script cleans up its temporary test database/process in its finally block.

## Build outputs

- Rust Core: native/target/release/mna-core.exe
- Tauri desktop: desktop/src-tauri/target/release/mna-studio-desktop.exe
- Repeatable build command: powershell -ExecutionPolicy Bypass -File tools/build-desktop.ps1
- Isolated E2E: powershell -ExecutionPolicy Bypass -File tools/qa/rust-core-e2e.ps1

## Git and deployment state

- No commit or push was made.
- No existing unrelated working-tree changes were reset or deleted.
- No production/legacy cutover was performed.
- Qwen and the currently active legacy/Core services were left running.
- This audit report records verified work, not a claim of full enterprise parity.
