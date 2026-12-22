---
title: "MNA Studio — Evidence Matrix"
doc_id: DOC-EVIDENCE-MATRIX
doc_type: delivery
status: Active
owner: "شرکت مبتکران نیک افزار"
lang: fa
version: 1.0.0
last_reviewed: 2026-12-19
generated: true
generator: tools/docs/render.py
---

# MNA Studio — Evidence Matrix
> Generated from `tools/docs/data_evidence.py`, `tools/docs/data_tasks.py` and repository paths. Do not edit generated tables manually.
## Status vocabulary
- **VERIFIED:** a configured check or directly observed evidence confirms the task acceptance criteria.
- **INTEGRATION_TESTED:** automated tests cover the primary implemented behavior; independent/live acceptance may still be open.
- **PARTIAL:** an implementation or test subset exists; acceptance criteria are not complete.
- **DESIGNED_ONLY:** design/documentation exists without implementation evidence.
- **NOT_STARTED:** no implementation or test evidence.
- **BLOCKED:** an external decision, runtime or authority is required.

**Tasks:** 146; VERIFIED=1، INTEGRATION_TESTED=13، PARTIAL=74، DESIGNED_ONLY=18، NOT_STARTED=38، BLOCKED=2.

## Summary by milestone

| Milestone | Tasks | VERIFIED | INTEGRATION_TESTED | PARTIAL | DESIGNED_ONLY | NOT_STARTED | BLOCKED |
|---|---:|---:|---:|---:|---:|---:|---:|
| M0 | 10 | 1 | 1 | 7 | 0 | 1 | 0 |
| M1 | 24 | 0 | 1 | 19 | 0 | 3 | 1 |
| M2 | 33 | 0 | 9 | 22 | 0 | 1 | 1 |
| M3 | 23 | 0 | 1 | 13 | 1 | 8 | 0 |
| M4 | 10 | 0 | 1 | 3 | 0 | 6 | 0 |
| M5 | 24 | 0 | 0 | 6 | 6 | 12 | 0 |
| M6 | 22 | 0 | 0 | 4 | 11 | 7 | 0 |

## Summary by epic

| Epic | Tasks | VERIFIED | INTEGRATION_TESTED | PARTIAL | DESIGNED_ONLY | NOT_STARTED | BLOCKED |
|---|---:|---:|---:|---:|---:|---:|---:|
| `BASE` — Baseline و کنترل تغییر | 7 | 1 | 0 | 5 | 0 | 0 | 1 |
| `DOC` — مستندات و حاکمیت | 10 | 0 | 1 | 7 | 0 | 2 | 0 |
| `ARC` — معماری، API و persistence | 9 | 0 | 0 | 5 | 0 | 3 | 1 |
| `SEC` — امنیت | 11 | 0 | 2 | 6 | 0 | 3 | 0 |
| `TOOL` — MCP و Tool Registry | 13 | 0 | 3 | 8 | 0 | 2 | 0 |
| `EVT` — Event Store و Streaming | 6 | 0 | 2 | 2 | 0 | 2 | 0 |
| `JOB` — Durable Jobs | 9 | 0 | 3 | 4 | 0 | 2 | 0 |
| `CHAT` — Chat، Harness و Streaming | 12 | 0 | 0 | 10 | 0 | 2 | 0 |
| `MDL` — Model Studio | 12 | 0 | 1 | 8 | 0 | 3 | 0 |
| `CTX` — Context و Knowledge | 10 | 0 | 1 | 3 | 0 | 6 | 0 |
| `AGT` — Agent و Subagent | 5 | 0 | 0 | 2 | 0 | 3 | 0 |
| `UI` — Workbench UI | 8 | 0 | 0 | 4 | 0 | 4 | 0 |
| `QA` — کیفیت و آزمون | 5 | 0 | 0 | 4 | 0 | 1 | 0 |
| `OPS` — عملیات و پورتابیلیتی | 7 | 0 | 0 | 5 | 0 | 2 | 0 |
| `REL` — انتشار | 4 | 0 | 0 | 1 | 0 | 3 | 0 |
| `CE` — Creative & Engineering Ecosystem | 18 | 0 | 0 | 0 | 18 | 0 | 0 |

## Task evidence

### BASE — Baseline و کنترل تغییر

| ID | Status | Title | Evidence | Note |
|---|---|---|---|---|
| `MNA-BASE-001` | PARTIAL | ثبت baseline تکرارپذیر (Git، نسخه‌ها، listenerها، فضای دیسک، تست‌ها، وضعیت MCPها) | `docs/IMPLEMENTATION-BASELINE-2026-12-19.md`<br>`tools/backup_metadata.py` | A historical baseline and metadata backup script exist, but no single reproducible snapshot script covers git/versions/listeners/disk/MCP state. |
| `MNA-BASE-002` | PARTIAL | backup و restore واقعی داده‌ها (SQLite Online Backup، manifest و checksum) | `tools/backup_metadata.py` | Metadata backup/restore verifies a manifest and checksums; live SQLite Online Backup/restore is not implemented. |
| `MNA-BASE-003` | VERIFIED | اجرای مجدد تست‌ها و ثبت baseline واقعی (جایگزین عدد «12 تست») | `docs/IMPLEMENTATION-STATUS.md`<br>`tools/qa/workit-test.ps1` | Configured workit check records commands, exit codes and measured Rust/Python test counts; historical baseline was corrected. |
| `MNA-BASE-004` | PARTIAL | هم‌ترازی پردازه‌ی API با source و launcher قطعی (venv) | `tools/Start-MNA-RustCore.ps1`<br>`Start-MNAStudio.ps1` | Rust core launcher pins data/runtime env; legacy launcher remains Python and deterministic API/venv alignment is not unified. |
| `MNA-BASE-005` | PARTIAL | build/version stamp در `GET /api/v1/system/info` و هشدار mismatch در UI | `native/mna-core/src/system.rs`<br>`desktop/src/App.tsx` | Health/diagnostics endpoints and legacy build metadata exist; UI mismatch warning is incomplete. |
| `MNA-BASE-006` | BLOCKED | smoke کامل Qwen: پاسخ غیرخالی، usage، timings و finish_reason | `docs/HANDOFF.md`<br>`tools/qa/rust-core-e2e.ps1` | Live Qwen smoke is blocked: runtime on port 1235 was absent at final read-only check; no restart was attempted. |
| `MNA-BASE-007` | PARTIAL | sanity کامل API/UI و asset versioning | `tests/test_smoke.py`<br>`tools/qa/rust-core-e2e.ps1` | Legacy Python smoke tests pass; full Rust API/UI sanity against a live runtime is blocked. |

### DOC — مستندات و حاکمیت

| ID | Status | Title | Evidence | Note |
|---|---|---|---|---|
| `MNA-DOC-001` | PARTIAL | پذیرش استاندارد مستندات و CI (lint متادیتا، لینک‌ها، شناسه‌ها، Mermaid) | `tools/docs/validate_docs.py`<br>`.github/workflows/ci.yml` | Link/whitespace/ID validation runs in the local gate and CI; Mermaid rendering and metadata lint are not enforced. |
| `MNA-DOC-002` | NOT_STARTED | `.gitattributes` و `.editorconfig` و نرمال‌سازی پایان خط به LF | `docs/DOCUMENTATION-GOVERNANCE.md` | No .gitattributes or .editorconfig; Windows CRLF warnings remain. |
| `MNA-DOC-003` | INTEGRATION_TESTED | ماتریس ردیابی خودکار نیازمندی ← تسک ← تست | `tools/docs/render.py`<br>`tools/docs/data_evidence.py` | Requirements, tasks and evidence matrix are generated and validated; full test-level traceability is still growing. |
| `MNA-DOC-004` | PARTIAL | نهایی‌سازی ADR-005…ADR-010 (Accepted/Rejected) توسط owner | `docs/DECISIONS.md`<br>`docs/ADR-005-native-hardware-and-persistent-local-api.md` | DEC-001..013 and ADR-005 exist; ADR-006..010 owner acceptance is incomplete. |
| `MNA-DOC-005` | PARTIAL | ثبت تصمیم‌های باز OD-001…OD-012 با owner، گزینه و تاریخ | `docs/DECISIONS.md`<br>`docs/FEATURE-PARITY-DECISIONS.md` | Decisions and parity choices are recorded, but owner/date/options closure for all open decisions is incomplete. |
| `MNA-DOC-006` | NOT_STARTED | سایت مستندات (MkDocs/Docusaurus) با Mermaid و پشتیبانی RTL | `docs/DOCUMENTATION-GOVERNANCE.md` | No MkDocs/Docusaurus documentation site or RTL publishing pipeline. |
| `MNA-DOC-007` | PARTIAL | راستی‌آزمایی ادعاهای خارجی (DeepSeek و…) با تاریخ بازیابی | `docs/FEATURE-RESEARCH-SOURCES.md`<br>`docs/research/DEEPSEEK-V4.1-FLASH.md` | Research notes exist; external claims have not been freshly date-verified. |
| `MNA-DOC-008` | PARTIAL | یکپارچه‌سازی وضعیت: چک‌باکس‌های ROADMAP/EXECUTION-PLAN فقط ارجاع به شناسه‌ی MNA | `docs/TASK-BOARD.md`<br>`docs/ROADMAP.md` | Task board tracks current work; ROADMAP/EXECUTION-PLAN checkboxes are not fully unified to MNA IDs. |
| `MNA-DOC-009` | PARTIAL | ماتریس parity (LM Studio / OpenCode) با نسخه‌ی مرجع pin‌شده | `docs/LM-STUDIO-FULL-FEATURE-MATRIX.md`<br>`docs/OPENCODE-FULL-FEATURE-MATRIX.md` | Parity matrices exist; reference versions are not freshly pinned/verified. |
| `MNA-DOC-010` | PARTIAL | شکستن اسناد حجیم (EXECUTION-PLAN، PRODUCT-EXECUTION-SPEC) به اسناد هم‌راستا با epicها + stub ریدایرکت | `docs/EXECUTION-MASTER-PLAN.md`<br>`docs/EXECUTION-PLAN.md` | Master plan exists; large legacy documents are not fully split into epic-aligned files with redirects. |

### ARC — معماری، API و persistence

| ID | Status | Title | Evidence | Note |
|---|---|---|---|---|
| `MNA-ARC-001` | PARTIAL | routerهای نسخه‌دار `/api/v1` و routeهای legacy با سیگنال deprecation | `native/mna-core/src/lib.rs`<br>`app/main.py` | Rust exposes versioned /api/v1 routes; legacy routes remain and deprecation signaling is incomplete. |
| `MNA-ARC-002` | PARTIAL | مدل خطای typed (RFC 9457) و نگاشت خطاهای runtime/MCP/policy | `native/mna-core/src/error.rs`<br>`native/mna-core/tests/integration.rs#health_is_public_but_api_requires_token_and_redacts_diagnostics` | RFC 9457 problem+json with trace_id is tested for auth paths; runtime/MCP/policy error mapping is not exhaustively verified. |
| `MNA-ARC-003` | NOT_STARTED | فهرست‌برداری routeهای legacy و snapshot OpenAPI با تشخیص تغییر شکننده در CI | `native/mna-core/src/lib.rs`<br>`docs/API-CONTRACT.md` | No automated OpenAPI snapshot, breaking-change diff, or legacy route inventory in CI. |
| `MNA-ARC-004` | PARTIAL | تطبیق ERD منطقی (DATA-MODEL) با schema واقعی SQLite v1 | `docs/PLATFORM-ARCHITECTURE.md`<br>`native/mna-core/migrations/0003_model_studio.sql` | SQLite schema is migration-managed; logical ERD alignment is not complete. |
| `MNA-ARC-005` | NOT_STARTED | بررسی خودکار مرزهای import (import-linter) در CI | `docs/ARCHITECTURE.md`<br>`tools/qa/workit-test.ps1` | No import-boundary linter or architecture check in CI. |
| `MNA-ARC-006` | PARTIAL | چارچوب migration (forward/rollback، backup پیش از migrate، تست) | `native/mna-core/src/db.rs`<br>`native/mna-core/migrations/0003_model_studio.sql` | Forward migrations are applied at startup; pre-migration backup, rollback and migration tests are incomplete. |
| `MNA-ARC-007` | PARTIAL | لایه‌ی repository و transaction boundary (Unit of Work) با تست قرارداد | `native/mna-core/src/db.rs`<br>`native/mna-core/src/jobs.rs` | SQLx transactions are used in service paths; a repository/Unit-of-Work abstraction with contract tests is absent. |
| `MNA-ARC-008` | BLOCKED | import idempotent داده‌ی JSON (session/config) به SQLite با گزارش reconciliation | `docs/TASK-BOARD.md`<br>`docs/MIGRATION-PYTHON-TO-RUST-REACT-TAURI.md` | Legacy Python session import requires explicit user cutover approval; no importer is implemented. |
| `MNA-ARC-009` | NOT_STARTED | Artifact Store (content-addressed، hash، retention، مسیر قابل تنظیم) | `docs/ARCHITECTURE.md`<br>`native/mna-core/src/rag.rs` | No content-addressed artifact store, retention policy or configurable artifact path. |

### SEC — امنیت

| ID | Status | Title | Evidence | Note |
|---|---|---|---|---|
| `MNA-SEC-001` | PARTIAL | اعتبارسنجی Host/Origin و محافظت CSRF و DNS-rebinding | `native/mna-core/src/auth.rs`<br>`native/mna-core/tests/integration.rs#health_is_public_but_api_requires_token_and_redacts_diagnostics` | Token auth and Origin allowlist are tested; explicit CSRF/DNS-rebinding hardening is partial. |
| `MNA-SEC-002` | INTEGRATION_TESTED | احراز هویت محلی و امتناع از bind غیر-loopback بدون auth | `native/mna-core/src/config.rs`<br>`native/mna-core/src/auth.rs`<br>`native/mna-core/tests/integration.rs#health_is_public_but_api_requires_token_and_redacts_diagnostics` | Loopback defaults and mandatory token on /api/v1 are tested; non-loopback bind refusal is not separately covered. |
| `MNA-SEC-003` | PARTIAL | جایگزینی auto-approval مبتنی بر annotation با allowlist مهرشده (server + tool + schema hash) | `native/mna-core/src/policy.rs`<br>`native/mna-core/tests/integration.rs#policy_dry_run_and_approval_bound_tool_execution` | Policy/approval binding is tested; full server+tool+schema-hash allowlist sealing is incomplete. |
| `MNA-SEC-004` | PARTIAL | pipeline redaction برای API، log، event، prompt و diagnostic + تست canary | `native/mna-core/src/system.rs`<br>`native/mna-core/tests/integration.rs#health_is_public_but_api_requires_token_and_redacts_diagnostics`<br>`tools/backup_metadata.py` | Diagnostics/token redaction is tested; complete API/log/event/prompt canary coverage is incomplete. |
| `MNA-SEC-005` | PARTIAL | محدودسازی مسیر workspace (canonicalization، traversal، symlink escape) | `native/mna-core/src/tools.rs`<br>`native/mna-core/tests/integration.rs#git_read_tools_report_status_diff_and_log_inside_project_root` | Canonical project-root confinement is tested for fs/git tools; symlink escape edge cases lack dedicated tests. |
| `MNA-SEC-006` | PARTIAL | کنترل prompt-injection: برچسب داده‌ی نامطمئن و ثبات policy | `docs/SECURITY.md`<br>`native/mna-core/src/agent.rs` | Server-side policy remains authoritative; untrusted-content labeling and prompt-injection defenses are not implemented. |
| `MNA-SEC-007` | INTEGRATION_TESTED | approval پایدار bind‌شده به hash آرگومان (single-use، expiry، SQLite) | `native/mna-core/src/approvals.rs`<br>`native/mna-core/src/tools_api.rs`<br>`native/mna-core/tests/integration.rs#policy_dry_run_and_approval_bound_tool_execution`<br>`native/mna-core/tests/integration.rs#agent_job_pauses_for_approval_and_resumes_once` | Argument-hash binding, expiry fields, single-use receipts and tamper refusal are covered by integration tests. |
| `MNA-SEC-008` | NOT_STARTED | audit log append-only با زنجیره‌ی hash (tamper-evident) | `docs/SECURITY.md`<br>`native/mna-core/src/events.rs` | Events are append-only but there is no hash chain or tamper-evident audit log. |
| `MNA-SEC-009` | PARTIAL | بازبینی و sign-off مدل تهدید (STRIDE) و فهرست residual risk | `docs/SECURITY.md`<br>`docs/RISK-REGISTER.md` | Threat model and risk register are drafted; STRIDE sign-off and residual-risk closure are open. |
| `MNA-SEC-010` | NOT_STARTED | اسکن وابستگی/لایسنس و تولید SBOM در CI | `.github/workflows/ci.yml`<br>`docs/RISK-REGISTER.md` | No dependency/license scanning or SBOM generation in CI. |
| `MNA-SEC-011` | NOT_STARTED | spike: ایزولاسیون سطح OS برای اجرای ابزار (Job Object/restricted token/WSL/container) | `docs/RISK-REGISTER.md`<br>`docs/ENGINEERING-OPPORTUNITY-BACKLOG.md` | No OS-level sandbox spike; MCP tools run with user privileges (R-021). |

### TOOL — MCP و Tool Registry

| ID | Status | Title | Evidence | Note |
|---|---|---|---|---|
| `MNA-TOOL-001` | PARTIAL | round-trip واقعی Agent ← PowerShell MCP (`get_powershell_info`) | `native/mna-core/src/mcp.rs`<br>`native/mna-core/tests/integration.rs#given_disconnected_stdio_server_when_connected_then_mcp_call_uses_approval_and_receipt` | Stdio MCP round-trip is tested with a local fixture; a real PowerShell MCP server round-trip is not verified. |
| `MNA-TOOL-002` | PARTIAL | تست approval: reject، approve فرمان read-only، تغییر آرگومان، expiry | `native/mna-core/tests/integration.rs#policy_dry_run_and_approval_bound_tool_execution`<br>`native/mna-core/tests/integration.rs#shell_tool_runs_only_after_approval_and_returns_bounded_output` | Reject, approve, argument tamper and single-use paths are tested; expiry has implementation but no dedicated integration test. |
| `MNA-TOOL-003` | NOT_STARTED | عیب‌یابی desktop-commander و resolution نسخه‌ی npx/node در ویندوز | `docs/IMPLEMENTATION-BASELINE-2026-12-19.md` | desktop-commander and Windows npx/node resolution were not diagnosed or fixed in this slice. |
| `MNA-TOOL-004` | PARTIAL | تشخیص MCP تکراری/orphan و supervisor | `native/mna-core/src/mcp.rs` | MCP server registry exists; duplicate/orphan detection and supervisor reconciliation are incomplete. |
| `MNA-TOOL-005` | PARTIAL | چرخه‌ی عمر MCP: initialize timeout، health، retry محدود، stderr tail در UI | `native/mna-core/src/mcp.rs`<br>`native/mna-core/tests/integration.rs#given_disconnected_stdio_server_when_connected_then_mcp_call_uses_approval_and_receipt` | Explicit stdio connect/list/call/disconnect is bounded; health, retry and stderr tail in UI are missing. |
| `MNA-TOOL-006` | PARTIAL | Tool Registry با اعتبارسنجی schema و hash نسخه‌ی schema | `native/mna-core/src/tools.rs`<br>`native/mna-core/src/policy.rs` | Static tool registry and schema-hash approval fields exist; full schema validation/version hashing is incomplete. |
| `MNA-TOOL-007` | PARTIAL | سیاست دسترسی ترمینال و ابزار (scopeهای read/write/process/network/browser/admin) | `native/mna-core/src/policy.rs` | Policy distinguishes read-only, write, shell and MCP calls; separate network/browser/admin scopes are absent. |
| `MNA-TOOL-008` | PARTIAL | Execution Service: سقف زمان/خروجی، kill درخت پردازه، receipt | `native/mna-core/src/tools.rs`<br>`native/mna-core/tests/integration.rs#shell_tool_runs_only_after_approval_and_returns_bounded_output` | Shell timeout, output caps and receipts are tested; process-tree termination is not proven. |
| `MNA-TOOL-009` | NOT_STARTED | Tool Broker: انتخاب task-aware و بارگذاری lazy schema | `docs/ARCHITECTURE.md`<br>`native/mna-core/src/tools.rs` | No task-aware tool broker or lazy schema loading. |
| `MNA-TOOL-011` | INTEGRATION_TESTED | Windows PowerShell execution adapter با policy، process supervision و output caps | `native/mna-core/src/tools.rs`<br>`native/mna-core/tests/integration.rs#shell_tool_runs_only_after_approval_and_returns_bounded_output` | Approved PowerShell/shell execution with timeout and bounded output is integration-tested. |
| `MNA-TOOL-012` | INTEGRATION_TESTED | Git read-only status/diff adapter برای project workspace | `native/mna-core/src/tools.rs`<br>`native/mna-core/tests/integration.rs#git_read_tools_report_status_diff_and_log_inside_project_root` | git_status, git_diff and git_log are read-only and confined to the project root in a temp-repo test. |
| `MNA-TOOL-013` | PARTIAL | Build/test runner با allowlisted commands و durable receipts | `native/mna-core/src/tools.rs`<br>`docs/IMPLEMENTATION-STATUS.md` | Generic shell/tool receipts exist; a dedicated allowlisted build/test runner is not implemented. |
| `MNA-TOOL-010` | INTEGRATION_TESTED | Filesystem adapter با workspace scope و canonical path validation | `native/mna-core/src/tools.rs`<br>`native/mna-core/tests/integration.rs#policy_dry_run_and_approval_bound_tool_execution` | fs_list/read/grep/write with workspace scope and approval-bound writes are integration-tested. |

### EVT — Event Store و Streaming

| ID | Status | Title | Evidence | Note |
|---|---|---|---|---|
| `MNA-EVT-001` | INTEGRATION_TESTED | Event Store و append اتمیک (تغییر state + event در یک transaction) با sequence یکنواخت | `native/mna-core/src/events.rs`<br>`native/mna-core/tests/integration.rs#sessions_events_and_sse_replay` | Events are persisted with monotonic sequence and replayed in order; broad atomicity across every service path is not exhaustively audited. |
| `MNA-EVT-002` | INTEGRATION_TESTED | endpoint ‏SSE با Last-Event-ID، heartbeat و صف محدود | `native/mna-core/src/events.rs`<br>`native/mna-core/tests/integration.rs#sessions_events_and_sse_replay` | SSE with Last-Event-ID/after_seq replay, dedupe, lag requery and 15s keep-alive is implemented and replay-tested. |
| `MNA-EVT-003` | PARTIAL | اعتبارسنجی envelope با JSON Schema، نسخه‌بندی و catalog رویدادها | `native/mna-core/src/events.rs`<br>`native/mna-core/migrations/0002_platform_core.sql` | Persisted event types exist; JSON Schema validation, envelope versioning and event catalog are incomplete. |
| `MNA-EVT-004` | PARTIAL | کلاینت EventSource در UI (dedupe با event_id، reconnect، مدیریت gap) | `desktop/src/api.ts`<br>`native/mna-core/src/events.rs` | Backend SSE endpoints exist; the desktop EventSource client with reconnect/gap handling is not implemented. |
| `MNA-EVT-005` | NOT_STARTED | سیاست retention و export رویداد | `native/mna-core/src/events.rs` | No event retention policy or export command. |
| `MNA-EVT-006` | NOT_STARTED | انتقال payload حجیم (stdout/stderr) به Artifact Store با offset | `native/mna-core/src/tools.rs`<br>`native/mna-core/src/events.rs` | No artifact-store externalization for large stdout/stderr payloads. |

### JOB — Durable Jobs

| ID | Status | Title | Evidence | Note |
|---|---|---|---|---|
| `MNA-JOB-001` | INTEGRATION_TESTED | پیاده‌سازی state machine از جدول STATE-MACHINES + تست انطباق خودکار | `native/mna-core/src/jobs.rs`<br>`native/mna-core/tests/integration.rs#job_transitions_are_guarded` | Guarded job transitions are tested; complete conformance against every state-machine table edge is not automated. |
| `MNA-JOB-002` | INTEGRATION_TESTED | ایجاد job پایدار و claim worker با lease | `native/mna-core/src/jobs.rs`<br>`native/mna-core/src/worker.rs`<br>`native/mna-core/tests/integration.rs#worker_recovers_expired_lease_without_duplicate_side_effects` | Durable job creation and worker lease claim are covered by worker recovery integration tests. |
| `MNA-JOB-003` | INTEGRATION_TESTED | heartbeat و reaper انقضای lease ← RECOVERABLE | `native/mna-core/src/worker.rs`<br>`native/mna-core/tests/integration.rs#worker_recovers_expired_lease_without_duplicate_side_effects` | Heartbeat/lease expiry reaping and RECOVERABLE recovery are tested. |
| `MNA-JOB-004` | PARTIAL | pause/resume/cancel در مرز امن | `native/mna-core/src/jobs.rs`<br>`native/mna-core/src/worker.rs` | Cancel and guarded transitions exist; pause/resume at a safe execution boundary is incomplete. |
| `MNA-JOB-005` | PARTIAL | intent/receipt ابزار، idempotency key و reconciliation | `native/mna-core/src/tools.rs`<br>`native/mna-core/src/approvals.rs`<br>`native/mna-core/src/agent.rs` | Tool receipts and single-use approval replay refusal are tested; general intent/receipt reconciliation is partial. |
| `MNA-JOB-006` | PARTIAL | checkpoint و recovery پس از restart (سناریوی DoD فاز ۲ به‌صورت E2E) | `native/mna-core/src/worker.rs`<br>`native/mna-core/tests/integration.rs#worker_recovers_expired_lease_without_duplicate_side_effects` | Lease recovery is tested in-process; full process-restart E2E without duplicate side effects is not proven. |
| `MNA-JOB-007` | NOT_STARTED | سقف همزمانی و admission control وابسته به منابع | `native/mna-core/src/jobs.rs` | No resource-aware concurrency caps or admission control. |
| `MNA-JOB-008` | NOT_STARTED | تست تزریق خطا (kill در هر transition و بین intent و receipt) | `native/mna-core/tests/integration.rs` | No fault-injection suite across every transition and intent/receipt boundary. |
| `MNA-JOB-009` | PARTIAL | idempotency key برای submit تکراری turn/job | `native/mna-core/src/agent.rs`<br>`native/mna-core/src/approvals.rs`<br>`native/mna-core/tests/integration.rs#agent_job_pauses_for_approval_and_resumes_once` | Approval/receipt idempotency is tested; duplicate job/turn submit idempotency keys are incomplete. |

### CHAT — Chat، Harness و Streaming

| ID | Status | Title | Evidence | Note |
|---|---|---|---|---|
| `MNA-CHAT-001` | PARTIAL | انتخاب مدل/runtime در هر session و ثبت در transcript (CH-01) | `native/mna-core/src/sessions.rs`<br>`native/mna-core/src/chat.rs` | Sessions and chat model selection are persisted in service paths; full per-session runtime selection UX is incomplete. |
| `MNA-CHAT-002` | PARTIAL | کنترل‌های generation وابسته به capability (Effort/Thinking/sampling) (CH-02) | `tests/test_agent_effort.py`<br>`native/mna-core/src/chat.rs` | Legacy effort/thinking controls are tested; Rust capability-dependent generation controls are partial. |
| `MNA-CHAT-003` | NOT_STARTED | Chat Playground: stop/regenerate/edit/continue، prompt preview، fork/export (CH-03) | `desktop/src/App.tsx` | No stop/regenerate/edit/continue/prompt-preview/fork/export chat controls. |
| `MNA-CHAT-004` | NOT_STARTED | حالت‌های Harness (Chat/Ask/Plan/Build/Debug/Review) متصل به policy (CH-04) | `desktop/src/App.tsx`<br>`docs/OPENCODE-FULL-FEATURE-MATRIX.md` | Chat/Ask/Plan/Build/Debug/Review harness modes are not implemented. |
| `MNA-CHAT-005` | PARTIAL | چرخه‌ی اجرای harness: resolve→plan→context→infer→parse→policy→approval→execute→reconcile→verify→persist (CH-05) | `native/mna-core/src/agent.rs`<br>`native/mna-core/src/tools_api.rs`<br>`native/mna-core/tests/integration.rs#agent_long_multistep_runs_over_12_tool_interactions` | Resolve/plan/infer/parse/policy/approval/execute/persist loop is tested; reconcile and verify phases are partial. |
| `MNA-CHAT-006` | PARTIAL | بازبینی UI چت و Workbench، تفکیک Playground از Workbench (CH-06) | `desktop/src/App.tsx`<br>`desktop/src/styles.css` | A basic Chat tab exists; Playground vs Workbench separation and review UX are incomplete. |
| `MNA-CHAT-007` | PARTIAL | TurnCoordinator مبتنی بر state machine به‌جای حلقه‌ی بازگشتی `AgentService` (CH-07) | `native/mna-core/src/agent.rs`<br>`native/mna-core/src/jobs.rs` | Persisted job/agent state machine exists; an explicit TurnCoordinator abstraction is incomplete. |
| `MNA-CHAT-008` | PARTIAL | API turn: POST←202 با events_url، SSE، cancel (CH-08) | `native/mna-core/src/chat.rs`<br>`native/mna-core/src/lib.rs`<br>`native/mna-core/tests/integration.rs#streaming_chat_emits_deltas_and_persists_messages` | Chat endpoints and SSE streaming are tested; POST 202 with events_url/cancel contract is not fully implemented. |
| `MNA-CHAT-009` | PARTIAL | stream توکن از llama.cpp و inference metrics (TTFT، prefill، decode rate) (CH-09) | `native/mna-core/src/chat.rs`<br>`native/mna-core/src/runtime.rs`<br>`native/mna-core/tests/integration.rs#streaming_chat_emits_deltas_and_persists_messages` | Token streaming and usage persistence are tested; TTFT/prefill/decode metrics are not recorded. |
| `MNA-CHAT-010` | PARTIAL | Activity Timeline و progress summary امن (CH-10) | `native/mna-core/src/events.rs`<br>`desktop/src/App.tsx` | Events are persisted and queryable; an activity timeline/progress summary UI is not implemented. |
| `MNA-CHAT-011` | PARTIAL | lifecycle load مدل و وضعیت runtime (CH-11) | `native/mna-core/src/runtime.rs`<br>`native/mna-core/src/system.rs` | Runtime status/capability endpoints exist; model load/unload lifecycle is not implemented in Rust. |
| `MNA-CHAT-012` | PARTIAL | ماتریس تست و release gate چت (CH-12) | `native/mna-core/tests/integration.rs`<br>`docs/FINAL-PARITY-REPORT.md` | Chat tests exist, but the full chat release gate and live-runtime matrix are incomplete. |

### MDL — Model Studio

| ID | Status | Title | Evidence | Note |
|---|---|---|---|---|
| `MNA-MDL-001` | INTEGRATION_TESTED | رابط Runtime Adapter + پیاده‌سازی llama.cpp + کیت تست قرارداد | `native/mna-core/src/runtime.rs`<br>`native/mna-core/tests/integration.rs#non_stream_chat_contract_and_runtime_status` | RuntimeAdapter trait and llama.cpp OpenAI-compatible adapter are mock-tested; a reusable adapter contract kit is partial. |
| `MNA-MDL-002` | PARTIAL | اعتبارسنجی metadata GGUF روی معماری‌ها و نسخه‌های مختلف (fixture) | `native/mna-core/src/catalog.rs`<br>`native/mna-core/tests/integration.rs#given_local_gguf_when_scanned_updated_and_deleted_then_catalog_changes_but_bytes_remain` | Synthetic GGUF metadata is parsed; multi-architecture/version fixtures are absent. |
| `MNA-MDL-003` | PARTIAL | Model Catalog: کامل‌بودن shard، checksum و رکورد پایدار | `native/mna-core/src/catalog.rs`<br>`native/mna-core/src/downloads.rs`<br>`native/mna-core/tests/integration.rs#given_valid_gguf_when_imported_directly_then_catalog_records_it_without_copying`<br>`native/mna-core/tests/integration.rs#given_valid_hash_when_model_download_finishes_then_file_is_promoted_and_cataloged` | Catalog records path/size/metadata and supports import without copy; verified download promotion requires caller SHA-256. Complete shard and catalog checksum verification is still missing. |
| `MNA-MDL-004` | PARTIAL | Resource Planner با confidence band و کالیبراسیون در برابر مصرف واقعی | `native/mna-core/src/catalog.rs`<br>`native/runtime-service/src/main.rs` | Basic estimate/hardware snapshot exists; confidence bands and real-usage calibration are absent. |
| `MNA-MDL-005` | PARTIAL | مدل پاسخ setting-resolution (applied/accepted/capped/unsupported/ignored/failed) | `native/mna-core/src/catalog.rs`<br>`docs/IMPLEMENTATION-STATUS.md` | Setting-resolution response semantics (applied/capped/unsupported/failed) are not complete. |
| `MNA-MDL-006` | NOT_STARTED | UI load wizard (Basic/Performance/Memory/Advanced) مبتنی بر capability | `desktop/src/App.tsx` | No UI load wizard. |
| `MNA-MDL-007` | PARTIAL | Profileها (global، per-model، per-engine، per-hardware، per-task) | `native/mna-core/src/presets.rs`<br>`native/mna-core/tests/integration.rs#given_startup_when_presets_are_listed_then_builtins_are_seeded_once_and_immutable` | Built-in/custom presets exist; global/per-model/per-engine/per-hardware/per-task profiles are incomplete. |
| `MNA-MDL-008` | PARTIAL | Telemetry منابع (RSS، device، pagefile) با «unavailable» صریح | `native/runtime-service/src/main.rs`<br>`tests/test_runtime_monitor.py` | Legacy/hardware telemetry is partial; Rust RSS/device/pagefile telemetry with explicit unavailable states is incomplete. |
| `MNA-MDL-009` | NOT_STARTED | preflight و rollback load ناموفق با تشخیص typed | `native/mna-core/src/runtime.rs`<br>`docs/PLAN-M6-MODEL-STUDIO.md` | No load preflight or rollback on failed model load. |
| `MNA-MDL-010` | NOT_STARTED | adapterهای LM Studio و Ollama | `native/mna-core/src/runtime.rs`<br>`docs/PLAN-M6-MODEL-STUDIO.md` | No LM Studio or Ollama adapters. |
| `MNA-MDL-011` | PARTIAL | Hardware Inventory (CPU/RAM/GPU/VRAM/disk) و snapshot منابع | `native/runtime-service/src/main.rs`<br>`docs/IMPLEMENTATION-STATUS.md` | Hardware sidecar tests pass for CPU/RAM/GPU/disk snapshot paths; live llama-server device enumeration is unavailable while runtime is offline. |
| `MNA-MDL-012` | PARTIAL | research track: امکان‌سنجی مدل‌های بسیار بزرگ (DeepSeek V4.1 Flash) | `docs/research/DEEPSEEK-V4.1-FLASH.md` | Research note exists; large-model feasibility track is not complete. |

### CTX — Context و Knowledge

| ID | Status | Title | Evidence | Note |
|---|---|---|---|---|
| `MNA-CTX-001` | NOT_STARTED | registry tokenizer (exact / usage / family / estimate) با برچسب منبع | `docs/VIRTUAL-CONTEXT-ARCHITECTURE.md` | No tokenizer registry with source labels. |
| `MNA-CTX-002` | PARTIAL | Context Pack builder در مسیر واقعی Agent (با رزرو خروجی و margin) | `native/mna-core/src/chat.rs`<br>`native/mna-core/tests/integration.rs#given_chat_preset_and_rag_context_when_turn_runs_then_runtime_receives_context_and_sources_return` | Chat injects bounded RAG context; a full Context Pack builder with output reservation/margin is not implemented. |
| `MNA-CTX-003` | PARTIAL | project indexer با hash و line range و به‌روزرسانی افزایشی | `native/mna-core/src/rag.rs`<br>`native/mna-core/tests/integration.rs#given_text_when_ingested_and_queried_then_deduplicated_results_keep_provenance` | Project-local ingestion and deduplication exist; hash/line-range incremental project indexer is partial. |
| `MNA-CTX-004` | INTEGRATION_TESTED | retrieval ترکیبی (lexical-first) با provenance | `native/mna-core/src/rag.rs`<br>`native/mna-core/tests/integration.rs#given_text_when_ingested_and_queried_then_deduplicated_results_keep_provenance`<br>`native/mna-core/tests/integration.rs#given_project_local_pdf_when_ingested_then_rag_query_returns_extracted_text_provenance` | Hybrid FTS5/feature-hash retrieval with provenance is tested across text, PDF, DOCX, HTML and Markdown. |
| `MNA-CTX-005` | NOT_STARTED | compaction سلسله‌مراتبی با زنجیره‌ی provenance و quality gate | `docs/VIRTUAL-CONTEXT-ARCHITECTURE.md`<br>`native/mna-core/src/chat.rs` | No hierarchical compaction with provenance/quality gate. |
| `MNA-CTX-006` | PARTIAL | externalization خروجی ابزار و truncation تطبیقی | `native/mna-core/src/tools.rs`<br>`native/mna-core/tests/integration.rs#shell_tool_runs_only_after_approval_and_returns_bounded_output` | Tool output caps/truncation exist; artifact-store externalization with offsets is absent. |
| `MNA-CTX-007` | NOT_STARTED | memory planes و memory browser (pin/edit/archive، تناقض‌یابی) | `docs/VIRTUAL-CONTEXT-ARCHITECTURE.md` | No memory planes or memory browser. |
| `MNA-CTX-008` | NOT_STARTED | Context inspector در UI (بودجه به تفکیک دسته، اندازه‌ی corpus جدا از پنجره‌ی مدل) | `desktop/src/App.tsx` | Context inspector UI is a placeholder. |
| `MNA-CTX-009` | NOT_STARTED | suite استرس 8K/16K/32K و تست بقای compaction | `docs/VIRTUAL-CONTEXT-ARCHITECTURE.md` | No 8K/16K/32K compaction stress suite. |
| `MNA-CTX-010` | NOT_STARTED | مجموعه‌ی ارزیابی retrieval (precision@k و source coverage) | `native/mna-core/src/rag.rs`<br>`docs/ENGINEERING-OPPORTUNITY-BACKLOG.md` | No retrieval evaluation set with precision@k/source coverage. |

### AGT — Agent و Subagent

| ID | Status | Title | Evidence | Note |
|---|---|---|---|---|
| `MNA-AGT-001` | NOT_STARTED | مدل plan/task graph با معیار پذیرش و پیشرفت زنده | `docs/OPENCODE-FULL-FEATURE-MATRIX.md`<br>`native/mna-core/src/agent.rs` | No plan/task graph model with acceptance criteria and live progress. |
| `MNA-AGT-002` | NOT_STARTED | قرارداد و scheduler زیرعامل‌ها | `native/mna-core/src/agent.rs` | No subagent contract or scheduler. |
| `MNA-AGT-003` | PARTIAL | ویرایش فایل، diff و حلقه‌ی verification (تست/diff پیش از اعلام پایان) | `native/mna-core/src/agent.rs`<br>`native/mna-core/src/tools.rs`<br>`native/mna-core/tests/integration.rs#agent_long_multistep_runs_over_12_tool_interactions` | Agent tool loop, fs/shell/git tools and approvals are tested; full edit→diff→test→verify workflow is incomplete. |
| `MNA-AGT-004` | NOT_STARTED | ایزولاسیون ویرایش همزمان (worktree یا مالکیت فایل) | `docs/ARCHITECTURE.md` | No worktree or file-ownership isolation for concurrent edits. |
| `MNA-AGT-005` | PARTIAL | قواعد ایمنی agent: سقف گام/زمان/بودجه و stop conditionهای قابل پیکربندی | `native/mna-core/src/agent.rs`<br>`native/mna-core/tests/integration.rs#agent_step_budget_is_enforced` | Step budget is tested; time/budget caps and configurable stop conditions are partial. |

### UI — Workbench UI

| ID | Status | Title | Evidence | Note |
|---|---|---|---|---|
| `MNA-UI-001` | PARTIAL | تصمیم frontend (ADR-010) و اثبات مفهوم یک پنل زنده با SSE | `desktop/src/App.tsx`<br>`desktop/src/api.ts` | React/Vite shell and token API wiring exist; a live SSE panel is not wired. |
| `MNA-UI-002` | PARTIAL | design system و baseline دسترس‌پذیری | `desktop/src/styles.css`<br>`desktop/src/App.tsx` | Basic styles exist; design-system and accessibility baseline are incomplete. |
| `MNA-UI-003` | PARTIAL | پوسته‌ی Workbench (project، session، پنل‌ها) | `desktop/src/App.tsx` | Workbench shell tabs exist; Projects, Jobs and Context remain placeholders. |
| `MNA-UI-004` | NOT_STARTED | file explorer، code viewer و diff/patch review | `desktop/src/App.tsx` | No file explorer, code viewer or diff/patch review. |
| `MNA-UI-005` | NOT_STARTED | پنل ترمینال و process manager | `desktop/src/App.tsx` | No terminal/process manager panel. |
| `MNA-UI-006` | NOT_STARTED | Job monitor (pause/resume/cancel/reconnect/recover) | `desktop/src/App.tsx` | Jobs tab is a placeholder; no pause/resume/cancel/recover UI. |
| `MNA-UI-007` | PARTIAL | E2E (Playwright) و screenshot acceptance | `tools/qa/live_browser_smoke.py` | A legacy browser smoke script exists; Playwright E2E and screenshot acceptance are not implemented. |
| `MNA-UI-008` | NOT_STARTED | RTL و i18n en-US/fa-IR | `desktop/src/App.tsx` | No RTL or en-US/fa-IR i18n. |

### QA — کیفیت و آزمون

| ID | Status | Title | Evidence | Note |
|---|---|---|---|---|
| `MNA-QA-001` | PARTIAL | pipeline CI: unit/contract/integration + lint و type-check | `.github/workflows/ci.yml`<br>`tools/qa/workit-test.ps1` | The local configured gate runs Rust/TS/Python/docs; GitHub Actions currently covers Python/docs and not Rust/TS. |
| `MNA-QA-002` | PARTIAL | کیت تست قرارداد adapter (runtime و tool) | `native/mna-core/src/runtime.rs`<br>`native/mna-core/src/mcp.rs`<br>`native/mna-core/tests/integration.rs` | Runtime/MCP mock tests exist; a formal adapter contract test kit is incomplete. |
| `MNA-QA-003` | PARTIAL | سناریوهای امنیتی خودکار (traversal، injection، bypass approval، canary secret) | `native/mna-core/tests/integration.rs#health_is_public_but_api_requires_token_and_redacts_diagnostics`<br>`native/mna-core/tests/integration.rs#policy_dry_run_and_approval_bound_tool_execution`<br>`native/mna-core/tests/integration.rs#given_missing_or_empty_expected_sha256_when_creating_download_then_rejected`<br>`native/mna-core/tests/integration.rs#given_wrong_partial_content_range_then_download_is_rejected_without_promotion` | Traversal, approval bypass, mandatory checksum validation, mismatch cleanup and range attacks are tested; prompt-injection/canary coverage is partial. |
| `MNA-QA-004` | NOT_STARTED | بودجه‌ها و benchmark عملکرد (startup، SSE latency، health زیر بار load) | `tools/qa/rust-core-e2e.ps1` | No performance budget or benchmark suite for startup/SSE/health under load. |
| `MNA-QA-005` | PARTIAL | خودکارسازی evidence (command، exit code، log، نسخه) برای هر task | `tools/qa/workit-test.ps1`<br>`docs/IMPLEMENTATION-STATUS.md` | Workit check records command/exit code/log evidence; per-task automatic evidence linking is partial. |

### OPS — عملیات و پورتابیلیتی

| ID | Status | Title | Evidence | Note |
|---|---|---|---|---|
| `MNA-OPS-001` | PARTIAL | ابزار snapshot تاریخ‌دار baseline (جایگزین ثبت دستی) | `tools/backup_metadata.py`<br>`docs/IMPLEMENTATION-BASELINE-2026-12-19.md` | Metadata backup script and historical baseline exist; a dated baseline snapshot tool is incomplete. |
| `MNA-OPS-002` | PARTIAL | فرمان `doctor` با خروجی redacted و قابل export | `native/mna-core/src/system.rs`<br>`native/mna-core/tests/integration.rs#health_is_public_but_api_requires_token_and_redacts_diagnostics` | Health/database/diagnostics endpoints are redacted; a doctor command with export is absent. |
| `MNA-OPS-003` | NOT_STARTED | bootstrap تک‌فرمانی روی ویندوز تمیز | `docs/ROADMAP.md`<br>`tools/ci.ps1` | No one-command clean Windows bootstrap. |
| `MNA-OPS-004` | PARTIAL | UX و فرمان backup/restore و retention | `tools/backup_metadata.py` | Metadata backup exists; SQLite backup/restore UX and retention are incomplete. |
| `MNA-OPS-005` | NOT_STARTED | update و rollback ایمن | `docs/ROADMAP.md` | No safe update/rollback mechanism. |
| `MNA-OPS-006` | PARTIAL | observability: لاگ ساخت‌یافته، trace id، متریک، diagnostic bundle | `native/mna-core/src/events.rs`<br>`native/mna-core/src/system.rs` | Structured tracing via RUST_LOG and redacted diagnostics exist; metrics and diagnostic bundle are incomplete. |
| `MNA-OPS-007` | PARTIAL | data root قابل‌تنظیم و preflight فضای آزاد (ممنوعیت پیش‌فرض C:) | `native/mna-core/src/config.rs`<br>`docs/DECISIONS.md` | Data root is configurable with no C: fallback; free-space preflight is not implemented. |

### REL — انتشار

| ID | Status | Title | Evidence | Note |
|---|---|---|---|---|
| `MNA-REL-001` | NOT_STARTED | تصمیم لایسنس و بازبینی مالکیت/وابستگی‌ها (OD-008) | `docs/ROADMAP.md` | License decision and dependency ownership review are open. |
| `MNA-REL-002` | NOT_STARTED | installer امضاشده و کانال update | `desktop/src-tauri/tauri.conf.json` | Tauri bundle is inactive; no signed installer or update channel. |
| `MNA-REL-003` | PARTIAL | چک‌لیست release، changelog و known issues | `docs/FINAL-PARITY-REPORT.md`<br>`docs/IMPLEMENTATION-STATUS.md` | Status/known issues are documented; a formal release checklist and changelog are incomplete. |
| `MNA-REL-004` | NOT_STARTED | تست نصب روی ماشین دوم تمیز (DoD فاز ۵ ROADMAP) | `docs/ROADMAP.md` | No clean second-machine install acceptance test. |

### CE — Creative & Engineering Ecosystem

| ID | Status | Title | Evidence | Note |
|---|---|---|---|---|
| `MNA-CE-000` | DESIGNED_ONLY | پلتفرم connector (manifest، registry، discovery، version pinning) (CE-0) | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | Connector platform design exists; no manifest/registry/discovery/version-pinning implementation. |
| `MNA-CE-001` | DESIGNED_ONLY | LSP/DAP adapters و اتصال editor/debugger به project session | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | LSP/DAP adapter design only. |
| `MNA-CE-002` | DESIGNED_ONLY | Blender vertical slice (CE-2) | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | Blender vertical slice design only. |
| `MNA-CE-003` | DESIGNED_ONLY | برنامه‌ی rollout و compatibility matrix برای Adobe/Video connectorها | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | Adobe/Video rollout and compatibility design only. |
| `MNA-CE-004` | DESIGNED_ONLY | برنامه‌ی rollout و compatibility matrix برای DCC/Real-time/CAD | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | DCC/Real-time/CAD rollout and compatibility design only. |
| `MNA-CE-005` | DESIGNED_ONLY | workflow بین‌برنامه‌ای و render queue | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | Cross-application workflow/render-queue design only. |
| `MNA-CE-006` | DESIGNED_ONLY | certification harness برای Core Engineering و Blender | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | Certification harness design only. |
| `MNA-CE-007` | DESIGNED_ONLY | Language/toolchain profiles و adapterهای compiler/test برای زبان‌های اصلی | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | Language/toolchain profiles design only. |
| `MNA-CE-008` | DESIGNED_ONLY | Docker/Compose و CI/CD adapters با project-scoped permissions | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | Docker/Compose and CI/CD adapters design only. |
| `MNA-CE-009` | DESIGNED_ONLY | Database development adapters و migration/test workflow | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | Database development adapters design only. |
| `MNA-CE-010` | DESIGNED_ONLY | Unreal Engine connector و asset/build workflow | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | Unreal Engine connector design only. |
| `MNA-CE-011` | DESIGNED_ONLY | Unity connector و project/build workflow | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | Unity connector design only. |
| `MNA-CE-012` | DESIGNED_ONLY | Houdini connector و procedural graph/render workflow | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | Houdini connector design only. |
| `MNA-CE-013` | DESIGNED_ONLY | Cinema 4D connector و scene/render workflow | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | Cinema 4D connector design only. |
| `MNA-CE-014` | DESIGNED_ONLY | Adobe After Effects connector و composition/render workflow | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | After Effects connector design only. |
| `MNA-CE-015` | DESIGNED_ONLY | Adobe Premiere Pro connector و sequence/export workflow | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | Premiere Pro connector design only. |
| `MNA-CE-016` | DESIGNED_ONLY | DaVinci Resolve connector و timeline/render workflow | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | DaVinci Resolve connector design only. |
| `MNA-CE-017` | DESIGNED_ONLY | CAD connector feasibility و format/interchange certification | `docs/CREATIVE-ENGINEERING-ECOSYSTEM.md` | CAD connector feasibility/interchange design only. |
