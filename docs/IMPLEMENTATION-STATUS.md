# Implementation Status

Last updated: 2026-12-22 (after evidence matrix and mandatory download SHA-256).

## Summary

| Area | State | Evidence |
|---|---|---|
| Mission pack audit | DONE | All 10 pack files read |
| Repository audit | DONE | `EXECUTION-MASTER-PLAN.md` §3–4 |
| Planning docs | DONE | This doc set + `ENGINEERING-OPPORTUNITY-BACKLOG.md` |
| 146-task evidence matrix | DONE | `docs/delivery/EVIDENCE-MATRIX.md` / `evidence-matrix.csv`; statuses and code/test refs validated for all 146 IDs |
| Rust Core (M1–M6.4 partial) | INTEGRATION_TESTED | Latest configured check: 12 unit + 33 integration + 2 runtime-service tests; fmt/clippy clean |
| Hardware sidecar (1237) | UNCHANGED | 2 tests still pass in workspace run |
| Python legacy control plane (1234) | UNCHANGED | Preserved as rollback; not modified |
| Local inference (1235) | BLOCKED / NOT PRESENT AT FINAL CHECK | Final read-only check found PID 8656 absent and no listener on 1235; PID 24872 Python remains. No restart/replacement attempted; live QA blocked |
| React/Tauri desktop | PARTIAL | Control-token API wiring and settings form exist; `npm run build` passes; workbench tabs remain scaffold/partial |
| Model Studio M6.1/M6.2 | INTEGRATION_TESTED (partial) | Catalog, direct GGUF import, presets, text/PDF/DOCX/HTML/Markdown RAG, chat preset/RAG context, and verified/resumable downloads with mandatory SHA-256 are covered by protected API tests; other file formats remain |
| Model Studio M6.3 | INTEGRATION_TESTED (partial) | Protected OpenAI models/chat/embeddings, chat SSE, cached model-list capabilities, and minimal text-completion/Responses/Anthropic wrappers pass against mock runtime; generic/Ollama and broader protocol features remain |
| Model Studio M6.4 | INTEGRATION_TESTED (stdio only) | Explicit local stdio connect/list/call/disconnect; mcp_call requires argument-bound approval and receipt. HTTP/OAuth transport remains unimplemented |
| Workbench M7 (bilingual UI) | NOT_STARTED | |
| Packaging/installer M8 | NOT_STARTED | |

## Implemented in Rust core (measured)

- Modular crate (`native/mna-core/src/`): config, error, db, auth, events, sessions, jobs, approvals, policy, tools, tools_api, runtime, chat, agent, worker, system, catalog, downloads, presets, RAG, MCP and compatibility APIs.
- Migration 0002: leases, heartbeat, checkpoints, tool receipts, policies, projects.
- Per-install control token auth (`Authorization: Bearer`, `X-MNA-Control-Key`, or compatibility `x-api-key`), Origin allowlist, constant-time compare.
- RFC 9457 problem+json errors with trace_id.
- Append-only events with SSE replay (`Last-Event-ID`/`after_seq`).
- Durable worker with lease, heartbeat, checkpoints, recovery, bounded retry.
- Policy engine (hard-deny destructive shell/path escape, allow read-only, ask write/shell, default deny) + dry-run endpoint.
- Built-in tools with project-root confinement and receipts; single-use approval binding.
- Runtime adapter trait + llama.cpp OpenAI-compatible adapter with streaming.
- Streaming chat endpoint and preserved non-stream chat contract.
- Bounded persisted agent runner with JSON tool protocol, approval pause/resume, idempotent receipts, step budget, cancellation.
- Redacted diagnostics.
- Migration 0003 and Model Studio catalog scan/estimate/metadata edit/catalog-only delete; scan and direct GGUF import/idempotence are tested with a small fixture. model.yaml overrides are not implemented.
- Built-in/custom preset management with idempotent seeding, duplicate protection, and immutable built-ins.
- RAG text ingestion, deduplication, hybrid FTS5/local feature-hash retrieval, provenance, project-root confinement, PDF/DOCX/HTML/Markdown extraction, and chat context/source responses are integration-tested. Source-code formats, OCR and other file formats still need individual verification.
- Download API with persisted state, pause/resume, Range validation, mandatory caller-provided SHA-256, size checks, atomic promotion, redirect policy, interrupted-download recovery, and catalog registration. Missing/blank digests are rejected, legacy unverified rows refuse promotion, and verified downloads are cataloged after atomic promotion.
- OpenAI-compatible `/v1/models`, `/v1/chat/completions` JSON/SSE, and `/v1/embeddings`; minimal text `/v1/completions`, `/v1/messages`, and `/v1/responses` wrappers are mock-tested. Unsupported tool/function calling returns 501 rather than being silently ignored.
- `/api/v1/runtime/capabilities` caches a protected model-list probe and reports adapter declarations without running inference.
- Local stdio MCP supervisor explicitly connects configured servers, bounds JSON-RPC messages/timeouts, redacts configured secrets, and routes `mcp_call` through ASK approval, canonical argument binding, single-use receipts, and owned-child disconnect.

## Commands run (measured 2026-12-21)

- `cargo fmt --all -- --check` → pass.
- `cargo clippy --workspace --all-targets -- -D warnings` → pass.
- `workit check test --full` → pass; Rust fmt, strict clippy, 12 unit + 33 integration + 2 runtime-service tests, desktop build, Python compileall/pytest (51 passed), docs validation, isolated renderer reproducibility.
- Latest check evidence: `200dfd66-8be9-4136-bceb-768d911b1677` (Workit task `4f331373-74a8-4426-adeb-551f5ce2655d`).
- Current-source release build passed via Workit evidence `c3b8e769-403f-448a-8e9e-5b142a3bbbe9`.

## Known gaps / not verified

- Live chat/stream against the user's running model on 1235 was not performed during M6 work (intentional; mock runtime used). Final read-only process check found the server absent, so live QA is blocked; do not restart it.
- `tools/qa/rust-core-e2e.ps1` has not been executed because its live 1235 runtime dependency is unavailable.
- MCP HTTP/OAuth, generic/OpenAI-compatible and Ollama runtime adapters, advanced protocol features (tool/function calling, multimodal inputs and streaming variants beyond chat completions) remain open. Minimal non-stream text completions/Responses/Anthropic wrappers and OpenAI chat SSE are mock-tested.
- Chat preset/RAG context and source provenance are now integration-tested; source-code/OCR and other document formats beyond PDF/DOCX/HTML/Markdown lack coverage; runtime model load/unload is not implemented in Rust.
- Local stdio MCP environment values are persisted in SQLite plaintext; API responses redact secret-like values, but no protected secret-reference/encryption mechanism exists. Do not store MCP secrets there (R-021).
- M7 bilingual UX and M8 CLI/packaging/updater/clean-machine acceptance remain open; live LM Studio/OpenCode research is stale.
- Live LM Studio/OpenCode parity docs not refreshed.
- Independent high-risk live-verifier verdict remains outstanding/unavailable; the passing configured check is not an independent live verdict.
