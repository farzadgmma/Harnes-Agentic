---
title: "MNA Studio — Documentation and Delivery Governance"
doc_id: DOC-GOVERNANCE
doc_type: governance
status: Active
owner: "شرکت مبتکران نیک افزار"
lang: fa
version: 1.0.0
last_reviewed: 2026-12-19
related:
  - EXECUTION-PLAN.md
  - ROADMAP.md
  - requirements/REQUIREMENTS.md
  - delivery/BACKLOG.md
---

# MNA Studio — حاکمیت مستندات و تحویل

این سند قواعدی را مشخص می‌کند که جلوی تناقض دوباره بین معماری، roadmap، نیازمندی‌ها و backlog را می‌گیرد. هدف، زیادکردن تعداد فایل‌ها نیست؛ هدف این است که هر نوع اطلاعات فقط یک مرجع معتبر داشته باشد.

## ۱. سلسله‌مراتب منبع حقیقت

| نوع اطلاعات | مرجع یکتا | نقش اسناد دیگر |
|---|---|---|
| هدف و دامنه محصول | `PRODUCT-EXECUTION-SPEC.md` | نیازمندی‌های testable در `requirements/REQUIREMENTS.md` |
| معماری هدف و domain boundary | `PLATFORM-ARCHITECTURE.md` | `ARCHITECTURE.md` فقط وضعیت As-Is را نشان می‌دهد |
| state machineها | `STATE-MACHINES.md` | اسناد Chat/Algorithm فقط projection و کاربرد آن را توضیح می‌دهند |
| API و event contract | `API-CONTRACT.md` | اسناد دیگر باید به آن ارجاع دهند، نه enum/route مستقل تعریف کنند |
| الگوریتم‌های VPC و compaction | `ALGORITHM-REFERENCE.md` و `VIRTUAL-CONTEXT-ARCHITECTURE.md` | هیچ سند دیگری نباید رفتار متفاوت برای budget یا summary تعریف کند |
| نیازمندی‌ها و traceability | `requirements/REQUIREMENTS.md` | هر requirement باید source، verification و task link داشته باشد |
| Task ID، dependency و acceptance | `delivery/BACKLOG.md` با منبع `tools/docs/data_tasks.py` | `EXECUTION-PLAN.md` ترتیب و توضیح اجرایی می‌دهد، اما task مستقل موازی نمی‌سازد |
| Milestone و exit criteria | `delivery/MILESTONES.md` | `ROADMAP.md` فقط خلاصه‌ی سطح بالا است |
| وضعیت پیاده‌سازی | `ROADMAP.md` + evidence واقعی در `docs/evidence/` | چک‌باکس‌های قدیمی به‌تنهایی status محسوب نمی‌شوند |
| connectorها و نسخه‌ها | `CREATIVE-ENGINEERING-ECOSYSTEM.md` و evidence هر connector | نام ابزار یا اتصال process به‌تنهایی certification نیست |

در صورت تعارض، مرجع یکتای جدول بالا غالب است. اصلاح مرجع باید در همان PR به همه‌ی ارجاع‌های لازم منتشر شود.

## ۲. دو نوع status را با هم مخلوط نکنید

### Product maturity

- `planned` — طراحی شده، کد ندارد.
- `prototype` — نمونه‌ی محدود/آزمایشی؛ برای استفاده‌ی عملی تضمین نشده.
- `implemented` — کد وجود دارد، ولی integration کامل یا evidence end-to-end ندارد.
- `integrated` — به flow محصول وصل شده، اما acceptance کامل هنوز پاس نشده.
- `verified` — معیار پذیرش با نسخه، محیط و evidence مشخص پاس شده.
- `experimental` — مسیر فعال با محدودیت و ریسک شناخته‌شده.
- `unsupported` — backend یا نسخه‌ی فعلی پشتیبانی نمی‌شود.
- `blocked` — وابستگی یا مانع مشخص جلوی اجرا را گرفته است.
- `deprecated` — مسیر قدیمی در دوره‌ی مهاجرت است.

`verified` تنها label مجاز برای ادعای «قابل استفاده/پشتیبانی‌شده» است. وجود class، route، DB table یا سند به‌تنهایی `implemented` یا `verified` بودن قابلیت را ثابت نمی‌کند.

### Connector lifecycle

`discovered → installed → configured → connected → capability_verified → version_verified → security_reviewed → certified`

وضعیت‌های جانبی: `degraded`, `failed`, `unsupported`. «connected» برابر «certified» نیست.

## ۳. اولویت و اندازه Task

- **P0:** مانع تکمیل milestone تخصیص‌یافته؛ تا بسته‌شدن آن milestone قابل release نیست.
- **P1:** مهم برای Beta/RC یا برای عمق workflow؛ ممکن است با برنامه‌ی تأییدشده کمی بعدتر اجرا شود.
- **P2:** توسعه‌ی اختیاری، تحقیق یا connector ثانویه.

Priority task با priority requirement یکی نیست. Requirement با Must/Should/Could اولویت محصول را بیان می‌کند؛ P0/P1/P2 فقط ترتیب اجرای task را مشخص می‌کند.

اندازه XS/S/M/L اندازه‌ی نسبی است، نه روز یا ساعت. تا وقتی velocity واقعی و capacity تیم اندازه‌گیری نشده، از آن تاریخ تحویل نسازید.

## ۴. Evidence و Definition of Done

Task فقط وقتی Done می‌شود که:

1. baseline commit و محیط اجرای تست ثبت شده باشد؛
2. implementation و فایل‌های تغییرکرده مشخص باشند؛
3. command، exit code و test output ذخیره شده باشند؛
4. برای UI screenshot/E2E، برای API response، برای Runtime log/health، و برای tool side effect receipt قابل بازبینی وجود داشته باشد؛
5. security scope، secrets و rollback بررسی شده باشد؛
6. محدودیت‌ها و موارد اجرا‌نشده صریح ثبت شده باشد.

Status بدون evidence لینک‌شده فقط ادعای متن است و `verified` محسوب نمی‌شود.

## ۵. سیاست ادعاهای محصول

تا زمانی که acceptance test واقعی پاس نشده، از این ادعاها در README یا UI استفاده نشود:

- `LM Studio parity` یا `OpenCode parity`؛
- `Enterprise-ready`؛
- `1M context equivalent`؛
- اجرای محلی و تعاملی یک مدل عظیم روی سخت‌افزار مشخص؛
- multi-agent یا durable multi-hour recovery.

می‌توان هدف/طرح را در سند با status `Target` یا `Research` توضیح داد، اما نباید آن را قابلیت حاضر جا زد.

## ۶. سیاست Research و داده‌های خارجی

هر ادعای مربوط به model architecture، parameter count، context limit، hardware requirement، adapter/API vendor یا license باید شامل منبع رسمی، تاریخ بررسی و status `verified`/`unverified` باشد. عددهای model card باید به همان checkpoint/revision محدود شوند؛ از آن‌ها قابلیت سازگاری با runtime دیگر نتیجه‌گیری نشود.

## ۷. زبان و metadata

- مستندات محصول و برنامه‌ی اجرایی کاربرمحور می‌توانند فارسی باشند.
- API schema، event name، state ID، source code و contract fieldها به انگلیسی و با identifier پایدار نوشته شوند.
- واژه‌ی فنی در اولین استفاده تعریف شود؛ از چند نام برای یک state/feature خودداری شود.
- سند دارای owner، status، version، last_reviewed و related docs باشد.

## ۸. تولید خودکار

`requirements/REQUIREMENTS.md`، `delivery/BACKLOG.md`، `delivery/backlog.csv` و `delivery/MILESTONES.md` خروجی تولیدی‌اند. منبع داده:

- `tools/docs/data_reqs.py`
- `tools/docs/data_tasks.py`

برای بازتولید از ریشه‌ی repo:

```powershell
python tools/docs/render.py
python tools/docs/validate_docs.py
```

Renderer باید پیش از نوشتن هر خروجی، schema داده را validate کند. Milestone رکورد دقیقاً پنج فیلد دارد:

`(id, title, objective, exit_criteria, out_of_scope)`

هیچ renderer نباید با index ثابت و نامعلوم به tuple دسترسی پیدا کند؛ destructuring یا dataclass استفاده شود. خطای تولید باید non-zero exit code بدهد و خروجی نیمه‌کاره به عنوان موفقیت گزارش نشود.

## ۹. تغییر نیازمندی یا acceptance

- Task جدید باید حداقل یک REQ داشته باشد.
- تغییر acceptance بعد از شروع task باید دلیل و تأیید owner داشته باشد.
- dependency به task در milestone آینده ممنوع است.
- DAG باید acyclic باشد.
- هر requirement باید حداقل یک task و verification method داشته باشد.
- Task status در Issue tracker تغییر می‌کند؛ generated backlog نباید status اجرا را cache کند.
