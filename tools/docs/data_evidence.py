"""Evidence matrix for the 146-task delivery backlog.

Status vocabulary is deliberately conservative:
- VERIFIED: a configured check or directly observed evidence confirms acceptance.
- INTEGRATION_TESTED: automated tests cover the primary implemented behavior.
- PARTIAL: an implementation or test subset exists; acceptance is not complete.
- DESIGNED_ONLY: design/documentation exists without implementation evidence.
- NOT_STARTED: no implementation or test evidence.
- BLOCKED: work cannot proceed without an external decision/runtime/authority.

Each entry is (status, refs, note). A ref is a repository path, optionally
followed by #symbol where symbol must appear in that file.
"""

EVIDENCE = {
    # ---------------- BASE
    "MNA-BASE-001": (
        "PARTIAL",
        ["docs/IMPLEMENTATION-BASELINE-2026-12-19.md", "tools/backup_metadata.py"],
        "A historical baseline and metadata backup script exist, but no single reproducible snapshot script covers git/versions/listeners/disk/MCP state.",
    ),
    "MNA-BASE-002": (
        "PARTIAL",
        ["tools/backup_metadata.py"],
        "Metadata backup/restore verifies a manifest and checksums; live SQLite Online Backup/restore is not implemented.",
    ),
    "MNA-BASE-003": (
        "VERIFIED",
        ["docs/IMPLEMENTATION-STATUS.md", "tools/qa/workit-test.ps1"],
        "Configured workit check records commands, exit codes and measured Rust/Python test counts; historical baseline was corrected.",
    ),
    "MNA-BASE-004": (
        "PARTIAL",
        ["tools/Start-MNA-RustCore.ps1", "Start-MNAStudio.ps1"],
        "Rust core launcher pins data/runtime env; legacy launcher remains Python and deterministic API/venv alignment is not unified.",
    ),
    "MNA-BASE-005": (
        "PARTIAL",
        ["native/mna-core/src/system.rs", "desktop/src/App.tsx"],
        "Health/diagnostics endpoints and legacy build metadata exist; UI mismatch warning is incomplete.",
    ),
    "MNA-BASE-006": (
        "BLOCKED",
        ["docs/HANDOFF.md", "tools/qa/rust-core-e2e.ps1"],
        "Live Qwen smoke is blocked: runtime on port 1235 was absent at final read-only check; no restart was attempted.",
    ),
    "MNA-BASE-007": (
        "PARTIAL",
        ["tests/test_smoke.py", "tools/qa/rust-core-e2e.ps1"],
        "Legacy Python smoke tests pass; full Rust API/UI sanity against a live runtime is blocked.",
    ),
    # ---------------- DOC
    "MNA-DOC-001": (
        "PARTIAL",
        ["tools/docs/validate_docs.py", ".github/workflows/ci.yml"],
        "Link/whitespace/ID validation runs in the local gate and CI; Mermaid rendering and metadata lint are not enforced.",
    ),
    "MNA-DOC-002": (
        "NOT_STARTED",
        ["docs/DOCUMENTATION-GOVERNANCE.md"],
        "No .gitattributes or .editorconfig; Windows CRLF warnings remain.",
    ),
    "MNA-DOC-003": (
        "INTEGRATION_TESTED",
        [
            "tools/docs/render.py",
            "tools/docs/data_evidence.py",
        ],
        "Requirements, tasks and evidence matrix are generated and validated; full test-level traceability is still growing.",
    ),
    "MNA-DOC-004": (
        "PARTIAL",
        [
            "docs/DECISIONS.md",
            "docs/ADR-005-native-hardware-and-persistent-local-api.md",
        ],
        "DEC-001..013 and ADR-005 exist; ADR-006..010 owner acceptance is incomplete.",
    ),
    "MNA-DOC-005": (
        "PARTIAL",
        ["docs/DECISIONS.md", "docs/FEATURE-PARITY-DECISIONS.md"],
        "Decisions and parity choices are recorded, but owner/date/options closure for all open decisions is incomplete.",
    ),
    "MNA-DOC-006": (
        "NOT_STARTED",
        ["docs/DOCUMENTATION-GOVERNANCE.md"],
        "No MkDocs/Docusaurus documentation site or RTL publishing pipeline.",
    ),
    "MNA-DOC-007": (
        "PARTIAL",
        ["docs/FEATURE-RESEARCH-SOURCES.md", "docs/research/DEEPSEEK-V4.1-FLASH.md"],
        "Research notes exist; external claims have not been freshly date-verified.",
    ),
    "MNA-DOC-008": (
        "PARTIAL",
        ["docs/TASK-BOARD.md", "docs/ROADMAP.md"],
        "Task board tracks current work; ROADMAP/EXECUTION-PLAN checkboxes are not fully unified to MNA IDs.",
    ),
    "MNA-DOC-009": (
        "PARTIAL",
        [
            "docs/LM-STUDIO-FULL-FEATURE-MATRIX.md",
            "docs/OPENCODE-FULL-FEATURE-MATRIX.md",
        ],
        "Parity matrices exist; reference versions are not freshly pinned/verified.",
    ),
    "MNA-DOC-010": (
        "PARTIAL",
        ["docs/EXECUTION-MASTER-PLAN.md", "docs/EXECUTION-PLAN.md"],
        "Master plan exists; large legacy documents are not fully split into epic-aligned files with redirects.",
    ),
    # ---------------- ARC
    "MNA-ARC-001": (
        "PARTIAL",
        ["native/mna-core/src/lib.rs", "app/main.py"],
        "Rust exposes versioned /api/v1 routes; legacy routes remain and deprecation signaling is incomplete.",
    ),
    "MNA-ARC-002": (
        "PARTIAL",
        [
            "native/mna-core/src/error.rs",
            "native/mna-core/tests/integration.rs#health_is_public_but_api_requires_token_and_redacts_diagnostics",
        ],
        "RFC 9457 problem+json with trace_id is tested for auth paths; runtime/MCP/policy error mapping is not exhaustively verified.",
    ),
    "MNA-ARC-003": (
        "NOT_STARTED",
        ["native/mna-core/src/lib.rs", "docs/API-CONTRACT.md"],
        "No automated OpenAPI snapshot, breaking-change diff, or legacy route inventory in CI.",
    ),
    "MNA-ARC-004": (
        "PARTIAL",
        [
            "docs/PLATFORM-ARCHITECTURE.md",
            "native/mna-core/migrations/0003_model_studio.sql",
        ],
        "SQLite schema is migration-managed; logical ERD alignment is not complete.",
    ),
    "MNA-ARC-005": (
        "NOT_STARTED",
        ["docs/ARCHITECTURE.md", "tools/qa/workit-test.ps1"],
        "No import-boundary linter or architecture check in CI.",
    ),
    "MNA-ARC-006": (
        "PARTIAL",
        [
            "native/mna-core/src/db.rs",
            "native/mna-core/migrations/0003_model_studio.sql",
        ],
        "Forward migrations are applied at startup; pre-migration backup, rollback and migration tests are incomplete.",
    ),
    "MNA-ARC-007": (
        "PARTIAL",
        ["native/mna-core/src/db.rs", "native/mna-core/src/jobs.rs"],
        "SQLx transactions are used in service paths; a repository/Unit-of-Work abstraction with contract tests is absent.",
    ),
    "MNA-ARC-008": (
        "BLOCKED",
        ["docs/TASK-BOARD.md", "docs/MIGRATION-PYTHON-TO-RUST-REACT-TAURI.md"],
        "Legacy Python session import requires explicit user cutover approval; no importer is implemented.",
    ),
    "MNA-ARC-009": (
        "NOT_STARTED",
        ["docs/ARCHITECTURE.md", "native/mna-core/src/rag.rs"],
        "No content-addressed artifact store, retention policy or configurable artifact path.",
    ),
    # ---------------- SEC
    "MNA-SEC-001": (
        "PARTIAL",
        [
            "native/mna-core/src/auth.rs",
            "native/mna-core/tests/integration.rs#health_is_public_but_api_requires_token_and_redacts_diagnostics",
        ],
        "Token auth and Origin allowlist are tested; explicit CSRF/DNS-rebinding hardening is partial.",
    ),
    "MNA-SEC-002": (
        "INTEGRATION_TESTED",
        [
            "native/mna-core/src/config.rs",
            "native/mna-core/src/auth.rs",
            "native/mna-core/tests/integration.rs#health_is_public_but_api_requires_token_and_redacts_diagnostics",
        ],
        "Loopback defaults and mandatory token on /api/v1 are tested; non-loopback bind refusal is not separately covered.",
    ),
    "MNA-SEC-003": (
        "PARTIAL",
        [
            "native/mna-core/src/policy.rs",
            "native/mna-core/tests/integration.rs#policy_dry_run_and_approval_bound_tool_execution",
        ],
        "Policy/approval binding is tested; full server+tool+schema-hash allowlist sealing is incomplete.",
    ),
    "MNA-SEC-004": (
        "PARTIAL",
        [
            "native/mna-core/src/system.rs",
            "native/mna-core/tests/integration.rs#health_is_public_but_api_requires_token_and_redacts_diagnostics",
            "tools/backup_metadata.py",
        ],
        "Diagnostics/token redaction is tested; complete API/log/event/prompt canary coverage is incomplete.",
    ),
    "MNA-SEC-005": (
        "PARTIAL",
        [
            "native/mna-core/src/tools.rs",
            "native/mna-core/tests/integration.rs#git_read_tools_report_status_diff_and_log_inside_project_root",
        ],
        "Canonical project-root confinement is tested for fs/git tools; symlink escape edge cases lack dedicated tests.",
    ),
    "MNA-SEC-006": (
        "PARTIAL",
        ["docs/SECURITY.md", "native/mna-core/src/agent.rs"],
        "Server-side policy remains authoritative; untrusted-content labeling and prompt-injection defenses are not implemented.",
    ),
    "MNA-SEC-007": (
        "INTEGRATION_TESTED",
        [
            "native/mna-core/src/approvals.rs",
            "native/mna-core/src/tools_api.rs",
            "native/mna-core/tests/integration.rs#policy_dry_run_and_approval_bound_tool_execution",
            "native/mna-core/tests/integration.rs#agent_job_pauses_for_approval_and_resumes_once",
        ],
        "Argument-hash binding, expiry fields, single-use receipts and tamper refusal are covered by integration tests.",
    ),
    "MNA-SEC-008": (
        "NOT_STARTED",
        ["docs/SECURITY.md", "native/mna-core/src/events.rs"],
        "Events are append-only but there is no hash chain or tamper-evident audit log.",
    ),
    "MNA-SEC-009": (
        "PARTIAL",
        ["docs/SECURITY.md", "docs/RISK-REGISTER.md"],
        "Threat model and risk register are drafted; STRIDE sign-off and residual-risk closure are open.",
    ),
    "MNA-SEC-010": (
        "NOT_STARTED",
        [".github/workflows/ci.yml", "docs/RISK-REGISTER.md"],
        "No dependency/license scanning or SBOM generation in CI.",
    ),
    "MNA-SEC-011": (
        "NOT_STARTED",
        ["docs/RISK-REGISTER.md", "docs/ENGINEERING-OPPORTUNITY-BACKLOG.md"],
        "No OS-level sandbox spike; MCP tools run with user privileges (R-021).",
    ),
    # ---------------- TOOL
    "MNA-TOOL-001": (
        "PARTIAL",
        [
            "native/mna-core/src/mcp.rs",
            "native/mna-core/tests/integration.rs#given_disconnected_stdio_server_when_connected_then_mcp_call_uses_approval_and_receipt",
        ],
        "Stdio MCP round-trip is tested with a local fixture; a real PowerShell MCP server round-trip is not verified.",
    ),
    "MNA-TOOL-002": (
        "PARTIAL",
        [
            "native/mna-core/tests/integration.rs#policy_dry_run_and_approval_bound_tool_execution",
            "native/mna-core/tests/integration.rs#shell_tool_runs_only_after_approval_and_returns_bounded_output",
        ],
        "Reject, approve, argument tamper and single-use paths are tested; expiry has implementation but no dedicated integration test.",
    ),
    "MNA-TOOL-003": (
        "NOT_STARTED",
        ["docs/IMPLEMENTATION-BASELINE-2026-12-19.md"],
        "desktop-commander and Windows npx/node resolution were not diagnosed or fixed in this slice.",
    ),
    "MNA-TOOL-004": (
        "PARTIAL",
        ["native/mna-core/src/mcp.rs"],
        "MCP server registry exists; duplicate/orphan detection and supervisor reconciliation are incomplete.",
    ),
    "MNA-TOOL-005": (
        "PARTIAL",
        [
            "native/mna-core/src/mcp.rs",
            "native/mna-core/tests/integration.rs#given_disconnected_stdio_server_when_connected_then_mcp_call_uses_approval_and_receipt",
        ],
        "Explicit stdio connect/list/call/disconnect is bounded; health, retry and stderr tail in UI are missing.",
    ),
    "MNA-TOOL-006": (
        "PARTIAL",
        ["native/mna-core/src/tools.rs", "native/mna-core/src/policy.rs"],
        "Static tool registry and schema-hash approval fields exist; full schema validation/version hashing is incomplete.",
    ),
    "MNA-TOOL-007": (
        "PARTIAL",
        ["native/mna-core/src/policy.rs"],
        "Policy distinguishes read-only, write, shell and MCP calls; separate network/browser/admin scopes are absent.",
    ),
    "MNA-TOOL-008": (
        "PARTIAL",
        [
            "native/mna-core/src/tools.rs",
            "native/mna-core/tests/integration.rs#shell_tool_runs_only_after_approval_and_returns_bounded_output",
        ],
        "Shell timeout, output caps and receipts are tested; process-tree termination is not proven.",
    ),
    "MNA-TOOL-009": (
        "NOT_STARTED",
        ["docs/ARCHITECTURE.md", "native/mna-core/src/tools.rs"],
        "No task-aware tool broker or lazy schema loading.",
    ),
    "MNA-TOOL-010": (
        "INTEGRATION_TESTED",
        [
            "native/mna-core/src/tools.rs",
            "native/mna-core/tests/integration.rs#policy_dry_run_and_approval_bound_tool_execution",
        ],
        "fs_list/read/grep/write with workspace scope and approval-bound writes are integration-tested.",
    ),
    "MNA-TOOL-011": (
        "INTEGRATION_TESTED",
        [
            "native/mna-core/src/tools.rs",
            "native/mna-core/tests/integration.rs#shell_tool_runs_only_after_approval_and_returns_bounded_output",
        ],
        "Approved PowerShell/shell execution with timeout and bounded output is integration-tested.",
    ),
    "MNA-TOOL-012": (
        "INTEGRATION_TESTED",
        [
            "native/mna-core/src/tools.rs",
            "native/mna-core/tests/integration.rs#git_read_tools_report_status_diff_and_log_inside_project_root",
        ],
        "git_status, git_diff and git_log are read-only and confined to the project root in a temp-repo test.",
    ),
    "MNA-TOOL-013": (
        "PARTIAL",
        ["native/mna-core/src/tools.rs", "docs/IMPLEMENTATION-STATUS.md"],
        "Generic shell/tool receipts exist; a dedicated allowlisted build/test runner is not implemented.",
    ),
    # ---------------- EVT
    "MNA-EVT-001": (
        "INTEGRATION_TESTED",
        [
            "native/mna-core/src/events.rs",
            "native/mna-core/tests/integration.rs#sessions_events_and_sse_replay",
        ],
        "Events are persisted with monotonic sequence and replayed in order; broad atomicity across every service path is not exhaustively audited.",
    ),
    "MNA-EVT-002": (
        "INTEGRATION_TESTED",
        [
            "native/mna-core/src/events.rs",
            "native/mna-core/tests/integration.rs#sessions_events_and_sse_replay",
        ],
        "SSE with Last-Event-ID/after_seq replay, dedupe, lag requery and 15s keep-alive is implemented and replay-tested.",
    ),
    "MNA-EVT-003": (
        "PARTIAL",
        [
            "native/mna-core/src/events.rs",
            "native/mna-core/migrations/0002_platform_core.sql",
        ],
        "Persisted event types exist; JSON Schema validation, envelope versioning and event catalog are incomplete.",
    ),
    "MNA-EVT-004": (
        "PARTIAL",
        ["desktop/src/api.ts", "native/mna-core/src/events.rs"],
        "Backend SSE endpoints exist; the desktop EventSource client with reconnect/gap handling is not implemented.",
    ),
    "MNA-EVT-005": (
        "NOT_STARTED",
        ["native/mna-core/src/events.rs"],
        "No event retention policy or export command.",
    ),
    "MNA-EVT-006": (
        "NOT_STARTED",
        ["native/mna-core/src/tools.rs", "native/mna-core/src/events.rs"],
        "No artifact-store externalization for large stdout/stderr payloads.",
    ),
    # ---------------- JOB
    "MNA-JOB-001": (
        "INTEGRATION_TESTED",
        [
            "native/mna-core/src/jobs.rs",
            "native/mna-core/tests/integration.rs#job_transitions_are_guarded",
        ],
        "Guarded job transitions are tested; complete conformance against every state-machine table edge is not automated.",
    ),
    "MNA-JOB-002": (
        "INTEGRATION_TESTED",
        [
            "native/mna-core/src/jobs.rs",
            "native/mna-core/src/worker.rs",
            "native/mna-core/tests/integration.rs#worker_recovers_expired_lease_without_duplicate_side_effects",
        ],
        "Durable job creation and worker lease claim are covered by worker recovery integration tests.",
    ),
    "MNA-JOB-003": (
        "INTEGRATION_TESTED",
        [
            "native/mna-core/src/worker.rs",
            "native/mna-core/tests/integration.rs#worker_recovers_expired_lease_without_duplicate_side_effects",
        ],
        "Heartbeat/lease expiry reaping and RECOVERABLE recovery are tested.",
    ),
    "MNA-JOB-004": (
        "PARTIAL",
        ["native/mna-core/src/jobs.rs", "native/mna-core/src/worker.rs"],
        "Cancel and guarded transitions exist; pause/resume at a safe execution boundary is incomplete.",
    ),
    "MNA-JOB-005": (
        "PARTIAL",
        [
            "native/mna-core/src/tools.rs",
            "native/mna-core/src/approvals.rs",
            "native/mna-core/src/agent.rs",
        ],
        "Tool receipts and single-use approval replay refusal are tested; general intent/receipt reconciliation is partial.",
    ),
    "MNA-JOB-006": (
        "PARTIAL",
        [
            "native/mna-core/src/worker.rs",
            "native/mna-core/tests/integration.rs#worker_recovers_expired_lease_without_duplicate_side_effects",
        ],
        "Lease recovery is tested in-process; full process-restart E2E without duplicate side effects is not proven.",
    ),
    "MNA-JOB-007": (
        "NOT_STARTED",
        ["native/mna-core/src/jobs.rs"],
        "No resource-aware concurrency caps or admission control.",
    ),
    "MNA-JOB-008": (
        "NOT_STARTED",
        ["native/mna-core/tests/integration.rs"],
        "No fault-injection suite across every transition and intent/receipt boundary.",
    ),
    "MNA-JOB-009": (
        "PARTIAL",
        [
            "native/mna-core/src/agent.rs",
            "native/mna-core/src/approvals.rs",
            "native/mna-core/tests/integration.rs#agent_job_pauses_for_approval_and_resumes_once",
        ],
        "Approval/receipt idempotency is tested; duplicate job/turn submit idempotency keys are incomplete.",
    ),
    # ---------------- CHAT
    "MNA-CHAT-001": (
        "PARTIAL",
        ["native/mna-core/src/sessions.rs", "native/mna-core/src/chat.rs"],
        "Sessions and chat model selection are persisted in service paths; full per-session runtime selection UX is incomplete.",
    ),
    "MNA-CHAT-002": (
        "PARTIAL",
        ["tests/test_agent_effort.py", "native/mna-core/src/chat.rs"],
        "Legacy effort/thinking controls are tested; Rust capability-dependent generation controls are partial.",
    ),
    "MNA-CHAT-003": (
        "NOT_STARTED",
        ["desktop/src/App.tsx"],
        "No stop/regenerate/edit/continue/prompt-preview/fork/export chat controls.",
    ),
    "MNA-CHAT-004": (
        "NOT_STARTED",
        ["desktop/src/App.tsx", "docs/OPENCODE-FULL-FEATURE-MATRIX.md"],
        "Chat/Ask/Plan/Build/Debug/Review harness modes are not implemented.",
    ),
    "MNA-CHAT-005": (
        "PARTIAL",
        [
            "native/mna-core/src/agent.rs",
            "native/mna-core/src/tools_api.rs",
            "native/mna-core/tests/integration.rs#agent_long_multistep_runs_over_12_tool_interactions",
        ],
        "Resolve/plan/infer/parse/policy/approval/execute/persist loop is tested; reconcile and verify phases are partial.",
    ),
    "MNA-CHAT-006": (
        "PARTIAL",
        ["desktop/src/App.tsx", "desktop/src/styles.css"],
        "A basic Chat tab exists; Playground vs Workbench separation and review UX are incomplete.",
    ),
    "MNA-CHAT-007": (
        "PARTIAL",
        ["native/mna-core/src/agent.rs", "native/mna-core/src/jobs.rs"],
        "Persisted job/agent state machine exists; an explicit TurnCoordinator abstraction is incomplete.",
    ),
    "MNA-CHAT-008": (
        "PARTIAL",
        [
            "native/mna-core/src/chat.rs",
            "native/mna-core/src/lib.rs",
            "native/mna-core/tests/integration.rs#streaming_chat_emits_deltas_and_persists_messages",
        ],
        "Chat endpoints and SSE streaming are tested; POST 202 with events_url/cancel contract is not fully implemented.",
    ),
    "MNA-CHAT-009": (
        "PARTIAL",
        [
            "native/mna-core/src/chat.rs",
            "native/mna-core/src/runtime.rs",
            "native/mna-core/tests/integration.rs#streaming_chat_emits_deltas_and_persists_messages",
        ],
        "Token streaming and usage persistence are tested; TTFT/prefill/decode metrics are not recorded.",
    ),
    "MNA-CHAT-010": (
        "PARTIAL",
        ["native/mna-core/src/events.rs", "desktop/src/App.tsx"],
        "Events are persisted and queryable; an activity timeline/progress summary UI is not implemented.",
    ),
    "MNA-CHAT-011": (
        "PARTIAL",
        ["native/mna-core/src/runtime.rs", "native/mna-core/src/system.rs"],
        "Runtime status/capability endpoints exist; model load/unload lifecycle is not implemented in Rust.",
    ),
    "MNA-CHAT-012": (
        "PARTIAL",
        ["native/mna-core/tests/integration.rs", "docs/FINAL-PARITY-REPORT.md"],
        "Chat tests exist, but the full chat release gate and live-runtime matrix are incomplete.",
    ),
    # ---------------- MDL
    "MNA-MDL-001": (
        "INTEGRATION_TESTED",
        [
            "native/mna-core/src/runtime.rs",
            "native/mna-core/tests/integration.rs#non_stream_chat_contract_and_runtime_status",
        ],
        "RuntimeAdapter trait and llama.cpp OpenAI-compatible adapter are mock-tested; a reusable adapter contract kit is partial.",
    ),
    "MNA-MDL-002": (
        "PARTIAL",
        [
            "native/mna-core/src/catalog.rs",
            "native/mna-core/tests/integration.rs#given_local_gguf_when_scanned_updated_and_deleted_then_catalog_changes_but_bytes_remain",
        ],
        "Synthetic GGUF metadata is parsed; multi-architecture/version fixtures are absent.",
    ),
    "MNA-MDL-003": (
        "PARTIAL",
        [
            "native/mna-core/src/catalog.rs",
            "native/mna-core/src/downloads.rs",
            "native/mna-core/tests/integration.rs#given_valid_gguf_when_imported_directly_then_catalog_records_it_without_copying",
            "native/mna-core/tests/integration.rs#given_valid_hash_when_model_download_finishes_then_file_is_promoted_and_cataloged",
        ],
        "Catalog records path/size/metadata and supports import without copy; verified download promotion requires caller SHA-256. Complete shard and catalog checksum verification is still missing.",
    ),
    "MNA-MDL-004": (
        "PARTIAL",
        ["native/mna-core/src/catalog.rs", "native/runtime-service/src/main.rs"],
        "Basic estimate/hardware snapshot exists; confidence bands and real-usage calibration are absent.",
    ),
    "MNA-MDL-005": (
        "PARTIAL",
        ["native/mna-core/src/catalog.rs", "docs/IMPLEMENTATION-STATUS.md"],
        "Setting-resolution response semantics (applied/capped/unsupported/failed) are not complete.",
    ),
    "MNA-MDL-006": (
        "NOT_STARTED",
        ["desktop/src/App.tsx"],
        "No UI load wizard.",
    ),
    "MNA-MDL-007": (
        "PARTIAL",
        [
            "native/mna-core/src/presets.rs",
            "native/mna-core/tests/integration.rs#given_startup_when_presets_are_listed_then_builtins_are_seeded_once_and_immutable",
        ],
        "Built-in/custom presets exist; global/per-model/per-engine/per-hardware/per-task profiles are incomplete.",
    ),
    "MNA-MDL-008": (
        "PARTIAL",
        ["native/runtime-service/src/main.rs", "tests/test_runtime_monitor.py"],
        "Legacy/hardware telemetry is partial; Rust RSS/device/pagefile telemetry with explicit unavailable states is incomplete.",
    ),
    "MNA-MDL-009": (
        "NOT_STARTED",
        ["native/mna-core/src/runtime.rs", "docs/PLAN-M6-MODEL-STUDIO.md"],
        "No load preflight or rollback on failed model load.",
    ),
    "MNA-MDL-010": (
        "NOT_STARTED",
        ["native/mna-core/src/runtime.rs", "docs/PLAN-M6-MODEL-STUDIO.md"],
        "No LM Studio or Ollama adapters.",
    ),
    "MNA-MDL-011": (
        "PARTIAL",
        ["native/runtime-service/src/main.rs", "docs/IMPLEMENTATION-STATUS.md"],
        "Hardware sidecar tests pass for CPU/RAM/GPU/disk snapshot paths; live llama-server device enumeration is unavailable while runtime is offline.",
    ),
    "MNA-MDL-012": (
        "PARTIAL",
        ["docs/research/DEEPSEEK-V4.1-FLASH.md"],
        "Research note exists; large-model feasibility track is not complete.",
    ),
    # ---------------- CTX
    "MNA-CTX-001": (
        "NOT_STARTED",
        ["docs/VIRTUAL-CONTEXT-ARCHITECTURE.md"],
        "No tokenizer registry with source labels.",
    ),
    "MNA-CTX-002": (
        "PARTIAL",
        [
            "native/mna-core/src/chat.rs",
            "native/mna-core/tests/integration.rs#given_chat_preset_and_rag_context_when_turn_runs_then_runtime_receives_context_and_sources_return",
        ],
        "Chat injects bounded RAG context; a full Context Pack builder with output reservation/margin is not implemented.",
    ),
    "MNA-CTX-003": (
        "PARTIAL",
        [
            "native/mna-core/src/rag.rs",
            "native/mna-core/tests/integration.rs#given_text_when_ingested_and_queried_then_deduplicated_results_keep_provenance",
        ],
        "Project-local ingestion and deduplication exist; hash/line-range incremental project indexer is partial.",
    ),
    "MNA-CTX-004": (
        "INTEGRATION_TESTED",
        [
            "native/mna-core/src/rag.rs",
            "native/mna-core/tests/integration.rs#given_text_when_ingested_and_queried_then_deduplicated_results_keep_provenance",
            "native/mna-core/tests/integration.rs#given_project_local_pdf_when_ingested_then_rag_query_returns_extracted_text_provenance",
        ],
        "Hybrid FTS5/feature-hash retrieval with provenance is tested across text, PDF, DOCX, HTML and Markdown.",
    ),
    "MNA-CTX-005": (
        "NOT_STARTED",
        ["docs/VIRTUAL-CONTEXT-ARCHITECTURE.md", "native/mna-core/src/chat.rs"],
        "No hierarchical compaction with provenance/quality gate.",
    ),
    "MNA-CTX-006": (
        "PARTIAL",
        [
            "native/mna-core/src/tools.rs",
            "native/mna-core/tests/integration.rs#shell_tool_runs_only_after_approval_and_returns_bounded_output",
        ],
        "Tool output caps/truncation exist; artifact-store externalization with offsets is absent.",
    ),
    "MNA-CTX-007": (
        "NOT_STARTED",
        ["docs/VIRTUAL-CONTEXT-ARCHITECTURE.md"],
        "No memory planes or memory browser.",
    ),
    "MNA-CTX-008": (
        "NOT_STARTED",
        ["desktop/src/App.tsx"],
        "Context inspector UI is a placeholder.",
    ),
    "MNA-CTX-009": (
        "NOT_STARTED",
        ["docs/VIRTUAL-CONTEXT-ARCHITECTURE.md"],
        "No 8K/16K/32K compaction stress suite.",
    ),
    "MNA-CTX-010": (
        "NOT_STARTED",
        ["native/mna-core/src/rag.rs", "docs/ENGINEERING-OPPORTUNITY-BACKLOG.md"],
        "No retrieval evaluation set with precision@k/source coverage.",
    ),
    # ---------------- AGT
    "MNA-AGT-001": (
        "NOT_STARTED",
        ["docs/OPENCODE-FULL-FEATURE-MATRIX.md", "native/mna-core/src/agent.rs"],
        "No plan/task graph model with acceptance criteria and live progress.",
    ),
    "MNA-AGT-002": (
        "NOT_STARTED",
        ["native/mna-core/src/agent.rs"],
        "No subagent contract or scheduler.",
    ),
    "MNA-AGT-003": (
        "PARTIAL",
        [
            "native/mna-core/src/agent.rs",
            "native/mna-core/src/tools.rs",
            "native/mna-core/tests/integration.rs#agent_long_multistep_runs_over_12_tool_interactions",
        ],
        "Agent tool loop, fs/shell/git tools and approvals are tested; full edit→diff→test→verify workflow is incomplete.",
    ),
    "MNA-AGT-004": (
        "NOT_STARTED",
        ["docs/ARCHITECTURE.md"],
        "No worktree or file-ownership isolation for concurrent edits.",
    ),
    "MNA-AGT-005": (
        "PARTIAL",
        [
            "native/mna-core/src/agent.rs",
            "native/mna-core/tests/integration.rs#agent_step_budget_is_enforced",
        ],
        "Step budget is tested; time/budget caps and configurable stop conditions are partial.",
    ),
    # ---------------- UI
    "MNA-UI-001": (
        "PARTIAL",
        ["desktop/src/App.tsx", "desktop/src/api.ts"],
        "React/Vite shell and token API wiring exist; a live SSE panel is not wired.",
    ),
    "MNA-UI-002": (
        "PARTIAL",
        ["desktop/src/styles.css", "desktop/src/App.tsx"],
        "Basic styles exist; design-system and accessibility baseline are incomplete.",
    ),
    "MNA-UI-003": (
        "PARTIAL",
        ["desktop/src/App.tsx"],
        "Workbench shell tabs exist; Projects, Jobs and Context remain placeholders.",
    ),
    "MNA-UI-004": (
        "NOT_STARTED",
        ["desktop/src/App.tsx"],
        "No file explorer, code viewer or diff/patch review.",
    ),
    "MNA-UI-005": (
        "NOT_STARTED",
        ["desktop/src/App.tsx"],
        "No terminal/process manager panel.",
    ),
    "MNA-UI-006": (
        "NOT_STARTED",
        ["desktop/src/App.tsx"],
        "Jobs tab is a placeholder; no pause/resume/cancel/recover UI.",
    ),
    "MNA-UI-007": (
        "PARTIAL",
        ["tools/qa/live_browser_smoke.py"],
        "A legacy browser smoke script exists; Playwright E2E and screenshot acceptance are not implemented.",
    ),
    "MNA-UI-008": (
        "NOT_STARTED",
        ["desktop/src/App.tsx"],
        "No RTL or en-US/fa-IR i18n.",
    ),
    # ---------------- QA
    "MNA-QA-001": (
        "PARTIAL",
        [".github/workflows/ci.yml", "tools/qa/workit-test.ps1"],
        "The local configured gate runs Rust/TS/Python/docs; GitHub Actions currently covers Python/docs and not Rust/TS.",
    ),
    "MNA-QA-002": (
        "PARTIAL",
        [
            "native/mna-core/src/runtime.rs",
            "native/mna-core/src/mcp.rs",
            "native/mna-core/tests/integration.rs",
        ],
        "Runtime/MCP mock tests exist; a formal adapter contract test kit is incomplete.",
    ),
    "MNA-QA-003": (
        "PARTIAL",
        [
            "native/mna-core/tests/integration.rs#health_is_public_but_api_requires_token_and_redacts_diagnostics",
            "native/mna-core/tests/integration.rs#policy_dry_run_and_approval_bound_tool_execution",
            "native/mna-core/tests/integration.rs#given_missing_or_empty_expected_sha256_when_creating_download_then_rejected",
            "native/mna-core/tests/integration.rs#given_wrong_partial_content_range_then_download_is_rejected_without_promotion",
        ],
        "Traversal, approval bypass, mandatory checksum validation, mismatch cleanup and range attacks are tested; prompt-injection/canary coverage is partial.",
    ),
    "MNA-QA-004": (
        "NOT_STARTED",
        ["tools/qa/rust-core-e2e.ps1"],
        "No performance budget or benchmark suite for startup/SSE/health under load.",
    ),
    "MNA-QA-005": (
        "PARTIAL",
        ["tools/qa/workit-test.ps1", "docs/IMPLEMENTATION-STATUS.md"],
        "Workit check records command/exit code/log evidence; per-task automatic evidence linking is partial.",
    ),
    # ---------------- OPS
    "MNA-OPS-001": (
        "PARTIAL",
        ["tools/backup_metadata.py", "docs/IMPLEMENTATION-BASELINE-2026-12-19.md"],
        "Metadata backup script and historical baseline exist; a dated baseline snapshot tool is incomplete.",
    ),
    "MNA-OPS-002": (
        "PARTIAL",
        [
            "native/mna-core/src/system.rs",
            "native/mna-core/tests/integration.rs#health_is_public_but_api_requires_token_and_redacts_diagnostics",
        ],
        "Health/database/diagnostics endpoints are redacted; a doctor command with export is absent.",
    ),
    "MNA-OPS-003": (
        "NOT_STARTED",
        ["docs/ROADMAP.md", "tools/ci.ps1"],
        "No one-command clean Windows bootstrap.",
    ),
    "MNA-OPS-004": (
        "PARTIAL",
        ["tools/backup_metadata.py"],
        "Metadata backup exists; SQLite backup/restore UX and retention are incomplete.",
    ),
    "MNA-OPS-005": (
        "NOT_STARTED",
        ["docs/ROADMAP.md"],
        "No safe update/rollback mechanism.",
    ),
    "MNA-OPS-006": (
        "PARTIAL",
        ["native/mna-core/src/events.rs", "native/mna-core/src/system.rs"],
        "Structured tracing via RUST_LOG and redacted diagnostics exist; metrics and diagnostic bundle are incomplete.",
    ),
    "MNA-OPS-007": (
        "PARTIAL",
        ["native/mna-core/src/config.rs", "docs/DECISIONS.md"],
        "Data root is configurable with no C: fallback; free-space preflight is not implemented.",
    ),
    # ---------------- REL
    "MNA-REL-001": (
        "NOT_STARTED",
        ["docs/ROADMAP.md"],
        "License decision and dependency ownership review are open.",
    ),
    "MNA-REL-002": (
        "NOT_STARTED",
        ["desktop/src-tauri/tauri.conf.json"],
        "Tauri bundle is inactive; no signed installer or update channel.",
    ),
    "MNA-REL-003": (
        "PARTIAL",
        ["docs/FINAL-PARITY-REPORT.md", "docs/IMPLEMENTATION-STATUS.md"],
        "Status/known issues are documented; a formal release checklist and changelog are incomplete.",
    ),
    "MNA-REL-004": (
        "NOT_STARTED",
        ["docs/ROADMAP.md"],
        "No clean second-machine install acceptance test.",
    ),
    # ---------------- CE
    "MNA-CE-000": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "Connector platform design exists; no manifest/registry/discovery/version-pinning implementation.",
    ),
    "MNA-CE-001": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "LSP/DAP adapter design only.",
    ),
    "MNA-CE-002": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "Blender vertical slice design only.",
    ),
    "MNA-CE-003": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "Adobe/Video rollout and compatibility design only.",
    ),
    "MNA-CE-004": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "DCC/Real-time/CAD rollout and compatibility design only.",
    ),
    "MNA-CE-005": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "Cross-application workflow/render-queue design only.",
    ),
    "MNA-CE-006": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "Certification harness design only.",
    ),
    "MNA-CE-007": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "Language/toolchain profiles design only.",
    ),
    "MNA-CE-008": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "Docker/Compose and CI/CD adapters design only.",
    ),
    "MNA-CE-009": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "Database development adapters design only.",
    ),
    "MNA-CE-010": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "Unreal Engine connector design only.",
    ),
    "MNA-CE-011": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "Unity connector design only.",
    ),
    "MNA-CE-012": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "Houdini connector design only.",
    ),
    "MNA-CE-013": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "Cinema 4D connector design only.",
    ),
    "MNA-CE-014": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "After Effects connector design only.",
    ),
    "MNA-CE-015": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "Premiere Pro connector design only.",
    ),
    "MNA-CE-016": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "DaVinci Resolve connector design only.",
    ),
    "MNA-CE-017": (
        "DESIGNED_ONLY",
        ["docs/CREATIVE-ENGINEERING-ECOSYSTEM.md"],
        "CAD connector feasibility/interchange design only.",
    ),
}
