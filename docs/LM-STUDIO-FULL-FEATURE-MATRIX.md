# LM Studio Full Feature Matrix (Model Studio)

Status values: NOT_STARTED / DESIGNED / IN_PROGRESS / IMPLEMENTED / INTEGRATION_TESTED / VERIFIED / BLOCKED / NOT_APPLICABLE.
Scope: REQUIRED / EQUIVALENT_DIFFERENT_DESIGN / PLATFORM_SPECIFIC / OPTIONAL_EXTENSION / DEFERRED / NOT_APPLICABLE / BLOCKED.

Baseline: Python 0.2.0 (control plane 1234) + Rust hardware sidecar (1237) + Rust core slice (1240). "Existing" refers to verified prior audit; "Rust target" refers to `native/mna-core`.

| ID | Feature | Scope | Status | Evidence / gap | Target |
|---|---|---|---|---|---|
| LMS-001 | Fully offline operation after install | REQUIRED | IMPLEMENTED | Python + llama.cpp local; Rust core uses no cloud | Keep |
| LMS-002 | Model discovery on configured storage roots (GGUF, mmap, metadata) | REQUIRED | INTEGRATION_TESTED (Rust scan) | Synthetic GGUF scan/metadata/estimate through protected API; recursive multi-root scale not measured | M6 |
| LMS-003 | Import local model file without re-download | REQUIRED | INTEGRATION_TESTED (direct GGUF) | Direct import/idempotence returns catalog metadata without copying or modifying the source file; model.yaml overrides remain absent | M6 |
| LMS-004 | Download models with progress | REQUIRED | INTEGRATION_TESTED | Local mock download API verifies durable state and progress-capable event path; no public internet download run | M6 |
| LMS-005 | Pause/resume downloads | REQUIRED | INTEGRATION_TESTED | Loopback fixture pauses a partial and observes a nonzero Range resume; restart recovery not yet integration-tested | M6 |
| LMS-006 | Checksum verification + atomic promotion | REQUIRED | INTEGRATION_TESTED | Caller-supplied SHA-256 is required at creation (missing/blank rejected); mismatch blocks promotion; correct hash/size promotes atomically and catalogs; legacy unverified rows refuse promotion | MNA-OPP-017 / M6 |
| LMS-007 | Model metadata / model.yaml overrides | REQUIRED | IN_PROGRESS | Bounded GGUF metadata scan implemented/tested; model.yaml overrides not implemented | M6 |
| LMS-008 | Runtime discovery (llama.cpp binary, version, devices) | REQUIRED | IMPLEMENTED (Python + Rust sidecar) | Hardware sidecar 1237 read-only | Keep |
| LMS-009 | Hardware inventory + telemetry (CPU/RAM/GPU/VRAM) | REQUIRED | IMPLEMENTED | `runtime-service`; 2 tests | Keep |
| LMS-010 | Load model with Basic profile | REQUIRED | IMPLEMENTED (Python, external process) | llama.cpp on 1235 managed by Python; Rust does not own process | Keep Python authority |
| LMS-011 | Load model with Advanced profile (context, KV, GPU layers, MoE) | REQUIRED | IMPLEMENTED (Python) | RuntimeManager params | Keep |
| LMS-012 | Unload model without stopping unrelated processes | REQUIRED | IMPLEMENTED (Python) | Owned process only | Keep |
| LMS-013 | Typed load capability results (APPLIED/ACCEPTED_EFFECTIVE_UNKNOWN/UNSUPPORTED/IGNORED_WITH_REASON/FAILED) | OPTIONAL_EXTENSION | DESIGNED | MNA-OPP-008 | M6 |
| LMS-014 | Capability registry per model/runtime/device | REQUIRED | DESIGNED | Not yet persisted | M6 |
| LMS-015 | Local server on 1235 (OpenAI-compatible) | REQUIRED | IMPLEMENTED (external llama.cpp) | Verified live | Keep untouched |
| LMS-016 | Parallel request slots / queue awareness | REQUIRED | NOT_STARTED | llama.cpp parallel=1; no admission control in Rust | M6 |
| LMS-017 | OpenAI Chat Completions endpoint (`/v1/chat/completions`) | REQUIRED | INTEGRATION_TESTED (mock runtime) | Protected models/chat routes tested for JSON and SSE chunk/finish/[DONE] shape; no live runtime call or tool calling | M6.3 |
| LMS-018 | Streaming chat (SSE) | REQUIRED | INTEGRATION_TESTED (mock runtime) | Session SSE persists deltas; OpenAI-compatible SSE route also passes mock chunk/finish/[DONE] test; live runtime streaming was not re-run | M5/M6.3 |
| LMS-019 | Responses API | REQUIRED | INTEGRATION_TESTED (minimal text/mock) | Protected `/v1/responses` maps a string input through chat and returns completed response/output_text; multimodal/tools/streaming remain unsupported | M6.3 |
| LMS-020 | Text Completions API | REQUIRED | INTEGRATION_TESTED (minimal text/mock) | Protected `/v1/completions` maps a single text prompt through chat; batching/streaming and token-level completion parity remain open | M6.3 |
| LMS-021 | Embeddings API | REQUIRED | INTEGRATION_TESTED (mock runtime) | Protected `/v1/embeddings` returns ordered indexed vectors and available usage through the adapter; live runtime support not probed | M6.3 |
| LMS-022 | Tool/function calling passthrough | REQUIRED | DESIGNED | Agent loop planned in Rust | M4 |
| LMS-023 | Structured output / JSON schema | REQUIRED | NOT_STARTED | — | M6 |
| LMS-024 | Anthropic Messages-compatible endpoint | REQUIRED | INTEGRATION_TESTED (minimal text/mock) | Protected `/v1/messages` maps text messages through chat and returns an Anthropic-shaped message; tools, multimodal content and streaming remain unsupported | M6.3 |
| LMS-025 | Jev-compatible endpoint | REQUIRED | NOT_STARTED | — | M6 |
| LMS-026 | REST management API (`/api/v1/models`, load/unload, status) | REQUIRED | IN_PROGRESS | Protected catalog list/scan/import/estimate/detail/update/delete and runtime status exist; runtime load/unload and compatibility routes remain | M6 |
| LMS-027 | Chat UI with sessions/history | REQUIRED | IMPLEMENTED (legacy UI) / IN_PROGRESS (Rust) | `static/` + Rust sessions/events; React desktop scaffold | M5/M7 |
| LMS-028 | Chat presets / system prompts / parameters | REQUIRED | INTEGRATION_TESTED (mock runtime) | Built-in/custom lifecycle and immutability tested; chat applies preset system prompt, temperature/max_tokens, with RAG context and source provenance | M6 |
| LMS-029 | Prompt templates | REQUIRED | NOT_STARTED | — | M6 |
| LMS-030 | Reasoning effort / thinking controls | REQUIRED | IMPLEMENTED (Rust chat) | `effort` field maps to `reasoning_effort` / disable thinking | Keep |
| LMS-031 | Speculative decoding config | OPTIONAL_EXTENSION | NOT_STARTED | llama.cpp flag exposure | M6 |
| LMS-032 | Model loading presets | REQUIRED | IN_PROGRESS | Built-in/custom load preset records are available; applying them to runtime loading is not implemented | M6 |
| LMS-033 | Document chat / RAG ingestion (PDF/DOCX/TXT/MD/code) | REQUIRED | IN_PROGRESS | Pasted text, project-local PDF/DOCX/HTML/Markdown extraction/query are tested; source-code formats, OCR and full document-chat acceptance remain | M6 |
| LMS-034 | RAG provenance + citations | REQUIRED | INTEGRATION_TESTED (retrieval/chat) | Text/PDF/DOCX/HTML/Markdown hits return document/title/collection/chunk/source provenance; chat returns sources and injects bounded context, broader citation UX remains | M6 |
| LMS-035 | OCR detection for scanned documents | OPTIONAL_EXTENSION | NOT_STARTED | — | M6 |
| LMS-036 | Full-text + vector hybrid retrieval | REQUIRED | IN_PROGRESS | FTS5 + deterministic local feature-hash vector scoring implemented; current API test covers retrieval result, not ranking quality or scale | M6 |
| LMS-037 | MCP client for local stdio servers | REQUIRED | INTEGRATION_TESTED (Rust stdio) | Explicit connect/list/call/disconnect tested; `mcp_call` requires approval and records receipts; Python manager remains available | M6.4 |
| LMS-038 | MCP remote HTTP servers + OAuth | REQUIRED | NOT_STARTED | Rust M6.4 currently supports local stdio only; HTTP/OAuth transport is unimplemented | Post-M6 |
| LMS-039 | CLI (`lms`-style groups: chat/get/import/load/unload/ls/ps/server/runtime/daemon/link) | REQUIRED | NOT_STARTED | `tools/Start-MNA-RustCore.ps1` only | M8 |
| LMS-040 | Headless server mode (`llmster`-style) | REQUIRED | IMPLEMENTED (llama.cpp external) | llama-server headless | Keep |
| LMS-041 | LM Link / remote device access | OPTIONAL_EXTENSION | DEFERRED | Not local-first default; security-sensitive | Post-v1 |
| LMS-042 | Runtime adapters: llama.cpp | REQUIRED | IMPLEMENTED (external) | Verified | Keep |
| LMS-043 | Runtime adapters: generic OpenAI-compatible / Ollama / vLLM | REQUIRED | DESIGNED | Adapter trait MNA-OPP-011 | Post-M6 |
| LMS-044 | Runtime adapters: HF Transformers / MLX | PLATFORM_SPECIFIC | DEFERRED | Not on Windows AMD baseline | Post-v1 |
| LMS-045 | UI language en-US / fa-IR RTL | REQUIRED | NOT_STARTED | Legacy UI partial; Rust workbench M7 | M7 |
| LMS-046 | Themes / appearance | OPTIONAL_EXTENSION | NOT_STARTED | — | M7 |
| LMS-047 | SDKs (TypeScript/Python) | OPTIONAL_EXTENSION | NOT_STARTED | OpenAPI generation later | M8 |
| LMS-048 | Local API key/authentication for model server | REQUIRED | DESIGNED | Rust core auth MNA-OPP-001; llama.cpp key via file | M1 |
| LMS-049 | Model process survives control-plane restart | REQUIRED | IMPLEMENTED (Python authority) | ADR-005 invariant | Preserve in Rust |
| LMS-050 | Diagnostics/health/build info | REQUIRED | IMPLEMENTED | `/api/v1/system/*` in Python and Rust; redacted diagnostics MNA-OPP-007 | M1 |
