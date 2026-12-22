---
title: "MNA Studio — Milestones and Exit Criteria"
doc_id: DOC-MILESTONES
doc_type: delivery
status: Active
owner: "شرکت مبتکران نیک افزار"
lang: fa
version: 1.0.0
last_reviewed: 2026-12-19
generated: true
generator: tools/docs/render.py
---

# MNA Studio — Milestones and Exit Criteria
> A milestone closes only when every exit criterion has linked evidence. No calendar dates are invented.

## M0 — Baseline و حاکمیت تحویل

**Objective:** وضعیت فعلی قابل بازتولید، داده‌ها قابل بازگشت و مستندات دارای یک منبع حقیقت و validation هستند.

**Exit criteria:**
- [ ] baseline تاریخ‌دار با command و exit code ثبت شده است
- [ ] backup واقعی و restore روی مسیر موقت verify شده است
- [ ] تعداد تست‌ها از working tree جاری دوباره اندازه‌گیری شده است
- [ ] CI/lint مستندات، شناسه‌ها، dependencyها و لینک‌های داخلی سبز است
- [ ] تعریف status، ownership، source-of-truth و task evidence مصوب و در repo ثبت است

**Out of scope:** بازنویسی گسترده UI، migration داده، ویژگی جدید محصول

**Tasks:** 10; **relative points:** 27

| Task ID | Title | Priority | Size |
|---|---|---|---|
| `MNA-BASE-001` | ثبت baseline تکرارپذیر (Git، نسخه‌ها، listenerها، فضای دیسک، تست‌ها، وضعیت MCPها) | P0 | M |
| `MNA-BASE-002` | backup و restore واقعی داده‌ها (SQLite Online Backup، manifest و checksum) | P0 | M |
| `MNA-BASE-003` | اجرای مجدد تست‌ها و ثبت baseline واقعی (جایگزین عدد «12 تست») | P0 | S |
| `MNA-DOC-001` | پذیرش استاندارد مستندات و CI (lint متادیتا، لینک‌ها، شناسه‌ها، Mermaid) | P0 | M |
| `MNA-DOC-002` | `.gitattributes` و `.editorconfig` و نرمال‌سازی پایان خط به LF | P0 | XS |
| `MNA-DOC-003` | ماتریس ردیابی خودکار نیازمندی ← تسک ← تست | P1 | S |
| `MNA-DOC-004` | نهایی‌سازی ADR-005…ADR-010 (Accepted/Rejected) توسط owner | P0 | S |
| `MNA-DOC-005` | ثبت تصمیم‌های باز OD-001…OD-012 با owner، گزینه و تاریخ | P0 | S |
| `MNA-QA-001` | pipeline CI: unit/contract/integration + lint و type-check | P0 | M |
| `MNA-OPS-001` | ابزار snapshot تاریخ‌دار baseline (جایگزین ثبت دستی) | P1 | S |

## M1 — هسته‌ی محلی امن و هم‌تراز

**Objective:** API، runtime موجود Qwen و ابزارهای پایه زنجیره‌ای قابل اتکا و امن هستند.

**Exit criteria:**
- [ ] process API با source/build identity هم‌نسخه است و نسخه از API خوانده می‌شود
- [ ] Qwen موجود بدون unload/reload در smoke تست غیرخالی پاسخ می‌دهد
- [ ] Agent↔PowerShell MCP round-trip با reject/approve/changed-args آزمایش شده است
- [ ] Host/Origin/CSRF، auth محلی، allowlist امضاشده ابزار و secret redaction آزموده شده‌اند
- [ ] routerهای /api/v1 و قرارداد خطای typed تعریف شده‌اند
- [ ] data root و فضای آزاد پیش از عملیات سنگین کنترل می‌شود

**Out of scope:** Durable Jobs کامل، streaming نهایی، Model Load Wizard، VPC کامل

**Tasks:** 24; **relative points:** 70

| Task ID | Title | Priority | Size |
|---|---|---|---|
| `MNA-BASE-004` | هم‌ترازی پردازه‌ی API با source و launcher قطعی (venv) | P0 | M |
| `MNA-BASE-005` | build/version stamp در `GET /api/v1/system/info` و هشدار mismatch در UI | P0 | S |
| `MNA-BASE-006` | smoke کامل Qwen: پاسخ غیرخالی، usage، timings و finish_reason | P0 | S |
| `MNA-BASE-007` | sanity کامل API/UI و asset versioning | P1 | S |
| `MNA-DOC-008` | یکپارچه‌سازی وضعیت: چک‌باکس‌های ROADMAP/EXECUTION-PLAN فقط ارجاع به شناسه‌ی MNA | P1 | S |
| `MNA-ARC-001` | routerهای نسخه‌دار `/api/v1` و routeهای legacy با سیگنال deprecation | P0 | M |
| `MNA-ARC-002` | مدل خطای typed (RFC 9457) و نگاشت خطاهای runtime/MCP/policy | P0 | M |
| `MNA-ARC-003` | فهرست‌برداری routeهای legacy و snapshot OpenAPI با تشخیص تغییر شکننده در CI | P1 | S |
| `MNA-ARC-005` | بررسی خودکار مرزهای import (import-linter) در CI | P1 | S |
| `MNA-SEC-001` | اعتبارسنجی Host/Origin و محافظت CSRF و DNS-rebinding | P0 | M |
| `MNA-SEC-002` | احراز هویت محلی و امتناع از bind غیر-loopback بدون auth | P0 | M |
| `MNA-SEC-003` | جایگزینی auto-approval مبتنی بر annotation با allowlist مهرشده (server + tool + schema hash) | P0 | M |
| `MNA-SEC-004` | pipeline redaction برای API، log، event، prompt و diagnostic + تست canary | P0 | M |
| `MNA-SEC-005` | محدودسازی مسیر workspace (canonicalization، traversal، symlink escape) | P0 | M |
| `MNA-SEC-009` | بازبینی و sign-off مدل تهدید (STRIDE) و فهرست residual risk | P0 | S |
| `MNA-TOOL-001` | round-trip واقعی Agent ← PowerShell MCP (`get_powershell_info`) | P0 | S |
| `MNA-TOOL-002` | تست approval: reject، approve فرمان read-only، تغییر آرگومان، expiry | P0 | S |
| `MNA-TOOL-003` | عیب‌یابی desktop-commander و resolution نسخه‌ی npx/node در ویندوز | P0 | S |
| `MNA-TOOL-004` | تشخیص MCP تکراری/orphan و supervisor | P1 | S |
| `MNA-TOOL-005` | چرخه‌ی عمر MCP: initialize timeout، health، retry محدود، stderr tail در UI | P1 | M |
| `MNA-TOOL-006` | Tool Registry با اعتبارسنجی schema و hash نسخه‌ی schema | P0 | M |
| `MNA-UI-001` | تصمیم frontend (ADR-010) و اثبات مفهوم یک پنل زنده با SSE | P0 | S |
| `MNA-QA-005` | خودکارسازی evidence (command، exit code، log، نسخه) برای هر task | P1 | S |
| `MNA-OPS-007` | data root قابل‌تنظیم و preflight فضای آزاد (ممنوعیت پیش‌فرض C:) | P0 | M |

## M2 — Live Agent Alpha و Durable Core

**Objective:** اولین vertical slice واقعی: انتخاب مدل، Effort مبتنی بر capability، streaming، ابزار، approval، event persistence و recovery.

**Exit criteria:**
- [ ] مدل/runtime در هر session انتخاب و persist می‌شود؛ Effort فقط بر اساس capability واقعی نمایش داده می‌شود
- [ ] دو چرخه‌ی مدل→ابزار→نتیجه→مدل در E2E با token streaming اجرا می‌شود
- [ ] Event Store و Job state در یک transaction نوشته می‌شوند؛ SSE با Last-Event-ID replay می‌شود
- [ ] پس از refresh، قطع مرورگر و restart سرویس، Job با همان شناسه recover می‌شود
- [ ] PowerShell و بسته‌ی حداقلی کدنویسی (workspace/Git/build/test) در repo آزمایشی کار می‌کنند
- [ ] approval دقیق به server/tool/schema/args hash/scope/session/expiry متصل و single-use است
- [ ] هیچ raw chain-of-thought، secret یا load percentage ساختگی به UI نمی‌رسد

**Out of scope:** subagentهای موازی، retrieval کامل، load wizard پیشرفته، بسته‌های گسترده Adobe/DCC

**Tasks:** 33; **relative points:** 162

| Task ID | Title | Priority | Size |
|---|---|---|---|
| `MNA-ARC-004` | تطبیق ERD منطقی (DATA-MODEL) با schema واقعی SQLite v1 | P1 | S |
| `MNA-ARC-006` | چارچوب migration (forward/rollback، backup پیش از migrate، تست) | P0 | M |
| `MNA-ARC-007` | لایه‌ی repository و transaction boundary (Unit of Work) با تست قرارداد | P0 | L |
| `MNA-ARC-008` | import idempotent داده‌ی JSON (session/config) به SQLite با گزارش reconciliation | P1 | M |
| `MNA-ARC-009` | Artifact Store (content-addressed، hash، retention، مسیر قابل تنظیم) | P0 | M |
| `MNA-SEC-006` | کنترل prompt-injection: برچسب داده‌ی نامطمئن و ثبات policy | P1 | M |
| `MNA-SEC-007` | approval پایدار bind‌شده به hash آرگومان (single-use، expiry، SQLite) | P0 | M |
| `MNA-TOOL-007` | سیاست دسترسی ترمینال و ابزار (scopeهای read/write/process/network/browser/admin) | P1 | M |
| `MNA-EVT-001` | Event Store و append اتمیک (تغییر state + event در یک transaction) با sequence یکنواخت | P0 | L |
| `MNA-EVT-002` | endpoint ‏SSE با Last-Event-ID، heartbeat و صف محدود | P0 | M |
| `MNA-EVT-003` | اعتبارسنجی envelope با JSON Schema، نسخه‌بندی و catalog رویدادها | P0 | S |
| `MNA-EVT-004` | کلاینت EventSource در UI (dedupe با event_id، reconnect، مدیریت gap) | P0 | M |
| `MNA-JOB-001` | پیاده‌سازی state machine از جدول STATE-MACHINES + تست انطباق خودکار | P0 | M |
| `MNA-JOB-002` | ایجاد job پایدار و claim worker با lease | P0 | M |
| `MNA-JOB-003` | heartbeat و reaper انقضای lease ← RECOVERABLE | P0 | M |
| `MNA-JOB-004` | pause/resume/cancel در مرز امن | P0 | M |
| `MNA-JOB-005` | intent/receipt ابزار، idempotency key و reconciliation | P0 | L |
| `MNA-JOB-006` | checkpoint و recovery پس از restart (سناریوی DoD فاز ۲ به‌صورت E2E) | P0 | L |
| `MNA-JOB-009` | idempotency key برای submit تکراری turn/job | P1 | S |
| `MNA-CHAT-001` | انتخاب مدل/runtime در هر session و ثبت در transcript (CH-01) | P0 | M |
| `MNA-CHAT-002` | کنترل‌های generation وابسته به capability (Effort/Thinking/sampling) (CH-02) | P0 | M |
| `MNA-CHAT-005` | چرخه‌ی اجرای harness: resolve→plan→context→infer→parse→policy→approval→execute→reconcile→verify→persist (CH-05) | P0 | L |
| `MNA-CHAT-007` | TurnCoordinator مبتنی بر state machine به‌جای حلقه‌ی بازگشتی `AgentService` (CH-07) | P0 | L |
| `MNA-CHAT-008` | API turn: POST←202 با events_url، SSE، cancel (CH-08) | P0 | M |
| `MNA-CHAT-009` | stream توکن از llama.cpp و inference metrics (TTFT، prefill، decode rate) (CH-09) | P0 | L |
| `MNA-CHAT-010` | Activity Timeline و progress summary امن (CH-10) | P0 | L |
| `MNA-CHAT-011` | lifecycle load مدل و وضعیت runtime (CH-11) | P1 | M |
| `MNA-CHAT-012` | ماتریس تست و release gate چت (CH-12) | P0 | M |
| `MNA-QA-003` | سناریوهای امنیتی خودکار (traversal، injection، bypass approval، canary secret) | P0 | L |
| `MNA-TOOL-011` | Windows PowerShell execution adapter با policy، process supervision و output caps | P0 | M |
| `MNA-TOOL-012` | Git read-only status/diff adapter برای project workspace | P0 | M |
| `MNA-TOOL-013` | Build/test runner با allowlisted commands و durable receipts | P0 | M |
| `MNA-TOOL-010` | Filesystem adapter با workspace scope و canonical path validation | P0 | M |

## M3 — Model Studio Preview

**Objective:** چرخه‌ی Model Catalog، resource planning، load، API serving و telemetry برای runtime پشتیبانی‌شده کامل می‌شود.

**Exit criteria:**
- [ ] llama.cpp adapter از contract suite عبور می‌کند و نسخه/قابلیت‌ها را گزارش می‌دهد
- [ ] کشف مدل، shard validation، metadata و profileهای قابل انتقال کار می‌کنند
- [ ] Load Wizard شامل Basic/Performance/Memory/Advanced و requested/effective settings است
- [ ] resource planner دارای assumptions/confidence/headroom است و با مصرف واقعی مقایسه می‌شود
- [ ] runtime health، load logs، process RAM و device metrics با unavailable صریح نمایش داده می‌شوند
- [ ] مدل local از OpenAI-compatible API با API key محلی قابل استفاده است

**Out of scope:** VPC کامل، parity کامل LM Studio، ادعای اجرای مدل‌های بسیار بزرگ بدون benchmark

**Tasks:** 23; **relative points:** 110

| Task ID | Title | Priority | Size |
|---|---|---|---|
| `MNA-DOC-007` | راستی‌آزمایی ادعاهای خارجی (DeepSeek و…) با تاریخ بازیابی | P2 | S |
| `MNA-SEC-008` | audit log append-only با زنجیره‌ی hash (tamper-evident) | P1 | M |
| `MNA-SEC-010` | اسکن وابستگی/لایسنس و تولید SBOM در CI | P1 | S |
| `MNA-TOOL-008` | Execution Service: سقف زمان/خروجی، kill درخت پردازه، receipt | P1 | L |
| `MNA-EVT-005` | سیاست retention و export رویداد | P1 | S |
| `MNA-EVT-006` | انتقال payload حجیم (stdout/stderr) به Artifact Store با offset | P1 | M |
| `MNA-JOB-007` | سقف همزمانی و admission control وابسته به منابع | P1 | M |
| `MNA-JOB-008` | تست تزریق خطا (kill در هر transition و بین intent و receipt) | P1 | M |
| `MNA-MDL-001` | رابط Runtime Adapter + پیاده‌سازی llama.cpp + کیت تست قرارداد | P0 | L |
| `MNA-MDL-002` | اعتبارسنجی metadata GGUF روی معماری‌ها و نسخه‌های مختلف (fixture) | P1 | M |
| `MNA-MDL-003` | Model Catalog: کامل‌بودن shard، checksum و رکورد پایدار | P1 | M |
| `MNA-MDL-004` | Resource Planner با confidence band و کالیبراسیون در برابر مصرف واقعی | P1 | L |
| `MNA-MDL-005` | مدل پاسخ setting-resolution (applied/accepted/capped/unsupported/ignored/failed) | P0 | M |
| `MNA-MDL-007` | Profileها (global، per-model، per-engine، per-hardware، per-task) | P1 | M |
| `MNA-MDL-008` | Telemetry منابع (RSS، device، pagefile) با «unavailable» صریح | P1 | L |
| `MNA-MDL-009` | preflight و rollback load ناموفق با تشخیص typed | P1 | M |
| `MNA-MDL-011` | Hardware Inventory (CPU/RAM/GPU/VRAM/disk) و snapshot منابع | P1 | M |
| `MNA-AGT-005` | قواعد ایمنی agent: سقف گام/زمان/بودجه و stop conditionهای قابل پیکربندی | P1 | M |
| `MNA-QA-002` | کیت تست قرارداد adapter (runtime و tool) | P1 | M |
| `MNA-QA-004` | بودجه‌ها و benchmark عملکرد (startup، SSE latency، health زیر بار load) | P1 | M |
| `MNA-OPS-002` | فرمان `doctor` با خروجی redacted و قابل export | P1 | M |
| `MNA-OPS-006` | observability: لاگ ساخت‌یافته، trace id، متریک، diagnostic bundle | P1 | L |
| `MNA-CE-000` | پلتفرم connector (manifest، registry، discovery، version pinning) (CE-0) | P1 | L |

## M4 — Context Fabric Preview

**Objective:** Context Pack، retrieval و compaction در مسیر واقعی Agent با provenance و تست بقا یکپارچه می‌شوند.

**Exit criteria:**
- [ ] tokenizer registry و context budget بر اساس ظرفیت مؤثر مدل/runtime کار می‌کنند
- [ ] retrieval exact + FTS5 + dependency expansion با path/line/hash evidence دارد
- [ ] compaction transcript را حذف نمی‌کند و با source range/version/hash ممیزی می‌شود
- [ ] suite 8K/16K/32K در workload ثابت هیچ prompt budget violation ندارد
- [ ] goal، constraints، approvals، modified files، tests و tool call/result در compaction حفظ می‌شوند
- [ ] precision@k، source coverage و stale-index metrics گزارش می‌شوند

**Out of scope:** ادعای معادل بودن با native 1M attention، multi-agent بدون budget/policy

**Tasks:** 10; **relative points:** 68

| Task ID | Title | Priority | Size |
|---|---|---|---|
| `MNA-TOOL-009` | Tool Broker: انتخاب task-aware و بارگذاری lazy schema | P2 | M |
| `MNA-CTX-001` | registry tokenizer (exact / usage / family / estimate) با برچسب منبع | P0 | L |
| `MNA-CTX-002` | Context Pack builder در مسیر واقعی Agent (با رزرو خروجی و margin) | P0 | L |
| `MNA-CTX-003` | project indexer با hash و line range و به‌روزرسانی افزایشی | P1 | L |
| `MNA-CTX-004` | retrieval ترکیبی (lexical-first) با provenance | P1 | L |
| `MNA-CTX-005` | compaction سلسله‌مراتبی با زنجیره‌ی provenance و quality gate | P0 | L |
| `MNA-CTX-006` | externalization خروجی ابزار و truncation تطبیقی | P1 | M |
| `MNA-CTX-007` | memory planes و memory browser (pin/edit/archive، تناقض‌یابی) | P1 | L |
| `MNA-CTX-009` | suite استرس 8K/16K/32K و تست بقای compaction | P0 | L |
| `MNA-CTX-010` | مجموعه‌ی ارزیابی retrieval (precision@k و source coverage) | P1 | M |

## M5 — Agent Workbench Beta و Creative Vertical Slice

**Objective:** Workbench پروژه‌محور و تجربه‌ی مهندسی/Blender با UI کامل، diff، tools و subagents محدود آماده می‌شود.

**Exit criteria:**
- [ ] project/session، plan/task tree، activity timeline، context inspector و job monitor در UI وجود دارند
- [ ] file explorer، editor/diff، terminal/process و Git workflow روی پروژه‌ی آزمایشی E2E کار می‌کنند
- [ ] subagentها قرارداد scope/tool/context/time دارند و مجوز خود را ارتقا نمی‌دهند
- [ ] design system، keyboard navigation، responsive و screenshot/E2E acceptance پاس می‌شود
- [ ] Core Engineering پیشرفته و Blender vertical slice در نسخه‌های مشخص certified هستند
- [ ] هیچ قابلیت صرفاً نمایشی بدون backend/evidence در UI فعال نیست

**Out of scope:** تمام connectorهای ویدیویی/DCC به‌صورت یکجا، remote/team deployment

**Tasks:** 24; **relative points:** 140

| Task ID | Title | Priority | Size |
|---|---|---|---|
| `MNA-DOC-009` | ماتریس parity (LM Studio / OpenCode) با نسخه‌ی مرجع pin‌شده | P2 | M |
| `MNA-SEC-011` | spike: ایزولاسیون سطح OS برای اجرای ابزار (Job Object/restricted token/WSL/container) | P2 | M |
| `MNA-CHAT-003` | Chat Playground: stop/regenerate/edit/continue، prompt preview، fork/export (CH-03) | P1 | L |
| `MNA-CHAT-004` | حالت‌های Harness (Chat/Ask/Plan/Build/Debug/Review) متصل به policy (CH-04) | P1 | M |
| `MNA-CHAT-006` | بازبینی UI چت و Workbench، تفکیک Playground از Workbench (CH-06) | P1 | M |
| `MNA-MDL-006` | UI load wizard (Basic/Performance/Memory/Advanced) مبتنی بر capability | P1 | L |
| `MNA-CTX-008` | Context inspector در UI (بودجه به تفکیک دسته، اندازه‌ی corpus جدا از پنجره‌ی مدل) | P1 | M |
| `MNA-AGT-001` | مدل plan/task graph با معیار پذیرش و پیشرفت زنده | P1 | M |
| `MNA-AGT-002` | قرارداد و scheduler زیرعامل‌ها | P1 | L |
| `MNA-AGT-003` | ویرایش فایل، diff و حلقه‌ی verification (تست/diff پیش از اعلام پایان) | P1 | L |
| `MNA-AGT-004` | ایزولاسیون ویرایش همزمان (worktree یا مالکیت فایل) | P2 | M |
| `MNA-UI-002` | design system و baseline دسترس‌پذیری | P1 | L |
| `MNA-UI-003` | پوسته‌ی Workbench (project، session، پنل‌ها) | P1 | L |
| `MNA-UI-004` | file explorer، code viewer و diff/patch review | P1 | L |
| `MNA-UI-005` | پنل ترمینال و process manager | P1 | L |
| `MNA-UI-006` | Job monitor (pause/resume/cancel/reconnect/recover) | P1 | M |
| `MNA-UI-007` | E2E (Playwright) و screenshot acceptance | P1 | L |
| `MNA-UI-008` | RTL و i18n en-US/fa-IR | P2 | M |
| `MNA-CE-001` | LSP/DAP adapters و اتصال editor/debugger به project session | P1 | M |
| `MNA-CE-002` | Blender vertical slice (CE-2) | P1 | L |
| `MNA-CE-006` | certification harness برای Core Engineering و Blender | P1 | M |
| `MNA-CE-007` | Language/toolchain profiles و adapterهای compiler/test برای زبان‌های اصلی | P1 | M |
| `MNA-CE-008` | Docker/Compose و CI/CD adapters با project-scoped permissions | P1 | L |
| `MNA-CE-009` | Database development adapters و migration/test workflow | P1 | M |

## M6 — Release Candidate و اکوسیستم توسعه‌یافته

**Objective:** نصب، backup/restore، update/rollback و گسترش connectorهای ویدیو/DCC با release evidence آماده می‌شوند.

**Exit criteria:**
- [ ] bootstrap تک‌فرمانی روی Windows clean VM نصب و doctor سبز می‌شود
- [ ] backup/restore روی ماشین دوم با checksum و schema migration موفق است
- [ ] update/rollback، SBOM، dependency/license scan و license تصمیم‌گیری شده‌اند
- [ ] After Effects/Premiere/Resolve و سایر DCCها فقط به تفکیک adapter و نسخه certification می‌شوند
- [ ] known issues، supported hardware/runtime matrix، changelog و release evidence منتشر شده است

**Out of scope:** پشتیبانی همه‌ی نرم‌افزارها بدون certification، پشتیبانی cloud/team مگر با تصمیم جداگانه

**Tasks:** 22; **relative points:** 132

| Task ID | Title | Priority | Size |
|---|---|---|---|
| `MNA-DOC-006` | سایت مستندات (MkDocs/Docusaurus) با Mermaid و پشتیبانی RTL | P2 | M |
| `MNA-DOC-010` | شکستن اسناد حجیم (EXECUTION-PLAN، PRODUCT-EXECUTION-SPEC) به اسناد هم‌راستا با epicها + stub ریدایرکت | P2 | M |
| `MNA-MDL-010` | adapterهای LM Studio و Ollama | P2 | L |
| `MNA-MDL-012` | research track: امکان‌سنجی مدل‌های بسیار بزرگ (DeepSeek V4.1 Flash) | P2 | L |
| `MNA-OPS-003` | bootstrap تک‌فرمانی روی ویندوز تمیز | P1 | L |
| `MNA-OPS-004` | UX و فرمان backup/restore و retention | P1 | M |
| `MNA-OPS-005` | update و rollback ایمن | P1 | L |
| `MNA-REL-001` | تصمیم لایسنس و بازبینی مالکیت/وابستگی‌ها (OD-008) | P1 | S |
| `MNA-REL-002` | installer امضاشده و کانال update | P2 | L |
| `MNA-REL-003` | چک‌لیست release، changelog و known issues | P1 | S |
| `MNA-REL-004` | تست نصب روی ماشین دوم تمیز (DoD فاز ۵ ROADMAP) | P1 | M |
| `MNA-CE-003` | برنامه‌ی rollout و compatibility matrix برای Adobe/Video connectorها | P2 | S |
| `MNA-CE-004` | برنامه‌ی rollout و compatibility matrix برای DCC/Real-time/CAD | P2 | S |
| `MNA-CE-005` | workflow بین‌برنامه‌ای و render queue | P2 | L |
| `MNA-CE-010` | Unreal Engine connector و asset/build workflow | P2 | L |
| `MNA-CE-011` | Unity connector و project/build workflow | P2 | L |
| `MNA-CE-012` | Houdini connector و procedural graph/render workflow | P2 | L |
| `MNA-CE-013` | Cinema 4D connector و scene/render workflow | P2 | L |
| `MNA-CE-014` | Adobe After Effects connector و composition/render workflow | P2 | L |
| `MNA-CE-015` | Adobe Premiere Pro connector و sequence/export workflow | P2 | L |
| `MNA-CE-016` | DaVinci Resolve connector و timeline/render workflow | P2 | L |
| `MNA-CE-017` | CAD connector feasibility و format/interchange certification | P2 | M |
