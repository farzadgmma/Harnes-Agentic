# MNA Studio — Python to Rust / React / Tauri Migration

## Architecture decision
- Rust + Axum + Tokio + Tower: primary platform API and domain services.
- SQLx + SQLite WAL: durable sessions, event log, jobs and approvals.
- React + TypeScript + Vite: Workbench frontend.
- Tauri 2: desktop shell.
- llama.cpp: external inference runtime; existing port 1235 remains independent.
- Python FastAPI: compatibility/legacy service during migration. Do not delete until parity and data migration gates pass.

## Port plan
| Service | Port | Role |
|---|---:|---|
| llama.cpp | 1235 | Model inference, unchanged |
| Python legacy | 1234 | Compatibility control plane during migration |
| Rust Core | 1240 | New Axum API |
| Hardware sidecar | 1237 | Existing Rust hardware inventory |

## Implemented in this slice
The new native/mna-core service:
- binds to loopback;
- opens a separate data/studio-rust.sqlite3 database in WAL mode;
- applies versioned SQLx migrations;
- persists sessions and append-only sequenced events;
- persists jobs and validates state transitions with optimistic version checks;
- persists argument-hash-bound approvals with expiry and single-use decisions;
- exposes a durable chat endpoint backed by the active llama.cpp OpenAI-compatible endpoint;
- exposes health, database and runtime status endpoints.

The desktop folder contains React + TypeScript + Vite and a Tauri 2 shell. It is a neutral functional scaffold pending the user's visual reference.

## Not migrated yet
- Full MCP client process supervisor and dynamic tool registry.
- Tool router, approval execution receipts and OS-level sandbox.
- True token-streaming chat from Rust (current chat endpoint is request/response).
- Durable worker execution, leases, heartbeats, checkpointing and crash recovery.
- Context Fabric, tokenizer adapters, retrieval and compaction.
- Runtime profile manager and safe model-load rollback.
- Migration/import of existing Python JSON sessions into SQLite.
- Tauri sidecar startup, installer, signing and updater.
- Final visual system, dockable/resizable panels, terminal/editor/diff and command palette.

## Cutover policy
Do not move or stop the current Python API or Qwen process in this slice. Validate the Rust service on 1240, compare API contracts, verify SQLite restart persistence, implement parity, then perform a separately reviewed cutover. The Python tree remains intact as rollback.

## Acceptance gates
1. cargo test for native/mna-core and native/runtime-service.
2. Rust Core starts and /api/v1/system/health returns ok.
3. SQLite records survive process restart.
4. Job state transitions reject illegal and stale-version updates.
5. Approval decisions reject changed argument hashes, expiry and duplicate decisions.
6. Chat uses the live /v1/models ID and records user/assistant events.
7. React npm run build succeeds.
8. Tauri dev build succeeds with Windows WebView2 and C++ prerequisites.
9. No changes to port 1235 or the running model process during this slice.


## Live migration evidence — 2026-12-20

This is the verified state after the first implementation pass:

| Check | Result |
|---|---|
| Rust Core tests | 3 passed |
| Existing Rust hardware service tests | 2 passed |
| React + TypeScript + Vite build | Passed; 30 modules transformed |
| Tauri 2 Windows build | Passed; Release executable produced |
| Rust Core health | Passed on 127.0.0.1:1240 |
| SQLx SQLite migration | Passed; schema version 1 |
| Live Qwen chat through Rust Core | Passed; exact response MNA-RUST-CORE-OK |
| Job state transitions | Passed: queued → running → succeeded |
| Durable approval | Passed; second/replayed decision rejected |
| Event log | 9 sequenced events persisted for the test session |
| Restart persistence | Passed; 1 session, 1 job, 1 approval and 9 events survived Rust Core restart |
| Qwen isolation | Passed; inference PID on port 1235 remained unchanged |
| Legacy app preservation | Python service on 1234 remains running |

Tauri build details:
- WebView2 and Visual Studio Community 2026 were detected.
- Rust toolchain was supplied through D:\DevTools\cargo\bin for the Tauri CLI process.
- The first Tauri build found a missing Windows resource icon. A neutral build-only placeholder icon was added at `desktop/src-tauri/icons/icon.ico`; this is not a final brand mark.
- Final build command: `npm run tauri -- build --no-bundle`.
- Output: `desktop/src-tauri/target/release/mna-studio-desktop.exe`.

The Tauri binary build is verified, but a signed installer/bundle, auto-started Rust API sidecar, updater and production packaging are not yet enabled. The desktop workspace is a functional migration scaffold; the final dockable multi-panel Workbench design is intentionally pending the user's visual reference.
