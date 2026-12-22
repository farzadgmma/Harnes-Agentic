# (id, title_fa, priority, size, milestone, deps, legacy, reqs, acceptance_fa)
EPICS = {
    "BASE": ("Baseline و کنترل تغییر", "Sprint 0 / فاز ۰–۱ پلن اجرایی"),
    "DOC": ("مستندات و حاکمیت", "استاندارد، CI مستندات، تصمیم‌ها"),
    "ARC": (
        "معماری، API و persistence",
        "قرارداد API، migration، repository، artifact store",
    ),
    "SEC": ("امنیت", "احراز هویت، approval، redaction، ایزولاسیون"),
    "TOOL": ("MCP و Tool Registry", "چرخه‌ی عمر MCP، registry، Execution Service"),
    "EVT": ("Event Store و Streaming", "رویداد پایدار، SSE، replay (پیش‌کشیده‌شده)"),
    "JOB": ("Durable Jobs", "state machine، lease، recovery، reconciliation"),
    "CHAT": ("Chat، Harness و Streaming", "بسته‌های CH-01…CH-12"),
    "MDL": ("Model Studio", "adapter، planner، profile، telemetry"),
    "CTX": ("Context و Knowledge", "VPC، retrieval، compaction، memory"),
    "AGT": ("Agent و Subagent", "plan، subagent، ویرایش و verification"),
    "UI": ("Workbench UI", "frontend، design system، E2E"),
    "QA": ("کیفیت و آزمون", "CI، contract، امنیت، عملکرد"),
    "OPS": ("عملیات و پورتابیلیتی", "doctor، bootstrap، backup، observability"),
    "REL": ("انتشار", "لایسنس، installer، release gate"),
    "CE": (
        "Creative & Engineering Ecosystem",
        "Engineering، Blender، Adobe/Video، DCC/Real-time و CAD connectorها",
    ),
}
T = []


def t(id, title, pri, size, ms, deps, legacy, reqs, ac):
    T.append(
        (
            f"MNA-{id}",
            title,
            pri,
            size,
            ms,
            [f"MNA-{d}" for d in deps],
            legacy,
            reqs,
            ac,
        )
    )


# ---------------- BASE
t(
    "BASE-001",
    "ثبت baseline تکرارپذیر (Git، نسخه‌ها، listenerها، فضای دیسک، تست‌ها، وضعیت MCPها)",
    "P0",
    "M",
    "M0",
    [],
    "P0-01",
    ["REQ-QA-01", "REQ-ARC-05"],
    "یک اسکریپت واحد گزارش تاریخ‌دار با command و exit code تولید می‌کند؛ هیچ secret در خروجی نیست (تست canary)؛ اجرای دوباره روی همان working tree خروجی معادل می‌دهد.",
)
t(
    "BASE-002",
    "backup و restore واقعی داده‌ها (SQLite Online Backup، manifest و checksum)",
    "P0",
    "M",
    "M0",
    ["BASE-001"],
    "P0-01",
    ["REQ-OPS-02"],
    "restore روی مسیر موقت انجام و checksum مقایسه می‌شود؛ هیچ کپی مستقیم DB زنده در کد یا اسکریپت وجود ندارد؛ زمان و schema version در manifest ثبت می‌شود.",
)
t(
    "BASE-003",
    "اجرای مجدد تست‌ها و ثبت baseline واقعی (جایگزین عدد «12 تست»)",
    "P0",
    "S",
    "M0",
    ["BASE-001"],
    "P0-01",
    ["REQ-QA-01"],
    "خروجی تست و compileall با command و exit code در evidence ذخیره شده؛ تعداد واقعی تست‌ها ثبت و ROADMAP اصلاح شده است.",
)
t(
    "BASE-004",
    "هم‌ترازی پردازه‌ی API با source و launcher قطعی (venv)",
    "P0",
    "M",
    "M1",
    ["BASE-001", "BASE-002"],
    "P0-02",
    ["REQ-ARC-05"],
    "علت mismatch نسخه (0.1.0 در برابر 0.2.0) مستند است؛ launcher از interpreter مشخص venv استفاده می‌کند؛ restart فقط پردازه‌ی API را عوض می‌کند و runtime مدل سالم می‌ماند؛ startup دوباره MCP manager تکراری نمی‌سازد.",
)
t(
    "BASE-005",
    "build/version stamp در `GET /api/v1/system/info` و هشدار mismatch در UI",
    "P0",
    "S",
    "M1",
    ["BASE-004", "ARC-001"],
    "جدید",
    ["REQ-ARC-05"],
    "پاسخ شامل version، commit، زمان build، نسخه‌ی Python و schema version است؛ UI در صورت ناهمخوانی نسخه‌ی UI و API هشدار می‌دهد؛ تست خودکار آن را پوشش می‌دهد.",
)
t(
    "BASE-006",
    "smoke کامل Qwen: پاسخ غیرخالی، usage، timings و finish_reason",
    "P0",
    "S",
    "M1",
    ["BASE-004"],
    "P0-03",
    ["REQ-QA-01", "REQ-CHAT-01"],
    "model id از `/v1/models` خوانده و با نام داخلی MNA reconcile می‌شود؛ پاسخ خالی شکست حساب می‌شود؛ مدل unload یا reload نمی‌شود؛ نتایج در evidence ثبت می‌شود.",
)
t(
    "BASE-007",
    "sanity کامل API/UI و asset versioning",
    "P1",
    "S",
    "M1",
    ["BASE-004"],
    "P0-06",
    ["REQ-UI-02", "REQ-QA-01"],
    "root UI، health، system، models، runtime status، tools و sessions تست می‌شوند؛ hard reload نسخه‌ی جدید asset را می‌گیرد؛ خطای مدل و MCP بدون پنهان‌کاری در UI دیده می‌شود.",
)
# ---------------- DOC
t(
    "DOC-001",
    "پذیرش استاندارد مستندات و CI (lint متادیتا، لینک‌ها، شناسه‌ها، Mermaid)",
    "P0",
    "M",
    "M0",
    [],
    "جدید",
    ["REQ-DOC-01"],
    "pipeline روی هر PR اجرا می‌شود و روی مجموعه‌ی فعلی سبز است؛ front matter ناقص، لینک شکسته یا ارجاع REQ/Task ناموجود merge را مسدود می‌کند.",
)
t(
    "DOC-002",
    "`.gitattributes` و `.editorconfig` و نرمال‌سازی پایان خط به LF",
    "P0",
    "XS",
    "M0",
    [],
    "جدید",
    ["REQ-DOC-01"],
    "`git ls-files --eol` هیچ فایل markdown با CRLF نشان نمی‌دهد؛ ویرایشگر و Git هر دو قاعده را اعمال می‌کنند.",
)
t(
    "DOC-003",
    "ماتریس ردیابی خودکار نیازمندی ← تسک ← تست",
    "P1",
    "S",
    "M0",
    ["DOC-001"],
    "جدید",
    ["REQ-DOC-01", "REQ-QA-01"],
    "`tools/docs/validate_docs.py --trace` گزارش پوشش می‌سازد؛ نیازمندی Must بدون تسک شکست CI است.",
)
t(
    "DOC-004",
    "نهایی‌سازی ADR-005…ADR-010 (Accepted/Rejected) توسط owner",
    "P0",
    "S",
    "M0",
    [],
    "جدید",
    ["REQ-DOC-01"],
    "هر ADR وضعیت نهایی، تاریخ و deciders دارد؛ `ADR-INDEX.md` به‌روز است؛ ADRهای رد‌شده دلیل ثبت‌شده دارند.",
)
t(
    "DOC-005",
    "ثبت تصمیم‌های باز OD-001…OD-012 با owner، گزینه و تاریخ",
    "P0",
    "S",
    "M0",
    [],
    "EXECUTION-PLAN §23",
    ["REQ-DOC-01"],
    "هر تصمیم باز owner، گزینه‌ها، توصیه، milestone سررسید و وضعیت دارد؛ تصمیم‌های بسته به ADR لینک می‌شوند.",
)
t(
    "DOC-006",
    "سایت مستندات (MkDocs/Docusaurus) با Mermaid و پشتیبانی RTL",
    "P2",
    "M",
    "M6",
    ["DOC-001"],
    "جدید",
    ["REQ-DOC-01"],
    "سایت از همان markdown ساخته می‌شود؛ نمودارها و جدول‌های فارسی درست رندر می‌شوند؛ build در CI اجرا می‌شود.",
)
t(
    "DOC-007",
    "راستی‌آزمایی ادعاهای خارجی (DeepSeek و…) با تاریخ بازیابی",
    "P2",
    "S",
    "M3",
    [],
    "PRODUCT-EXECUTION-SPEC §6",
    ["REQ-DOC-01"],
    "هر عدد خارجی منبع، تاریخ بازیابی و وضعیت verified/unverified دارد؛ بخش §6 به سند research منتقل یا با این متادیتا به‌روز می‌شود.",
)
t(
    "DOC-008",
    "یکپارچه‌سازی وضعیت: چک‌باکس‌های ROADMAP/EXECUTION-PLAN فقط ارجاع به شناسه‌ی MNA",
    "P1",
    "S",
    "M1",
    ["DOC-003"],
    "جدید",
    ["REQ-DOC-01"],
    "وضعیت هر تسک فقط در BACKLOG/Issue tracker تغییر می‌کند؛ چک‌باکس‌های قدیمی حذف یا به شناسه ارجاع می‌دهند؛ CI ناسازگاری را می‌گیرد.",
)
t(
    "DOC-009",
    "ماتریس parity (LM Studio / OpenCode) با نسخه‌ی مرجع pin‌شده",
    "P2",
    "M",
    "M5",
    [],
    "PRODUCT-EXECUTION-SPEC §3–4",
    ["REQ-DOC-01"],
    "هر ردیف ماتریس قابلیت، نسخه‌ی محصول مرجع، وضعیت maturity و evidence دارد؛ عبارت «parity» فقط برای ردیف‌های verified مجاز است.",
)
t(
    "DOC-010",
    "شکستن اسناد حجیم (EXECUTION-PLAN، PRODUCT-EXECUTION-SPEC) به اسناد هم‌راستا با epicها + stub ریدایرکت",
    "P2",
    "M",
    "M6",
    ["DOC-008"],
    "جدید",
    ["REQ-DOC-01"],
    "هر سند جدید کمتر از حدود ۲۵ هزار کلمه است؛ لینک‌های قدیمی (README و غیره) با stub یا تغییر مسیر سالم می‌مانند؛ link-check سبز است.",
)
# ---------------- ARC
t(
    "ARC-001",
    "routerهای نسخه‌دار `/api/v1` و routeهای legacy با سیگنال deprecation",
    "P0",
    "M",
    "M1",
    ["BASE-004"],
    "ROADMAP Phase 0",
    ["REQ-ARC-01"],
    "همه‌ی endpointهای جدید زیر `/api/v1` هستند؛ routeهای legacy هدر Deprecation/Sunset/Link برمی‌گردانند؛ UI جدید فقط از `/api/v1` استفاده می‌کند.",
)
t(
    "ARC-002",
    "مدل خطای typed (RFC 9457) و نگاشت خطاهای runtime/MCP/policy",
    "P0",
    "M",
    "M1",
    ["ARC-001"],
    "ROADMAP Phase 0",
    ["REQ-ARC-02"],
    "همه‌ی خطاها `application/problem+json` با `code` پایدار و `trace_id` هستند؛ فهرست codeها در API-CONTRACT با تست قرارداد هم‌خوان است.",
)
t(
    "ARC-003",
    "فهرست‌برداری routeهای legacy و snapshot OpenAPI با تشخیص تغییر شکننده در CI",
    "P1",
    "S",
    "M1",
    ["ARC-001"],
    "جدید",
    ["REQ-ARC-01"],
    "جدول نگاشت legacy→v1 در API-CONTRACT کامل می‌شود؛ `openapi.json` در Git است و diff شکننده در CI شکست می‌دهد.",
)
t(
    "ARC-004",
    "تطبیق ERD منطقی (DATA-MODEL) با schema واقعی SQLite v1",
    "P1",
    "S",
    "M2",
    [],
    "جدید",
    ["REQ-ARC-03"],
    "ERD از DB واقعی تولید و با سند مقایسه می‌شود؛ هر اختلاف یا در سند یا در کد اصلاح و در گزارش ثبت می‌شود.",
)
t(
    "ARC-005",
    "بررسی خودکار مرزهای import (import-linter) در CI",
    "P1",
    "S",
    "M1",
    [],
    "ROADMAP Phase 0",
    ["REQ-ARC-04", "NFR-MAINT-01"],
    "قرارداد independence/layers در CI اجرا می‌شود؛ نقض عمدی یک مرز در PR آزمایشی شکست می‌دهد.",
)
t(
    "ARC-006",
    "چارچوب migration (forward/rollback، backup پیش از migrate، تست)",
    "P0",
    "M",
    "M2",
    ["BASE-002"],
    "ROADMAP Phase 0",
    ["REQ-ARC-03"],
    "هر migration تست upgrade و rollback دارد؛ پیش از migrate backup خودکار گرفته می‌شود؛ شکست در میانه DB را در حالت سازگار رها می‌کند.",
)
t(
    "ARC-007",
    "لایه‌ی repository و transaction boundary (Unit of Work) با تست قرارداد",
    "P0",
    "L",
    "M2",
    ["ARC-006"],
    "ROADMAP Phase 2",
    ["REQ-ARC-03"],
    "هیچ API نوشتنی خارج از Unit of Work نیست (بررسی خودکار)؛ تست قرارداد روی SQLite می‌گذرد و رابط برای PostgreSQL آینده تغییر نمی‌کند.",
)
t(
    "ARC-008",
    "import idempotent داده‌ی JSON (session/config) به SQLite با گزارش reconciliation",
    "P1",
    "M",
    "M2",
    ["ARC-007", "BASE-002"],
    "EXECUTION-PLAN §8.1",
    ["REQ-ARC-03"],
    "اجرای دوباره import نتیجه‌ی تکراری نمی‌سازد؛ گزارش تعداد خوانده/نوشته/ردشده تهیه می‌شود؛ هیچ داده‌ای بی‌صدا حذف نمی‌شود.",
)
t(
    "ARC-009",
    "Artifact Store (content-addressed، hash، retention، مسیر قابل تنظیم)",
    "P0",
    "M",
    "M2",
    ["ARC-007", "OPS-007"],
    "EXECUTION-PLAN §8.2",
    ["REQ-CTX-08", "REQ-OPS-01"],
    "blobها با SHA-256 ذخیره و از DB ارجاع می‌شوند؛ retention قابل پیکربندی است؛ مسیر ذخیره روی data root است و فضای آزاد پیش از نوشتن بررسی می‌شود.",
)
# ---------------- SEC
t(
    "SEC-001",
    "اعتبارسنجی Host/Origin و محافظت CSRF و DNS-rebinding",
    "P0",
    "M",
    "M1",
    ["ARC-001"],
    "جدید",
    ["REQ-SEC-02"],
    "درخواست با Host یا Origin غیرمجاز رد می‌شود؛ تست rebinding شبیه‌سازی‌شده شکست می‌خورد؛ درخواست مجاز UI بدون تغییر کار می‌کند.",
)
t(
    "SEC-002",
    "احراز هویت محلی و امتناع از bind غیر-loopback بدون auth",
    "P0",
    "M",
    "M1",
    ["ARC-001"],
    "جدید",
    ["REQ-SEC-01"],
    "bind به 0.0.0.0 بدون auth فعال شروع نمی‌شود؛ token در مسیر امن و با ACL محدود ذخیره می‌شود؛ تست انکار دسترسی بدون token سبز است.",
)
t(
    "SEC-003",
    "جایگزینی auto-approval مبتنی بر annotation با allowlist مهرشده (server + tool + schema hash)",
    "P0",
    "M",
    "M1",
    ["TOOL-006"],
    "SECURITY.md",
    ["REQ-SEC-04"],
    "ابزاری که فقط annotation read-only دارد بدون ورود به allowlist خودکار اجرا نمی‌شود؛ تغییر schema یا نسخه‌ی server مجوز را باطل می‌کند؛ تست «rug-pull» (تغییر schema پس از تأیید) می‌گذرد.",
)
t(
    "SEC-004",
    "pipeline redaction برای API، log، event، prompt و diagnostic + تست canary",
    "P0",
    "M",
    "M1",
    [],
    "PLATFORM §13",
    ["REQ-SEC-05", "NFR-SEC-01"],
    "secret canary در همه‌ی خروجی‌ها جست‌وجو می‌شود و صفر مورد پیدا می‌شود؛ قاعده‌ی redaction یک‌جا تعریف شده است نه پراکنده.",
)
t(
    "SEC-005",
    "محدودسازی مسیر workspace (canonicalization، traversal، symlink escape)",
    "P0",
    "M",
    "M1",
    [],
    "PLATFORM §13",
    ["REQ-SEC-06"],
    "تست‌های `..`، symlink، junction ویندوز، مسیر UNC و نام‌های رزرو شکست می‌خورند؛ تنها ریشه‌های مجاز قابل دسترس‌اند.",
)
t(
    "SEC-006",
    "کنترل prompt-injection: برچسب داده‌ی نامطمئن و ثبات policy",
    "P1",
    "M",
    "M2",
    ["SEC-007"],
    "CHAT-STREAMING §8",
    ["REQ-SEC-07"],
    "متن داخل tool output یا فایل که دستور می‌دهد نمی‌تواند policy یا approval را تغییر دهد؛ مجموعه‌ی تست injection در CI اجرا می‌شود.",
)
t(
    "SEC-007",
    "approval پایدار bind‌شده به hash آرگومان (single-use، expiry، SQLite)",
    "P0",
    "M",
    "M2",
    ["ARC-007", "EVT-001"],
    "EXECUTION-PLAN §6.5",
    ["REQ-SEC-03"],
    "approval با hash کانونی (RFC 8785) ذخیره می‌شود؛ تغییر آرگومان، انقضا یا مصرف قبلی آن را باطل می‌کند؛ restart وضعیت pending را حفظ می‌کند.",
)
t(
    "SEC-008",
    "audit log append-only با زنجیره‌ی hash (tamper-evident)",
    "P1",
    "M",
    "M3",
    ["EVT-001"],
    "SECURITY.md",
    ["REQ-SEC-08"],
    "ویرایش یا حذف رکورد میانی در verify شناسایی می‌شود؛ تغییر policy، approval، نصب extension و lifecycle runtime ثبت می‌شود.",
)
t(
    "SEC-009",
    "بازبینی و sign-off مدل تهدید (STRIDE) و فهرست residual risk",
    "P0",
    "S",
    "M1",
    [],
    "جدید",
    ["REQ-SEC-01", "REQ-SEC-07"],
    "THREAT-MODEL توسط owner بازبینی و امضا شده؛ هر تهدید High به یک تسک یا ریسک پذیرفته‌شده لینک است.",
)
t(
    "SEC-010",
    "اسکن وابستگی/لایسنس و تولید SBOM در CI",
    "P1",
    "S",
    "M3",
    ["QA-001"],
    "PRODUCT §10.2",
    ["REQ-SEC-09"],
    "هر build یک SBOM و گزارش آسیب‌پذیری/لایسنس تولید می‌کند؛ یافته‌ی Critical build را مسدود می‌کند.",
)
t(
    "SEC-011",
    "spike: ایزولاسیون سطح OS برای اجرای ابزار (Job Object/restricted token/WSL/container)",
    "P2",
    "M",
    "M5",
    ["TOOL-008"],
    "SECURITY.md",
    ["REQ-SEC-10"],
    "گزارش مقایسه‌ی گزینه‌ها با PoC برای دست‌کم یکی و ADR جدید؛ محدودیت‌های هر گزینه روی ویندوز ثبت شده است.",
)
# ---------------- TOOL
t(
    "TOOL-001",
    "round-trip واقعی Agent ← PowerShell MCP (`get_powershell_info`)",
    "P0",
    "S",
    "M1",
    ["BASE-006"],
    "P0-04",
    ["REQ-TOOL-02"],
    "transcript شامل tool call و tool result است؛ خروجی در UI دیده می‌شود؛ شواهد ثبت شده است.",
)
t(
    "TOOL-002",
    "تست approval: reject، approve فرمان read-only، تغییر آرگومان، expiry",
    "P0",
    "S",
    "M1",
    ["TOOL-001"],
    "P0-04",
    ["REQ-SEC-03"],
    "reject فرمان را اجرا نمی‌کند؛ approve فقط فرمان بی‌خطر را با stdout و exit code ثبت می‌کند؛ تغییر آرگومان approval را باطل می‌کند؛ هیچ فرمان مخرب اجرا نمی‌شود.",
)
t(
    "TOOL-003",
    "عیب‌یابی desktop-commander و resolution نسخه‌ی npx/node در ویندوز",
    "P0",
    "S",
    "M1",
    ["BASE-001"],
    "P0-05",
    ["REQ-TOOL-01"],
    "stderr و علت خروج استخراج و در گزارش ثبت شده؛ سرور یا سالم می‌شود یا وضعیت degraded با دلیل دقیق در UI دیده می‌شود.",
)
t(
    "TOOL-004",
    "تشخیص MCP تکراری/orphan و supervisor",
    "P1",
    "S",
    "M1",
    ["TOOL-003"],
    "P0-05",
    ["REQ-TOOL-01"],
    "start دوباره یا restart API پردازه‌ی orphan نمی‌سازد؛ تشخیص و پاک‌سازی ایمن آزموده شده است.",
)
t(
    "TOOL-005",
    "چرخه‌ی عمر MCP: initialize timeout، health، retry محدود، stderr tail در UI",
    "P1",
    "M",
    "M1",
    ["TOOL-003"],
    "EXECUTION-PLAN §6.3",
    ["REQ-TOOL-01"],
    "هر MCP یکی از حالت‌های connecting/connected/degraded/failed را با دلیل نشان می‌دهد؛ retry سقف دارد؛ reconnect شمارش می‌شود.",
)
t(
    "TOOL-006",
    "Tool Registry با اعتبارسنجی schema و hash نسخه‌ی schema",
    "P0",
    "M",
    "M1",
    [],
    "جدید",
    ["REQ-TOOL-02"],
    "آرگومان نامعتبر پیش از اجرا رد می‌شود؛ هر ابزار با server identity و schema hash ثبت می‌شود؛ تغییر hash رویداد و هشدار می‌سازد.",
)
t(
    "TOOL-007",
    "سیاست دسترسی ترمینال و ابزار (scopeهای read/write/process/network/browser/admin)",
    "P1",
    "M",
    "M2",
    ["SEC-007", "TOOL-006"],
    "EXECUTION-PLAN §6.2",
    ["REQ-TOOL-03"],
    "هر scope مستقل قابل پیکربندی است؛ حالت‌های read-only ابزار نوشتنی را advertise نمی‌کنند؛ تست matrix سبز است.",
)
t(
    "TOOL-008",
    "Execution Service: سقف زمان/خروجی، kill درخت پردازه، receipt",
    "P1",
    "L",
    "M3",
    ["JOB-005", "ARC-009"],
    "PLATFORM §6",
    ["REQ-TOOL-03", "NFR-OBS-01"],
    "timeout، سقف خروجی و پایان درخت پردازه آزموده شده؛ هر اجرا receipt با session/job/approval/trace دارد؛ خروجی حجیم به artifact می‌رود.",
)
t(
    "TOOL-009",
    "Tool Broker: انتخاب task-aware و بارگذاری lazy schema",
    "P2",
    "M",
    "M4",
    ["TOOL-006", "CTX-002"],
    "CE-0",
    ["REQ-TOOL-04"],
    "تعداد schema ارسالی به مدل در هر گام با مجموعه‌ی لازم محدود است؛ مصرف توکن ابزارها اندازه‌گیری و گزارش می‌شود.",
)
# ---------------- EVT
t(
    "EVT-001",
    "Event Store و append اتمیک (تغییر state + event در یک transaction) با sequence یکنواخت",
    "P0",
    "L",
    "M2",
    ["ARC-007"],
    "CH-07",
    ["REQ-JOB-02", "NFR-REL-02"],
    "تست crash-after-commit هیچ eventی را گم نمی‌کند؛ sequence بدون حفره و یکنواخت است؛ `synchronous=FULL` در پیکربندی DB اعمال و آزموده شده است.",
)
t(
    "EVT-002",
    "endpoint ‏SSE با Last-Event-ID، heartbeat و صف محدود",
    "P0",
    "M",
    "M2",
    ["EVT-001", "ARC-001"],
    "CH-08",
    ["REQ-JOB-06"],
    "قطع و وصل شبکه بدون گم‌شدن event؛ مصرف کننده‌ی کند حافظه‌ی نامحدود نمی‌گیرد؛ درخواست پیش از retention پاسخ `410` با راه‌حل می‌گیرد.",
)
t(
    "EVT-003",
    "اعتبارسنجی envelope با JSON Schema، نسخه‌بندی و catalog رویدادها",
    "P0",
    "S",
    "M2",
    ["EVT-001"],
    "CH-08",
    ["REQ-JOB-02"],
    "هر event پیش از persist با `event-envelope.v1.schema.json` اعتبارسنجی می‌شود؛ catalog در API-CONTRACT با تست هم‌خوان است.",
)
t(
    "EVT-004",
    "کلاینت EventSource در UI (dedupe با event_id، reconnect، مدیریت gap)",
    "P0",
    "M",
    "M2",
    ["EVT-002"],
    "CH-08",
    ["REQ-JOB-06", "REQ-CHAT-04"],
    "refresh مرورگر و قطع شبکه turn را از دست نمی‌دهد؛ eventهای تکراری یک بار رندر می‌شوند؛ ترتیب sequence حفظ می‌شود.",
)
t(
    "EVT-005",
    "سیاست retention و export رویداد",
    "P1",
    "S",
    "M3",
    ["EVT-001"],
    "CHAT-STREAMING §4.4",
    ["NFR-SCAL-01", "REQ-OPS-06"],
    "retention قابل پیکربندی است؛ export قابل حسابرسی و redacted است؛ حذف رویداد audit ممنوع است.",
)
t(
    "EVT-006",
    "انتقال payload حجیم (stdout/stderr) به Artifact Store با offset",
    "P1",
    "M",
    "M3",
    ["EVT-001", "ARC-009"],
    "CH-10",
    ["REQ-CTX-08", "NFR-SCAL-01"],
    "payload بزرگ‌تر از آستانه فقط به‌صورت preview و offset در stream می‌آید؛ بازیابی کامل از artifact ممکن است.",
)
# ---------------- JOB
t(
    "JOB-001",
    "پیاده‌سازی state machine از جدول STATE-MACHINES + تست انطباق خودکار",
    "P0",
    "M",
    "M2",
    ["EVT-001"],
    "EXECUTION-PLAN §8.3",
    ["REQ-JOB-01"],
    "جدول transition به‌صورت داده در کد است؛ تست property-based همه‌ی transitionهای مجاز و غیرمجاز را می‌سنجد؛ transition نامعتبر `job.invalid_transition` برمی‌گرداند.",
)
t(
    "JOB-002",
    "ایجاد job پایدار و claim worker با lease",
    "P0",
    "M",
    "M2",
    ["JOB-001"],
    "ROADMAP Phase 2",
    ["REQ-JOB-01"],
    "در هر لحظه حداکثر یک lease فعال برای هر job (قید یکتایی DB)؛ claim همزمان دو worker فقط یکی را موفق می‌کند.",
)
t(
    "JOB-003",
    "heartbeat و reaper انقضای lease ← RECOVERABLE",
    "P0",
    "M",
    "M2",
    ["JOB-002"],
    "ROADMAP Phase 2",
    ["REQ-JOB-03"],
    "قطع heartbeat پس از TTL job را RECOVERABLE می‌کند؛ worker زنده هرگز اشتباهاً reap نمی‌شود (تست ساعت جعلی).",
)
t(
    "JOB-004",
    "pause/resume/cancel در مرز امن",
    "P0",
    "M",
    "M2",
    ["JOB-002"],
    "ROADMAP Phase 2",
    ["REQ-JOB-05"],
    "pause فقط در مرز گام اثر می‌کند؛ cancel ابزار فعال را طبق semantics خودش متوقف و وضعیت نهایی را ثبت می‌کند؛ قطع مرورگر job را متوقف نمی‌کند.",
)
t(
    "JOB-005",
    "intent/receipt ابزار، idempotency key و reconciliation",
    "P0",
    "L",
    "M2",
    ["JOB-002", "SEC-007"],
    "ROADMAP Phase 2",
    ["REQ-JOB-04", "REQ-SEC-03"],
    "intent پیش از اثر جانبی و receipt پس از آن ذخیره می‌شود؛ پس از crash نتیجه‌ی نامعلوم قبل از retry reconcile می‌شود؛ عملیات non-idempotent هرگز کورکورانه تکرار نمی‌شود.",
)
t(
    "JOB-006",
    "checkpoint و recovery پس از restart (سناریوی DoD فاز ۲ به‌صورت E2E)",
    "P0",
    "L",
    "M2",
    ["JOB-003", "JOB-005"],
    "ROADMAP Phase 2 DoD",
    ["REQ-JOB-03", "NFR-REL-01"],
    "سناریو: اجرای task، بستن مرورگر، restart پردازه‌ی web، reconnect با job id و ادامه بدون از دست رفتن اقدام‌های انجام‌شده و بدون تکرار اثر جانبی نامعلوم.",
)
t(
    "JOB-007",
    "سقف همزمانی و admission control وابسته به منابع",
    "P1",
    "M",
    "M3",
    ["JOB-002", "MDL-011"],
    "ROADMAP Phase 2",
    ["REQ-JOB-07", "NFR-RES-01"],
    "job بیش از سقف در QUEUED می‌ماند؛ کمبود headroom منابع admission را با دلیل رد می‌کند.",
)
t(
    "JOB-008",
    "تست تزریق خطا (kill در هر transition و بین intent و receipt)",
    "P1",
    "M",
    "M3",
    ["JOB-006"],
    "جدید",
    ["NFR-REL-01", "NFR-REL-02"],
    "100٪ سناریوهای تزریق‌شده به حالت recoverable می‌رسند و بدون اثر جانبی تکراری ادامه می‌دهند؛ گزارش در evidence ثبت می‌شود.",
)
t(
    "JOB-009",
    "idempotency key برای submit تکراری turn/job",
    "P1",
    "S",
    "M2",
    ["JOB-002"],
    "CH-07",
    ["REQ-JOB-08"],
    "ارسال تکراری با همان کلید همان turn_id را برمی‌گرداند و job دوم نمی‌سازد.",
)
# ---------------- CHAT
t(
    "CHAT-001",
    "انتخاب مدل/runtime در هر session و ثبت در transcript (CH-01)",
    "P1",
    "M",
    "M2",
    ["ARC-007"],
    "CH-01",
    ["REQ-CHAT-01"],
    "مدل نامشخص اجازه‌ی submit نمی‌دهد؛ تغییر مدل در میانه‌ی session به‌صورت event ثبت می‌شود؛ حالت‌های Offline/Loading/Busy در composer دیده می‌شوند.",
)
t(
    "CHAT-002",
    "کنترل‌های generation وابسته به capability (Effort/Thinking/sampling) (CH-02)",
    "P1",
    "M",
    "M3",
    ["MDL-001", "CHAT-001"],
    "CH-02",
    ["REQ-CHAT-06"],
    "کنترل Effort فقط برای مدل پشتیبان نمایش داده می‌شود؛ min/max/default از capability واقعی می‌آید؛ مقدار requested و effective در trace است.",
)
t(
    "CHAT-003",
    "Chat Playground: stop/regenerate/edit/continue، prompt preview، fork/export (CH-03)",
    "P1",
    "L",
    "M5",
    ["CHAT-008", "CHAT-009"],
    "CH-03",
    ["REQ-CHAT-02"],
    "همه‌ی کنترل‌ها با مدل واقعی E2E آزموده شده‌اند؛ stop فقط request را لغو می‌کند.",
)
t(
    "CHAT-004",
    "حالت‌های Harness (Chat/Ask/Plan/Build/Debug/Review) متصل به policy (CH-04)",
    "P1",
    "M",
    "M5",
    ["TOOL-007", "CHAT-007"],
    "CH-04",
    ["REQ-CHAT-08"],
    "حالت read-only ابزار نوشتنی را به مدل نشان نمی‌دهد و اجرا نمی‌کند؛ تست matrix حالت×ابزار سبز است.",
)
t(
    "CHAT-005",
    "چرخه‌ی اجرای harness: resolve→plan→context→infer→parse→policy→approval→execute→reconcile→verify→persist (CH-05)",
    "P0",
    "L",
    "M2",
    ["CHAT-007", "JOB-005"],
    "CH-05",
    ["REQ-CHAT-03", "NFR-OBS-01"],
    "هر گام trace id، status و duration دارد؛ timeout نتیجه‌ی مبهم را unknown/reconcilable می‌کند؛ cancel مستقل از پردازه‌ی مدل است.",
)
t(
    "CHAT-006",
    "بازبینی UI چت و Workbench، تفکیک Playground از Workbench (CH-06)",
    "P1",
    "M",
    "M5",
    ["UI-003"],
    "CH-06",
    ["REQ-UI-01", "REQ-UI-02"],
    "screenshot test در 1920×1080 و viewportهای کوچک‌تر؛ هیچ تنظیم مهمی فقط در JSON نیست؛ حالت‌های offline/loading/unsupported/approval/error دیده می‌شوند.",
)
t(
    "CHAT-007",
    "TurnCoordinator مبتنی بر state machine به‌جای حلقه‌ی بازگشتی `AgentService` (CH-07)",
    "P0",
    "L",
    "M2",
    ["JOB-002", "EVT-001"],
    "CH-07",
    ["REQ-AGT-01", "REQ-CHAT-03", "REQ-JOB-01"],
    "turn تا stop condition یا approval ادامه می‌یابد؛ هر transition در Event Store ثبت می‌شود؛ cancel/pause/timeout مستقل از اتصال مرورگرند؛ سقف گام و زمان اعمال می‌شود.",
)
t(
    "CHAT-008",
    "API turn: POST←202 با events_url، SSE، cancel (CH-08)",
    "P0",
    "M",
    "M2",
    ["CHAT-007", "EVT-002"],
    "CH-08",
    ["REQ-JOB-06", "REQ-CHAT-02"],
    "POST فوراً turn_id/job_id/events_url می‌دهد؛ cancel به request مدل وصل است و runtime را نمی‌کشد؛ `/api/chat` فقط تا مهاجرت UI می‌ماند.",
)
t(
    "CHAT-009",
    "stream توکن از llama.cpp و inference metrics (TTFT، prefill، decode rate) (CH-09)",
    "P0",
    "L",
    "M2",
    ["CHAT-008"],
    "CH-09",
    ["REQ-CHAT-02", "REQ-MDL-08"],
    "deltaها به UI می‌رسند؛ آرگومان‌های ناقص tool-call بدون اجرای زودهنگام buffer و validate می‌شوند؛ metric ناموجود null است نه صفر.",
)
t(
    "CHAT-010",
    "Activity Timeline و progress summary امن (CH-10)",
    "P0",
    "L",
    "M2",
    ["CHAT-008", "EVT-004"],
    "CH-10",
    ["REQ-CHAT-04", "REQ-CHAT-05"],
    "هر tool request، approval، stdout/stderr، exit code و result گروه trace جدا دارد؛ chain-of-thought خام، promptهای داخلی و secret در هیچ خروجی دیده نمی‌شود (تست).",
)
t(
    "CHAT-011",
    "lifecycle load مدل و وضعیت runtime (CH-11)",
    "P1",
    "M",
    "M3",
    ["MDL-001"],
    "CH-11",
    ["REQ-CHAT-07", "REQ-MDL-10"],
    "حالت‌های discovered…ready/failed از لاگ و health واقعی می‌آیند؛ درصد فقط اگر engine بدهد؛ restart API مدل فعال را unload نمی‌کند.",
)
t(
    "CHAT-012",
    "ماتریس تست و release gate چت (CH-12)",
    "P0",
    "M",
    "M2",
    ["CHAT-010", "JOB-006"],
    "CH-12",
    ["REQ-CHAT-03", "REQ-QA-01"],
    "حداقل دو چرخه‌ی مدل→ابزار→نتیجه→مدل E2E؛ قطع شبکه و reconnect با Last-Event-ID؛ refresh مرورگر job را از دست نمی‌دهد؛ stop مدل را لغو می‌کند نه runtime را.",
)
# ---------------- MDL
t(
    "MDL-001",
    "رابط Runtime Adapter + پیاده‌سازی llama.cpp + کیت تست قرارداد",
    "P0",
    "L",
    "M3",
    ["ARC-002"],
    "ROADMAP Phase 1",
    ["REQ-MDL-04", "REQ-QA-02"],
    "رابط قابلیت‌ها، اعتبارسنجی load، load/unload، effective config و health را پوشش می‌دهد؛ کیت قرارداد روی llama.cpp و یک adapter ساختگی می‌گذرد.",
)
t(
    "MDL-002",
    "اعتبارسنجی metadata GGUF روی معماری‌ها و نسخه‌های مختلف (fixture)",
    "P1",
    "M",
    "M3",
    [],
    "ROADMAP Phase 1",
    ["REQ-MDL-02"],
    "مجموعه‌ی fixture چند معماری؛ metadata ناقص «unknown» می‌شود؛ ورودی مخرب/بسیار بزرگ با سقف اندازه رد می‌شود.",
)
t(
    "MDL-003",
    "Model Catalog: کامل‌بودن shard، checksum و رکورد پایدار",
    "P1",
    "M",
    "M3",
    ["MDL-002"],
    "EXECUTION-PLAN §3",
    ["REQ-MDL-01"],
    "shard ناقص، تکراری یا غیرقابل‌دسترس گزارش می‌شود؛ checksum ثبت و بازبینی می‌شود؛ اسکن وزن مدل را بارگذاری نمی‌کند.",
)
t(
    "MDL-004",
    "Resource Planner با confidence band و کالیبراسیون در برابر مصرف واقعی",
    "P1",
    "L",
    "M3",
    ["MDL-002", "MDL-011"],
    "ROADMAP Phase 1",
    ["REQ-MDL-05"],
    "هر عدد منبع و confidence دارد؛ خطای تخمین در برابر مصرف واقعی اندازه‌گیری و نمایش داده می‌شود؛ هیچ کنترل «درصد SSD» وجود ندارد.",
)
t(
    "MDL-005",
    "مدل پاسخ setting-resolution (applied/accepted/capped/unsupported/ignored/failed)",
    "P0",
    "M",
    "M3",
    ["MDL-001"],
    "ADR-004",
    ["REQ-MDL-03"],
    "هر تنظیم درخواستی دقیقاً یک وضعیت و توضیح دارد؛ هیچ تنظیمی بی‌صدا حذف نمی‌شود؛ تست قرارداد adapter آن را می‌سنجد.",
)
t(
    "MDL-006",
    "UI load wizard (Basic/Performance/Memory/Advanced) مبتنی بر capability",
    "P1",
    "L",
    "M5",
    ["MDL-005", "UI-003"],
    "ROADMAP Phase 1",
    ["REQ-MDL-04", "REQ-UI-02"],
    "گزینه‌ی ناپشتیبانی‌شده غیرفعال با دلیل نمایش داده می‌شود؛ requested در برابر effective دیده می‌شود.",
)
t(
    "MDL-007",
    "Profileها (global، per-model، per-engine، per-hardware، per-task)",
    "P1",
    "M",
    "M3",
    ["MDL-005"],
    "MODEL-STUDIO §7",
    ["REQ-MDL-07"],
    "profile به‌صورت load intent نرمال ذخیره و روی سخت‌افزار جدید دوباره اعتبارسنجی می‌شود.",
)
t(
    "MDL-008",
    "Telemetry منابع (RSS، device، pagefile) با «unavailable» صریح",
    "P1",
    "L",
    "M3",
    ["MDL-011"],
    "ROADMAP Phase 1",
    ["REQ-MDL-08"],
    "متریک ناموجود هرگز صفر نمایش داده نمی‌شود؛ RSS پردازه از RAM کل سیستم جدا است.",
)
t(
    "MDL-009",
    "preflight و rollback load ناموفق با تشخیص typed",
    "P1",
    "M",
    "M3",
    ["MDL-004", "MDL-005"],
    "ROADMAP Phase 1",
    ["REQ-MDL-06", "NFR-RES-01"],
    "کمبود headroom قبل از launch هشدار/توقف می‌دهد؛ load ناموفق آرگومان یا قید رد‌شده را نام می‌برد و محیط را برمی‌گرداند.",
)
t(
    "MDL-010",
    "adapterهای LM Studio و Ollama",
    "P2",
    "L",
    "M6",
    ["MDL-001"],
    "ROADMAP Phase 1",
    ["REQ-MDL-09"],
    "هر دو adapter کیت قرارداد را می‌گذرانند؛ محدودیت‌های هر engine در ماتریس قابلیت ثبت است.",
)
t(
    "MDL-011",
    "Hardware Inventory (CPU/RAM/GPU/VRAM/disk) و snapshot منابع",
    "P1",
    "M",
    "M3",
    [],
    "PLATFORM §6",
    ["REQ-MDL-05"],
    "inventory بدون بارگذاری مدل کار می‌کند؛ نبود GPU یا driver باعث خرابی بقیه‌ی Studio نمی‌شود (graceful degradation).",
)
t(
    "MDL-012",
    "research track: امکان‌سنجی مدل‌های بسیار بزرگ (DeepSeek V4.1 Flash)",
    "P2",
    "L",
    "M6",
    ["MDL-008"],
    "PRODUCT §6.4",
    ["REQ-MDL-05"],
    "نتیجه به‌صورت viable/experimental/infeasible با benchmark روی سخت‌افزار مشخص ثبت می‌شود؛ تا آن زمان هیچ ادعای پشتیبانی محلی در README/UI نیست.",
)
# ---------------- CTX
t(
    "CTX-001",
    "registry tokenizer (exact / usage / family / estimate) با برچسب منبع",
    "P0",
    "L",
    "M4",
    ["MDL-001"],
    "ROADMAP Phase 3",
    ["REQ-CTX-03"],
    "هر شمارش برچسب منبع و confidence دارد؛ تخمین هرگز «exact» نمایش داده نمی‌شود؛ خطای تخمین در برابر usage سرور سنجیده می‌شود.",
)
t(
    "CTX-002",
    "Context Pack builder در مسیر واقعی Agent (با رزرو خروجی و margin)",
    "P0",
    "L",
    "M4",
    ["CTX-001", "CHAT-007"],
    "ROADMAP Phase 3",
    ["REQ-CTX-02"],
    "هیچ درخواستی عمداً بیش از بودجه نیست؛ محتوای protected هرگز حذف نمی‌شود و در صورت عدم جا شدن `context.budget_blocked` داده می‌شود؛ جفت tool call/result شکسته نمی‌شود.",
)
t(
    "CTX-003",
    "project indexer با hash و line range و به‌روزرسانی افزایشی",
    "P1",
    "L",
    "M4",
    ["ARC-009"],
    "EXECUTION-PLAN §9.2",
    ["REQ-CTX-04"],
    "تغییر فایل chunkهای وابسته را stale می‌کند؛ خطای parse شمارش می‌شود؛ ایندکس‌کردن فایل‌های حجیم/باینری سقف دارد.",
)
t(
    "CTX-004",
    "retrieval ترکیبی (lexical-first) با provenance",
    "P1",
    "L",
    "M4",
    ["CTX-003"],
    "EXECUTION-PLAN §9.3",
    ["REQ-CTX-04"],
    "هر evidence مسیر، بازه‌ی خط و hash دارد؛ snippet با فایل فعلی hash-match می‌شود وگرنه مردود است.",
)
t(
    "CTX-005",
    "compaction سلسله‌مراتبی با زنجیره‌ی provenance و quality gate",
    "P0",
    "L",
    "M4",
    ["CTX-002", "ARC-007"],
    "ADR-002",
    ["REQ-CTX-01", "REQ-CTX-05"],
    "transcript هرگز حذف نمی‌شود؛ هدف، قیود، approvalهای معلق، مسیر/hash فایل‌های تغییر‌یافته و گام بعدی در تست بقا حفظ می‌شود؛ summary خالی/نامعتبر fail-closed است.",
)
t(
    "CTX-006",
    "externalization خروجی ابزار و truncation تطبیقی",
    "P1",
    "M",
    "M4",
    ["EVT-006", "CTX-002"],
    "PLATFORM §7.3",
    ["REQ-CTX-08"],
    "prompt فقط preview محدود و ارجاع artifact می‌گیرد؛ بازیابی بخش دقیق به‌درخواست مدل ممکن است.",
)
t(
    "CTX-007",
    "memory planes و memory browser (pin/edit/archive، تناقض‌یابی)",
    "P1",
    "L",
    "M4",
    ["CTX-005"],
    "AGENT-RUNTIME §3",
    ["REQ-CTX-07"],
    "هر آیتم provenance و lifecycle دارد؛ قید کاربر بر summary مدل اولویت دارد؛ تناقض‌ها علامت می‌خورند.",
)
t(
    "CTX-008",
    "Context inspector در UI (بودجه به تفکیک دسته، اندازه‌ی corpus جدا از پنجره‌ی مدل)",
    "P1",
    "M",
    "M5",
    ["CTX-002", "UI-003"],
    "ROADMAP Phase 3",
    ["REQ-CTX-06"],
    "مصرف هر دسته و تاریخچه‌ی compaction دیده می‌شود؛ corpus هرگز «context window» نامیده نمی‌شود.",
)
t(
    "CTX-009",
    "suite استرس 8K/16K/32K و تست بقای compaction",
    "P0",
    "L",
    "M4",
    ["CTX-005"],
    "ROADMAP Phase 3 DoD",
    ["REQ-CTX-09", "NFR-CTX-01"],
    "جلسه‌ی چندساعته‌ی شبیه‌سازی‌شده روی 8K هرگز از بودجه عبور نمی‌کند؛ نتایج در evidence و regression gate ثبت می‌شود.",
)
t(
    "CTX-010",
    "مجموعه‌ی ارزیابی retrieval (precision@k و source coverage)",
    "P1",
    "M",
    "M4",
    ["CTX-004"],
    "EXECUTION-PLAN §20",
    ["REQ-CTX-04"],
    "سنجه‌ها روی مجموعه‌ی ثابت اندازه‌گیری و در هر تغییر retrieval مقایسه می‌شوند.",
)
# ---------------- AGT
t(
    "AGT-001",
    "مدل plan/task graph با معیار پذیرش و پیشرفت زنده",
    "P1",
    "M",
    "M5",
    ["CHAT-007"],
    "ROADMAP Phase 4",
    ["REQ-AGT-02"],
    "plan ذخیره، قابل ویرایش و به job/steps لینک است؛ UI پیشرفت واقعی (نه ساختگی) نشان می‌دهد.",
)
t(
    "AGT-002",
    "قرارداد و scheduler زیرعامل‌ها",
    "P1",
    "L",
    "M5",
    ["JOB-006", "SEC-007", "AGT-001"],
    "EXECUTION-PLAN §10.3",
    ["REQ-AGT-03"],
    "زیرعامل نمی‌تواند مجوز خود را ارتقا دهد؛ بودجه‌ی context/زمان/گام اعمال می‌شود؛ والد خروجی را verify می‌کند.",
)
t(
    "AGT-003",
    "ویرایش فایل، diff و حلقه‌ی verification (تست/diff پیش از اعلام پایان)",
    "P1",
    "L",
    "M5",
    ["SEC-005", "TOOL-008"],
    "EXECUTION-PLAN §10.4",
    ["REQ-AGT-05"],
    "پایان task فقط پس از اجرای معیارها و نمایش diff؛ ویرایش خارج از scope رد می‌شود.",
)
t(
    "AGT-004",
    "ایزولاسیون ویرایش همزمان (worktree یا مالکیت فایل)",
    "P2",
    "M",
    "M5",
    ["AGT-002"],
    "AGENT-RUNTIME §9",
    ["REQ-AGT-04"],
    "دو زیرعامل همزمان روی یک فایل تداخل نمی‌سازند؛ تضاد توسط والد حل می‌شود.",
)
t(
    "AGT-005",
    "قواعد ایمنی agent: سقف گام/زمان/بودجه و stop conditionهای قابل پیکربندی",
    "P1",
    "M",
    "M3",
    ["CHAT-007"],
    "EXECUTION-PLAN §18",
    ["REQ-AGT-01", "NFR-RES-01"],
    "رسیدن به هر سقف turn را با دلیل متوقف می‌کند؛ آستانه‌ها پیکربندی‌پذیرند و مقدار پیش‌فرض از baseline می‌آید.",
)
# ---------------- UI
t(
    "UI-001",
    "تصمیم frontend (ADR-010) و اثبات مفهوم یک پنل زنده با SSE",
    "P0",
    "S",
    "M1",
    [],
    "EXECUTION-PLAN §23",
    ["REQ-UI-01"],
    "ADR-010 نهایی؛ PoC یک پنل timeline با EventSource و مهاجرت تدریجی (strangler) اثبات شده است.",
)
t(
    "UI-002",
    "design system و baseline دسترس‌پذیری",
    "P1",
    "L",
    "M5",
    ["UI-001"],
    "EXECUTION-PLAN §11.4",
    ["NFR-USAB-01"],
    "tokenها، مولفه‌های پایه و راهنمای دسترس‌پذیری مستند؛ بررسی خودکار a11y در CI.",
)
t(
    "UI-003",
    "پوسته‌ی Workbench (project، session، پنل‌ها)",
    "P1",
    "L",
    "M5",
    ["UI-002", "ARC-001"],
    "ROADMAP Phase 4",
    ["REQ-UI-01"],
    "پنل‌های plan، context، tools، approvals، terminal و artifacts جداگانه و قابل دسترسی با کیبورد.",
)
t(
    "UI-004",
    "file explorer، code viewer و diff/patch review",
    "P1",
    "L",
    "M5",
    ["UI-003", "AGT-003"],
    "ROADMAP Phase 4",
    ["REQ-UI-01"],
    "diff از تغییرات واقعی agent ساخته می‌شود؛ رد/پذیرش patch ثبت می‌شود.",
)
t(
    "UI-005",
    "پنل ترمینال و process manager",
    "P1",
    "L",
    "M5",
    ["UI-003", "TOOL-008"],
    "ROADMAP Phase 4",
    ["REQ-UI-01"],
    "خروجی زنده، توقف و دیدن scope مجوز؛ خروجی حجیم از artifact بارگذاری می‌شود.",
)
t(
    "UI-006",
    "Job monitor (pause/resume/cancel/reconnect/recover)",
    "P1",
    "M",
    "M5",
    ["UI-003", "JOB-004"],
    "ROADMAP Phase 4",
    ["REQ-UI-01"],
    "وضعیت job پس از restart بازیابی و کنترل‌ها مطابق state machine فعال/غیرفعال می‌شوند.",
)
t(
    "UI-007",
    "E2E (Playwright) و screenshot acceptance",
    "P1",
    "L",
    "M5",
    ["UI-003"],
    "CH-06",
    ["REQ-UI-01"],
    "سناریوهای اصلی در 1920×1080 و viewport کوچک‌تر در CI اجرا می‌شوند؛ مسیرهای کیبورد پوشش داده شده است.",
)
t(
    "UI-008",
    "RTL و i18n en-US/fa-IR",
    "P2",
    "M",
    "M5",
    ["UI-002"],
    "جدید",
    ["NFR-USAB-01", "REQ-UI-03"],
    "جهت پیام‌ها و composer ورودی به‌درستی تشخیص داده می‌شود؛ فارسی/عربی RTL و شناسه‌های لاتین، کد و آرگومان‌های ساختاری LTR می‌مانند.",
)
# ---------------- QA
t(
    "QA-001",
    "pipeline CI: unit/contract/integration + lint و type-check",
    "P0",
    "M",
    "M0",
    ["BASE-003"],
    "EXECUTION-PLAN §12.1",
    ["REQ-QA-01"],
    "CI روی هر PR اجرا و نتیجه artifact می‌شود؛ شکست تست merge را مسدود می‌کند.",
)
t(
    "QA-002",
    "کیت تست قرارداد adapter (runtime و tool)",
    "P1",
    "M",
    "M3",
    ["MDL-001", "TOOL-006"],
    "ADR-004",
    ["REQ-QA-02"],
    "یک suite مشترک برای همه‌ی adapterها؛ adapter جدید بدون گذراندن آن «supported» نمی‌شود.",
)
t(
    "QA-003",
    "سناریوهای امنیتی خودکار (traversal، injection، bypass approval، canary secret)",
    "P0",
    "L",
    "M2",
    ["SEC-004", "SEC-005", "SEC-007"],
    "EXECUTION-PLAN §12.2",
    ["REQ-SEC-03", "REQ-SEC-06", "NFR-SEC-01"],
    "هر سناریو یک تست خودکار دارد؛ شکست هر کدام release gate را می‌بندد.",
)
t(
    "QA-004",
    "بودجه‌ها و benchmark عملکرد (startup، SSE latency، health زیر بار load)",
    "P1",
    "M",
    "M3",
    ["BASE-006", "MDL-008"],
    "EXECUTION-PLAN §12.3",
    ["NFR-PERF-01", "NFR-PERF-02", "NFR-PERF-03"],
    "مقادیر هدف از اندازه‌گیری M0/M3 کالیبره و به‌صورت regression gate فعال می‌شوند.",
)
t(
    "QA-005",
    "خودکارسازی evidence (command، exit code، log، نسخه) برای هر task",
    "P1",
    "S",
    "M1",
    ["BASE-001"],
    "EXECUTION-PLAN §17",
    ["REQ-QA-01"],
    "قالب گزارش task به‌صورت فایل تولید می‌شود؛ PR بدون evidence ناقص علامت می‌خورد.",
)
# ---------------- OPS
t(
    "OPS-001",
    "ابزار snapshot تاریخ‌دار baseline (جایگزین ثبت دستی)",
    "P1",
    "S",
    "M0",
    ["BASE-001"],
    "EXECUTION-PLAN §3",
    ["REQ-QA-01"],
    "snapshot جدید در `docs/evidence/` با نام تاریخ‌دار و بدون secret ساخته می‌شود؛ snapshotهای قبلی تغییر نمی‌کنند.",
)
t(
    "OPS-002",
    "فرمان `doctor` با خروجی redacted و قابل export",
    "P1",
    "M",
    "M3",
    ["BASE-005", "SEC-004"],
    "PRODUCT §10.3",
    ["REQ-OPS-03"],
    "همه‌ی موارد §10.3 را جمع می‌کند؛ مسیرهای خصوصی و secretها طبق policy redact می‌شوند.",
)
t(
    "OPS-003",
    "bootstrap تک‌فرمانی روی ویندوز تمیز",
    "P1",
    "L",
    "M6",
    ["OPS-002", "OPS-007"],
    "PRODUCT §9",
    ["REQ-OPS-04", "NFR-PORT-01"],
    "روی VM تمیز با یک فرمان نصب و سلامت‌سنجی می‌شود؛ هیچ مسیر مطلق ماشین در قرارداد نیست.",
)
t(
    "OPS-004",
    "UX و فرمان backup/restore و retention",
    "P1",
    "M",
    "M6",
    ["BASE-002", "ARC-009"],
    "EXECUTION-PLAN §13.2",
    ["REQ-OPS-02"],
    "restore روی ماشین دوم موفق و مستند است.",
)
t(
    "OPS-005",
    "update و rollback ایمن",
    "P1",
    "L",
    "M6",
    ["OPS-004"],
    "EXECUTION-PLAN §13.3",
    ["REQ-OPS-05"],
    "update شکست‌خورده به نسخه‌ی قبلی با داده‌ی سالم برمی‌گردد (تست).",
)
t(
    "OPS-006",
    "observability: لاگ ساخت‌یافته، trace id، متریک، diagnostic bundle",
    "P1",
    "L",
    "M3",
    ["EVT-001", "SEC-004"],
    "PLATFORM §2",
    ["REQ-OPS-06", "NFR-OBS-01"],
    "هر اجرای ابزار به session/job/approval/trace لینک است؛ bundle redacted و قابل export است.",
)
t(
    "OPS-007",
    "data root قابل‌تنظیم و preflight فضای آزاد (ممنوعیت پیش‌فرض C:)",
    "P0",
    "M",
    "M1",
    [],
    "EXECUTION-PLAN §2",
    ["REQ-OPS-01"],
    "مسیر data/cache/temp/log/artifact قابل تنظیم است؛ پیش از عملیات حجیم فضای آزاد بررسی و در کمبود، عملیات متوقف می‌شود.",
)
# ---------------- REL
t(
    "REL-001",
    "تصمیم لایسنس و بازبینی مالکیت/وابستگی‌ها (OD-008)",
    "P1",
    "S",
    "M6",
    ["SEC-010"],
    "EXECUTION-PLAN §19",
    ["REQ-REL-01"],
    "لایسنس انتخاب و فایل LICENSE و گزارش وابستگی‌ها منتشر شده است.",
)
t(
    "REL-002",
    "installer امضاشده و کانال update",
    "P2",
    "L",
    "M6",
    ["OPS-005"],
    "ROADMAP Phase 5",
    ["REQ-REL-02"],
    "installer امضا و روی ویندوز تمیز آزموده شده است.",
)
t(
    "REL-003",
    "چک‌لیست release، changelog و known issues",
    "P1",
    "S",
    "M6",
    [],
    "EXECUTION-PLAN §14",
    ["REQ-QA-01"],
    "هر release شامل changelog، known issues، شواهد تست و ماتریس سخت‌افزار/engine پشتیبانی‌شده است.",
)
t(
    "REL-004",
    "تست نصب روی ماشین دوم تمیز (DoD فاز ۵ ROADMAP)",
    "P1",
    "M",
    "M6",
    ["OPS-003", "OPS-004"],
    "ROADMAP Phase 5 DoD",
    ["REQ-OPS-04"],
    "نصب، انتخاب مدل، import MCP، restore پروژه و اجرای job امن با audit کامل روی ماشین دوم گزارش شده است.",
)
# ---------------- CE
t(
    "CE-000",
    "پلتفرم connector (manifest، registry، discovery، version pinning) (CE-0)",
    "P2",
    "L",
    "M6",
    ["TOOL-006", "SEC-003", "JOB-006"],
    "CE-0",
    ["REQ-CE-01"],
    "یک connector نمونه با manifest ثبت، کشف و pin می‌شود؛ بدون grant سیاست غیرفعال می‌ماند.",
)
t(
    "CE-001",
    "LSP/DAP adapters و اتصال editor/debugger به project session",
    "P1",
    "M",
    "M5",
    ["CE-000", "TOOL-010", "TOOL-012"],
    "CE-1",
    ["REQ-CE-01"],
    "LSP/DAP serverها در نسخه‌های مشخص discover و launch می‌شوند؛ root و process scope پروژه اعمال می‌شود؛ diagnostics، symbols و debug session با timeout/stop و evidence آزموده می‌شود.",
)
t(
    "CE-002",
    "Blender vertical slice (CE-2)",
    "P2",
    "L",
    "M6",
    ["CE-000"],
    "CE-2",
    ["REQ-CE-01"],
    "نسخه‌ی Blender و schema ابزار گواهی؛ Python دلخواه با approval و ایزولاسیون جدا؛ undo/recovery آزموده.",
)
t(
    "CE-003",
    "برنامه‌ی rollout و compatibility matrix برای Adobe/Video connectorها",
    "P2",
    "S",
    "M6",
    ["CE-014", "CE-015", "CE-016"],
    "CE-3",
    ["REQ-CE-01", "REQ-CE-03"],
    "هر برنامه در task مستقل نسخه، قابلیت، permission و smoke evidence دارد؛ این task فقط ماتریس یکپارچه و release status را کنترل می‌کند.",
)
t(
    "CE-004",
    "برنامه‌ی rollout و compatibility matrix برای DCC/Real-time/CAD",
    "P2",
    "S",
    "M6",
    ["CE-010", "CE-011", "CE-012", "CE-013", "CE-017"],
    "CE-4",
    ["REQ-CE-01", "REQ-CE-03"],
    "هر برنامه در task مستقل version/capability/permission/evidence دارد؛ این task ماتریس سازگاری و سطح پشتیبانی را یکپارچه می‌کند.",
)
t(
    "CE-005",
    "workflow بین‌برنامه‌ای و render queue",
    "P2",
    "L",
    "M6",
    ["CE-002", "JOB-007", "CE-014", "CE-015", "CE-016"],
    "CE-5",
    ["REQ-CE-01", "REQ-CE-03"],
    "یک workflow نمونه Blender→After Effects یا Blender→Premiere با asset manifest، رزرو CPU/GPU/disk، resume/cancel، اعتبارسنجی خروجی و audit trail اجرا می‌شود.",
)
t(
    "CE-006",
    "certification harness برای Core Engineering و Blender",
    "P1",
    "M",
    "M5",
    ["CE-000", "CE-001", "CE-002"],
    "CE-6",
    ["REQ-CE-01"],
    "suite قرارداد مشترک برای Core Engineering و Blender از smoke، permission, timeout, recovery و artifact validation عبور می‌کند؛ connector تأییدنشده certified نامیده نمی‌شود.",
)

t(
    "TOOL-011",
    "Windows PowerShell execution adapter با policy، process supervision و output caps",
    "P0",
    "M",
    "M2",
    ["TOOL-007", "JOB-005", "BASE-006"],
    "EXECUTION-PLAN §6، §10",
    ["REQ-TOOL-05"],
    "فرمان در workspace مجاز با approval دقیق اجرا می‌شود؛ stdout/stderr/exit code، duration و process tree ثبت می‌شوند؛ timeout و output cap آزموده می‌شوند.",
)
t(
    "TOOL-012",
    "Git read-only status/diff adapter برای project workspace",
    "P0",
    "M",
    "M2",
    ["TOOL-010", "TOOL-007"],
    "EXECUTION-PLAN §10",
    ["REQ-TOOL-05"],
    "status، diff و branch metadata برای repo scope درست خوانده می‌شود؛ path escape رد می‌شود؛ اجرای read-only هیچ index/worktree را تغییر نمی‌دهد.",
)
t(
    "TOOL-013",
    "Build/test runner با allowlisted commands و durable receipts",
    "P0",
    "M",
    "M2",
    ["TOOL-011", "TOOL-012", "JOB-005"],
    "EXECUTION-PLAN §10",
    ["REQ-TOOL-05"],
    "فرمان‌های build/test پیکربندی‌شده در workspace اجرا می‌شوند؛ timeout، process tree، output cap، exit code و artifact evidence ثبت می‌شوند.",
)
t(
    "CE-007",
    "Language/toolchain profiles و adapterهای compiler/test برای زبان‌های اصلی",
    "P1",
    "M",
    "M5",
    ["CE-001", "TOOL-013"],
    "CE-1",
    ["REQ-CE-01"],
    "هر language profile نسخه‌ی compiler/runtime و فرمان build/test را معرفی می‌کند؛ fixture پروژه برای زبان‌های انتخابی build/test می‌شود؛ محدودیت نسخه ثبت می‌شود.",
)
t(
    "CE-008",
    "Docker/Compose و CI/CD adapters با project-scoped permissions",
    "P1",
    "L",
    "M5",
    ["CE-007", "JOB-006"],
    "CE-1",
    ["REQ-CE-01"],
    "container و pipeline فقط با permission grant اجرا می‌شوند؛ secrets به prompt/log وارد نمی‌شوند؛ lifecycle، logs، cancellation و failure evidence آزموده می‌شود.",
)
t(
    "CE-009",
    "Database development adapters و migration/test workflow",
    "P1",
    "M",
    "M5",
    ["CE-001", "CE-007"],
    "CE-1",
    ["REQ-CE-01"],
    "حداقل دو موتور دیتابیس از نظر discovery، schema inspection، migration/test command و credential redaction با fixture آزمایش می‌شوند.",
)
t(
    "CE-010",
    "Unreal Engine connector و asset/build workflow",
    "P2",
    "L",
    "M6",
    ["CE-000"],
    "CE-4",
    ["REQ-CE-01", "REQ-CE-03"],
    "version-pinned Unreal project discovery، asset inspection، build/render task و cancellation در fixture project آزموده می‌شود؛ unsupported APIs صریح اعلام می‌شوند.",
)
t(
    "CE-011",
    "Unity connector و project/build workflow",
    "P2",
    "L",
    "M6",
    ["CE-000"],
    "CE-4",
    ["REQ-CE-01", "REQ-CE-03"],
    "version-pinned Unity project discovery، asset inspection، build/test و editor lifecycle در fixture project آزموده می‌شود.",
)
t(
    "CE-012",
    "Houdini connector و procedural graph/render workflow",
    "P2",
    "L",
    "M6",
    ["CE-000"],
    "CE-4",
    ["REQ-CE-01", "REQ-CE-03"],
    "نسخه و node/API compatibility pin می‌شود؛ اجرای graph و render در scene آزمایشی، timeout و recovery با artifact evidence آزموده می‌شوند.",
)
t(
    "CE-013",
    "Cinema 4D connector و scene/render workflow",
    "P2",
    "L",
    "M6",
    ["CE-000"],
    "CE-4",
    ["REQ-CE-01", "REQ-CE-03"],
    "scene inspection و یک workflow ساخت/render در نسخه‌ی مشخص با save-copy، cancellation و خروجی قابل اعتبارسنجی اجرا می‌شود.",
)
t(
    "CE-014",
    "Adobe After Effects connector و composition/render workflow",
    "P2",
    "L",
    "M6",
    ["CE-000"],
    "CE-3",
    ["REQ-CE-01", "REQ-CE-03"],
    "composition discovery، layer/property inspection، تغییر محدود با approval، render queue و output validation روی پروژه‌ی آزمایشی انجام می‌شود.",
)
t(
    "CE-015",
    "Adobe Premiere Pro connector و sequence/export workflow",
    "P2",
    "L",
    "M6",
    ["CE-000"],
    "CE-3",
    ["REQ-CE-01", "REQ-CE-03"],
    "project/sequence discovery، timeline metadata، تغییرات محدود با approval، export queue و خروجی قابل اعتبارسنجی روی fixture انجام می‌شود.",
)
t(
    "CE-016",
    "DaVinci Resolve connector و timeline/render workflow",
    "P2",
    "L",
    "M6",
    ["CE-000"],
    "CE-3",
    ["REQ-CE-01", "REQ-CE-03"],
    "project/timeline discovery، media metadata، تغییرات محدود با approval و render/export در نسخه‌ی pinned با validation آزموده می‌شود.",
)
t(
    "CE-017",
    "CAD connector feasibility و format/interchange certification",
    "P2",
    "M",
    "M6",
    ["CE-000"],
    "CE-4",
    ["REQ-CE-01", "REQ-CE-03"],
    "برای یک CAD application انتخاب‌شده، format import/export، geometry inspection، unit consistency و file integrity با fixture بررسی و تصمیم supported/experimental ثبت می‌شود.",
)

MILESTONES = [
    (
        "M0",
        "Baseline و بنیان مستندات",
        "وضعیت واقعی سیستم قابل بازتولید و داده‌ها قابل بازگشت است؛ مستندات و CI آن قابل اتکا هستند.",
        [
            "Baseline تکرارپذیر با command و exit code ثبت شده است",
            "backup واقعی گرفته و restore روی مسیر موقت verify شده است",
            "تست‌های فعلی دوباره اجرا و تعداد واقعی ثبت شده است",
            "CI مستندات و متادیتا سبز است؛ همه‌ی فایل‌های markdown با LF هستند",
            "ADR-005…010 و OD-001…012 تعیین تکلیف یا به owner واگذار شده‌اند",
        ],
        "بازنویسی معماری، migration داده، تغییر UI",
    ),
    (
        "M1",
        "هسته‌ی هم‌تراز و امن",
        "API و runtime یک زنجیره‌ی واحد و قابل‌اتکا هستند؛ مرز امنیتی حداقلی برقرار است؛ API نسخه‌دار شده است.",
        [
            "نسخه‌ی پردازه‌ی API با source یکی است و از `/api/v1/system/info` خوانده می‌شود",
            "round-trip Agent↔PowerShell MCP با approval (reject/approve/تغییر آرگومان) اثبات شده است",
            "Host/Origin/CSRF، auth محلی و allowlist مهرشده‌ی ابزار (به‌جای annotation) فعال و تست‌شده‌اند",
            "routerهای `/api/v1`، مدل خطای typed و snapshot OpenAPI در CI هستند",
            "data root قابل تنظیم و preflight فضای آزاد فعال است",
            "مدل تهدید توسط owner امضا شده است",
        ],
        "persistence جدید SQLite برای session، durable job، streaming",
    ),
    (
        "M2",
        "چت زنده و Durable (Internal Alpha)",
        "نخستین برش عمودی کامل: چت streaming + ابزار + approval + job پایدار که پس از restart ادامه می‌یابد.",
        [
            "سناریوی DoD فاز ۲: اجرای task، بستن مرورگر، restart پردازه‌ی web، reconnect با job id، ادامه بدون تکرار اثر جانبی نامعلوم",
            "حداقل دو چرخه‌ی مدل→ابزار→نتیجه→مدل به‌صورت E2E با token streaming",
            "Event Store با تست crash-after-commit؛ approval پایدار bind به hash آرگومان",
            "activity timeline بدون chain-of-thought خام یا secret",
            "سناریوهای امنیتی QA-003 سبز",
        ],
        "subagent، retrieval، load wizard",
    ),
    (
        "M3",
        "Model Studio حرفه‌ای و سخت‌سازی Jobs",
        "چرخه‌ی کامل مدل (کشف، تخمین، load، effective config، telemetry) روی adapter استاندارد؛ Jobها زیر تزریق خطا پایدارند.",
        [
            "رابط adapter با llama.cpp و دست‌کم adapter ساختگی کیت قرارداد را می‌گذراند",
            "Resource Planner با confidence و خطای تخمین اندازه‌گیری‌شده؛ بدون کنترل «درصد SSD»",
            "setting-resolution برای همه‌ی تنظیمات (applied/accepted/capped/unsupported/ignored/failed)",
            "تزریق خطای JOB-008 با ۱۰۰٪ موفقیت",
            "doctor، audit hash-chain و observability فعال‌اند",
        ],
        "Context Fabric کامل، UI Workbench",
    ),
    (
        "M4",
        "Context و Knowledge",
        "Context Pack واقعی در Agent، retrieval با provenance، compaction ممیزی‌پذیر.",
        [
            "خروجی suite 8K/16K/32K: صفر نقض بودجه",
            "compaction تست بقا (هدف، قیود، approval، مسیر/hash، جفت tool call/result) را می‌گذراند",
            "retrieval دارای precision@k ثبت‌شده است",
            "هیچ تخمین توکنی به‌عنوان exact نمایش داده نمی‌شود",
        ],
        "UI نهایی inspector",
    ),
    (
        "M5",
        "Agent Workbench (Beta)",
        "Workbench پروژه‌محور: plan، diff، ترمینال، subagent، job monitor با E2E و دسترس‌پذیری.",
        [
            "کاربر وظیفه‌ی repo می‌دهد، plan و ابزارها را می‌بیند، approval می‌دهد، diff را بازبینی و پس از restart ادامه می‌دهد (DoD فاز ۴)",
            "E2E و screenshot در 1920×1080 و viewport کوچک‌تر",
            "subagent با قرارداد محدود و بدون ارتقای خودسرانه‌ی مجوز",
            "ماتریس parity فقط ردیف‌های verified",
        ],
        "installer امضاشده، connectorهای DCC",
    ),
    (
        "M6",
        "Release Candidate و اکوسیستم",
        "نصب تک‌فرمانی، backup/restore، update/rollback، release gate و برش‌های اولیه‌ی اکوسیستم (اختیاری).",
        [
            "نصب روی ماشین دوم تمیز و restore پروژه موفق (DoD فاز ۵)",
            "update/rollback آزموده شده؛ installer امضا شده",
            "SBOM، لایسنس و known issues منتشر شده‌اند",
            "هر connector فقط پس از certification «supported» است",
        ],
        "قابلیت‌های researchی که هنوز feasibility نشده‌اند",
    ),
]


# MNA Studio delivery alignment overlay (reviewed 2026-12-19).
# Keep milestone tuple schema exactly: (id, title, objective, exit_criteria, out_of_scope).
def _replace_task(short_id, **changes):
    full = "MNA-" + short_id
    keys = {
        "title": 1,
        "priority": 2,
        "size": 3,
        "milestone": 4,
        "deps": 5,
        "legacy": 6,
        "reqs": 7,
        "acceptance": 8,
    }
    for i, row in enumerate(T):
        if row[0] == full:
            vals = list(row)
            for key, value in changes.items():
                vals[keys[key]] = value
            T[i] = tuple(vals)
            return
    raise KeyError(full)


_replace_task(
    "CHAT-001",
    priority="P0",
    acceptance="در M2، مدل‌های قابل استفاده از Model Catalog/Runtime API کشف می‌شوند؛ هر session دارای model_id و runtime_id پایدار است؛ انتخاب مدل نامعتبر submit را متوقف می‌کند؛ تغییر مدل event ثبت می‌کند؛ آزمون E2E با Qwen فعال و یک runtime fixture انجام می‌شود.",
)
_replace_task(
    "CHAT-002",
    priority="P0",
    milestone="M2",
    deps=["MNA-CHAT-001"],
    acceptance="در M2، UI فقط capabilityهای واقعی مدل/runtime را ارائه می‌کند؛ برای Qwen و runtime fixture تست قرارداد دارد؛ Effort/Thinking در صورت پشتیبانی مقدار min/max/default واقعی دارد و در غیر این صورت unsupported را واضح نشان می‌دهد؛ requested/effective در trace ذخیره می‌شود.",
)
_replace_task(
    "CHAT-011",
    milestone="M2",
    deps=["MNA-BASE-006", "MNA-CHAT-007"],
    acceptance="در M2، وضعیت runtime موجود از process log و health واقعی منتشر می‌شود؛ درصد فقط در صورت ارائه engine نمایش داده می‌شود؛ سلامت API و مدل مستقل است؛ کنترل‌پلین مدل فعال را با restart API خاموش نمی‌کند.",
)
_replace_task(
    "CE-000",
    priority="P1",
    milestone="M3",
    acceptance="manifest و registry نسخه‌دار برای connectorها ایجاد می‌شود؛ app/version و capability fingerprint ثبت می‌شود؛ بدون policy grant هیچ connector ابزار فعال نمی‌کند؛ حداقل یک connector نمونه از قرارداد مشترک عبور می‌کند.",
)
_replace_task(
    "CE-001",
    title="LSP/DAP adapters و اتصال editor/debugger به project session",
    priority="P1",
    size="M",
    milestone="M5",
    deps=["MNA-CE-000", "MNA-TOOL-010", "MNA-TOOL-012"],
    acceptance="LSP/DAP serverها در نسخه‌های مشخص discover و launch می‌شوند؛ root و process scope پروژه اعمال می‌شود؛ diagnostics، symbols و debug session با timeout/stop و evidence آزموده می‌شود.",
)
_replace_task(
    "CE-002",
    priority="P1",
    milestone="M5",
    reqs=["REQ-CE-01", "REQ-CE-02"],
    acceptance="vertical slice واقعی Blender در نسخه مشخص: discovery، read-only scene inspection، ساخت object/material با ابزارهای typed، approval جدا برای Python دلخواه، save-copy/undo، preview render و validation artifact در پروژه موقت؛ شواهد E2E ثبت می‌شود.",
)
_replace_task("CE-003", priority="P2", milestone="M6", reqs=["REQ-CE-01", "REQ-CE-03"])
_replace_task("CE-004", priority="P2", milestone="M6", reqs=["REQ-CE-01", "REQ-CE-03"])
_replace_task("CE-005", priority="P2", milestone="M6", reqs=["REQ-CE-01", "REQ-CE-03"])
_replace_task(
    "CE-006",
    priority="P1",
    size="M",
    milestone="M5",
    acceptance="suite قرارداد مشترک برای Core Engineering و Blender از smoke، permission، timeout، recovery و artifact validation عبور می‌کند؛ connector تأییدنشده certified نامیده نمی‌شود.",
)
if not any(x[0] == "MNA-TOOL-010" for x in T):
    t(
        "TOOL-010",
        "Filesystem adapter با workspace scope و canonical path validation",
        "P0",
        "M",
        "M2",
        ["TOOL-006", "TOOL-007", "JOB-005"],
        "EXECUTION-PLAN §6، §10",
        ["REQ-TOOL-05"],
        "فقط ریشه‌های مجاز workspace قابل read/write هستند؛ traversal، symlink/junction escape و مسیر خارج workspace رد می‌شود؛ هر write دارای approval، receipt و artifact evidence است.",
    )
MILESTONES = [
    (
        "M0",
        "Baseline و حاکمیت تحویل",
        "وضعیت فعلی قابل بازتولید، داده‌ها قابل بازگشت و مستندات دارای یک منبع حقیقت و validation هستند.",
        [
            "baseline تاریخ‌دار با command و exit code ثبت شده است",
            "backup واقعی و restore روی مسیر موقت verify شده است",
            "تعداد تست‌ها از working tree جاری دوباره اندازه‌گیری شده است",
            "CI/lint مستندات، شناسه‌ها، dependencyها و لینک‌های داخلی سبز است",
            "تعریف status، ownership، source-of-truth و task evidence مصوب و در repo ثبت است",
        ],
        "بازنویسی گسترده UI، migration داده، ویژگی جدید محصول",
    ),
    (
        "M1",
        "هسته‌ی محلی امن و هم‌تراز",
        "API، runtime موجود Qwen و ابزارهای پایه زنجیره‌ای قابل اتکا و امن هستند.",
        [
            "process API با source/build identity هم‌نسخه است و نسخه از API خوانده می‌شود",
            "Qwen موجود بدون unload/reload در smoke تست غیرخالی پاسخ می‌دهد",
            "Agent↔PowerShell MCP round-trip با reject/approve/changed-args آزمایش شده است",
            "Host/Origin/CSRF، auth محلی، allowlist امضاشده ابزار و secret redaction آزموده شده‌اند",
            "routerهای /api/v1 و قرارداد خطای typed تعریف شده‌اند",
            "data root و فضای آزاد پیش از عملیات سنگین کنترل می‌شود",
        ],
        "Durable Jobs کامل، streaming نهایی، Model Load Wizard، VPC کامل",
    ),
    (
        "M2",
        "Live Agent Alpha و Durable Core",
        "اولین vertical slice واقعی: انتخاب مدل، Effort مبتنی بر capability، streaming، ابزار، approval، event persistence و recovery.",
        [
            "مدل/runtime در هر session انتخاب و persist می‌شود؛ Effort فقط بر اساس capability واقعی نمایش داده می‌شود",
            "دو چرخه‌ی مدل→ابزار→نتیجه→مدل در E2E با token streaming اجرا می‌شود",
            "Event Store و Job state در یک transaction نوشته می‌شوند؛ SSE با Last-Event-ID replay می‌شود",
            "پس از refresh، قطع مرورگر و restart سرویس، Job با همان شناسه recover می‌شود",
            "PowerShell و بسته‌ی حداقلی کدنویسی (workspace/Git/build/test) در repo آزمایشی کار می‌کنند",
            "approval دقیق به server/tool/schema/args hash/scope/session/expiry متصل و single-use است",
            "هیچ raw chain-of-thought، secret یا load percentage ساختگی به UI نمی‌رسد",
        ],
        "subagentهای موازی، retrieval کامل، load wizard پیشرفته، بسته‌های گسترده Adobe/DCC",
    ),
    (
        "M3",
        "Model Studio Preview",
        "چرخه‌ی Model Catalog، resource planning، load، API serving و telemetry برای runtime پشتیبانی‌شده کامل می‌شود.",
        [
            "llama.cpp adapter از contract suite عبور می‌کند و نسخه/قابلیت‌ها را گزارش می‌دهد",
            "کشف مدل، shard validation، metadata و profileهای قابل انتقال کار می‌کنند",
            "Load Wizard شامل Basic/Performance/Memory/Advanced و requested/effective settings است",
            "resource planner دارای assumptions/confidence/headroom است و با مصرف واقعی مقایسه می‌شود",
            "runtime health، load logs، process RAM و device metrics با unavailable صریح نمایش داده می‌شوند",
            "مدل local از OpenAI-compatible API با API key محلی قابل استفاده است",
        ],
        "VPC کامل، parity کامل LM Studio، ادعای اجرای مدل‌های بسیار بزرگ بدون benchmark",
    ),
    (
        "M4",
        "Context Fabric Preview",
        "Context Pack، retrieval و compaction در مسیر واقعی Agent با provenance و تست بقا یکپارچه می‌شوند.",
        [
            "tokenizer registry و context budget بر اساس ظرفیت مؤثر مدل/runtime کار می‌کنند",
            "retrieval exact + FTS5 + dependency expansion با path/line/hash evidence دارد",
            "compaction transcript را حذف نمی‌کند و با source range/version/hash ممیزی می‌شود",
            "suite 8K/16K/32K در workload ثابت هیچ prompt budget violation ندارد",
            "goal، constraints، approvals، modified files، tests و tool call/result در compaction حفظ می‌شوند",
            "precision@k، source coverage و stale-index metrics گزارش می‌شوند",
        ],
        "ادعای معادل بودن با native 1M attention، multi-agent بدون budget/policy",
    ),
    (
        "M5",
        "Agent Workbench Beta و Creative Vertical Slice",
        "Workbench پروژه‌محور و تجربه‌ی مهندسی/Blender با UI کامل، diff، tools و subagents محدود آماده می‌شود.",
        [
            "project/session، plan/task tree، activity timeline، context inspector و job monitor در UI وجود دارند",
            "file explorer، editor/diff، terminal/process و Git workflow روی پروژه‌ی آزمایشی E2E کار می‌کنند",
            "subagentها قرارداد scope/tool/context/time دارند و مجوز خود را ارتقا نمی‌دهند",
            "design system، keyboard navigation، responsive و screenshot/E2E acceptance پاس می‌شود",
            "Core Engineering پیشرفته و Blender vertical slice در نسخه‌های مشخص certified هستند",
            "هیچ قابلیت صرفاً نمایشی بدون backend/evidence در UI فعال نیست",
        ],
        "تمام connectorهای ویدیویی/DCC به‌صورت یکجا، remote/team deployment",
    ),
    (
        "M6",
        "Release Candidate و اکوسیستم توسعه‌یافته",
        "نصب، backup/restore، update/rollback و گسترش connectorهای ویدیو/DCC با release evidence آماده می‌شوند.",
        [
            "bootstrap تک‌فرمانی روی Windows clean VM نصب و doctor سبز می‌شود",
            "backup/restore روی ماشین دوم با checksum و schema migration موفق است",
            "update/rollback، SBOM، dependency/license scan و license تصمیم‌گیری شده‌اند",
            "After Effects/Premiere/Resolve و سایر DCCها فقط به تفکیک adapter و نسخه certification می‌شوند",
            "known issues، supported hardware/runtime matrix، changelog و release evidence منتشر شده است",
        ],
        "پشتیبانی همه‌ی نرم‌افزارها بدون certification، پشتیبانی cloud/team مگر با تصمیم جداگانه",
    ),
]
