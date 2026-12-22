---
title: "MNA Studio — Backlog"
doc_id: DOC-BACKLOG
doc_type: delivery
status: Active
owner: "شرکت مبتکران نیک افزار"
lang: fa
version: 1.0.0
last_reviewed: 2026-12-19
generated: true
generator: tools/docs/render.py
---

# MNA Studio — Backlog
> Generated from `tools/docs/data_tasks.py`. This file is the canonical task catalogue; execution status lives in the Issue tracker.
## قرارداد
- **P0:** مانع تکمیل milestone خودش؛ **P1:** اولویت بالا برای تکمیل Beta/RC؛ **P2:** توسعه‌ی اختیاری یا research.
- **Size:** XS/S/M/L فقط اندازه نسبی کار است؛ پس از baseline و ظرفیت واقعی تیم کالیبره می‌شود و زمان تحویل نیست.
- **Points:** برای مقایسه‌ی نسبی بسته‌ها XS=1، S=2، M=4، L=8؛ این اعداد روز/ساعت نیستند.
- هر task باید dependency، requirement و acceptance criteria داشته باشد. Done بدون evidence معتبر نیست.

## خلاصه milestoneها

| Milestone | هدف | Tasks | P0 | Relative points |
|---|---|---:|---:|---:|
| M0 | Baseline و حاکمیت تحویل | 10 | 8 | 27 |
| M1 | هسته‌ی محلی امن و هم‌تراز | 24 | 17 | 70 |
| M2 | Live Agent Alpha و Durable Core | 33 | 27 | 162 |
| M3 | Model Studio Preview | 23 | 2 | 110 |
| M4 | Context Fabric Preview | 10 | 4 | 68 |
| M5 | Agent Workbench Beta و Creative Vertical Slice | 24 | 0 | 140 |
| M6 | Release Candidate و اکوسیستم توسعه‌یافته | 22 | 0 | 132 |

## Epics

| Epic | Description | Tasks |
|---|---|---:|
| `BASE` | Baseline و کنترل تغییر: Sprint 0 / فاز ۰–۱ پلن اجرایی | 7 |
| `DOC` | مستندات و حاکمیت: استاندارد، CI مستندات، تصمیم‌ها | 10 |
| `ARC` | معماری، API و persistence: قرارداد API، migration، repository، artifact store | 9 |
| `SEC` | امنیت: احراز هویت، approval، redaction، ایزولاسیون | 11 |
| `TOOL` | MCP و Tool Registry: چرخه‌ی عمر MCP، registry، Execution Service | 13 |
| `EVT` | Event Store و Streaming: رویداد پایدار، SSE، replay (پیش‌کشیده‌شده) | 6 |
| `JOB` | Durable Jobs: state machine، lease، recovery، reconciliation | 9 |
| `CHAT` | Chat، Harness و Streaming: بسته‌های CH-01…CH-12 | 12 |
| `MDL` | Model Studio: adapter، planner، profile، telemetry | 12 |
| `CTX` | Context و Knowledge: VPC، retrieval، compaction، memory | 10 |
| `AGT` | Agent و Subagent: plan، subagent، ویرایش و verification | 5 |
| `UI` | Workbench UI: frontend، design system، E2E | 8 |
| `QA` | کیفیت و آزمون: CI، contract، امنیت، عملکرد | 5 |
| `OPS` | عملیات و پورتابیلیتی: doctor، bootstrap، backup، observability | 7 |
| `REL` | انتشار: لایسنس، installer، release gate | 4 |
| `CE` | Creative & Engineering Ecosystem: Engineering، Blender، Adobe/Video، DCC/Real-time و CAD connectorها | 18 |

## نگاشت شناسه‌های قدیمی

| Legacy ID | New task IDs |
|---|---|
| CE-0 | `MNA-TOOL-009`, `MNA-CE-000` |
| CE-1 | `MNA-CE-001`, `MNA-CE-007`, `MNA-CE-008`, `MNA-CE-009` |
| CE-2 | `MNA-CE-002` |
| CE-3 | `MNA-CE-003`, `MNA-CE-014`, `MNA-CE-015`, `MNA-CE-016` |
| CE-4 | `MNA-CE-004`, `MNA-CE-010`, `MNA-CE-011`, `MNA-CE-012`, `MNA-CE-013`, `MNA-CE-017` |
| CE-5 | `MNA-CE-005` |
| CE-6 | `MNA-CE-006` |
| CH-01 | `MNA-CHAT-001` |
| CH-02 | `MNA-CHAT-002` |
| CH-03 | `MNA-CHAT-003` |
| CH-04 | `MNA-CHAT-004` |
| CH-05 | `MNA-CHAT-005` |
| CH-06 | `MNA-CHAT-006`, `MNA-UI-007` |
| CH-07 | `MNA-EVT-001`, `MNA-JOB-009`, `MNA-CHAT-007` |
| CH-08 | `MNA-EVT-002`, `MNA-EVT-003`, `MNA-EVT-004`, `MNA-CHAT-008` |
| CH-09 | `MNA-CHAT-009` |
| CH-10 | `MNA-EVT-006`, `MNA-CHAT-010` |
| CH-11 | `MNA-CHAT-011` |
| CH-12 | `MNA-CHAT-012` |
| P0-01 | `MNA-BASE-001`, `MNA-BASE-002`, `MNA-BASE-003` |
| P0-02 | `MNA-BASE-004` |
| P0-03 | `MNA-BASE-006` |
| P0-04 | `MNA-TOOL-001`, `MNA-TOOL-002` |
| P0-05 | `MNA-TOOL-003`, `MNA-TOOL-004` |
| P0-06 | `MNA-BASE-007` |

## تسک‌ها به تفکیک Epic

### BASE — Baseline و کنترل تغییر

| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |
|---|---|---|---|---|---|---|---|---|
| `MNA-BASE-001` | ثبت baseline تکرارپذیر (Git، نسخه‌ها، listenerها، فضای دیسک، تست‌ها، وضعیت MCPها) | P0 | M | M0 | — | یک اسکریپت واحد گزارش تاریخ‌دار با command و exit code تولید می‌کند؛ هیچ secret در خروجی نیست (تست canary)؛ اجرای دوباره روی همان working tree خروجی معادل می‌دهد. | P0-01 | `REQ-QA-01`, `REQ-ARC-05` |
| `MNA-BASE-002` | backup و restore واقعی داده‌ها (SQLite Online Backup، manifest و checksum) | P0 | M | M0 | `MNA-BASE-001` | restore روی مسیر موقت انجام و checksum مقایسه می‌شود؛ هیچ کپی مستقیم DB زنده در کد یا اسکریپت وجود ندارد؛ زمان و schema version در manifest ثبت می‌شود. | P0-01 | `REQ-OPS-02` |
| `MNA-BASE-003` | اجرای مجدد تست‌ها و ثبت baseline واقعی (جایگزین عدد «12 تست») | P0 | S | M0 | `MNA-BASE-001` | خروجی تست و compileall با command و exit code در evidence ذخیره شده؛ تعداد واقعی تست‌ها ثبت و ROADMAP اصلاح شده است. | P0-01 | `REQ-QA-01` |
| `MNA-BASE-004` | هم‌ترازی پردازه‌ی API با source و launcher قطعی (venv) | P0 | M | M1 | `MNA-BASE-001`, `MNA-BASE-002` | علت mismatch نسخه (0.1.0 در برابر 0.2.0) مستند است؛ launcher از interpreter مشخص venv استفاده می‌کند؛ restart فقط پردازه‌ی API را عوض می‌کند و runtime مدل سالم می‌ماند؛ startup دوباره MCP manager تکراری نمی‌سازد. | P0-02 | `REQ-ARC-05` |
| `MNA-BASE-005` | build/version stamp در `GET /api/v1/system/info` و هشدار mismatch در UI | P0 | S | M1 | `MNA-BASE-004`, `MNA-ARC-001` | پاسخ شامل version، commit، زمان build، نسخه‌ی Python و schema version است؛ UI در صورت ناهمخوانی نسخه‌ی UI و API هشدار می‌دهد؛ تست خودکار آن را پوشش می‌دهد. | جدید | `REQ-ARC-05` |
| `MNA-BASE-006` | smoke کامل Qwen: پاسخ غیرخالی، usage، timings و finish_reason | P0 | S | M1 | `MNA-BASE-004` | model id از `/v1/models` خوانده و با نام داخلی MNA reconcile می‌شود؛ پاسخ خالی شکست حساب می‌شود؛ مدل unload یا reload نمی‌شود؛ نتایج در evidence ثبت می‌شود. | P0-03 | `REQ-QA-01`, `REQ-CHAT-01` |
| `MNA-BASE-007` | sanity کامل API/UI و asset versioning | P1 | S | M1 | `MNA-BASE-004` | root UI، health، system، models، runtime status، tools و sessions تست می‌شوند؛ hard reload نسخه‌ی جدید asset را می‌گیرد؛ خطای مدل و MCP بدون پنهان‌کاری در UI دیده می‌شود. | P0-06 | `REQ-UI-02`, `REQ-QA-01` |

### DOC — مستندات و حاکمیت

| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |
|---|---|---|---|---|---|---|---|---|
| `MNA-DOC-001` | پذیرش استاندارد مستندات و CI (lint متادیتا، لینک‌ها، شناسه‌ها، Mermaid) | P0 | M | M0 | — | pipeline روی هر PR اجرا می‌شود و روی مجموعه‌ی فعلی سبز است؛ front matter ناقص، لینک شکسته یا ارجاع REQ/Task ناموجود merge را مسدود می‌کند. | جدید | `REQ-DOC-01` |
| `MNA-DOC-002` | `.gitattributes` و `.editorconfig` و نرمال‌سازی پایان خط به LF | P0 | XS | M0 | — | `git ls-files --eol` هیچ فایل markdown با CRLF نشان نمی‌دهد؛ ویرایشگر و Git هر دو قاعده را اعمال می‌کنند. | جدید | `REQ-DOC-01` |
| `MNA-DOC-003` | ماتریس ردیابی خودکار نیازمندی ← تسک ← تست | P1 | S | M0 | `MNA-DOC-001` | `tools/docs/validate_docs.py --trace` گزارش پوشش می‌سازد؛ نیازمندی Must بدون تسک شکست CI است. | جدید | `REQ-DOC-01`, `REQ-QA-01` |
| `MNA-DOC-004` | نهایی‌سازی ADR-005…ADR-010 (Accepted/Rejected) توسط owner | P0 | S | M0 | — | هر ADR وضعیت نهایی، تاریخ و deciders دارد؛ `ADR-INDEX.md` به‌روز است؛ ADRهای رد‌شده دلیل ثبت‌شده دارند. | جدید | `REQ-DOC-01` |
| `MNA-DOC-005` | ثبت تصمیم‌های باز OD-001…OD-012 با owner، گزینه و تاریخ | P0 | S | M0 | — | هر تصمیم باز owner، گزینه‌ها، توصیه، milestone سررسید و وضعیت دارد؛ تصمیم‌های بسته به ADR لینک می‌شوند. | EXECUTION-PLAN §23 | `REQ-DOC-01` |
| `MNA-DOC-006` | سایت مستندات (MkDocs/Docusaurus) با Mermaid و پشتیبانی RTL | P2 | M | M6 | `MNA-DOC-001` | سایت از همان markdown ساخته می‌شود؛ نمودارها و جدول‌های فارسی درست رندر می‌شوند؛ build در CI اجرا می‌شود. | جدید | `REQ-DOC-01` |
| `MNA-DOC-007` | راستی‌آزمایی ادعاهای خارجی (DeepSeek و…) با تاریخ بازیابی | P2 | S | M3 | — | هر عدد خارجی منبع، تاریخ بازیابی و وضعیت verified/unverified دارد؛ بخش §6 به سند research منتقل یا با این متادیتا به‌روز می‌شود. | PRODUCT-EXECUTION-SPEC §6 | `REQ-DOC-01` |
| `MNA-DOC-008` | یکپارچه‌سازی وضعیت: چک‌باکس‌های ROADMAP/EXECUTION-PLAN فقط ارجاع به شناسه‌ی MNA | P1 | S | M1 | `MNA-DOC-003` | وضعیت هر تسک فقط در BACKLOG/Issue tracker تغییر می‌کند؛ چک‌باکس‌های قدیمی حذف یا به شناسه ارجاع می‌دهند؛ CI ناسازگاری را می‌گیرد. | جدید | `REQ-DOC-01` |
| `MNA-DOC-009` | ماتریس parity (LM Studio / OpenCode) با نسخه‌ی مرجع pin‌شده | P2 | M | M5 | — | هر ردیف ماتریس قابلیت، نسخه‌ی محصول مرجع، وضعیت maturity و evidence دارد؛ عبارت «parity» فقط برای ردیف‌های verified مجاز است. | PRODUCT-EXECUTION-SPEC §3–4 | `REQ-DOC-01` |
| `MNA-DOC-010` | شکستن اسناد حجیم (EXECUTION-PLAN، PRODUCT-EXECUTION-SPEC) به اسناد هم‌راستا با epicها + stub ریدایرکت | P2 | M | M6 | `MNA-DOC-008` | هر سند جدید کمتر از حدود ۲۵ هزار کلمه است؛ لینک‌های قدیمی (README و غیره) با stub یا تغییر مسیر سالم می‌مانند؛ link-check سبز است. | جدید | `REQ-DOC-01` |

### ARC — معماری، API و persistence

| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |
|---|---|---|---|---|---|---|---|---|
| `MNA-ARC-001` | routerهای نسخه‌دار `/api/v1` و routeهای legacy با سیگنال deprecation | P0 | M | M1 | `MNA-BASE-004` | همه‌ی endpointهای جدید زیر `/api/v1` هستند؛ routeهای legacy هدر Deprecation/Sunset/Link برمی‌گردانند؛ UI جدید فقط از `/api/v1` استفاده می‌کند. | ROADMAP Phase 0 | `REQ-ARC-01` |
| `MNA-ARC-002` | مدل خطای typed (RFC 9457) و نگاشت خطاهای runtime/MCP/policy | P0 | M | M1 | `MNA-ARC-001` | همه‌ی خطاها `application/problem+json` با `code` پایدار و `trace_id` هستند؛ فهرست codeها در API-CONTRACT با تست قرارداد هم‌خوان است. | ROADMAP Phase 0 | `REQ-ARC-02` |
| `MNA-ARC-003` | فهرست‌برداری routeهای legacy و snapshot OpenAPI با تشخیص تغییر شکننده در CI | P1 | S | M1 | `MNA-ARC-001` | جدول نگاشت legacy→v1 در API-CONTRACT کامل می‌شود؛ `openapi.json` در Git است و diff شکننده در CI شکست می‌دهد. | جدید | `REQ-ARC-01` |
| `MNA-ARC-004` | تطبیق ERD منطقی (DATA-MODEL) با schema واقعی SQLite v1 | P1 | S | M2 | — | ERD از DB واقعی تولید و با سند مقایسه می‌شود؛ هر اختلاف یا در سند یا در کد اصلاح و در گزارش ثبت می‌شود. | جدید | `REQ-ARC-03` |
| `MNA-ARC-005` | بررسی خودکار مرزهای import (import-linter) در CI | P1 | S | M1 | — | قرارداد independence/layers در CI اجرا می‌شود؛ نقض عمدی یک مرز در PR آزمایشی شکست می‌دهد. | ROADMAP Phase 0 | `REQ-ARC-04`, `NFR-MAINT-01` |
| `MNA-ARC-006` | چارچوب migration (forward/rollback، backup پیش از migrate، تست) | P0 | M | M2 | `MNA-BASE-002` | هر migration تست upgrade و rollback دارد؛ پیش از migrate backup خودکار گرفته می‌شود؛ شکست در میانه DB را در حالت سازگار رها می‌کند. | ROADMAP Phase 0 | `REQ-ARC-03` |
| `MNA-ARC-007` | لایه‌ی repository و transaction boundary (Unit of Work) با تست قرارداد | P0 | L | M2 | `MNA-ARC-006` | هیچ API نوشتنی خارج از Unit of Work نیست (بررسی خودکار)؛ تست قرارداد روی SQLite می‌گذرد و رابط برای PostgreSQL آینده تغییر نمی‌کند. | ROADMAP Phase 2 | `REQ-ARC-03` |
| `MNA-ARC-008` | import idempotent داده‌ی JSON (session/config) به SQLite با گزارش reconciliation | P1 | M | M2 | `MNA-ARC-007`, `MNA-BASE-002` | اجرای دوباره import نتیجه‌ی تکراری نمی‌سازد؛ گزارش تعداد خوانده/نوشته/ردشده تهیه می‌شود؛ هیچ داده‌ای بی‌صدا حذف نمی‌شود. | EXECUTION-PLAN §8.1 | `REQ-ARC-03` |
| `MNA-ARC-009` | Artifact Store (content-addressed، hash، retention، مسیر قابل تنظیم) | P0 | M | M2 | `MNA-ARC-007`, `MNA-OPS-007` | blobها با SHA-256 ذخیره و از DB ارجاع می‌شوند؛ retention قابل پیکربندی است؛ مسیر ذخیره روی data root است و فضای آزاد پیش از نوشتن بررسی می‌شود. | EXECUTION-PLAN §8.2 | `REQ-CTX-08`, `REQ-OPS-01` |

### SEC — امنیت

| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |
|---|---|---|---|---|---|---|---|---|
| `MNA-SEC-001` | اعتبارسنجی Host/Origin و محافظت CSRF و DNS-rebinding | P0 | M | M1 | `MNA-ARC-001` | درخواست با Host یا Origin غیرمجاز رد می‌شود؛ تست rebinding شبیه‌سازی‌شده شکست می‌خورد؛ درخواست مجاز UI بدون تغییر کار می‌کند. | جدید | `REQ-SEC-02` |
| `MNA-SEC-002` | احراز هویت محلی و امتناع از bind غیر-loopback بدون auth | P0 | M | M1 | `MNA-ARC-001` | bind به 0.0.0.0 بدون auth فعال شروع نمی‌شود؛ token در مسیر امن و با ACL محدود ذخیره می‌شود؛ تست انکار دسترسی بدون token سبز است. | جدید | `REQ-SEC-01` |
| `MNA-SEC-003` | جایگزینی auto-approval مبتنی بر annotation با allowlist مهرشده (server + tool + schema hash) | P0 | M | M1 | `MNA-TOOL-006` | ابزاری که فقط annotation read-only دارد بدون ورود به allowlist خودکار اجرا نمی‌شود؛ تغییر schema یا نسخه‌ی server مجوز را باطل می‌کند؛ تست «rug-pull» (تغییر schema پس از تأیید) می‌گذرد. | SECURITY.md | `REQ-SEC-04` |
| `MNA-SEC-004` | pipeline redaction برای API، log، event، prompt و diagnostic + تست canary | P0 | M | M1 | — | secret canary در همه‌ی خروجی‌ها جست‌وجو می‌شود و صفر مورد پیدا می‌شود؛ قاعده‌ی redaction یک‌جا تعریف شده است نه پراکنده. | PLATFORM §13 | `REQ-SEC-05`, `NFR-SEC-01` |
| `MNA-SEC-005` | محدودسازی مسیر workspace (canonicalization، traversal، symlink escape) | P0 | M | M1 | — | تست‌های `..`، symlink، junction ویندوز، مسیر UNC و نام‌های رزرو شکست می‌خورند؛ تنها ریشه‌های مجاز قابل دسترس‌اند. | PLATFORM §13 | `REQ-SEC-06` |
| `MNA-SEC-006` | کنترل prompt-injection: برچسب داده‌ی نامطمئن و ثبات policy | P1 | M | M2 | `MNA-SEC-007` | متن داخل tool output یا فایل که دستور می‌دهد نمی‌تواند policy یا approval را تغییر دهد؛ مجموعه‌ی تست injection در CI اجرا می‌شود. | CHAT-STREAMING §8 | `REQ-SEC-07` |
| `MNA-SEC-007` | approval پایدار bind‌شده به hash آرگومان (single-use، expiry، SQLite) | P0 | M | M2 | `MNA-ARC-007`, `MNA-EVT-001` | approval با hash کانونی (RFC 8785) ذخیره می‌شود؛ تغییر آرگومان، انقضا یا مصرف قبلی آن را باطل می‌کند؛ restart وضعیت pending را حفظ می‌کند. | EXECUTION-PLAN §6.5 | `REQ-SEC-03` |
| `MNA-SEC-008` | audit log append-only با زنجیره‌ی hash (tamper-evident) | P1 | M | M3 | `MNA-EVT-001` | ویرایش یا حذف رکورد میانی در verify شناسایی می‌شود؛ تغییر policy، approval، نصب extension و lifecycle runtime ثبت می‌شود. | SECURITY.md | `REQ-SEC-08` |
| `MNA-SEC-009` | بازبینی و sign-off مدل تهدید (STRIDE) و فهرست residual risk | P0 | S | M1 | — | THREAT-MODEL توسط owner بازبینی و امضا شده؛ هر تهدید High به یک تسک یا ریسک پذیرفته‌شده لینک است. | جدید | `REQ-SEC-01`, `REQ-SEC-07` |
| `MNA-SEC-010` | اسکن وابستگی/لایسنس و تولید SBOM در CI | P1 | S | M3 | `MNA-QA-001` | هر build یک SBOM و گزارش آسیب‌پذیری/لایسنس تولید می‌کند؛ یافته‌ی Critical build را مسدود می‌کند. | PRODUCT §10.2 | `REQ-SEC-09` |
| `MNA-SEC-011` | spike: ایزولاسیون سطح OS برای اجرای ابزار (Job Object/restricted token/WSL/container) | P2 | M | M5 | `MNA-TOOL-008` | گزارش مقایسه‌ی گزینه‌ها با PoC برای دست‌کم یکی و ADR جدید؛ محدودیت‌های هر گزینه روی ویندوز ثبت شده است. | SECURITY.md | `REQ-SEC-10` |

### TOOL — MCP و Tool Registry

| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |
|---|---|---|---|---|---|---|---|---|
| `MNA-TOOL-001` | round-trip واقعی Agent ← PowerShell MCP (`get_powershell_info`) | P0 | S | M1 | `MNA-BASE-006` | transcript شامل tool call و tool result است؛ خروجی در UI دیده می‌شود؛ شواهد ثبت شده است. | P0-04 | `REQ-TOOL-02` |
| `MNA-TOOL-002` | تست approval: reject، approve فرمان read-only، تغییر آرگومان، expiry | P0 | S | M1 | `MNA-TOOL-001` | reject فرمان را اجرا نمی‌کند؛ approve فقط فرمان بی‌خطر را با stdout و exit code ثبت می‌کند؛ تغییر آرگومان approval را باطل می‌کند؛ هیچ فرمان مخرب اجرا نمی‌شود. | P0-04 | `REQ-SEC-03` |
| `MNA-TOOL-003` | عیب‌یابی desktop-commander و resolution نسخه‌ی npx/node در ویندوز | P0 | S | M1 | `MNA-BASE-001` | stderr و علت خروج استخراج و در گزارش ثبت شده؛ سرور یا سالم می‌شود یا وضعیت degraded با دلیل دقیق در UI دیده می‌شود. | P0-05 | `REQ-TOOL-01` |
| `MNA-TOOL-004` | تشخیص MCP تکراری/orphan و supervisor | P1 | S | M1 | `MNA-TOOL-003` | start دوباره یا restart API پردازه‌ی orphan نمی‌سازد؛ تشخیص و پاک‌سازی ایمن آزموده شده است. | P0-05 | `REQ-TOOL-01` |
| `MNA-TOOL-005` | چرخه‌ی عمر MCP: initialize timeout، health، retry محدود، stderr tail در UI | P1 | M | M1 | `MNA-TOOL-003` | هر MCP یکی از حالت‌های connecting/connected/degraded/failed را با دلیل نشان می‌دهد؛ retry سقف دارد؛ reconnect شمارش می‌شود. | EXECUTION-PLAN §6.3 | `REQ-TOOL-01` |
| `MNA-TOOL-006` | Tool Registry با اعتبارسنجی schema و hash نسخه‌ی schema | P0 | M | M1 | — | آرگومان نامعتبر پیش از اجرا رد می‌شود؛ هر ابزار با server identity و schema hash ثبت می‌شود؛ تغییر hash رویداد و هشدار می‌سازد. | جدید | `REQ-TOOL-02` |
| `MNA-TOOL-007` | سیاست دسترسی ترمینال و ابزار (scopeهای read/write/process/network/browser/admin) | P1 | M | M2 | `MNA-SEC-007`, `MNA-TOOL-006` | هر scope مستقل قابل پیکربندی است؛ حالت‌های read-only ابزار نوشتنی را advertise نمی‌کنند؛ تست matrix سبز است. | EXECUTION-PLAN §6.2 | `REQ-TOOL-03` |
| `MNA-TOOL-008` | Execution Service: سقف زمان/خروجی، kill درخت پردازه، receipt | P1 | L | M3 | `MNA-JOB-005`, `MNA-ARC-009` | timeout، سقف خروجی و پایان درخت پردازه آزموده شده؛ هر اجرا receipt با session/job/approval/trace دارد؛ خروجی حجیم به artifact می‌رود. | PLATFORM §6 | `REQ-TOOL-03`, `NFR-OBS-01` |
| `MNA-TOOL-009` | Tool Broker: انتخاب task-aware و بارگذاری lazy schema | P2 | M | M4 | `MNA-TOOL-006`, `MNA-CTX-002` | تعداد schema ارسالی به مدل در هر گام با مجموعه‌ی لازم محدود است؛ مصرف توکن ابزارها اندازه‌گیری و گزارش می‌شود. | CE-0 | `REQ-TOOL-04` |
| `MNA-TOOL-011` | Windows PowerShell execution adapter با policy، process supervision و output caps | P0 | M | M2 | `MNA-TOOL-007`, `MNA-JOB-005`, `MNA-BASE-006` | فرمان در workspace مجاز با approval دقیق اجرا می‌شود؛ stdout/stderr/exit code، duration و process tree ثبت می‌شوند؛ timeout و output cap آزموده می‌شوند. | EXECUTION-PLAN §6، §10 | `REQ-TOOL-05` |
| `MNA-TOOL-012` | Git read-only status/diff adapter برای project workspace | P0 | M | M2 | `MNA-TOOL-010`, `MNA-TOOL-007` | status، diff و branch metadata برای repo scope درست خوانده می‌شود؛ path escape رد می‌شود؛ اجرای read-only هیچ index/worktree را تغییر نمی‌دهد. | EXECUTION-PLAN §10 | `REQ-TOOL-05` |
| `MNA-TOOL-013` | Build/test runner با allowlisted commands و durable receipts | P0 | M | M2 | `MNA-TOOL-011`, `MNA-TOOL-012`, `MNA-JOB-005` | فرمان‌های build/test پیکربندی‌شده در workspace اجرا می‌شوند؛ timeout، process tree، output cap، exit code و artifact evidence ثبت می‌شوند. | EXECUTION-PLAN §10 | `REQ-TOOL-05` |
| `MNA-TOOL-010` | Filesystem adapter با workspace scope و canonical path validation | P0 | M | M2 | `MNA-TOOL-006`, `MNA-TOOL-007`, `MNA-JOB-005` | فقط ریشه‌های مجاز workspace قابل read/write هستند؛ traversal، symlink/junction escape و مسیر خارج workspace رد می‌شود؛ هر write دارای approval، receipt و artifact evidence است. | EXECUTION-PLAN §6، §10 | `REQ-TOOL-05` |

### EVT — Event Store و Streaming

| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |
|---|---|---|---|---|---|---|---|---|
| `MNA-EVT-001` | Event Store و append اتمیک (تغییر state + event در یک transaction) با sequence یکنواخت | P0 | L | M2 | `MNA-ARC-007` | تست crash-after-commit هیچ eventی را گم نمی‌کند؛ sequence بدون حفره و یکنواخت است؛ `synchronous=FULL` در پیکربندی DB اعمال و آزموده شده است. | CH-07 | `REQ-JOB-02`, `NFR-REL-02` |
| `MNA-EVT-002` | endpoint ‏SSE با Last-Event-ID، heartbeat و صف محدود | P0 | M | M2 | `MNA-EVT-001`, `MNA-ARC-001` | قطع و وصل شبکه بدون گم‌شدن event؛ مصرف کننده‌ی کند حافظه‌ی نامحدود نمی‌گیرد؛ درخواست پیش از retention پاسخ `410` با راه‌حل می‌گیرد. | CH-08 | `REQ-JOB-06` |
| `MNA-EVT-003` | اعتبارسنجی envelope با JSON Schema، نسخه‌بندی و catalog رویدادها | P0 | S | M2 | `MNA-EVT-001` | هر event پیش از persist با `event-envelope.v1.schema.json` اعتبارسنجی می‌شود؛ catalog در API-CONTRACT با تست هم‌خوان است. | CH-08 | `REQ-JOB-02` |
| `MNA-EVT-004` | کلاینت EventSource در UI (dedupe با event_id، reconnect، مدیریت gap) | P0 | M | M2 | `MNA-EVT-002` | refresh مرورگر و قطع شبکه turn را از دست نمی‌دهد؛ eventهای تکراری یک بار رندر می‌شوند؛ ترتیب sequence حفظ می‌شود. | CH-08 | `REQ-JOB-06`, `REQ-CHAT-04` |
| `MNA-EVT-005` | سیاست retention و export رویداد | P1 | S | M3 | `MNA-EVT-001` | retention قابل پیکربندی است؛ export قابل حسابرسی و redacted است؛ حذف رویداد audit ممنوع است. | CHAT-STREAMING §4.4 | `NFR-SCAL-01`, `REQ-OPS-06` |
| `MNA-EVT-006` | انتقال payload حجیم (stdout/stderr) به Artifact Store با offset | P1 | M | M3 | `MNA-EVT-001`, `MNA-ARC-009` | payload بزرگ‌تر از آستانه فقط به‌صورت preview و offset در stream می‌آید؛ بازیابی کامل از artifact ممکن است. | CH-10 | `REQ-CTX-08`, `NFR-SCAL-01` |

### JOB — Durable Jobs

| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |
|---|---|---|---|---|---|---|---|---|
| `MNA-JOB-001` | پیاده‌سازی state machine از جدول STATE-MACHINES + تست انطباق خودکار | P0 | M | M2 | `MNA-EVT-001` | جدول transition به‌صورت داده در کد است؛ تست property-based همه‌ی transitionهای مجاز و غیرمجاز را می‌سنجد؛ transition نامعتبر `job.invalid_transition` برمی‌گرداند. | EXECUTION-PLAN §8.3 | `REQ-JOB-01` |
| `MNA-JOB-002` | ایجاد job پایدار و claim worker با lease | P0 | M | M2 | `MNA-JOB-001` | در هر لحظه حداکثر یک lease فعال برای هر job (قید یکتایی DB)؛ claim همزمان دو worker فقط یکی را موفق می‌کند. | ROADMAP Phase 2 | `REQ-JOB-01` |
| `MNA-JOB-003` | heartbeat و reaper انقضای lease ← RECOVERABLE | P0 | M | M2 | `MNA-JOB-002` | قطع heartbeat پس از TTL job را RECOVERABLE می‌کند؛ worker زنده هرگز اشتباهاً reap نمی‌شود (تست ساعت جعلی). | ROADMAP Phase 2 | `REQ-JOB-03` |
| `MNA-JOB-004` | pause/resume/cancel در مرز امن | P0 | M | M2 | `MNA-JOB-002` | pause فقط در مرز گام اثر می‌کند؛ cancel ابزار فعال را طبق semantics خودش متوقف و وضعیت نهایی را ثبت می‌کند؛ قطع مرورگر job را متوقف نمی‌کند. | ROADMAP Phase 2 | `REQ-JOB-05` |
| `MNA-JOB-005` | intent/receipt ابزار، idempotency key و reconciliation | P0 | L | M2 | `MNA-JOB-002`, `MNA-SEC-007` | intent پیش از اثر جانبی و receipt پس از آن ذخیره می‌شود؛ پس از crash نتیجه‌ی نامعلوم قبل از retry reconcile می‌شود؛ عملیات non-idempotent هرگز کورکورانه تکرار نمی‌شود. | ROADMAP Phase 2 | `REQ-JOB-04`, `REQ-SEC-03` |
| `MNA-JOB-006` | checkpoint و recovery پس از restart (سناریوی DoD فاز ۲ به‌صورت E2E) | P0 | L | M2 | `MNA-JOB-003`, `MNA-JOB-005` | سناریو: اجرای task، بستن مرورگر، restart پردازه‌ی web، reconnect با job id و ادامه بدون از دست رفتن اقدام‌های انجام‌شده و بدون تکرار اثر جانبی نامعلوم. | ROADMAP Phase 2 DoD | `REQ-JOB-03`, `NFR-REL-01` |
| `MNA-JOB-007` | سقف همزمانی و admission control وابسته به منابع | P1 | M | M3 | `MNA-JOB-002`, `MNA-MDL-011` | job بیش از سقف در QUEUED می‌ماند؛ کمبود headroom منابع admission را با دلیل رد می‌کند. | ROADMAP Phase 2 | `REQ-JOB-07`, `NFR-RES-01` |
| `MNA-JOB-008` | تست تزریق خطا (kill در هر transition و بین intent و receipt) | P1 | M | M3 | `MNA-JOB-006` | 100٪ سناریوهای تزریق‌شده به حالت recoverable می‌رسند و بدون اثر جانبی تکراری ادامه می‌دهند؛ گزارش در evidence ثبت می‌شود. | جدید | `NFR-REL-01`, `NFR-REL-02` |
| `MNA-JOB-009` | idempotency key برای submit تکراری turn/job | P1 | S | M2 | `MNA-JOB-002` | ارسال تکراری با همان کلید همان turn_id را برمی‌گرداند و job دوم نمی‌سازد. | CH-07 | `REQ-JOB-08` |

### CHAT — Chat، Harness و Streaming

| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |
|---|---|---|---|---|---|---|---|---|
| `MNA-CHAT-001` | انتخاب مدل/runtime در هر session و ثبت در transcript (CH-01) | P0 | M | M2 | `MNA-ARC-007` | در M2، مدل‌های قابل استفاده از Model Catalog/Runtime API کشف می‌شوند؛ هر session دارای model_id و runtime_id پایدار است؛ انتخاب مدل نامعتبر submit را متوقف می‌کند؛ تغییر مدل event ثبت می‌کند؛ آزمون E2E با Qwen فعال و یک runtime fixture انجام می‌شود. | CH-01 | `REQ-CHAT-01` |
| `MNA-CHAT-002` | کنترل‌های generation وابسته به capability (Effort/Thinking/sampling) (CH-02) | P0 | M | M2 | `MNA-CHAT-001` | در M2، UI فقط capabilityهای واقعی مدل/runtime را ارائه می‌کند؛ برای Qwen و runtime fixture تست قرارداد دارد؛ Effort/Thinking در صورت پشتیبانی مقدار min/max/default واقعی دارد و در غیر این صورت unsupported را واضح نشان می‌دهد؛ requested/effective در trace ذخیره می‌شود. | CH-02 | `REQ-CHAT-06` |
| `MNA-CHAT-003` | Chat Playground: stop/regenerate/edit/continue، prompt preview، fork/export (CH-03) | P1 | L | M5 | `MNA-CHAT-008`, `MNA-CHAT-009` | همه‌ی کنترل‌ها با مدل واقعی E2E آزموده شده‌اند؛ stop فقط request را لغو می‌کند. | CH-03 | `REQ-CHAT-02` |
| `MNA-CHAT-004` | حالت‌های Harness (Chat/Ask/Plan/Build/Debug/Review) متصل به policy (CH-04) | P1 | M | M5 | `MNA-TOOL-007`, `MNA-CHAT-007` | حالت read-only ابزار نوشتنی را به مدل نشان نمی‌دهد و اجرا نمی‌کند؛ تست matrix حالت×ابزار سبز است. | CH-04 | `REQ-CHAT-08` |
| `MNA-CHAT-005` | چرخه‌ی اجرای harness: resolve→plan→context→infer→parse→policy→approval→execute→reconcile→verify→persist (CH-05) | P0 | L | M2 | `MNA-CHAT-007`, `MNA-JOB-005` | هر گام trace id، status و duration دارد؛ timeout نتیجه‌ی مبهم را unknown/reconcilable می‌کند؛ cancel مستقل از پردازه‌ی مدل است. | CH-05 | `REQ-CHAT-03`, `NFR-OBS-01` |
| `MNA-CHAT-006` | بازبینی UI چت و Workbench، تفکیک Playground از Workbench (CH-06) | P1 | M | M5 | `MNA-UI-003` | screenshot test در 1920×1080 و viewportهای کوچک‌تر؛ هیچ تنظیم مهمی فقط در JSON نیست؛ حالت‌های offline/loading/unsupported/approval/error دیده می‌شوند. | CH-06 | `REQ-UI-01`, `REQ-UI-02` |
| `MNA-CHAT-007` | TurnCoordinator مبتنی بر state machine به‌جای حلقه‌ی بازگشتی `AgentService` (CH-07) | P0 | L | M2 | `MNA-JOB-002`, `MNA-EVT-001` | turn تا stop condition یا approval ادامه می‌یابد؛ هر transition در Event Store ثبت می‌شود؛ cancel/pause/timeout مستقل از اتصال مرورگرند؛ سقف گام و زمان اعمال می‌شود. | CH-07 | `REQ-AGT-01`, `REQ-CHAT-03`, `REQ-JOB-01` |
| `MNA-CHAT-008` | API turn: POST←202 با events_url، SSE، cancel (CH-08) | P0 | M | M2 | `MNA-CHAT-007`, `MNA-EVT-002` | POST فوراً turn_id/job_id/events_url می‌دهد؛ cancel به request مدل وصل است و runtime را نمی‌کشد؛ `/api/chat` فقط تا مهاجرت UI می‌ماند. | CH-08 | `REQ-JOB-06`, `REQ-CHAT-02` |
| `MNA-CHAT-009` | stream توکن از llama.cpp و inference metrics (TTFT، prefill، decode rate) (CH-09) | P0 | L | M2 | `MNA-CHAT-008` | deltaها به UI می‌رسند؛ آرگومان‌های ناقص tool-call بدون اجرای زودهنگام buffer و validate می‌شوند؛ metric ناموجود null است نه صفر. | CH-09 | `REQ-CHAT-02`, `REQ-MDL-08` |
| `MNA-CHAT-010` | Activity Timeline و progress summary امن (CH-10) | P0 | L | M2 | `MNA-CHAT-008`, `MNA-EVT-004` | هر tool request، approval، stdout/stderr، exit code و result گروه trace جدا دارد؛ chain-of-thought خام، promptهای داخلی و secret در هیچ خروجی دیده نمی‌شود (تست). | CH-10 | `REQ-CHAT-04`, `REQ-CHAT-05` |
| `MNA-CHAT-011` | lifecycle load مدل و وضعیت runtime (CH-11) | P1 | M | M2 | `MNA-BASE-006`, `MNA-CHAT-007` | در M2، وضعیت runtime موجود از process log و health واقعی منتشر می‌شود؛ درصد فقط در صورت ارائه engine نمایش داده می‌شود؛ سلامت API و مدل مستقل است؛ کنترل‌پلین مدل فعال را با restart API خاموش نمی‌کند. | CH-11 | `REQ-CHAT-07`, `REQ-MDL-10` |
| `MNA-CHAT-012` | ماتریس تست و release gate چت (CH-12) | P0 | M | M2 | `MNA-CHAT-010`, `MNA-JOB-006` | حداقل دو چرخه‌ی مدل→ابزار→نتیجه→مدل E2E؛ قطع شبکه و reconnect با Last-Event-ID؛ refresh مرورگر job را از دست نمی‌دهد؛ stop مدل را لغو می‌کند نه runtime را. | CH-12 | `REQ-CHAT-03`, `REQ-QA-01` |

### MDL — Model Studio

| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |
|---|---|---|---|---|---|---|---|---|
| `MNA-MDL-001` | رابط Runtime Adapter + پیاده‌سازی llama.cpp + کیت تست قرارداد | P0 | L | M3 | `MNA-ARC-002` | رابط قابلیت‌ها، اعتبارسنجی load، load/unload، effective config و health را پوشش می‌دهد؛ کیت قرارداد روی llama.cpp و یک adapter ساختگی می‌گذرد. | ROADMAP Phase 1 | `REQ-MDL-04`, `REQ-QA-02` |
| `MNA-MDL-002` | اعتبارسنجی metadata GGUF روی معماری‌ها و نسخه‌های مختلف (fixture) | P1 | M | M3 | — | مجموعه‌ی fixture چند معماری؛ metadata ناقص «unknown» می‌شود؛ ورودی مخرب/بسیار بزرگ با سقف اندازه رد می‌شود. | ROADMAP Phase 1 | `REQ-MDL-02` |
| `MNA-MDL-003` | Model Catalog: کامل‌بودن shard، checksum و رکورد پایدار | P1 | M | M3 | `MNA-MDL-002` | shard ناقص، تکراری یا غیرقابل‌دسترس گزارش می‌شود؛ checksum ثبت و بازبینی می‌شود؛ اسکن وزن مدل را بارگذاری نمی‌کند. | EXECUTION-PLAN §3 | `REQ-MDL-01` |
| `MNA-MDL-004` | Resource Planner با confidence band و کالیبراسیون در برابر مصرف واقعی | P1 | L | M3 | `MNA-MDL-002`, `MNA-MDL-011` | هر عدد منبع و confidence دارد؛ خطای تخمین در برابر مصرف واقعی اندازه‌گیری و نمایش داده می‌شود؛ هیچ کنترل «درصد SSD» وجود ندارد. | ROADMAP Phase 1 | `REQ-MDL-05` |
| `MNA-MDL-005` | مدل پاسخ setting-resolution (applied/accepted/capped/unsupported/ignored/failed) | P0 | M | M3 | `MNA-MDL-001` | هر تنظیم درخواستی دقیقاً یک وضعیت و توضیح دارد؛ هیچ تنظیمی بی‌صدا حذف نمی‌شود؛ تست قرارداد adapter آن را می‌سنجد. | ADR-004 | `REQ-MDL-03` |
| `MNA-MDL-006` | UI load wizard (Basic/Performance/Memory/Advanced) مبتنی بر capability | P1 | L | M5 | `MNA-MDL-005`, `MNA-UI-003` | گزینه‌ی ناپشتیبانی‌شده غیرفعال با دلیل نمایش داده می‌شود؛ requested در برابر effective دیده می‌شود. | ROADMAP Phase 1 | `REQ-MDL-04`, `REQ-UI-02` |
| `MNA-MDL-007` | Profileها (global، per-model، per-engine، per-hardware، per-task) | P1 | M | M3 | `MNA-MDL-005` | profile به‌صورت load intent نرمال ذخیره و روی سخت‌افزار جدید دوباره اعتبارسنجی می‌شود. | MODEL-STUDIO §7 | `REQ-MDL-07` |
| `MNA-MDL-008` | Telemetry منابع (RSS، device، pagefile) با «unavailable» صریح | P1 | L | M3 | `MNA-MDL-011` | متریک ناموجود هرگز صفر نمایش داده نمی‌شود؛ RSS پردازه از RAM کل سیستم جدا است. | ROADMAP Phase 1 | `REQ-MDL-08` |
| `MNA-MDL-009` | preflight و rollback load ناموفق با تشخیص typed | P1 | M | M3 | `MNA-MDL-004`, `MNA-MDL-005` | کمبود headroom قبل از launch هشدار/توقف می‌دهد؛ load ناموفق آرگومان یا قید رد‌شده را نام می‌برد و محیط را برمی‌گرداند. | ROADMAP Phase 1 | `REQ-MDL-06`, `NFR-RES-01` |
| `MNA-MDL-010` | adapterهای LM Studio و Ollama | P2 | L | M6 | `MNA-MDL-001` | هر دو adapter کیت قرارداد را می‌گذرانند؛ محدودیت‌های هر engine در ماتریس قابلیت ثبت است. | ROADMAP Phase 1 | `REQ-MDL-09` |
| `MNA-MDL-011` | Hardware Inventory (CPU/RAM/GPU/VRAM/disk) و snapshot منابع | P1 | M | M3 | — | inventory بدون بارگذاری مدل کار می‌کند؛ نبود GPU یا driver باعث خرابی بقیه‌ی Studio نمی‌شود (graceful degradation). | PLATFORM §6 | `REQ-MDL-05` |
| `MNA-MDL-012` | research track: امکان‌سنجی مدل‌های بسیار بزرگ (DeepSeek V4.1 Flash) | P2 | L | M6 | `MNA-MDL-008` | نتیجه به‌صورت viable/experimental/infeasible با benchmark روی سخت‌افزار مشخص ثبت می‌شود؛ تا آن زمان هیچ ادعای پشتیبانی محلی در README/UI نیست. | PRODUCT §6.4 | `REQ-MDL-05` |

### CTX — Context و Knowledge

| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |
|---|---|---|---|---|---|---|---|---|
| `MNA-CTX-001` | registry tokenizer (exact / usage / family / estimate) با برچسب منبع | P0 | L | M4 | `MNA-MDL-001` | هر شمارش برچسب منبع و confidence دارد؛ تخمین هرگز «exact» نمایش داده نمی‌شود؛ خطای تخمین در برابر usage سرور سنجیده می‌شود. | ROADMAP Phase 3 | `REQ-CTX-03` |
| `MNA-CTX-002` | Context Pack builder در مسیر واقعی Agent (با رزرو خروجی و margin) | P0 | L | M4 | `MNA-CTX-001`, `MNA-CHAT-007` | هیچ درخواستی عمداً بیش از بودجه نیست؛ محتوای protected هرگز حذف نمی‌شود و در صورت عدم جا شدن `context.budget_blocked` داده می‌شود؛ جفت tool call/result شکسته نمی‌شود. | ROADMAP Phase 3 | `REQ-CTX-02` |
| `MNA-CTX-003` | project indexer با hash و line range و به‌روزرسانی افزایشی | P1 | L | M4 | `MNA-ARC-009` | تغییر فایل chunkهای وابسته را stale می‌کند؛ خطای parse شمارش می‌شود؛ ایندکس‌کردن فایل‌های حجیم/باینری سقف دارد. | EXECUTION-PLAN §9.2 | `REQ-CTX-04` |
| `MNA-CTX-004` | retrieval ترکیبی (lexical-first) با provenance | P1 | L | M4 | `MNA-CTX-003` | هر evidence مسیر، بازه‌ی خط و hash دارد؛ snippet با فایل فعلی hash-match می‌شود وگرنه مردود است. | EXECUTION-PLAN §9.3 | `REQ-CTX-04` |
| `MNA-CTX-005` | compaction سلسله‌مراتبی با زنجیره‌ی provenance و quality gate | P0 | L | M4 | `MNA-CTX-002`, `MNA-ARC-007` | transcript هرگز حذف نمی‌شود؛ هدف، قیود، approvalهای معلق، مسیر/hash فایل‌های تغییر‌یافته و گام بعدی در تست بقا حفظ می‌شود؛ summary خالی/نامعتبر fail-closed است. | ADR-002 | `REQ-CTX-01`, `REQ-CTX-05` |
| `MNA-CTX-006` | externalization خروجی ابزار و truncation تطبیقی | P1 | M | M4 | `MNA-EVT-006`, `MNA-CTX-002` | prompt فقط preview محدود و ارجاع artifact می‌گیرد؛ بازیابی بخش دقیق به‌درخواست مدل ممکن است. | PLATFORM §7.3 | `REQ-CTX-08` |
| `MNA-CTX-007` | memory planes و memory browser (pin/edit/archive، تناقض‌یابی) | P1 | L | M4 | `MNA-CTX-005` | هر آیتم provenance و lifecycle دارد؛ قید کاربر بر summary مدل اولویت دارد؛ تناقض‌ها علامت می‌خورند. | AGENT-RUNTIME §3 | `REQ-CTX-07` |
| `MNA-CTX-008` | Context inspector در UI (بودجه به تفکیک دسته، اندازه‌ی corpus جدا از پنجره‌ی مدل) | P1 | M | M5 | `MNA-CTX-002`, `MNA-UI-003` | مصرف هر دسته و تاریخچه‌ی compaction دیده می‌شود؛ corpus هرگز «context window» نامیده نمی‌شود. | ROADMAP Phase 3 | `REQ-CTX-06` |
| `MNA-CTX-009` | suite استرس 8K/16K/32K و تست بقای compaction | P0 | L | M4 | `MNA-CTX-005` | جلسه‌ی چندساعته‌ی شبیه‌سازی‌شده روی 8K هرگز از بودجه عبور نمی‌کند؛ نتایج در evidence و regression gate ثبت می‌شود. | ROADMAP Phase 3 DoD | `REQ-CTX-09`, `NFR-CTX-01` |
| `MNA-CTX-010` | مجموعه‌ی ارزیابی retrieval (precision@k و source coverage) | P1 | M | M4 | `MNA-CTX-004` | سنجه‌ها روی مجموعه‌ی ثابت اندازه‌گیری و در هر تغییر retrieval مقایسه می‌شوند. | EXECUTION-PLAN §20 | `REQ-CTX-04` |

### AGT — Agent و Subagent

| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |
|---|---|---|---|---|---|---|---|---|
| `MNA-AGT-001` | مدل plan/task graph با معیار پذیرش و پیشرفت زنده | P1 | M | M5 | `MNA-CHAT-007` | plan ذخیره، قابل ویرایش و به job/steps لینک است؛ UI پیشرفت واقعی (نه ساختگی) نشان می‌دهد. | ROADMAP Phase 4 | `REQ-AGT-02` |
| `MNA-AGT-002` | قرارداد و scheduler زیرعامل‌ها | P1 | L | M5 | `MNA-JOB-006`, `MNA-SEC-007`, `MNA-AGT-001` | زیرعامل نمی‌تواند مجوز خود را ارتقا دهد؛ بودجه‌ی context/زمان/گام اعمال می‌شود؛ والد خروجی را verify می‌کند. | EXECUTION-PLAN §10.3 | `REQ-AGT-03` |
| `MNA-AGT-003` | ویرایش فایل، diff و حلقه‌ی verification (تست/diff پیش از اعلام پایان) | P1 | L | M5 | `MNA-SEC-005`, `MNA-TOOL-008` | پایان task فقط پس از اجرای معیارها و نمایش diff؛ ویرایش خارج از scope رد می‌شود. | EXECUTION-PLAN §10.4 | `REQ-AGT-05` |
| `MNA-AGT-004` | ایزولاسیون ویرایش همزمان (worktree یا مالکیت فایل) | P2 | M | M5 | `MNA-AGT-002` | دو زیرعامل همزمان روی یک فایل تداخل نمی‌سازند؛ تضاد توسط والد حل می‌شود. | AGENT-RUNTIME §9 | `REQ-AGT-04` |
| `MNA-AGT-005` | قواعد ایمنی agent: سقف گام/زمان/بودجه و stop conditionهای قابل پیکربندی | P1 | M | M3 | `MNA-CHAT-007` | رسیدن به هر سقف turn را با دلیل متوقف می‌کند؛ آستانه‌ها پیکربندی‌پذیرند و مقدار پیش‌فرض از baseline می‌آید. | EXECUTION-PLAN §18 | `REQ-AGT-01`, `NFR-RES-01` |

### UI — Workbench UI

| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |
|---|---|---|---|---|---|---|---|---|
| `MNA-UI-001` | تصمیم frontend (ADR-010) و اثبات مفهوم یک پنل زنده با SSE | P0 | S | M1 | — | ADR-010 نهایی؛ PoC یک پنل timeline با EventSource و مهاجرت تدریجی (strangler) اثبات شده است. | EXECUTION-PLAN §23 | `REQ-UI-01` |
| `MNA-UI-002` | design system و baseline دسترس‌پذیری | P1 | L | M5 | `MNA-UI-001` | tokenها، مولفه‌های پایه و راهنمای دسترس‌پذیری مستند؛ بررسی خودکار a11y در CI. | EXECUTION-PLAN §11.4 | `NFR-USAB-01` |
| `MNA-UI-003` | پوسته‌ی Workbench (project، session، پنل‌ها) | P1 | L | M5 | `MNA-UI-002`, `MNA-ARC-001` | پنل‌های plan، context، tools، approvals، terminal و artifacts جداگانه و قابل دسترسی با کیبورد. | ROADMAP Phase 4 | `REQ-UI-01` |
| `MNA-UI-004` | file explorer، code viewer و diff/patch review | P1 | L | M5 | `MNA-UI-003`, `MNA-AGT-003` | diff از تغییرات واقعی agent ساخته می‌شود؛ رد/پذیرش patch ثبت می‌شود. | ROADMAP Phase 4 | `REQ-UI-01` |
| `MNA-UI-005` | پنل ترمینال و process manager | P1 | L | M5 | `MNA-UI-003`, `MNA-TOOL-008` | خروجی زنده، توقف و دیدن scope مجوز؛ خروجی حجیم از artifact بارگذاری می‌شود. | ROADMAP Phase 4 | `REQ-UI-01` |
| `MNA-UI-006` | Job monitor (pause/resume/cancel/reconnect/recover) | P1 | M | M5 | `MNA-UI-003`, `MNA-JOB-004` | وضعیت job پس از restart بازیابی و کنترل‌ها مطابق state machine فعال/غیرفعال می‌شوند. | ROADMAP Phase 4 | `REQ-UI-01` |
| `MNA-UI-007` | E2E (Playwright) و screenshot acceptance | P1 | L | M5 | `MNA-UI-003` | سناریوهای اصلی در 1920×1080 و viewport کوچک‌تر در CI اجرا می‌شوند؛ مسیرهای کیبورد پوشش داده شده است. | CH-06 | `REQ-UI-01` |
| `MNA-UI-008` | RTL و i18n en-US/fa-IR | P2 | M | M5 | `MNA-UI-002` | جهت پیام‌ها و composer ورودی به‌درستی تشخیص داده می‌شود؛ فارسی/عربی RTL و شناسه‌های لاتین، کد و آرگومان‌های ساختاری LTR می‌مانند. | جدید | `NFR-USAB-01`, `REQ-UI-03` |

### QA — کیفیت و آزمون

| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |
|---|---|---|---|---|---|---|---|---|
| `MNA-QA-001` | pipeline CI: unit/contract/integration + lint و type-check | P0 | M | M0 | `MNA-BASE-003` | CI روی هر PR اجرا و نتیجه artifact می‌شود؛ شکست تست merge را مسدود می‌کند. | EXECUTION-PLAN §12.1 | `REQ-QA-01` |
| `MNA-QA-002` | کیت تست قرارداد adapter (runtime و tool) | P1 | M | M3 | `MNA-MDL-001`, `MNA-TOOL-006` | یک suite مشترک برای همه‌ی adapterها؛ adapter جدید بدون گذراندن آن «supported» نمی‌شود. | ADR-004 | `REQ-QA-02` |
| `MNA-QA-003` | سناریوهای امنیتی خودکار (traversal، injection، bypass approval، canary secret) | P0 | L | M2 | `MNA-SEC-004`, `MNA-SEC-005`, `MNA-SEC-007` | هر سناریو یک تست خودکار دارد؛ شکست هر کدام release gate را می‌بندد. | EXECUTION-PLAN §12.2 | `REQ-SEC-03`, `REQ-SEC-06`, `NFR-SEC-01` |
| `MNA-QA-004` | بودجه‌ها و benchmark عملکرد (startup، SSE latency، health زیر بار load) | P1 | M | M3 | `MNA-BASE-006`, `MNA-MDL-008` | مقادیر هدف از اندازه‌گیری M0/M3 کالیبره و به‌صورت regression gate فعال می‌شوند. | EXECUTION-PLAN §12.3 | `NFR-PERF-01`, `NFR-PERF-02`, `NFR-PERF-03` |
| `MNA-QA-005` | خودکارسازی evidence (command، exit code، log، نسخه) برای هر task | P1 | S | M1 | `MNA-BASE-001` | قالب گزارش task به‌صورت فایل تولید می‌شود؛ PR بدون evidence ناقص علامت می‌خورد. | EXECUTION-PLAN §17 | `REQ-QA-01` |

### OPS — عملیات و پورتابیلیتی

| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |
|---|---|---|---|---|---|---|---|---|
| `MNA-OPS-001` | ابزار snapshot تاریخ‌دار baseline (جایگزین ثبت دستی) | P1 | S | M0 | `MNA-BASE-001` | snapshot جدید در `docs/evidence/` با نام تاریخ‌دار و بدون secret ساخته می‌شود؛ snapshotهای قبلی تغییر نمی‌کنند. | EXECUTION-PLAN §3 | `REQ-QA-01` |
| `MNA-OPS-002` | فرمان `doctor` با خروجی redacted و قابل export | P1 | M | M3 | `MNA-BASE-005`, `MNA-SEC-004` | همه‌ی موارد §10.3 را جمع می‌کند؛ مسیرهای خصوصی و secretها طبق policy redact می‌شوند. | PRODUCT §10.3 | `REQ-OPS-03` |
| `MNA-OPS-003` | bootstrap تک‌فرمانی روی ویندوز تمیز | P1 | L | M6 | `MNA-OPS-002`, `MNA-OPS-007` | روی VM تمیز با یک فرمان نصب و سلامت‌سنجی می‌شود؛ هیچ مسیر مطلق ماشین در قرارداد نیست. | PRODUCT §9 | `REQ-OPS-04`, `NFR-PORT-01` |
| `MNA-OPS-004` | UX و فرمان backup/restore و retention | P1 | M | M6 | `MNA-BASE-002`, `MNA-ARC-009` | restore روی ماشین دوم موفق و مستند است. | EXECUTION-PLAN §13.2 | `REQ-OPS-02` |
| `MNA-OPS-005` | update و rollback ایمن | P1 | L | M6 | `MNA-OPS-004` | update شکست‌خورده به نسخه‌ی قبلی با داده‌ی سالم برمی‌گردد (تست). | EXECUTION-PLAN §13.3 | `REQ-OPS-05` |
| `MNA-OPS-006` | observability: لاگ ساخت‌یافته، trace id، متریک، diagnostic bundle | P1 | L | M3 | `MNA-EVT-001`, `MNA-SEC-004` | هر اجرای ابزار به session/job/approval/trace لینک است؛ bundle redacted و قابل export است. | PLATFORM §2 | `REQ-OPS-06`, `NFR-OBS-01` |
| `MNA-OPS-007` | data root قابل‌تنظیم و preflight فضای آزاد (ممنوعیت پیش‌فرض C:) | P0 | M | M1 | — | مسیر data/cache/temp/log/artifact قابل تنظیم است؛ پیش از عملیات حجیم فضای آزاد بررسی و در کمبود، عملیات متوقف می‌شود. | EXECUTION-PLAN §2 | `REQ-OPS-01` |

### REL — انتشار

| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |
|---|---|---|---|---|---|---|---|---|
| `MNA-REL-001` | تصمیم لایسنس و بازبینی مالکیت/وابستگی‌ها (OD-008) | P1 | S | M6 | `MNA-SEC-010` | لایسنس انتخاب و فایل LICENSE و گزارش وابستگی‌ها منتشر شده است. | EXECUTION-PLAN §19 | `REQ-REL-01` |
| `MNA-REL-002` | installer امضاشده و کانال update | P2 | L | M6 | `MNA-OPS-005` | installer امضا و روی ویندوز تمیز آزموده شده است. | ROADMAP Phase 5 | `REQ-REL-02` |
| `MNA-REL-003` | چک‌لیست release، changelog و known issues | P1 | S | M6 | — | هر release شامل changelog، known issues، شواهد تست و ماتریس سخت‌افزار/engine پشتیبانی‌شده است. | EXECUTION-PLAN §14 | `REQ-QA-01` |
| `MNA-REL-004` | تست نصب روی ماشین دوم تمیز (DoD فاز ۵ ROADMAP) | P1 | M | M6 | `MNA-OPS-003`, `MNA-OPS-004` | نصب، انتخاب مدل، import MCP، restore پروژه و اجرای job امن با audit کامل روی ماشین دوم گزارش شده است. | ROADMAP Phase 5 DoD | `REQ-OPS-04` |

### CE — Creative & Engineering Ecosystem

| ID | Title | P | Size | Milestone | Depends on | Acceptance criteria | Legacy source | Requirements |
|---|---|---|---|---|---|---|---|---|
| `MNA-CE-000` | پلتفرم connector (manifest، registry، discovery، version pinning) (CE-0) | P1 | L | M3 | `MNA-TOOL-006`, `MNA-SEC-003`, `MNA-JOB-006` | manifest و registry نسخه‌دار برای connectorها ایجاد می‌شود؛ app/version و capability fingerprint ثبت می‌شود؛ بدون policy grant هیچ connector ابزار فعال نمی‌کند؛ حداقل یک connector نمونه از قرارداد مشترک عبور می‌کند. | CE-0 | `REQ-CE-01` |
| `MNA-CE-001` | LSP/DAP adapters و اتصال editor/debugger به project session | P1 | M | M5 | `MNA-CE-000`, `MNA-TOOL-010`, `MNA-TOOL-012` | LSP/DAP serverها در نسخه‌های مشخص discover و launch می‌شوند؛ root و process scope پروژه اعمال می‌شود؛ diagnostics، symbols و debug session با timeout/stop و evidence آزموده می‌شود. | CE-1 | `REQ-CE-01` |
| `MNA-CE-002` | Blender vertical slice (CE-2) | P1 | L | M5 | `MNA-CE-000` | vertical slice واقعی Blender در نسخه مشخص: discovery، read-only scene inspection، ساخت object/material با ابزارهای typed، approval جدا برای Python دلخواه، save-copy/undo، preview render و validation artifact در پروژه موقت؛ شواهد E2E ثبت می‌شود. | CE-2 | `REQ-CE-01`, `REQ-CE-02` |
| `MNA-CE-003` | برنامه‌ی rollout و compatibility matrix برای Adobe/Video connectorها | P2 | S | M6 | `MNA-CE-014`, `MNA-CE-015`, `MNA-CE-016` | هر برنامه در task مستقل نسخه، قابلیت، permission و smoke evidence دارد؛ این task فقط ماتریس یکپارچه و release status را کنترل می‌کند. | CE-3 | `REQ-CE-01`, `REQ-CE-03` |
| `MNA-CE-004` | برنامه‌ی rollout و compatibility matrix برای DCC/Real-time/CAD | P2 | S | M6 | `MNA-CE-010`, `MNA-CE-011`, `MNA-CE-012`, `MNA-CE-013`, `MNA-CE-017` | هر برنامه در task مستقل version/capability/permission/evidence دارد؛ این task ماتریس سازگاری و سطح پشتیبانی را یکپارچه می‌کند. | CE-4 | `REQ-CE-01`, `REQ-CE-03` |
| `MNA-CE-005` | workflow بین‌برنامه‌ای و render queue | P2 | L | M6 | `MNA-CE-002`, `MNA-JOB-007`, `MNA-CE-014`, `MNA-CE-015`, `MNA-CE-016` | یک workflow نمونه Blender→After Effects یا Blender→Premiere با asset manifest، رزرو CPU/GPU/disk، resume/cancel، اعتبارسنجی خروجی و audit trail اجرا می‌شود. | CE-5 | `REQ-CE-01`, `REQ-CE-03` |
| `MNA-CE-006` | certification harness برای Core Engineering و Blender | P1 | M | M5 | `MNA-CE-000`, `MNA-CE-001`, `MNA-CE-002` | suite قرارداد مشترک برای Core Engineering و Blender از smoke، permission، timeout، recovery و artifact validation عبور می‌کند؛ connector تأییدنشده certified نامیده نمی‌شود. | CE-6 | `REQ-CE-01` |
| `MNA-CE-007` | Language/toolchain profiles و adapterهای compiler/test برای زبان‌های اصلی | P1 | M | M5 | `MNA-CE-001`, `MNA-TOOL-013` | هر language profile نسخه‌ی compiler/runtime و فرمان build/test را معرفی می‌کند؛ fixture پروژه برای زبان‌های انتخابی build/test می‌شود؛ محدودیت نسخه ثبت می‌شود. | CE-1 | `REQ-CE-01` |
| `MNA-CE-008` | Docker/Compose و CI/CD adapters با project-scoped permissions | P1 | L | M5 | `MNA-CE-007`, `MNA-JOB-006` | container و pipeline فقط با permission grant اجرا می‌شوند؛ secrets به prompt/log وارد نمی‌شوند؛ lifecycle، logs، cancellation و failure evidence آزموده می‌شود. | CE-1 | `REQ-CE-01` |
| `MNA-CE-009` | Database development adapters و migration/test workflow | P1 | M | M5 | `MNA-CE-001`, `MNA-CE-007` | حداقل دو موتور دیتابیس از نظر discovery، schema inspection، migration/test command و credential redaction با fixture آزمایش می‌شوند. | CE-1 | `REQ-CE-01` |
| `MNA-CE-010` | Unreal Engine connector و asset/build workflow | P2 | L | M6 | `MNA-CE-000` | version-pinned Unreal project discovery، asset inspection، build/render task و cancellation در fixture project آزموده می‌شود؛ unsupported APIs صریح اعلام می‌شوند. | CE-4 | `REQ-CE-01`, `REQ-CE-03` |
| `MNA-CE-011` | Unity connector و project/build workflow | P2 | L | M6 | `MNA-CE-000` | version-pinned Unity project discovery، asset inspection، build/test و editor lifecycle در fixture project آزموده می‌شود. | CE-4 | `REQ-CE-01`, `REQ-CE-03` |
| `MNA-CE-012` | Houdini connector و procedural graph/render workflow | P2 | L | M6 | `MNA-CE-000` | نسخه و node/API compatibility pin می‌شود؛ اجرای graph و render در scene آزمایشی، timeout و recovery با artifact evidence آزموده می‌شوند. | CE-4 | `REQ-CE-01`, `REQ-CE-03` |
| `MNA-CE-013` | Cinema 4D connector و scene/render workflow | P2 | L | M6 | `MNA-CE-000` | scene inspection و یک workflow ساخت/render در نسخه‌ی مشخص با save-copy، cancellation و خروجی قابل اعتبارسنجی اجرا می‌شود. | CE-4 | `REQ-CE-01`, `REQ-CE-03` |
| `MNA-CE-014` | Adobe After Effects connector و composition/render workflow | P2 | L | M6 | `MNA-CE-000` | composition discovery، layer/property inspection، تغییر محدود با approval، render queue و output validation روی پروژه‌ی آزمایشی انجام می‌شود. | CE-3 | `REQ-CE-01`, `REQ-CE-03` |
| `MNA-CE-015` | Adobe Premiere Pro connector و sequence/export workflow | P2 | L | M6 | `MNA-CE-000` | project/sequence discovery، timeline metadata، تغییرات محدود با approval، export queue و خروجی قابل اعتبارسنجی روی fixture انجام می‌شود. | CE-3 | `REQ-CE-01`, `REQ-CE-03` |
| `MNA-CE-016` | DaVinci Resolve connector و timeline/render workflow | P2 | L | M6 | `MNA-CE-000` | project/timeline discovery، media metadata، تغییرات محدود با approval و render/export در نسخه‌ی pinned با validation آزموده می‌شود. | CE-3 | `REQ-CE-01`, `REQ-CE-03` |
| `MNA-CE-017` | CAD connector feasibility و format/interchange certification | P2 | M | M6 | `MNA-CE-000` | برای یک CAD application انتخاب‌شده، format import/export، geometry inspection، unit consistency و file integrity با fixture بررسی و تصمیم supported/experimental ثبت می‌شود. | CE-4 | `REQ-CE-01`, `REQ-CE-03` |
