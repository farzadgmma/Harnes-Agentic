---
title: "MNA Studio — Canonical Delivery Milestones"
doc_id: DOC-DELIVERY-MILESTONES
doc_type: plan
status: Active
owner: "شرکت مبتکران نیک افزار"
lang: fa
version: 1.0.0
last_reviewed: 2026-12-19
related:
  - EXECUTION-PLAN.md
  - ROADMAP.md
  - delivery/MILESTONES.md
  - delivery/BACKLOG.md
---

# MNA Studio — ترتیب قطعی تحویل پروژه

این سند تناقض ترتیب قبلی را حل می‌کند. هفت milestone از M0 تا M6، ترتیب اصلی اجرا هستند. بخش‌های CH، CE و P0/P1/P2 زیرمجموعه‌ی همین milestoneها هستند، نه roadmap موازی.

| Milestone | خروجی | نتیجه‌ی قابل نمایش |
|---|---|---|
| M0 | Baseline و حاکمیت تحویل | وضعیت قابل تکرار، backup/restore، task/requirement traceability و docs CI |
| M1 | هسته‌ی محلی امن و هم‌تراز | Qwen موجود، API صحیح، PowerShell MCP، approval و security baseline |
| M2 | Live Agent Alpha و Durable Core | مدل و runtime selector، Effort مبتنی بر capability، streaming، tool timeline، jobs و recovery |
| M3 | Model Studio Preview | Model Catalog، loader، runtime profile، resource planner، local API serving و telemetry |
| M4 | Context Fabric Preview | VPC، hybrid retrieval، provenance، memory و compaction یکپارچه |
| M5 | Agent Workbench Beta + Creative Vertical Slice | UI حرفه‌ای، کدنویسی پروژه‌محور، Git/terminal/diff، subagents محدود و Blender vertical slice |
| M6 | Release Candidate و اکوسیستم توسعه‌یافته | نصب تک‌فرمانی، update/rollback، backup/restore، SBOM و گسترش Adobe/Video/DCC connectors |

## ۱. چرا این ترتیب؟

- بدون M0 و M1، baseline و مجوزهای اجرای محلی قابل اعتماد نیستند.
- M2 اولین برش واقعاً قابل استفاده‌ی Harness است. انتخاب مدل، Effort، streaming و ابزار باید از همان نسخه‌ی Alpha وجود داشته باشند؛ این‌ها قرار نیست تا تکمیل UI نهایی عقب بیفتند.
- M3 قابلیت‌های عمیق Model Studio را تکمیل می‌کند. M2 فقط از مدل‌ها/runtimeهای فعال و قابل کشف استفاده می‌کند؛ Model Catalog و Load Wizard کامل در M3 قرار دارند.
- M4 Context Fabric را در مسیر واقعی Agent می‌نشاند؛ صرف وجود الگوریتم یا helper کافی نیست.
- M5 تجربه‌ی نهایی Workbench و بسته‌ی ضروری توسعه را کامل می‌کند. Blender در این مرحله یک vertical slice واقعی و قابل تست دارد.
- M6 بسته‌بندی و connectors گسترده‌ی Adobe/Video/DCC را اضافه می‌کند. هر connector مستقل certified می‌شود؛ ناتمام‌بودن connector اختیاری نباید core release را به‌طور مصنوعی متوقف کند، ولی آن connector نباید supported معرفی شود.

## ۲. مرز هر مرحله

### M0 — Baseline & Governance

- capture کردن Git/process/runtime/storage/test baseline؛
- backup و restore قابل اثبات؛
- تثبیت سند مرجع، status vocabulary، requirements، backlog، milestone و CI مستندات.

### M1 — Secure Local Core

- نسخه و build identity واقعی API؛
- Qwen فعلی بدون launch/reload غیرضروری؛
- PowerShell MCP و round-trip Agent؛
- permission scopes، exact-argument approval، Host/Origin/CSRF و redaction؛
- API versioning و قرارداد خطای typed.

### M2 — Live Agent Alpha

- per-session model/runtime selection بر اساس endpoint مدل‌های فعال؛
- Effort/Thinking فقط در صورت پشتیبانی capability؛
- token streaming و Activity Timeline؛
- TurnCoordinator، Event Store، durable Job، SSE replay؛
- tool execution receipt، approval persistence و recovery؛
- بسته‌ی حداقلی workspace/PowerShell/Git/build/test.

### M3 — Model Studio

- catalog، GGUF sharding/metadata، runtime adapter؛
- load wizard، profile، resource planner، effective configuration؛
- runtime lifecycle، inference/load metrics؛
- local OpenAI-compatible model API.

### M4 — Context Fabric

- tokenizer registry، Working Context Budget؛
- lexical/exact/dependency retrieval و optional vector search؛
- source provenance، stale invalidation، artifact store؛
- hierarchical compaction، memory planes و stress test.

### M5 — Workbench Beta and Blender

- project explorer، editor/diff، Git؛
- integrated terminal/process manager؛
- plan/task graph، Context Inspector، approvals، artifacts و Job Monitor؛
- subagents محدود با budget و scope؛
- design system و E2E/a11y؛
- Blender integration vertical slice در نسخه‌ی مشخص.

### M6 — Release and Extended Ecosystem

- Windows one-command bootstrap و clean-machine validation؛
- backup/restore، schema upgrade، update/rollback؛
- license decision، dependency scan، SBOM، release evidence؛
- After Effects، Premiere، Resolve، Unreal/Unity، Houdini/Cinema 4D و سایر DCC/CAD بر اساس تقاضا و certification مستقل.

## ۳. قواعد release

1. هر milestone فقط با exit criteria سند `delivery/MILESTONES.md` بسته می‌شود.
2. «Internal Alpha»، «Beta» و «Release Candidate» label هستند، نه تاریخ.
3. هیچ تسکی صرفاً به دلیل وجود کد یا UI Done نیست.
4. هیچ connector فقط به دلیل connected بودن supported/certified نیست.
5. هیچ ادعای native 1M context از VPC نتیجه‌گیری نمی‌شود.
6. هیچ ادعای اجرای محلی DeepSeek V4.1-Flash روی سخت‌افزار هدف قبل از benchmark و certification داده نمی‌شود.
