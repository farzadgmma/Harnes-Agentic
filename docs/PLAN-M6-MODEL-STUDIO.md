# M6 Model Studio — Implementation Plan

- **Status:** Active; partial M6.1–M6.4 slices are integration-tested; M6.5 and remaining parity gaps are open
- **Branch:** `feature/model-studio-m6`
- **Baseline:** existing modular Rust core (`native/mna-core`), SQLite WAL, Axum/Tokio, local llama.cpp-compatible runtime
- **Related plan:** `EXECUTION-MASTER-PLAN.md` §§ 5–10
- **Related board:** `TASK-BOARD.md` (T-022 onward)
- **Research baseline:** `FEATURE-RESEARCH-SOURCES.md`, `LM-STUDIO-FULL-FEATURE-MATRIX.md`, `FEATURE-PARITY-DECISIONS.md`

## Goal and scope

Integrate the in-progress Model Studio foundation into the Rust Core and close a useful, testable M6 vertical slice: a persistent local model catalog, verified/resumable downloads, immutable built-in plus user presets, local document ingestion/retrieval with provenance, runtime capability/API compatibility endpoints, and local MCP management/tool invocation. Keep the current Python control plane available as rollback; do not cut over or import its data as part of this plan.

The catalog, download, preset, RAG, compatibility and MCP modules are declared/wired into the library/router/application startup and exercised through protected public APIs. M6.1–M6.4 remain partial product slices: direct local-model import, every file-format parser, generic runtime adapters, full protocol compatibility, HTTP/OAuth MCP and chat integration are not complete or claimed. Download creation now requires caller-provided SHA-256 and refuses unverified promotion.

This plan does not claim M7 bilingual workbench parity or M8 CLI/installer/updater/clean-machine parity. Those remain separate milestones.

## Constraints and established design

- Keep the Rust modular monolith, SQLite WAL, SQLx migrations, Axum routes and in-process worker. Avoid a new service/process.
- Preserve loopback-by-default, per-install control-token authentication, protected API routes, redacted errors, workspace path confinement and approval/receipt policy.
- At the initial audit, the local inference server was PID 8656 on 1235. Final read-only recheck found that PID absent and no listener on 1235; legacy Python PID 24872 remained. Never start, stop, signal or reconfigure either process; no tests bind ports 1234, 1235, 1237 or 1240; network tests use ephemeral loopback ports.
- Downloads accept HTTPS, or HTTP only for loopback tests/local services; validate names/paths, checksum before promotion, and promote atomically without overwriting an existing model. Recovery must not treat an interrupted partial download as complete.
- Catalog deletion removes metadata only. RAG reads remain confined to the configured project root; no OCR, cloud embedding, or remote egress is implied. Embeddings are explicitly local deterministic feature-hash embeddings unless later replaced by a selected local runtime adapter.
- MCP commands are user-configured local executables; never launch them without an explicit connect action, never kill unowned processes, and require policy/approval/receipt for tool calls with side effects.
- Preserve all pre-existing dirty/untracked work. No reset, stash, broad cleanup, install, remote publication, or user-data migration without explicit user authorization.

## Slices and dependency order

### M6.1 — Persistence, catalog, presets, and local retrieval

**Status: INTEGRATION_TESTED (partial).** Public API coverage verifies synthetic GGUF catalog scan/estimate/update/catalog-only delete and direct import/idempotence without copying; idempotent built-in and custom preset lifecycle; pasted-text RAG deduplication, hybrid retrieval/provenance, deletion, and project-root confinement; PDF/DOCX/HTML/Markdown extraction/query provenance; and chat preset settings with bounded RAG context/source metadata. Source-code formats, OCR, model.yaml overrides, broader catalog roots, and UI integration still need coverage.

1. Compile/read through the already-present migration 0003 and modules; verify FTS5 is available in the actual SQLite build.
2. Declare modules and route seams. Initialize/persist built-in presets at startup idempotently.
3. Expose catalog scan/import/read/update/catalog-delete and safe metadata/estimate routes; scan only explicit/configured roots and fail clearly when no root is available.
4. Expose preset list/get/create/update/delete routes; built-ins stay immutable.
5. Expose RAG ingest/list/get/query/delete routes; support pasted text and bounded local files, chunking, deterministic local embeddings, hybrid retrieval, and source/chunk provenance. Make unsupported/corrupt inputs fail explicitly.

### M6.2 — Model downloads

**Status: INTEGRATION_TESTED.** Public API tests verify a required caller-supplied SHA-256 (missing/blank rejected), atomic promotion/catalog registration, bad-checksum cleanup, pause/resume with Range, invalid 206/416 rejection, and stale-control identity cleanup. Promotion refuses legacy unverified rows; no unverified model download is promoted.

1. Initialize the download manager and interrupted-download recovery.
2. Expose create/list/get/pause/resume/cancel routes and persist state/progress/events.
3. Test HTTP Range resume, checksum mismatch, size mismatch, invalid URL/name/path, destination conflict, pause/cancel, restart recovery, and successful atomic promotion using a mock server bound to an ephemeral loopback port.
4. Register a completed GGUF in the catalog only after promotion and checksum/size verification.

### M6.3 — Runtime/API compatibility

**Status: INTEGRATION_TESTED (partial).** Protected `/v1/models`, `/v1/chat/completions` JSON/SSE, `/v1/embeddings`, minimal non-stream `/v1/completions`, `/v1/messages`, `/v1/responses`, `x-api-key` control-token alias, and a 30-second cached runtime model-list capability probe pass against the ephemeral mock runtime. Capability probing does not run inference. Generic/Ollama adapters and advanced protocol features (tools, multimodal inputs and streaming variants of completion/messages/responses) remain open.

1. Extend the runtime adapter seam for runtime identity, embeddings, and completions; keep llama.cpp as the only claimed implemented runtime until each route is tested.
2. Add a protected capability probe/cache route that reports reachability/models/features/errors as observations, not proof that unsupported parameters took effect.
3. Add minimal documented compatibility routes for models, chat completions (streaming and non-streaming), text completions, embeddings, and Anthropic Messages/responses only to the extent supported by the adapter. Require existing control auth or an explicit model API-key header mapping; keep secrets out of diagnostics.
4. Exercise all protocol routes against an ephemeral mock runtime; do not call or mutate the live model for these tests.

### M6.4 — MCP management and invocation

**Status: INTEGRATION_TESTED (local stdio only).** Explicit server configuration/connect, initialize/tools-list, approval-gated `mcp_call`, argument-bound receipt, replay rejection and disconnect pass with the controlled local fixture. Remote/loopback HTTP JSON-RPC and OAuth are not implemented.

1. Add a manager boundary for configured stdio MCP servers and, if feasible without weakening the local-first security contract, loopback HTTP JSON-RPC servers. Persist non-secret configuration; redact secret headers/env/arguments in responses.
2. Implement initialize/list-tools/call lifecycle, timeouts and bounded output; only stop child processes the manager created.
3. Add management routes and an explicit connect/disconnect flow. Add `mcp_call` to the tool registry with default-deny/ASK policy, immutable argument approval and durable receipts. Do not auto-connect servers or auto-approve calls.
4. Verify with a controlled mock MCP process/server and assert no external process or service is touched.

### M6.5 — Integration, evidence, and handoff

**Status: IN_PROGRESS.** Latest configured `workit check test --full` evidence is `200dfd66-8be9-4136-bceb-768d911b1677` (12 unit + 33 integration + 2 runtime-service tests, desktop build, Python 51 tests and docs checks). Current-source release build passed (Workit evidence `c3b8e769-403f-448a-8e9e-5b142a3bbbe9`). Final PID recheck found 8656 absent; live QA is blocked until the user restores the runtime. Independent high-risk live verification remains outstanding/unavailable.

1. Run formatter, clippy, all Rust unit/integration/runtime-service tests, and the desktop TypeScript/Vite build.
2. Run the configured named Workit `test` check on the final tree. Add `.workit/checks.json` only after inspecting existing CI/test commands; ensure the configured command covers the Rust workspace and desktop build and handles Windows PowerShell errors/exit codes correctly.
3. Build `cargo build --release --workspace`. If feasible, run the existing QA script on its own unoccupied QA port and private disposable data directory; its optional chat call to the live runtime is read-only. Never use or kill ports/processes reserved above.
4. Update task board, implementation status, work log, risks, feature matrices/backlog, handoff, and parity report with measured evidence and remaining gaps. Do not claim full parity from M6 alone.

## Acceptance scenarios (public API/test seams)

- **Catalog:** Given a temporary configured model root with a small valid GGUF fixture, when I scan it, then the local Rust API returns and persists that model's path, shard/size data, and bounded metadata. Given an explicit local `.gguf` path, when I import it, then the catalog registers it idempotently without copying/deleting the source. Invalid/non-GGUF paths fail; updating/deleting a catalog entry never removes the model file.
- **Downloads:** Given a controlled loopback HTTP fixture and a required expected SHA-256, when a download completes, then only the checksum-verified complete file is atomically promoted and cataloged. Given a missing/blank/malformed digest, bad checksum/size, unsafe filename, disallowed URL, destination conflict, cancellation, or interrupted partial file, then no invalid destination is promoted and the durable status/event is truthful. Pause/resume uses Range where supported and does not duplicate or corrupt bytes.
- **Presets:** Given startup, when presets are listed, then the documented built-ins are present once. Given a user preset, when it is created/updated/deleted, then its payload persists; attempts to mutate/delete a built-in or create a duplicate are rejected.
- **RAG:** Given pasted text or a supported bounded project-local document, when ingested, then a deduplicated document and bounded chunks persist. Given a query with matching content, when retrieval runs, then ranked hits include source document/chunk provenance. Deletion removes only the selected document/chunks. Unsupported/corrupt/binary/oversize input fails explicitly; no OCR or network embedding is claimed.
- **Runtime compatibility:** Given a mock OpenAI-compatible runtime, when protected callers query models or invoke supported chat/completion/embedding routes, then responses follow the documented shape and chat SSE carries ordered deltas/termination. Given no/invalid auth, protected routes return the problem contract. Unsupported operations/features are reported honestly rather than fabricated.
- **MCP:** Given a configured but disconnected test server, when the user explicitly connects, then initialize/list-tools succeeds; when a call is made, then execution obeys policy, approval argument binding, receipts, output caps and owned-child cleanup. Invalid config, timeout, denied call and unavailable server produce bounded structured failures without auto-approval.
- **Safety/regression:** Existing auth, SQLite durability, event replay, tool policy, worker recovery, bounded agent behavior, and chat tests remain green. M6 tests did not manage external processes; the final read-only check found PID 8656 absent and Python PID 24872 still present, so unchanged inference-process continuity is not claimed.

## Verification and exit criteria

- Every public endpoint in the implemented M6.1–M6.4 slices has success and relevant denial/invalid/error integration coverage using temporary data and ephemeral mock services.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, desktop `npm run build`, configured `workit check test`, and release build succeed on the final tree.
- Live QA, if run, uses only a separately checked QA port/data directory and does not terminate or reconfigure the existing local model or Python control plane.
- Public API/auth behavior, resource bounds, path safety, provenance, and event/persistence behavior are observed, not inferred from implementation alone.
- Update parity documentation as partial M6 completion only. Independent live verification is required by high-risk policy; if the available host has no independent-verifier capability, record that as an open limitation and do not label the work independently verified.

## Known open implementation questions / safe defaults

- Keep current runtime adapter llama.cpp-only; capability responses must identify observed support and must not imply Ollama/vLLM/Anthropic upstream support.
- Keep URL policy HTTPS with loopback-only HTTP; redirects must not escape to non-HTTPS or non-loopback destinations. Test redirect handling before relying on it.
- MCP environment values may contain secrets. API responses redact secret-like values and logs omit them, but stdio environment configuration is currently persisted in SQLite in plaintext. Do not place secrets there until a protected secret-reference mechanism exists; track as an open storage risk.
- If a required protocol implementation or a safe bounded PDF/docx parser cannot be verified, report it as unsupported/deferred rather than expanding scope into unreviewed third-party downloads or OCR/cloud services.
