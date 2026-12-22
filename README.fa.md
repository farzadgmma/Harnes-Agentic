# MNA Studio
## پلتفرم مهندسی هوش مصنوعی محلی شرکت مبتکران نیک افزار

MNA Studio پروژه‌ای برای ساخت یک محیط حرفه‌ای و یکپارچه جهت اجرای مدل‌های محلی، مدیریت منابع سخت‌افزاری، توسعه‌ی Agentهای پروژه‌محور، اتصال ابزارها از طریق MCP و مدیریت حافظه‌ی بلندمدت پروژه است.

هدف پروژه ساخت یک چت ساده یا صرفاً یک رابط برای llama.cpp نیست. هدف، ایجاد یک پلتفرم مهندسی هوش مصنوعی است که مدل، Runtime، حافظه، Context، ابزارها، فایل‌ها، Jobها و سیاست‌های امنیتی را در یک Harness واحد مدیریت کند.

**ریپو:** https://github.com/farzadgmma/Harnes-Agentic
**وضعیت:** عمومی (Public)
**رابط محلی پیش‌فرض:** http://127.0.0.1:1234/

**اسناد اجرایی:** [پلن اجرای پروژه](docs/EXECUTION-PLAN.md) · [مشخصات محصول و Harness](docs/PRODUCT-EXECUTION-SPEC.md) · [چت زنده و رد اجرای Agent](docs/CHAT-STREAMING-AND-EXECUTION-TRACE.md) · [اکوسیستم ابزارهای مهندسی و خلاق](docs/CREATIVE-ENGINEERING-ECOSYSTEM.md) · [State Machineها](docs/STATE-MACHINES.md) · [قرارداد API](docs/API-CONTRACT.md) · [نیازمندی‌ها](docs/requirements/REQUIREMENTS.md) · [Backlog](docs/delivery/BACKLOG.md) · [Milestoneها](docs/DELIVERY-MILESTONES.md) · [حاکمیت مستندات](docs/DOCUMENTATION-GOVERNANCE.md) · [تحقیق DeepSeek V4.1 Flash](docs/research/DEEPSEEK-V4.1-FLASH.md)

## اصل معماری: ظرفیت پنجره‌ی مدل با حافظه‌ی Harness یکی نیست

در MNA Studio سه مفهوم مستقل داریم:

1. **Model Context Window:** ظرفیت واقعی پنجره‌ی Context مدل و Runtime، مانند 8K، 32K، 128K یا 512K. این مقدار باید از قابلیت واقعی مدل و موتور اجرا تأیید شود.
2. **Working Context Budget:** بخشی از پنجره‌ی مدل که برای هر درخواست مصرف می‌شود؛ پس از رزرو System Prompt، دستورهای پروژه، ابزارها، فضای پاسخ و حاشیه‌ی ایمنی.
3. **Virtual Project Context:** کل مخزن بیرونی دانش پروژه شامل فایل‌ها، مکالمات، رویدادهای ابزار، لاگ‌ها، تصمیم‌ها، خلاصه‌ها، Artifactها و حافظه‌ی پایدار.

در نتیجه، مدل 8K می‌تواند به کمک Harness روی یک پروژه‌ی بسیار بزرگ کار کند؛ چون در هر مرحله فقط شواهد مرتبط را دریافت می‌کند، ابزارها را اجرا می‌کند، نتیجه را ذخیره و راستی‌آزمایی می‌کند و برای مرحله‌ی بعدی Context جدید می‌سازد.

این به معنی دیدن 20 میلیون توکن به‌صورت هم‌زمان توسط مدل 8K نیست. ظرفیت پروژه در حافظه‌ی بیرونی Harness نگهداری می‌شود و پنجره‌ی مدل همچنان محدود است.

Compact نیز نباید تاریخچه‌ی اصلی را حذف کند. خلاصه‌ها ساختارهای مشتق‌شده هستند؛ Transcript اصلی، فایل‌ها، خروجی ابزارها و Artifactها منبع حقیقت باقی می‌مانند.

## دامنه‌ی اصلی محصول

### Model Studio
- کتابخانه‌ی مدل‌ها و اسکن فایل‌های GGUF.
- تشخیص مدل‌های چندشاردی و خواندن Metadata.
- مدیریت Runtime و پروفایل‌های بارگذاری.
- تنظیم Context، GPU Layers، Device Split، CPU Threads و Batch.
- تنظیم KV Cache و Offload.
- کنترل CPU MoE، Lazy Loading و mmap.
- تخمین مصرف حافظه و نمایش محدودیت‌های سخت‌افزار.

### Agent Workbench
- نشست‌های پروژه‌محور و دستورهای اختصاصی پروژه.
- برنامه‌ریزی و تقسیم کار به Taskهای کوچک.
- فراخوانی ابزارها و MCP با Approval.
- مدیریت فایل، ترمینال، مرورگر و Process.
- نمایش Context، حافظه و رویدادهای اجرا.
- Jobهای پایدار و قابل بازیابی.
- معماری Subagent و اجرای موازی در نقشه‌ی توسعه.

### Virtual Context Fabric
- حافظه‌ی Working، Episodic، Semantic، Procedural، Decision، Constraint و Artifact.
- Retrieval ترکیبی بر اساس شناسه، جست‌وجوی متنی، وابستگی کد و در آینده جست‌وجوی برداری.
- خلاصه‌سازی سلسله‌مراتبی و نسخه‌دار.
- نگهداری منبع اصلی و جلوگیری از Semantic Drift.
- بازیابی اطلاعات متناسب با Context واقعی مدل.

## الگوریتم‌های مهندسی‌شده

مستند docs/ALGORITHM-REFERENCE.md جزئیات الگوریتم‌ها را شرح می‌دهد:

- Adaptive Context Budgeting
- Hybrid Retrieval و Evidence Ranking
- Hierarchical Source-Grounded Compaction
- Multi-Plane Memory و مدیریت تناقض
- Durable Agent Execution
- Idempotency و Reconciliation برای جلوگیری از اجرای تکراری ابزارها
- Resource-Aware Model Loading
- Context Pack Reconstruction برای مدل‌های کوچک و بزرگ

## معماری فنی

پروژه در ابتدا به‌صورت Modular Monolith پیاده می‌شود تا نصب و اجرا روی یک سیستم شخصی ساده بماند؛ اما مرزهای داخلی برای جداسازی آینده‌ی Workerها، Runtime Hostها و MCP Hostها طراحی شده‌اند.

مستندات اصلی:
- docs/PLATFORM-ARCHITECTURE.md
- docs/VIRTUAL-CONTEXT-ARCHITECTURE.md
- docs/ALGORITHM-REFERENCE.md
- docs/AGENT-RUNTIME-AND-MEMORY.md
- docs/MODEL-STUDIO-TECHNICAL.md
- docs/ROADMAP.md
- docs/EXECUTION-PLAN.md — برنامه‌ی اجرایی مرحله‌بندی‌شده، اولویت‌ها، وابستگی‌ها و معیارهای پذیرش.
- docs/PRODUCT-EXECUTION-SPEC.md — مشخصات محصول، Model Studio، چت و Agent Harness.
- docs/CREATIVE-ENGINEERING-ECOSYSTEM.md — اتصال نرم‌افزارهای کدنویسی، سه‌بعدی، ویدیو، VFX و صدا به Harness.

## وضعیت پیاده‌سازی

زیرساخت‌هایی مانند مدیریت اولیه‌ی llama.cpp، اسکن GGUF، قراردادهای Adapter، Context Budget، State Machine مربوط به Job و اسکیمای SQLite WAL در مخزن وجود دارند.

اما VPC کامل، اتصال زنده‌ی Compaction به حلقه‌ی Agent، Worker پایدار با Recovery، Subagentهای واقعی، Streaming کامل و UI هم‌سطح ابزارهای IDE هنوز در حال توسعه‌اند. وجود یک مدل داده یا سند معماری به معنی تکمیل قابلیت نیست.

## اجرای ویندوز

~~~powershell
git clone https://github.com/farzadgmma/Harnes-Agentic.git
cd Harnes-Agentic
Set-ExecutionPolicy -Scope Process Bypass
.\Start-MNAStudio.ps1
~~~

برنامه در http://127.0.0.1:1234/ باز می‌شود.

## امنیت

برنامه به‌صورت پیش‌فرض روی Loopback اجرا می‌شود. اتصال MCP به معنی قابل اعتماد بودن آن نیست؛ MCP معمولاً مجوزهای حساب سیستم‌عامل را به ارث می‌برد. عملیات نوشتن، ترمینال، Process و شبکه باید دارای Scope و Approval مستقل باشند.

ریپو عمومی است، اما هنوز License انتخاب نشده؛ عمومی بودن GitHub به‌تنهایی مجوز استفاده یا بازتوزیع کد تحت یک مجوز Open Source نیست.


## سخت‌افزار، آفلود و API محلی

در Model Studio اطلاعات CPU، RAM و دیسک‌ها با سرویس محلی Rust خوانده می‌شود؛ ظرفیت و حافظه آزاد GPU از خروجی Backend فعال llama.cpp گرفته می‌شود، نه مقدار نامطمئن AdapterRAM در WMI. حالت Auto Fit و انتخاب دستی تعداد لایه‌های GPU از هم جدا هستند. تخمین تعداد لایه‌ها تقریبی است و تصمیم نهایی با Backend است. SSD محل فایل مدل و mmap است، نه یک مخزن مستقل برای آفلود تانسورها. API مدل روی `http://127.0.0.1:1235/v1` در فرایندی جدا از مرورگر اجرا می‌شود؛ بستن تب آن را متوقف نمی‌کند. کلید API فقط با اقدام صریح کاربر برای کپی‌کردن نمایش داده می‌شود.
