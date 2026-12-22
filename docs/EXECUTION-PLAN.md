# MNA Studio — Master Execution Plan

> **Owner:** شرکت مبتکران نیک افزار
> **Product:** MNA Studio
> **Status:** Execution blueprint; implementation is not yet complete
> **Baseline date:** 2026-12-19
> **Repository:** `farzadgmma/Harnes-Agentic`, branch `main`, baseline commit `61f671990f9e688bfc42ed54cc11e1dd43f7a241`
> **Scope:** Local-first Model Studio + Agentic Development Workbench + Virtual Project Context + durable execution + portable deployment

این سند مرجع اجرایی پروژه است. تمام کارهای بعدی باید به یکی از فازها و شناسه‌های این سند متصل باشند. اسناد معماری موجود، طراحی هدف و الگوریتم‌ها را توضیح می‌دهند؛ این سند مشخص می‌کند چه چیزی، با چه ترتیبی، در کدام بخش، با چه آزمونی و با چه معیار پذیرشی پیاده‌سازی شود.

## 1. نتیجه نهایی مورد انتظار

MNA Studio باید چهار قابلیت یکپارچه ارائه کند:

1. **Model Studio:** کشف مدل‌های محلی، metadata، برآورد منابع، تنظیم و اجرای runtimeها، نمایش تنظیمات مؤثر، health، logs و metrics.
2. **Agent Workbench:** Agent متصل به پروژه، فایل‌ها، ترمینال، processها، مرورگر و MCP؛ اجرای چندمرحله‌ای با plan، tool trace، approval و امکان توقف/ادامه.
3. **Virtual Project Context (VPC):** نگهداری و بازیابی دانش پروژه از منابع پایدار، بدون ادعای قرار دادن کل corpus در context مدل.
4. **Durable Execution & Portability:** اجرای jobهای طولانی با checkpoint و recovery، و نصب روی سیستم دیگر با bootstrap واحد و کشف مجدد hardware، model، runtime و toolها.

**معیار محصول:** کاربر پروژه‌ای را انتخاب کند، یک هدف چندمرحله‌ای بدهد، plan را بررسی کند، ابزارهای لازم را مجاز کند، اجرای واقعی را دنبال کند، برنامه را ببندد و بعداً job را از آخرین checkpoint معتبر ادامه دهد؛ بدون از دست رفتن transcript، artifact، provenance یا approval.

## 2. قواعد غیرقابل مذاکره

- **واقعیت را از هدف جدا کن.** وجود class، جدول دیتابیس، endpoint یا سند معماری به‌معنای پیاده‌سازی کامل قابلیت نیست.
- **Context مدل با VPC یکی نیست.** مدل 8K، 128K یا 512K فقط context مؤثر تأییدشده خودش را در یک درخواست می‌بیند. VPC می‌تواند corpus بزرگ‌تری نگه دارد، اما فقط بخش بازیابی‌شده و بودجه‌بندی‌شده وارد prompt می‌شود.
- **عدد context را حدس نزن.** مقدار مؤثر با metadata مدل، سقف معماری/آموزش، runtime، tokenizer، provider و حافظه سنجیده شود.
- **SSD حافظه VRAM یا RAM نیست.** mmap، lazy loading، page cache و pagefile جداگانه گزارش شوند؛ کنترل «درصدی از مدل روی SSD» ممنوع است مگر مفهوم فنی آن دقیق و واقعی باشد.
- **هیچ tool call بدون policy اجرا نشود.** مجوز به ابزار، عملیات، scope، آرگومان دقیق و مدت اعتبار متصل باشد. تغییر آرگومان، approval قبلی را باطل کند.
- **ترمینال ویندوز قدرتمند ولی کنترل‌شده باشد.** MCP PowerShell با سطح دسترسی حساب فعلی ویندوز اجرا می‌شود و sandbox نیست. فرمان‌های تغییردهنده وضعیت باید approval صریح داشته باشند.
- **Transcript و artifact منبع حقیقت‌اند.** Summary فقط projection مشتق‌شده است؛ پیام‌ها، خروجی ابزار، log یا فایل واقعی را جایگزین نمی‌کند.
- **Retry باید امن باشد.** ابزار non-idempotent پس از timeout/restart کورکورانه تکرار نشود؛ اول وضعیت اجرای قبلی reconcile شود.
- **Local-first باقی بماند.** API و runtime روی loopback باشند؛ هیچ پورت یا secret بدون طراحی auth و threat model منتشر نشود.
- **درایو C محل پیش‌فرض مدل و cache نیست.** data/cache/temp/log/artifact root قابل تنظیم باشد و فضای آزاد پیش از عملیات حجیم بررسی شود.
- **پردازه را بی‌دلیل terminate نکن.** به‌خصوص Qwen runtime، ترمینال‌های کاربر و Chrome.

## 3. خط مبنای تأییدشده در 2026-12-19

این snapshot از بررسی همان سیستم و ریپوی محلی به‌دست آمده است. PIDها موقتی‌اند و نباید در script یا config ثابت شوند.

| مورد | مشاهده | تفسیر اجرایی |
|---|---|---|
| Git | `main` همگام با `origin/main` روی `61f6719`؛ working tree قبل از سند clean بود | هر تغییر بعدی commit مستقل داشته باشد |
| Repo | `E:\\AI-Research\\Harnes-Agentic` | مسیر development فعلی |
| MNA API | `127.0.0.1:1234`، health=200 | API روشن است |
| API version | endpoint نسخه `0.1.0` می‌دهد، source محلی `app/main.py` نسخه `0.2.0` دارد | process قدیمی در حافظه است؛ restart کنترل‌شده لازم است |
| Qwen runtime | `127.0.0.1:1235`، `/health` و `/v1/models` برابر 200 | runtime فعال است؛ دوباره launch نکن |
| Model | Qwen4-35B-A3B-abliterated، دو shard، Q4_K_M | model موجود و شناسایی شده؛ completeness و checksum باید ثبت شوند |
| Runtime config | context=131072، parallel=1، gpu-layers=0، CPU MoE، lazy-mode=on، load-mode=auto، flash-attn=auto، threads=8، batch=512، ubatch=128، MoE cache=512 MiB | وضعیت فعلی benchmark مرجع باشد؛ با config و log تطبیق داده شود |
| Inference | درخواست کوتاه chat completion پاسخ متنی داد؛ تست با سقف خروجی خیلی کم پاسخ خالی داشت | خروجی خالی نباید success محسوب شود |
| PowerShell MCP | connected، دو tool | اتصال اولیه آماده؛ round-trip از Agent باید اثبات شود |
| Context7 / Exa | connected، هرکدام دو tool | اتصال smoke شده؛ ابزار شبکه تحت policy بماند |
| Playwright | connected، 25 tool | اتصال اولیه برقرار؛ browser profile و scope بررسی شود |
| Desktop Commander | state=error، صفر tool | stderr و spawn/initialize باید عیب‌یابی شود |
| Security | approval برای toolهای غیر read-only در Agent code وجود دارد؛ terminal در سطح OS user اجرا می‌شود | approval persistence و scope enforcement باید تکمیل شود |
| Tests | قبلاً 12 تست پایه گزارش شده بود | اجرای مجدد از working tree جاری الزامی است؛ این عدد E2E یا recovery نیست |

### 3.1 مؤلفه‌ها و فایل‌های فعلی

- `app/main.py`: FastAPI control plane و routeهای فعلی `/api/*`.
- `app/runtime.py`: مدیریت پایه llama.cpp و کشف/تحلیل GGUF.
- `app/agent.py`: حلقه ساده chat/tool-call و approval در حافظه.
- `app/mcp_manager.py`: supervisor فرایندهای MCP و discovery ابزارها.
- `mcp/windows_powershell/server.py`: MCP ترمینال PowerShell.
- `app/platform/database.py`: schema پایه SQLite/WAL؛ هنوز جایگزین کامل JSON session persistence نیست.
- `app/domains/context/engine.py`: توابع پایه budget و انتخاب turn؛ هنوز retrieval/compaction کامل در هر Agent turn فعال نیست.
- `app/domains/jobs/state.py`: state machine پایه؛ worker پایدار و recovery end-to-end هنوز اثبات نشده است.
- `static/`: UI فعلی vanilla HTML/CSS/JS؛ Workbench کامل هنوز موجود نیست.
- `examples/mcp-servers.windows.json`: نمونه سرورهای MCP.
- اسناد `docs/`: معماری، ADRها، الگوریتم‌ها، امنیت و roadmap.

### 3.2 برچسب وضعیت قابلیت‌ها

واژگان قطعی maturity و lifecycle در DOCUMENTATION-GOVERNANCE.md تعریف شده‌اند. وضعیت اجرای هر Task فقط از Backlog/Issue و evidence واقعی خوانده می‌شود؛ وجود فایل یا سند معماری به معنی پیاده‌سازی نیست.


- **Implemented & verified:** کد موجود و تست قابل تکرار موفق.
- **Implemented, not integrated:** primitive وجود دارد ولی در مسیر واقعی محصول استفاده نمی‌شود.
- **Connected, smoke-tested:** health/connection تأیید شده؛ رفتار محصولی کامل هنوز نه.
- **Designed only:** فقط طراحی شده است.
- **Blocked:** وابستگی/نقص مشخص مانع است.
- **Not started:** هنوز شروع نشده.

قابلیت Designed only یا Implemented, not integrated در UI و README به‌عنوان قابلیت عملیاتی معرفی نشود.

## 4. فاز صفر — تثبیت baseline، کنترل تغییر و آماده‌سازی

**اولویت: P0. هدف:** نقطه شروع قابل بازیابی و جلوگیری از خراب‌شدن مدل، config، داده و Git.

### 4.1 ثبت وضعیت و شواهد

1. branch، commit، status، remotes و diff را ثبت کن.
2. نسخه Python، Node، runtime، OS، GPU driver و معماری CPU را ثبت کن.
3. listenerها، command line سرویس‌ها و health endpointها را ثبت کن؛ secret ذخیره نشود.
4. فضای آزاد درایوهای C/D/E/H/I و محل data/cache/temp ثبت شود.
5. source version و process version مقایسه و mismatchها به task تبدیل شوند.
6. تست‌های فعلی اجرا و log به‌عنوان baseline ذخیره شود.
7. MCPها، status، tool count، stderr tail و startup duration ثبت شوند.

### 4.2 حفاظت از داده

1. قبل از migration از `data/`، session JSONها، config و DBها backup بگیر.
2. runtime key و MCP secret فقط در محل امن بمانند؛ داخل report یا Git ننویس.
3. برای SQLite از Online Backup API استفاده کن؛ کپی مستقیم DB زنده به‌همراه WAL ممنوع.
4. نام backup، زمان، schema version و checksum ثبت شود.
5. restore واقعی روی مسیر موقت آزمایش شود؛ صرف وجود backup کافی نیست.

### 4.3 قرارداد Git

1. هر فاز branch یا commit مستقل داشته باشد.
2. هر commit یک vertical slice مشخص را پوشش دهد.
3. پیش از commit، lint، tests، checks مرتبط و `git diff --check` اجرا شوند.
4. فایل runtime، DB محلی، log، cache، model، key، env و browser profile وارد Git نشوند.
5. push به GitHub فقط پس از review و اجازه جداگانه باشد؛ این سند مجوز push نیست.

**معیار پذیرش:** baseline تکرارپذیر، backup/restore آزمایش‌شده، تست پایه سبز، secret-free diff و گزارش اختلاف source/process.

## 5. فاز یک — هم‌تراز کردن سرویس فعال، Qwen و API

**اولویت: P0. هدف:** UI، control plane و Qwen یک زنجیره واحد و قابل استفاده باشند.

### 5.1 رفع source/process mismatch

1. اختلاف نسخه `/api/health` با `app/main.py` بررسی شود؛ working directory، executable، command line، import path و launcher مشخص شوند.
2. interpreter و dependencies process جاری با `.venv` و `pyproject.toml` مقایسه شوند.
3. پیش از restart، سلامت Qwen، پورت 1235 و process مالک آن دوباره بررسی شوند.
4. فقط FastAPI روی پورت 1234 کنترل‌شده restart شود؛ PID ثابت در script hard-code نشود.
5. بعد از restart، version API با source/build metadata برابر شود.
6. launcher idempotent باشد؛ دو بار اجرا باعث دو API، worker یا MCP supervisor نشود.
7. اگر پورت اشغال است، process owner و command line گزارش شود؛ terminate خودکار ممنوع.

### 5.2 Qwen runtime contract

1. health و model identity با bearer auth معتبر بررسی شوند.
2. `/v1/chat/completions` با prompt کوتاه و max token محدود تست شود.
3. موفقیت فقط وقتی است که content غیرخالی یا خروجی پشتیبانی‌شده صریح وجود داشته باشد.
4. response شامل content، finish_reason، usage و timings ثبت شود؛ reasoning داخلی به user نشت نکند.
5. model identifier پذیرفته‌شده از `/v1/models` بخوان یا mapping adapter بساز؛ مقدار ثابت `local-model` نباید ابهام ایجاد کند.
6. connect timeout، inference timeout و tool timeout مستقل باشند.
7. streaming و non-streaming جدا تست شوند؛ cancel جریان نباید runtime اصلی را terminate کند.
8. reconnect API نباید نیازمند reload مدل باشد.

### 5.3 همسان‌سازی config و process

1. config ذخیره‌شده با command line واقعی llama-server تطبیق داده شود.
2. هر parameter وضعیت applied، accepted، unsupported، ignored یا failed بگیرد.
3. setting ردشده یا حذف‌شده پنهان نشود.
4. context مؤثر، parallel، GPU layers، CPU MoE، KV cache، lazy/mmap و batch values در Runtime Details نمایش داده شوند.
5. default config با runtime واقعی یکی فرض نشود.
6. دو shard مدل در Catalog یک logical model بسازند.

### 5.4 API و UI smoke

1. `GET /` UI متناظر با همان نسخه را برگرداند.
2. health، system، models، runtime status و capabilities تست شوند.
3. از UI یک session ساخته و پاسخ Qwen دریافت شود.
4. refresh و تب جدید نباید frontend قدیمی یا service worker stale نشان دهند.
5. static asset versioning اضافه شود؛ cache clearing فقط در صورت وجود cache/service worker قدیمی انجام شود.
6. خطاها تفکیک شوند: model offline، auth error، timeout، wrong model id و MCP unavailable.

**معیار پذیرش فاز یک:** UI نسخه جاری را نشان دهد؛ Qwen بدون restart مجدد model پاسخ واقعی بدهد؛ effective config با process تطبیق کند؛ chat session کار کند؛ هیچ secret در endpointها دیده نشود.

## 6. فاز دو — MCP، ترمینال ویندوز و policy اجرایی

**اولویت: P0. هدف:** ابزارهای قابل اعتماد با دسترسی کافی و approval واقعی.

### 6.1 Windows PowerShell MCP

فایل فعلی: `mcp/windows_powershell/server.py`.

1. `get_powershell_info` نسخه، executable، architecture و working directory را برگرداند.
2. `run_powershell_command` command، working directory، timeout و output cap را validate کند.
3. working directory باید absolute، موجود و مطابق policy باشد.
4. stdout و stderr جدا نگهداری شوند؛ خروجی بزرگ به artifact تبدیل و فقط preview به prompt برود.
5. timeout نتیجه را unknown/reconcileable کند، نه success.
6. environment و command output پیش از log/UI redaction شوند.
7. MCP در سطح دسترسی همان Windows user اجرا می‌شود؛ sandbox نیست.
8. auto-approval فقط برای read-onlyهای قابل تشخیص و policy معتبر مجاز باشد.
9. تغییر فایل، حذف، نصب، process/service control، network/security settings، credential و command مبهم نیازمند approval باشد.
10. approval به hash آرگومان، tool، working directory، scope، session/job و expiration متصل باشد.
11. تغییر command یا args بعد از approval آن را باطل کند.
12. cancel، process tree و نتیجه نهایی قابل مشاهده باشند.
13. encoding، PowerShell 5.1/7 و ExecutionPolicy مستند و تست شوند.

### 6.2 سیاست دسترسی ترمینال

**پروفایل توسعه محلی (opt-in):**

- Agent بتواند PowerShell را با سطح دسترسی حساب ویندوز جاری فراخوانی کند.
- کاربر workspace و working directory پیش‌فرض را تعیین کند.
- read-only inspection فقط با classification معتبر auto-approve شود.
- قبل از هر فرمان تغییردهنده، command، args، working directory، timeout و اثر احتمالی نمایش داده شود.
- approve-all یا اجرای دائمی بدون نظارت پیش‌فرض نباشد.
- فرمان‌های حساس، حذف گسترده، تغییر policy امنیتی، network/firewall، credential و admin action تأیید جداگانه بخواهند.
- secretها به prompt یا شبکه منتقل نشوند.

این مدل «قابلیت فراخوانی کامل ترمینال» را از «اجرای بدون تأیید هر فرمان» جدا می‌کند. اولی نیاز محصول است؛ دومی پیش‌فرض امن نیست.

### 6.3 MCP manager و lifecycle

1. startup، initialize، tools/list، ping و shutdown هر MCP timeout و log مشخص داشته باشند.
2. stateها: disabled، starting، connected، degraded، error، stopping و disconnected.
3. علت خطا شامل exit code، stderr tail، startup duration، command resolution و retry count باشد.
4. reconnect با backoff و سقف retry باشد.
5. مسیر واقعی Node/npm/npx روی Windows صریحاً تست شود.
6. tool schemaها validate شوند؛ نام تکراری و schema ناسازگار مدیریت شود.
7. `annotations` metadata سرورند، نه اثبات امنیت tool.
8. tool receipt شامل server id، tool name، args hash و correlation id باشد.
9. secretهای argv/env و error output redacted شوند.
10. disconnect یک MCP به مدل یا سایر MCPها لطمه نزند.

### 6.4 عیب‌یابی MCPهای موجود

1. Desktop Commander فعلی error است؛ stderr و علت spawn/initialize استخراج شود.
2. Node executable، npm CLI، npx resolution، cache و temp path بررسی شوند.
3. duplicate process و orphan MCP بررسی شود.
4. تا round-trip موفق، UI آن را error/disconnected نشان دهد.
5. Context7 و Exa برای هر tool یک smoke test کوچک داشته باشند.
6. Playwright open/close/navigation/screenshot و cleanup با isolated profile تست شود.
7. اتصال شبکه‌ای به‌تنهایی مجوز filesystem یا shell ایجاد نکند.

### 6.5 تست Agent ↔ Qwen ↔ PowerShell

1. از Agent بخواه `get_powershell_info` را فراخوانی کند.
2. tool call باید واقعاً از Qwen دریافت و از MNA اجرا شود؛ نمایش اسم ابزار کافی نیست.
3. tool call و result در transcript ثبت شوند.
4. `run_powershell_command` باید به approval برسد، مگر policy مشخص دیگری ثبت شده باشد.
5. rejection بدون اجرای command ثبت شود.
6. approval فقط همان command و args را آزاد کند.
7. تغییر یک argument موجب approval جدید شود.
8. timeout یا restart server باید receipt و وضعیت نامشخص را حفظ کند.

**معیار پذیرش فاز دو:** PowerShell tool از چت Agent کار کند؛ فرمان تغییردهنده بدون approval اجرا نشود؛ provenance ثبت شود؛ MCPها مستقل باشند؛ Desktop Commander با شواهد connected یا error گزارش شود.

## 7. فاز سه — Model Studio در سطح محصول حرفه‌ای

**اولویت: P1. هدف:** چرخه عمر مدل قابل مدیریت، قابل اندازه‌گیری و چند-engine.

### 7.1 Model Catalog

1. چند model root روی D/E/H/I و مسیر دلخواه پشتیبانی شود.
2. scan غیرمخرب باشد و وزن مدل را load نکند.
3. GGUF shardها بر اساس metadata و canonical identity گروه‌بندی شوند.
4. shard جاافتاده، فایل تکراری، مدل ناقص، permission error و checksum mismatch تشخیص داده شوند.
5. architecture، params، layers، dimensions، attention/KV heads، expert count، tokenizer metadata و quantization فقط در صورت وجود metadata نمایش داده شوند.
6. format inspectorها مستقل باشند؛ Catalog به GGUF hard-code نشود.
7. model artifact و runtime instance جدا بمانند.
8. حذف رکورد Catalog هرگز فایل اصلی را بدون تأیید مستقل حذف نکند.

### 7.2 Runtime adapters

ابتدا llama.cpp adapter کامل شود؛ سپس فقط adapterهای موردنیاز افزوده شوند.

هر adapter باید identify engine/version/features، discover devices، validate config، estimate resources، start/stop/reload، health/model identity، effective settings، metrics/logs، typed errors و graceful cancellation داشته باشد.

ترتیب پیشنهادی: llama.cpp → generic OpenAI-compatible endpoint → LM Studio → Ollama → سایر engineها در صورت نیاز واقعی. vLLM/MLX تا محیط تست واقعی آماده نشده، adapter قابل انتشار محسوب نشوند.

### 7.3 Hardware Inventory

1. CPU model، core/thread، feature flags و NUMA در صورت وجود.
2. RAM total/available/committed و pagefile.
3. GPU vendor/device، dedicated VRAM، shared memory و backend.
4. storage device، filesystem، فضای آزاد و محل data/model.
5. telemetry با timestamp و تفکیک snapshot لحظه‌ای از مقدار قابل اتکا.
6. اگر Windows GPU metric API در دسترس نبود، unavailable نشان بده؛ عدد ساختگی ممنوع.

### 7.4 Resource Planner

برای هر load موارد زیر تخمین زده شوند:
1. اندازه فایل و shardها؛
2. weight placement؛
3. KV cache بر اساس layer، KV heads، head dimension، context، parallel و cache type؛
4. compute buffers و batch/ubatch؛
5. MoE expert residency/cache؛
6. CPU/RAM reserve و OS headroom؛
7. mmap/lazy/page cache؛
8. swap/pagefile pressure؛
9. confidence interval و assumptions؛
10. هشدار و load plan جایگزین.

Dedicated VRAM، shared GPU memory، system RAM، mapped pages، storage و pagefile جدا نمایش داده شوند؛ SSD به‌عنوان RAM معرفی نشود.

### 7.5 Load configuration

- Basic: model، context، parallel، GPU layers/device و threads.
- Performance: batch، ubatch، continuous batching، flash attention و operation offload.
- Memory: K/V cache types، KV offload، CPU MoE، MoE cache، lazy/mmap و load mode.
- Advanced: split mode، tensor split، main GPU، RoPE، keep/context shift، LoRA و engine extra args.
- Presetها per-model و per-device و versioned باشند.
- قبل از launch validation انجام شود.
- option ناشناخته بدون capability به command line منتقل نشود.

### 7.6 Runtime lifecycle و telemetry

1. stateها: starting، loading، ready، degraded، stopping، exited و failed.
2. PID/process tree observation باشد، نه شناسه ثابت.
3. log streaming با redaction.
4. CPU/RAM/VRAM و context/queue metrics فقط در صورت دسترسی واقعی.
5. effective config از log/endpoint خوانده شود.
6. start/stop/restart کنترل‌شده و kill اجباری با approval.
7. crash recovery runtime مستقل از Agent job باشد.
8. profile شامل نام، تاریخ، engine version و hardware signature باشد.

**معیار پذیرش فاز سه:** مدل split درست شناسایی شود؛ planner assumptions/confidence داشته باشد؛ تنظیمات ردشده پنهان نشوند؛ process و API مستقل health داشته باشند؛ حداقل یک profile ذخیره و بازیابی شود.

## 8. فاز چهار — persistence، SQLite migration و Durable Jobs

**اولویت: P1. هدف:** خروج قابلیت‌های حیاتی از حافظه process و session JSON بدون migration کنترل‌شده.

### 8.1 پایگاه داده و migration

1. SQLite WAL، foreign keys، busy timeout و migration versioning تکمیل شود.
2. migration runner هر مرحله را transactionally اجرا کند.
3. backup خودکار پیش از migration و rollback plan تعریف شود.
4. Project، Workspace، Session، Message، MessagePart، Job، JobStep، JobEvent، Checkpoint، Approval، ToolExecution، Artifact، RuntimeInstance و AuditEvent دارای کلید پایدار باشند.
5. timestamp، schema_version، owner scope و correlation id استاندارد شوند.
6. JSON sessionهای فعلی با migration idempotent منتقل شوند.
7. فایل‌های JSON تا پایان verify و backup حذف نشوند.
8. رکورد خراب، duplicate یا ناقص گزارش شود؛ silently drop ممنوع.
9. restore و forward migration روی fixtureهای واقعی تست شوند.

### 8.2 Transcript و Artifact Store

1. پیام و tool call به‌صورت event/message part اتمیک ثبت شوند.
2. tool call، result، approval، rejection، timeout و retry link شوند.
3. stdout/log/screenshot/file حجیم بیرون prompt ذخیره شود.
4. artifact شامل hash، size، MIME، source tool، job/session id، زمان، retention و path باشد.
5. پاکسازی بر اساس retention policy و reference count باشد.
6. transcript append-only بماند؛ summary آن را overwrite نکند.

### 8.3 Durable Job Engine

1. state machine کامل و transitionهای مجاز/غیرمجاز تعریف شوند.
2. Job شامل intent، plan، steps، status، current step، attempts، deadline، priority، event seq و idempotency key باشد.
3. worker lease دارای owner، expires_at و heartbeat باشد.
4. پس از crash/restart، lease منقضی شناسایی و job به paused/recoverable برگردد.
5. checkpoint در مرز مرحله‌ها و پیش از عملیات حساس نوشته شود.
6. approvalهای معلق بعد از restart باقی بمانند؛ expiration و binding بررسی شود.
7. timeout نتیجه tool را unknown کند تا reconcile انجام شود.
8. browser disconnect هیچ jobی را cancel نکند.
9. pause، resume، stop و cancel semantics دقیق باشند.
10. retry بر اساس error class و idempotency policy باشد.
11. دو worker هم‌زمان یک job را اجرا نکنند.
12. هر transition یک JobEvent append کند.

### 8.4 Event stream و reconnect

- SSE یا WebSocket با event sequence پایدار.
- reconnect بر اساس job id و last seen sequence.
- snapshot فعلی به‌همراه eventهای از دست‌رفته.
- heartbeat و disconnect visibility.
- کاربر از session جدا شود و بعداً job را باز کند.

**معیار پذیرش فاز چهار:** migration روی copy واقعی JSON انجام شود؛ transcript بازیابی شود؛ job پس از restart از checkpoint ادامه یابد؛ tool غیر idempotent دوبار اجرا نشود؛ approval با args exact معتبر بماند.

## 9. فاز پنج — Virtual Project Context و Context Engineering

**اولویت: P1. هدف:** context system واقعی برای repo بزرگ و مدل‌هایی با هر اندازه context.

### 9.1 Context planes و source of truth

- **Model Context Window:** سقف واقعی runtime/provider/model.
- **Working Context Budget (WCB):** سهم prompt جاری بعد از system، project policy، tools، history، retrieved evidence، output reserve و safety margin.
- **Virtual Project Context (VPC):** مخزن بیرونی فایل‌ها، پیام‌ها، artifactها، logها، memoryها، تصمیم‌ها و checkpointها.

عدد VPC به‌عنوان context هم‌زمان مدل نمایش داده نشود. «۲۰ میلیون توکن پروژه» فقط اگر corpus اندازه‌گیری شده باشد قابل بیان است و به معنی ارسال ۲۰ میلیون توکن نیست.

### 9.2 Project indexing

1. workspace roots با permission صریح ثبت شوند.
2. ignore rules برای .git، build output، binary، cache، secrets و فایل‌های حجیم قابل تنظیم باشند.
3. فایل با content hash و version stamp ثبت شود.
4. parser برای زبان‌ها و فرمت‌های موردنیاز اضافه شود.
5. binary یا unsupported به‌صورت metadata-only ثبت شود.
6. indexing incremental بر اساس mtime/size/hash و full rescan قابل بازسازی باشد.
7. خطاهای parse و index status قابل مشاهده باشند.
8. symlink/path traversal از project root خارج نشود.

### 9.3 Retrieval

لایه‌ها به‌صورت ترکیبی:
1. exact identifier/path/symbol/commit/hash lookup؛
2. SQLite FTS5/BM25 برای lexical retrieval؛
3. symbol/dependency/call graph؛
4. optional vector retrieval با embedding محلی؛
5. reranking با budget محدود؛
6. diversity/coverage تا chunkهای مشابه prompt را پر نکنند.

هر snippet دارای path، line range، hash، index version و provenance باشد. پیش از edit، source فعلی از filesystem دوباره خوانده و hash بررسی شود. snippet قدیمی به‌تنهایی مبنای patch نیست.

### 9.4 Context Pack Builder

1. context مؤثر را از runtime/provider بخوان.
2. tokenizer دقیق در اولویت؛ byte heuristic فقط fallback با confidence label باشد.
3. system instructions و safety policy protected باشند.
4. user constraints و task objective در بخش protected قرار گیرند.
5. tool schema فقط برای ابزار مرتبط انتخاب شود.
6. budget بر اساس task type تخصیص یابد؛ coding، debugging، research و planning یکسان نیستند.
7. output reserve و margin بر اساس مدل و workload تنظیم شوند.
8. prompt نهایی پیش از ارسال audit و اندازه‌گیری شود.
9. در overflow ابتدا retrieval/tool schema محدود شود؛ policy یا درخواست کاربر silently حذف نشود.
10. usage واقعی provider برای اصلاح estimator استفاده شود.

### 9.5 Memory planes

- Working: هدف و قدم فعال job.
- Episodic: رویدادها و تجربه‌های session.
- Semantic/project: facts و ساختار پروژه با provenance.
- Procedural: روش‌ها و دستورکارهای تکرارپذیر.
- Decision: تصمیم معماری، دلیل و تاریخ.
- Constraint: قیدهای کاربر و محدودیت‌ها.
- Artifact: خلاصه قابل جست‌وجو همراه pointer به نسخه اصلی.

هر memory دارای owner، provenance، confidence، timestamps، source refs و invalidation criteria باشد. تناقض‌ها حل‌نشده نمایش داده شوند، نه اینکه بی‌صدا یکی انتخاب شود.

### 9.6 Hierarchical compaction

1. Turnها اتمیک group شوند؛ tool call/result از هم جدا نشوند.
2. complete-turn selection استفاده شود.
3. summary شامل objective، constraints، decisions، completed work، changed files/hashes، tests، failures، blockers، approvals و next action باشد.
4. هر summary به message/event range و summary قبلی link شود.
5. compaction transaction با snapshot و جلوگیری از race با تغییرات هم‌زمان باشد.
6. transcript hash و coverage report قبل/بعد ثبت شود.
7. summary خالی/ناقص fail closed شود.
8. source messages و tool receipts حذف نشوند.
9. budget پس از compaction دوباره اندازه‌گیری شود.
10. summary stale با تغییر فایل/تصمیم invalidate شود.

### 9.7 Context test matrix

- پنجره‌های 8K، 16K، 32K، 128K، 256K و 512K فقط در صورت capability معتبر runtime/model آزمایش شوند.
- workloadهای short، coding، large repo retrieval، tool-heavy و multi-turn.
- prompt fit، latency، output reserve، retrieval precision، missing constraints و compaction loss اندازه‌گیری شوند.
- مدل 8K با corpus بزرگ تست شود تا retrieval مرحله‌ای اثبات شود.
- 512K فقط وقتی ادعا شود که مدل، runtime و profile واقعاً پذیرفته باشند.

**معیار پذیرش فاز پنج:** retrieval با provenance/hash قابل تکرار؛ prompt در budget؛ source اصلی حفظ؛ compaction audit/reversible؛ مدل کوچک قادر به کار مرحله‌ای با repo بزرگ.

## 10. فاز شش — Agent Orchestration و subagents

**اولویت: P1. هدف:** تبدیل حلقه ساده chat/tool به اجرای پایدار، قابل توقف و قابل واگذاری.

### 10.1 Agent turn engine

1. turn مراحل مشخص داشته باشد: plan → context pack → inference → tool proposal → policy decision → execution → receipt → verification → response.
2. هر مرحله correlation id و status داشته باشد.
3. برای مدل و ابزار deadline و token/step budget مستقل تعریف شود.
4. tool callهای چندگانه با dependency graph اجرا شوند؛ فقط عملیات مستقل parallel شوند.
5. خروجی ابزار untrusted باشد؛ prompt injection نتواند policy را override کند.
6. پس از هر edit/test verification اجباری باشد.
7. Agent موفقیت را بدون receipt/test اثبات‌شده اعلام نکند.
8. max tool rounds به‌تنهایی جایگزین job budget و loop detection نشود.

### 10.2 Planning و task graph

- plan دارای goal، assumptions، scope، steps، dependencies و acceptance criteria باشد.
- user پیش از تغییرات پرریسک plan را ببیند و اصلاح کند.
- completed/failed/blocked/in_progress/needs_approval جدا باشند.
- تغییر plan versioned و audit شود.
- عملیات برگشت‌ناپذیر approval مستقل داشته باشد.

### 10.3 Subagents

1. delegation به child job با parent id و scope مجزا تبدیل شود.
2. هر subagent model/tool/token/time/permission budget مستقل داشته باشد.
3. child از permissions parent فراتر نرود.
4. child deliverable ساختاریافته، evidence و unresolved questions بدهد.
5. parent نتیجه را verify/reconcile کند؛ خروجی خام child کافی نیست.
6. parallelism با RAM/VRAM/context و runtime slots کنترل شود.
7. delegation loop و cycle با budget و cycle detection متوقف شود.
8. لغو parent سیاست صریح برای childها داشته باشد.

### 10.4 File editing و verification

- read snapshot و hash قبل از edit؛
- patch به‌جای overwrite کامل در صورت امکان؛
- diff قابل نمایش؛
- path و symlink validation؛
- temp write و atomic replace؛
- backup برای فایل حساس یا migration؛
- lint/test مرتبط؛
- rollback patch در صورت failure؛
- artifact و event ثبت‌شده.

### 10.5 Agent safety

- action classification بر اساس رفتار واقعی، نه فقط اسم tool.
- approval دقیق به args و مقصد.
- network egress و browser origin scope.
- secrets بیرون prompt و logs.
- path scope برای workspace.
- command timeout، output cap و process-tree tracking.
- audit برای grant/revoke/approve/reject/execution.
- kill switch مستقل برای job، runtime و MCP.

**معیار پذیرش فاز شش:** Agent plan چندمرحله‌ای بسازد، کار مستقل را به child واگذار کند، permissions child محدود بماند، هر تغییر verify شود و job پس از restart از checkpoint ادامه یابد.

## 11. فاز هفت — Agent Workbench و UI

**اولویت: P2. هدف:** رابطی در سطح ابزار حرفه‌ای توسعه، نه پنجره چت با چند دکمه.

### 11.1 تصمیم frontend

1. بدهی فنی UI vanilla فعلی مستند شود.
2. قبل از rewrite، API contract و state model تثبیت شوند.
3. ADR جداگانه برای ادامه vanilla یا React/TypeScript نوشته شود.
4. انتخاب بر اساس file explorer، diff، terminal streaming، job timeline، editor و testing باشد.
5. policy و approval logic به frontend منتقل نشود.

### 11.2 صفحات اصلی

**Studio**
- Overview و resource dashboard
- Model Library و metadata
- Model detail و profiles
- Load configuration tabs
- Resource Planner
- Runtime Instances و logs
- Engine compatibility

**Agent Workbench**
- Project/workspace selector
- Session list و searchable history
- Chat با streaming
- Plan/task tree
- Tool timeline و approval cards
- Context inspector و budget breakdown
- Memory browser
- File explorer و diff viewer
- Terminal و process panel
- Artifact browser
- Job monitor و reconnect

**Platform Administration**
- MCP registry و tool list
- permission scopes و approval policy
- runtime/model profiles
- secret references
- storage/index status
- audit/logs/backup/restore
- diagnostics و extension management

### 11.3 UX الزامی

1. tool call پیش از اجرا با status نمایش داده شود.
2. approval card command/args، working directory، scope و اثر را نشان دهد.
3. پس از اجرا receipt و stdout/stderr preview دیده شود.
4. terminal session و job جدا مدیریت شوند.
5. Context inspector مصرف token هر بخش و source آن را نشان دهد.
6. file diff قبل/بعد write قابل review باشد.
7. job eventها با reconnect و pagination نمایش داده شوند.
8. API unavailable با runtime unavailable اشتباه نشود.
9. model loading/indexing UI را freeze نکند.
10. حالت‌های empty/loading/disconnected/error/permission denied طراحی شوند.
11. فارسی/انگلیسی و RTL/LTR پشتیبانی شود.

### 11.4 Accessibility و design system

- typography، spacing، color tokens و component states یکپارچه؛
- keyboard navigation و focus state؛
- screen reader labels و contrast؛
- responsive layout؛
- destructive action با یک click اتفاق نیفتد؛
- confirmation برای عملیات برگشت‌ناپذیر.

**معیار پذیرش فاز هفت:** مسیر انتخاب پروژه تا اجرای task و بررسی diff از UI قابل انجام باشد؛ approval، terminal، context و job state با API واقعی منطبق باشند؛ refresh/reconnect state را از بین نبرد.

## 12. فاز هشت — کیفیت، امنیت، کارایی و E2E

**اولویت: P1/P2؛ در تمام فازها الزامی. هدف:** تبدیل ادعاهای معماری به شواهد قابل تکرار.

### 12.1 لایه‌های تست

1. Unit: budget، state machine، parser، planner، validators و redaction.
2. Contract: هر runtime adapter و MCP server.
3. Integration: API + SQLite + runtime mock + MCP fake.
4. Live smoke: Qwen، PowerShell و MCPهای متصل.
5. Playwright E2E: model selection، chat، tool approval، diff و job reconnect.
6. Recovery: restart کنترل‌شده API/worker در محیط تست؛ نه kill تصادفی runtime واقعی.
7. Migration: fixtureهای واقعی anonymized و backup/restore.
8. Performance: محدودیت منابع و stop criteria سخت.

### 12.2 سناریوهای امنیتی

- path traversal و symlink escape؛
- command injection و shell quoting؛
- MCP schema poisoning و tool-name collision؛
- prompt injection از file/web/tool output؛
- SSRF و network خارج scope؛
- secret leak در API/log/error/export؛
- approval replay و changed-argument attack؛
- double execution بعد timeout؛
- unauthorized host/origin/CSRF؛
- race در file writing؛
- denial of service از timeout/output flood.

### 12.3 سنجه‌ها

- model load time و time-to-first-token؛
- prompt processing و generation tokens/sec؛
- API latency و error rate؛
- RAM/VRAM peak و pagefile pressure؛
- tool round-trip latency؛
- index time و retrieval precision؛
- context pack utilization و output reserve؛
- compaction loss audit؛
- job recovery time و duplicate execution count؛
- MCP availability/reconnect frequency.

### 12.4 Test evidence

هر تست commit، OS/hardware signature، dependency versions، command، start/end time، exit code و artifact داشته باشد. failure با rerunهای بی‌پایان پنهان نشود؛ علت و معیار رفع ثبت شود.

**معیار پذیرش فاز هشت:** critical flowها E2E؛ restart/recovery و approval replay تست؛ benchmark تکرارپذیر؛ limitations در release notes؛ هیچ تست destructive روی محیط واقعی بدون مجوز.

## 13. فاز نه — نصب، portability و lifecycle روی سیستم دوم

**اولویت: P2. هدف:** clone + bootstrap بدون فرض مسیرهای دستگاه فعلی.

### 13.1 Bootstrap

1. preflight برای OS، architecture، Python، Node، Git و tools.
2. virtualenv در مسیر پروژه/data root.
3. dependencies با version constraints یا lockfile.
4. data root و workspace قابل انتخاب.
5. hardware inventory و storage roots کشف شوند.
6. model roots قابل انتخاب باشند؛ مدل بزرگ خودکار download نشود.
7. runtime binary/path کشف شود؛ download binary نیازمند consent و checksum باشد.
8. MCPها بر اساس platform validate/install شوند.
9. API key محلی تولید شود؛ هر دستگاه کلید مستقل داشته باشد.
10. health check و diagnostics bundle ایجاد شود.

### 13.2 Backup و Restore

- export/import config بدون secret؛
- secretها از طریق setup مجدد یا local secret store؛
- backup transcript/database/artifact با manifest و checksum؛
- model weights فقط با انتخاب کاربر منتقل شوند؛
- migration پیش از restore preview شود؛
- restore روی محیط خالی و نسخه پشتیبانی‌شده تست شود.

### 13.3 Update و rollback

- release versioned و migration compatibility؛
- backup پیش از update؛
- stop/start مستقل API و runtime؛
- health gate پس از update؛
- rollback code/schema طبق policy؛
- config migration قابل گزارش؛
- update failure نباید مدل موجود را بی‌دلیل unload کند.

**معیار پذیرش فاز نه:** نصب پاک روی سیستم دوم با فرمان اصلی؛ عدم وابستگی به مسیر absolute دستگاه قبلی؛ گزارش MCP/runtime ناسازگار؛ restore واقعی موفق.

## 14. فاز ده — Release Candidate و انتشار

**اولویت: P2. هدف:** انتشار با پیش‌نیازها، محدوده و ریسک روشن.

### 14.1 مستندات release

- supported OS/runtime/model formats؛
- hardware support matrix و محدودیت GPU؛
- نصب و عیب‌یابی؛
- model setup و context limitations؛
- MCP install/permission model؛
- backup/restore و data layout؛
- known issues؛
- threat model و network exposure warning؛
- upgrade/rollback guide؛
- changelog و migration notes.

### 14.2 License و open source policy

Public بودن GitHub به معنی انتخاب license نیست. پیش از معرفی پروژه به‌عنوان open source باید ownership کد، dependency licenses، third-party MCP packages، model weights و assets بررسی شوند. License بدون تصمیم صاحب پروژه اضافه نشود.

### 14.3 Release gate

نسخه فقط وقتی RC است که:
- P0ها بسته باشند؛
- critical P1ها بسته یا با blocker و risk owner ثبت شده باشند؛
- test suite و E2E اجرا شده باشند؛
- backup/restore و job recovery اثبات شده باشند؛
- secrets scan و dependency review انجام شده باشد؛
- README و feature matrix با واقعیت منطبق باشند؛
- artifact قابل نصب و rollback باشد.

## 15. ترتیب اجرایی و dependencyها

ترتیب تحویل رسمی در DELIVERY-MILESTONES.md و معیار خروج دقیق در delivery/MILESTONES.md تعریف شده است. این بخش مسیر اجرایی را توضیح می‌دهد؛ ایجاد Milestone یا تغییر ترتیب آن در اینجا مجاز نیست.

| Milestone | ترتیب اجرا | خروجی اصلی | قاعده |
|---|---|---|---|
| M0 — Baseline & Governance | snapshot، backup/restore، inventory، test baseline، docs CI، requirements/backlog | وضعیت قابل تکرار و قابل بازگشت | پیش‌نیاز تغییرات پرریسک |
| M1 — Secure Local Core | API/source alignment، حفظ Qwen فعال، PowerShell MCP round-trip، Host/Origin/CSRF، approval policy، API v1 | زنجیره‌ی محلی امن و هم‌نسخه | تعمیر Control Plane نباید Runtime مدل سالم را بی‌دلیل متوقف کند |
| M2 — Live Agent Alpha | Model/Runtime selector، Effort capability، streaming، Event Store، SSE replay، durable jobs، approval persistence، حداقل ابزار کدنویسی | اولین Harness واقعاً قابل استفاده | Loader کامل در M3 می‌آید؛ M2 از مدل/runtime قابل کشف استفاده می‌کند |
| M3 — Model Studio Preview | Catalog، adapter، load wizard، profiles، resource planner، local API serving، telemetry | چرخه‌ی کامل کشف تا اجرا و سرویس‌دهی مدل | همه‌ی settingها capability-driven هستند |
| M4 — Context Fabric Preview | tokenizer، retrieval، provenance، VPC، memory، adaptive compaction | کار روی corpus بزرگ با context pack محدود | transcript و artifact با summary جایگزین نمی‌شوند |
| M5 — Agent Workbench Beta | UI کامل، project/file/diff/Git، terminal/process، plan، subagents محدود، engineering پیشرفته، Blender vertical slice | محیط مهندسی و اولین integration خلاق واقعی | Blender در پروژه‌ی موقت و با approval/undo آزموده می‌شود |
| M6 — Release Candidate & Extended Ecosystem | one-command install، doctor، backup/restore، update/rollback، SBOM/license، Adobe/Video/DCC گسترش‌یافته | انتشار قابل نصب و پشتیبانی | connector بدون certification نباید supported نامیده شود |

**Crosswalk با شناسه‌های Backlog:**
- M0: BASE، DOC و بخش زیرساختی QA.
- M1: BASE، ARC، SEC، TOOL و OPS-007.
- M2: EVT، JOB، CHAT، TOOL-010 و کنترل‌های امنیتی ضروری.
- M3: MDL، OPS، OBS و CE-000.
- M4: CTX و وابستگی‌های داده/Artifact.
- M5: AGT، UI، CE-001، CE-002 و CE-006.
- M6: OPS، REL، CE-003، CE-004 و CE-005.

**قواعد تقدم:** Model/runtime selector و Effort پایه، streaming و اجرای ابزار در M2 الزامی‌اند؛ این‌ها تا UI نهایی M5 عقب نمی‌افتند. حداقل Filesystem، PowerShell، Git status/diff و build/test runner نیز در M2 لازم‌اند. LSP/DAP گسترده، Docker/CI/CD، database adapters و IDE integrations در M5 تکمیل می‌شوند. Blender در M5 یک vertical slice مستقل است؛ After Effects، Premiere، Resolve و سایر DCCها در M6 گسترش می‌یابند.

هر تغییر در ترتیب باید در delivery/MILESTONES.md، داده‌ی tools/docs/data_tasks.py و ADR مرتبط هم‌زمان ثبت شود؛ جابه‌جایی یک عنوان در این سند کافی نیست.

## 16. اولین بسته اجرایی — Sprint 0 / P0

این بسته اولین کار عملی پس از تأیید پلن است. دامنه آن محدود است تا سیستم فعلی پایدار بماند.

### P0-01 — Baseline و تست تکرارپذیر

- [ ] Git status، commit، remotes و diff ثبت شوند.
- [ ] interpreter واقعی API با venv مقایسه شود.
- [ ] تست‌های فعلی اجرا و log شوند.
- [ ] فضای آزاد درایوهای مورد استفاده ثبت شود.
- [ ] runtime process و endpoint ثبت شوند؛ هیچ runtime دوباره launch نشود.
- [ ] backup از config/session/runtime metadata بدون secret تهیه و restore verify شود.

### P0-02 — API code/process alignment

- [ ] علت version mismatch مشخص شود.
- [ ] launcher بررسی شود؛ مسیر Python deterministic و ترجیحاً venv باشد.
- [ ] فقط FastAPI process در زمان امن restart شود.
- [ ] health/version/import path verify شود.
- [ ] زنده بودن Qwen process/port بعد از restart دوباره بررسی شود.
- [ ] startup دوگانه و duplicate MCP manager تست شود.

### P0-03 — Qwen end-to-end

- [ ] model id از `/v1/models` خوانده شود.
- [ ] prompt کوتاه و response غیرخالی verify شود.
- [ ] usage/timings/finish_reason ثبت شود.
- [ ] model name در MNA با model id واقعی reconcile شود.
- [ ] یک session از UI بساز و پاسخ بگیر.
- [ ] مدل unload/reload نشود؛ این بسته فقط اتصال به process موجود را آزمایش می‌کند.

### P0-04 — PowerShell MCP

- [ ] `get_powershell_info` از داخل Agent فراخوانی شود.
- [ ] transcript شامل tool call و tool result باشد.
- [ ] `run_powershell_command` از Agent به approval برسد.
- [ ] reject باعث عدم اجرای command شود.
- [ ] approve یک فرمان harmless/read-only را با stdout/exit code ثبت کند.
- [ ] changed-argument و approval expiry تست شوند.
- [ ] فرمان مخرب یا گسترده برای smoke test اجرا نشود.

### P0-05 — MCP diagnostics

- [ ] desktop-commander stderr/exit reason استخراج شود.
- [ ] npx/node resolution روی Windows بررسی شود.
- [ ] Context7/Exa/Playwright smoke و tool names ثبت شوند.
- [ ] duplicate process و orphan MCP بررسی شوند.
- [ ] UI state و error را دقیق نمایش دهد.

### P0-06 — API/UI sanity

- [ ] root UI، health، system، models، runtime status، tools و sessions تست شوند.
- [ ] API version و UI version با build منطبق باشند.
- [ ] refresh/hard reload با asset version جدید تست شود.
- [ ] UI خطای مدل و MCP را بدون مخفی‌کاری نشان دهد.

### Sprint 0 DoD

- تمام P0ها پاس شده یا موارد باقیمانده علت، ریسک و owner داشته باشند.
- گزارش تست شامل command و exit code باشد.
- Qwen process فعلی زنده و endpoint سالم باقی بماند.
- MNA Agent حداقل یک round-trip واقعی با PowerShell MCP داشته باشد.
- approval/permission bypass جدید فعال نشده باشد.
- Git diff فقط شامل فایل‌های مجاز باشد و هیچ data/secret stage نشود.

## 17. Definition of Done مشترک

هر task بدون تکمیل این checklist بسته نمی‌شود:

1. **Scope:** هدف، non-goals و فایل‌های درگیر مشخص‌اند.
2. **Design:** تصمیم و trade-offهای معماری ثبت شده‌اند.
3. **Security:** permission، data exposure، secrets و destructive paths بررسی شده‌اند.
4. **Implementation:** error path، timeout، cancellation و cleanup لحاظ شده‌اند.
5. **Tests:** unit/contract/integration/E2E مناسب اجرا شده‌اند.
6. **Evidence:** command، exit code، log، screenshot یا API response ذخیره شده است.
7. **Docs:** README/API/ADR/operations docs به‌روز هستند.
8. **Git hygiene:** diff check، no secret، no unrelated files و commit تمیز.
9. **Rollback:** روش برگشت و اثر بر داده/مدل مشخص است.
10. **Honest status:** فقط چیزی که واقعاً آزمایش شده verified اعلام شود.

### قالب گزارش task

- Task ID:
- Scope:
- Baseline commit:
- Files changed:
- Implementation:
- Tests executed:
- Test results:
- Evidence artifacts:
- Security review:
- Known limitations:
- Rollback:
- Status: implemented / verified / blocked / not started
- Commit:

## 18. Stop Conditions

اجرای task متوقف و گزارش شود اگر:

- backup یا restore قابل اثبات نیست؛
- working tree تغییر ناشناخته دارد؛
- API یا مدل به endpoint اشتباه اشاره می‌کند؛
- RAM/VRAM/storage headroom از آستانه مصوب پایین‌تر است؛
- model shard ناقص یا checksum نامعتبر است؛
- approval به آرگومان دقیق bind نشده است؛
- MCP schema مبهم یا permission بیش از scope است؛
- نتیجه عملیات non-idempotent نامشخص است؛
- migration بخشی از داده را silently حذف می‌کند؛
- source snippet با فایل فعلی hash/line match ندارد؛
- تست ممکن است روی فایل/سرویس کاربر اثر مخرب بگذارد؛
- endpoint ناخواسته روی LAN/public bind شده است؛
- secret در log، UI، API یا Git دیده می‌شود.

## 19. ریسک‌های شناخته‌شده و کنترل

| ریسک | اثر | کنترل |
|---|---|---|
| process قدیمی API | UI و source رفتار متفاوت دارند | version/build stamp و restart کنترل‌شده |
| Qwen inference سنگین | فشار RAM و latency | عدم launch تکراری، preflight و parallel محدود |
| context count اشتباه | overflow یا prefill کند | tokenizer/runtime usage و WCB واقعی |
| MCP در سطح OS user | دسترسی وسیع به فایل/process | approval exact args، scope، audit و warning |
| MCP startup failure | tool در UI غایب یا stale | stderr، timeout، health و retry محدود |
| JSON session legacy | از دست رفتن داده در migration | backup، idempotent import و reconciliation |
| summary staleness | تصمیم یا code change غلط | provenance، re-open و hash validation |
| job double execution | عملیات تکراری | lease، idempotency و receipt |
| index stale | retrieval از فایل قدیمی | hash و invalidation |
| SSD به‌عنوان RAM | تخمین منابع اشتباه | تفکیک storage/mmap/page cache/pagefile |
| public repo بدون license | ابهام حقوق استفاده | تصمیم مالک و dependency review |

## 20. سنجه‌های محصول

### Model Studio
- model scan success و incomplete shard count؛
- requested vs effective context؛
- model load duration و startup failure؛
- prompt processing و generation tokens/sec؛
- RAM peak، VRAM peak و pagefile pressure؛
- runtime health، queue depth و active slots؛
- resource estimate error در برابر usage واقعی.

### Agent & Tools
- task completion/failure/cancel؛
- tool round-trip latency؛
- approval pending time، reject count و expired approvals؛
- duplicate tool execution count؛
- MCP availability، startup time و reconnect count؛
- agent loop count و stop-condition count.

### Context & Memory
- indexed files، parse failures و stale chunks؛
- retrieval precision@k و source coverage؛
- prompt budget per category؛
- actual provider usage vs estimated tokens؛
- compaction frequency و loss audit failures؛
- summary stale rate؛
- artifact storage growth.

### Durable Jobs
- queued/active/paused/recoverable jobs؛
- lease expiry و heartbeat misses؛
- recovery success rate؛
- checkpoint age؛
- time to reconnect؛
- unknown outcomes و reconciled outcomes.

KPI با داده ساختگی یا تخمین بدون برچسب نمایش داده نشود. اگر metric unavailable است، UI باید unavailable نشان دهد.

## 21. نسخه‌بندی و سازگاری

1. API جدید زیر `/api/v1` باشد؛ routeهای `/api/*` در migration window compatibility بمانند.
2. database schema version مستقل از app version باشد.
3. MCP definitions و tool schema version ثبت شوند.
4. runtime adapter قابلیت‌ها را per engine version ارائه کند.
5. Context summary format نسخه‌دار باشد و reader نسخه‌های پشتیبانی‌شده قدیمی را بخواند.
6. Job event و checkpoint schema backward-compatible طراحی شوند.
7. breaking change نیازمند migration، ADR و rollback plan است.

## 22. خروجی هر فاز

| فاز | تحویل‌دادنی | سند یا artifact |
|---|---|---|
| 0 | baseline، backup، test inventory | baseline report و backup manifest |
| 1 | API/runtime alignment و Qwen chat | runtime smoke report |
| 2 | MCP lifecycle، PowerShell approval و audit | MCP test matrix و security report |
| 3 | Model Catalog، Planner و runtime profiles | model capability matrix |
| 4 | SQLite migration و Durable Jobs | migration/recovery evidence |
| 5 | VPC، retrieval، context pack و compaction | context benchmark و retrieval audit |
| 6 | Orchestrator، delegation و verification | agent workflow E2E |
| 7 | Agent Workbench UI | UI/E2E evidence |
| 8 | performance/security/reliability | release test report |
| 9 | bootstrap، backup/restore و update | clean-machine install report |
| 10 | Release Candidate | changelog، known issues و release checklist |

## 23. تصمیم‌های باز پیش از فاز مرتبط

این موارد مانع نوشتن پلن نیستند، اما پیش از اجرای بخش مرتبط owner باید تصمیم را ثبت کند:

- frontend نهایی React/TypeScript باشد یا vanilla UI فعلی مرحله‌ای تکامل یابد؟
- data root پیش‌فرض در نصب جدید کدام مسیر باشد؟
- release اول فقط Windows باشد یا Linux/macOS هم scope شود؟
- کدام MCPها core و کدام optional باشند؟
- Exa/Web network tools پیش‌فرض فعال باشند یا opt-in؟
- retention و encryption policy برای transcript/artifact چیست؟
- سقف subagent و parallel tool execution روی سخت‌افزار هدف چقدر باشد؟
- چه licenseای پس از بررسی ownership/dependencies انتخاب شود؟
- حداقل RAM/VRAM و مدل‌های supported برای انتشار چیست؟

## 24. نقطه شروع بعدی

اولین اجرای پروژه از **Sprint 0 / P0** در بخش 16 آغاز می‌شود. تا پایان آن:

- معماری جدید یا UI rewrite گسترده شروع نمی‌شود.
- model weights جابه‌جا، unload یا دوباره download نمی‌شوند.
- API فقط پس از ثبت process و تأیید سلامت Qwen restart می‌شود.
- MCP terminal در دسترس Agent می‌ماند، ولی approval فرمان‌های تغییردهنده فعال است.
- هیچ تغییری به GitHub push نمی‌شود مگر پس از review و اجازه جداگانه.

پس از Sprint 0 گزارش شواهد تهیه می‌شود و فازهای بعدی بر اساس blocker واقعی، نه حدس و زیبایی معماری، اولویت‌بندی خواهند شد.

## 25. اسناد مرجع

- `README.md` — معرفی محصول، نصب و وضعیت فعلی.
- `README.fa.md` — معرفی فارسی.
- `docs/PLATFORM-ARCHITECTURE.md` — معماری کلان و domain boundaries.
- `docs/VIRTUAL-CONTEXT-ARCHITECTURE.md` — VPC و context planes.
- `docs/ALGORITHM-REFERENCE.md` — budget، retrieval، memory و compaction.
- `docs/AGENT-RUNTIME-AND-MEMORY.md` — اجرای Agent و حافظه.
- `docs/MODEL-STUDIO-TECHNICAL.md` — مدل، runtime و resource management.
- `docs/SECURITY.md` — مرز امنیتی و محدودیت‌های فعلی.
- `docs/ADR-001-modular-monolith.md` تا `docs/ADR-004-runtime-resource-model.md` — تصمیم‌های معماری.
- `docs/ROADMAP.md` — roadmap سطح بالا؛ این سند checklist اجرایی دقیق‌تر را ارائه می‌کند.

**اصل پایانی:** MNA Studio وقتی حرفه‌ای است که رفتارهای حیاتی آن با تست و شواهد قابل اثبات باشد؛ نه وقتی که فقط کنترل‌های زیادی در UI یا نمودار معماری بزرگی دارد.
## 26. Chat Model Selector و Full Harness — اجرای اجباری

این بسته به‌عنوان deliverable مستقل به Workbench UI اضافه می‌شود. کنترل انتخاب مدل، Effort و ابزارها جزء امکانات فرعی نیستند.

### CH-01 — Model/runtime selection
- [ ] Model selector در header چت پیاده شود و مدل نامشخص اجازه submit ندهد.
- [ ] Runtime instance و Model ID هر session persist شوند.
- [ ] تغییر model/runtime، اثر روی context/profile و tool compatibility را نشان دهد.
- [ ] مدل Offline/Loading/Busy به‌درستی در composer منعکس شود.
- [ ] ادامه‌ی session با مدل دیگر با event تغییر مدل ثبت شود.

### CH-02 — Capability-aware generation controls
- [ ] adapter capability برای thinking mode و reasoning effort تعریف شود.
- [ ] کنترل Effort فقط برای مدل‌های پشتیبانی‌کننده نمایش داده شود.
- [ ] min/max/step/default و mapping presetها از capability واقعی بیاید.
- [ ] مقدار request و effective setting در trace ذخیره شود.
- [ ] Qwen و DeepSeek با protocol/template صحیح خود جدا تست شوند.
- [ ] temperature/top_p/max output/stop/seed و structured output فقط در صورت پشتیبانی فعال باشند.

### CH-03 — Chat Playground
- [ ] generation streaming و stop/cancel؛
- [ ] regenerate/edit/continue؛
- [ ] prompt preview و token usage؛
- [ ] model/profile selector؛
- [ ] context meter و inspector؛
- [ ] session list/search/fork/export؛
- [ ] attachment/modalities با capability check؛
- [ ] API request diagnostics و error states.

### CH-04 — Harness modes
- [ ] Chat / Ask / Plan / Build / Debug / Review modeها تعریف و به policy وصل شوند.
- [ ] modeهای read-only ابزار write را advertise یا execute نکنند.
- [ ] task/plan graph و progress timeline افزوده شود.
- [ ] tool registry per-session و per-project قابل مدیریت باشد.
- [ ] protocol-specific encoders/parsers برای tool call و streaming ایجاد شوند.
- [ ] approval card args-bound و auditable باشد.
- [ ] output tool به artifact و trace متصل شود.

### CH-05 — Harness execution lifecycle
- [ ] resolve → plan → context → infer → parse → policy → approval → execute → reconcile → verify → persist اجرا شود.
- [ ] هر step trace id، status و duration داشته باشد.
- [ ] timeout نتیجه‌ی مبهم را unknown/reconcileable کند.
- [ ] cancellation درخواست از process مدل مستقل باشد.
- [ ] durable job state و checkpoint به UI وصل شود.
- [ ] subagent تنها پس از آماده‌شدن durable job/policy layer فعال شود.

### CH-06 — UI review
- [ ] Chat Playground از Agent Workbench به‌وضوح تفکیک شود.
- [ ] model/runtime/effort controls در header قابل کشف باشند.
- [ ] plan، context، tools، approvals، terminal و artifacts به صورت panelهای مجزا باشند.
- [ ] حالت‌های offline/loading/unsupported/approval-required/error نمایش داده شوند.
- [ ] screenshot test در 1920×1080 و viewportهای کوچک‌تر انجام شود.
- [ ] هیچ تنظیم مهمی فقط در config JSON پنهان نباشد.

**DoD:** کاربر مدل و runtime را برای هر گفتگو انتخاب کند؛ settingهای generation و Effort واقعی را مطابق capability مدل کنترل کند؛ در Chat mode پاسخ مستقیم بگیرد؛ در Agent mode plan و ابزارها را با approval مدیریت کند؛ context، trace و state اجرای task را ببیند؛ و session/job بعد از restart قابل بازیابی باشد.

## 27. Creative & Engineering Tool Ecosystem — اجرا و پذیرش

**اولویت مرحله‌ای و وابستگی محصول:** این workstream نباید به اتصال چند MCP پراکنده تقلیل پیدا کند؛ اما همه‌ی connectorها هم‌زمان و هم‌اولویت نیستند.

| زمان تحویل | محدوده | Backlog |
|---|---|---|
| M2 / P0 | حداقل ابزارهای کدنویسی: workspace files، PowerShell، Git status/diff، build/test runner | MNA-TOOL-010 |
| M3 | Connector manifest/registry، discovery، version pinning و policy integration | MNA-CE-000 |
| M5 | Engineering پیشرفته (LSP/DAP، IDE/toolchains، Docker، CI/CD و database adapters) و Blender vertical slice | MNA-CE-001، MNA-CE-002، MNA-CE-006 |
| M6 | After Effects، Premiere، Resolve، Unreal/Unity، Houdini و سایر DCC/CAD و workflowهای بین‌برنامه‌ای | MNA-CE-003 تا MNA-CE-005 |

Core tools در M2 یک برش حداقلی و امن‌اند؛ به معنی تکمیل تمام زبان‌ها، IDEها یا Debuggerها نیستند. معیار هر integration همان Certification Matrix این سند است.

### CE-0 — Connector platform foundation

- [ ] Connector manifest، registry و compatibility schema.
- [ ] Application discovery برای نسخه، edition، executable و active project.
- [ ] MCP/API/CLI/LSP/DAP adapter contracts.
- [ ] Tool Broker با lazy schema loading و task-aware selection.
- [ ] Capability fingerprint و connector version pinning.
- [ ] Permission scopes و risk classes.
- [ ] Optional integration packs، health و diagnostics.
- [ ] Logical connector profile برای portability.

### CE-1 — Core Software Engineering Pack

- [ ] Filesystem، terminal، process و Git.
- [ ] GitHub؛ سپس GitLab/Bitbucket در صورت نیاز.
- [ ] LSP و DAP client infrastructure.
- [ ] Python/TypeScript/C++/C#/Rust/Go/Java/PowerShell toolchains.
- [ ] Build/test/lint/typecheck runners.
- [ ] Playwright/browser automation و docs retrieval.
- [ ] Docker/Compose و database connectors.
- [ ] CI/CD، observability، security scan و SBOM adapters.
- [ ] Profile per project و least-privilege permission model.

### CE-2 — Blender vertical slice

- [ ] Discover Blender version و executable.
- [ ] Verify سازگاری Blender Lab MCP و connectorهای جامعه.
- [ ] نصب/فعال‌سازی فقط با approval.
- [ ] Read-only scene inspection.
- [ ] Typed object/material/camera/light tools.
- [ ] Arbitrary Python با approval و isolation جدا.
- [ ] Save-copy، undo و recovery.
- [ ] Tiny render preview و artifact validation.
- [ ] Certify version و tool schema.

### CE-3 — Adobe and Video Production

- [ ] Detect نسخه‌های After Effects و Premiere.
- [ ] بررسی و pin کردن bridge community یا ساخت MNA adapter.
- [ ] After Effects composition/layer/keyframe workflow.
- [ ] Premiere sequence/track/clip/timeline workflow.
- [ ] Adobe Media Encoder/export workflow در صورت پشتیبانی.
- [ ] DaVinci Resolve scripting/MCP adapter.
- [ ] FFmpeg/FFprobe و OpenTimelineIO.
- [ ] Subtitle، audio و render validation.

### CE-4 — DCC and Real-time

- [ ] Cinema 4D vendor MCP با access groups محدود.
- [ ] Unreal MCP با وضعیت Experimental per-version.
- [ ] Unity CLI MCP؛ عدم استفاده از مسیر deprecated.
- [ ] Houdini HOM/hython adapter.
- [ ] Maya و 3ds Max adapter investigation.
- [ ] Nuke/Fusion/Natron adapter investigation.
- [ ] Substance/ZBrush/CAD support assessment.
- [ ] USD/glTF/FBX/Alembic interchange tests.

### CE-5 — Cross-app workflow and render queue

- [ ] Project Asset Graph و dependency index.
- [ ] Workflow DAG و Durable Jobs.
- [ ] Render queue و CPU/GPU/disk reservations.
- [ ] Artifact lineage و cross-app handoff manifest.
- [ ] Preview/review/approval UI.
- [ ] Resume/cancel/reconnect و partial output recovery.
- [ ] Post-render probe، checksum و delivery validation.

### CE-6 — Connector Certification

- [ ] Common contract test suite.
- [ ] App-specific fixture projects.
- [ ] Read-only، reversible، destructive و script-execution tests.
- [ ] Timeout/cancel/reconnect tests.
- [ ] No-secret logs و network exposure review.
- [ ] Clean-machine install/update/uninstall tests.
- [ ] Version compatibility matrix و known limitations.

### Integration priority

اولویت اجرایی:
1. Core engineering tools؛
2. Tool Broker و security policy؛
3. Blender؛
4. Premiere/After Effects و Resolve؛
5. Unreal/Unity/Cinema 4D؛
6. Houdini/Maya/3ds Max و سایر DCC/CAD؛
7. cross-app render workflow.

این ترتیب به معنی بی‌اهمیت بودن نرم‌افزارهای دیگر نیست؛ هدف ساختن یک عمق integration واقعی و قابل تست است، سپس گسترش connectorها.

### CE Definition of Done

هر integration فقط پس از ثبت app/version، adapter source/version، capability list، permission model، smoke test، failure/recovery behavior، evidence و known limitations از حالت experimental به certified ارتقا پیدا می‌کند.

مرجع کامل: docs/CREATIVE-ENGINEERING-ECOSYSTEM.md



## 28. Live Chat Streaming, Model Telemetry و Agent Activity Trace — P0

این بخش refinement اجباری CH-01 تا CH-06 است. تجربه‌ی مطلوب باید چرخه‌ی model → progress → tool → result → model → verification را به‌صورت زنده، قابل فهم و قابل بازیابی نمایش دهد.

### وضعیت baseline مشاهده‌شده

- فایل app/agent.py از stream=false استفاده می‌کند.
- POST /api/chat فقط پس از کامل شدن turn یک JSON برمی‌گرداند.
- static/app.js منتظر همان JSON می‌ماند و سپس transcript را دوباره render می‌کند.
- خروجی‌های tool به‌شکل مستقل و کامل در timeline نمایش داده نمی‌شوند.
- approvalهای pending در memory process هستند.
- در UI فعلی model selector/runtime selector برای هر session وجود ندارد؛ فقط label مدل فعال دیده می‌شود.
- event stream، reconnect/replay، model load telemetry و live process output در مسیر فعلی chat تکمیل نشده‌اند.

### CH-07 — Event-driven turn coordinator

- [ ] AgentService ساده و recursive به TurnCoordinator مبتنی بر state machine تبدیل شود.
- [ ] برای هر turn شناسه‌های turn_id، job_id، trace_id و sequence ایجاد شود.
- [ ] هر transition و هر اقدام مهم به Event Store پایدار نوشته شود.
- [ ] event source از harness، model adapter و tool adapter تفکیک شود.
- [ ] transcript و tool receipt منبع حقیقت باقی بمانند؛ status summary فقط projection نمایشی است.
- [ ] cancel، pause، resume، timeout و approval state مستقل از اتصال مرورگر باشند.
- [ ] duplicate submit با idempotency key کنترل شود.
- [ ] یک turn تا رسیدن به stop condition یا approval واقعی ادامه یابد؛ tool call پایان turn محسوب نشود.

### CH-08 — Streaming API و replay

- [ ] POST turn به‌سرعت turn_id و events_url برگرداند.
- [ ] GET SSE events با sequence پایدار و Last-Event-ID پیاده شود.
- [ ] event مهم پیش از broadcast persist شود.
- [ ] eventهای تکراری در reconnect در UI deduplicate شوند.
- [ ] event payload schema_version و validation داشته باشد.
- [ ] POST cancel به inference request متصل شود و runtime اصلی را terminate نکند.
- [ ] legacy /api/chat فقط تا زمان مهاجرت UI حفظ شود.
- [ ] browser refresh و API disconnect نباید turn را ناخواسته متوقف کند.

### CH-09 — Model token stream و inference metrics

- [ ] llama.cpp adapter از streaming protocol واقعی استفاده کند.
- [ ] متن پاسخ با partial delta به UI برسد.
- [ ] partial tool-call arguments بدون اجرای زودهنگام buffer و validate شوند.
- [ ] time-to-first-token، prompt tokens، prefill duration، output tokens و decode rate در صورت پشتیبانی ثبت شوند.
- [ ] usage و metrics ناموجود null/unknown باشند؛ صفر یا درصد ساختگی ممنوع.
- [ ] cancellation در لایه request انجام شود؛ server/runtime مدل باقی بماند.
- [ ] model/runtime identity و effective generation settings در trace ذخیره شود.

### CH-10 — User-facing progress و Activity Timeline

- [ ] رویدادهای پیشرفت کوتاه در timeline از متن پاسخ نهایی جدا باشند.
- [ ] هر progress پیام source داشته باشد: harness-generated یا model-provided summary.
- [ ] summary بگوید چه کاری در حال انجام است و دلیل اجرایی سطح‌بالا چیست.
- [ ] raw private chain-of-thought، hidden reasoning tokens و promptهای داخلی به UI یا log صادر نشوند.
- [ ] مدل در صورت پشتیبانی می‌تواند summary ساخت‌یافته بدهد؛ در غیر این صورت orchestrator status واقعی را نمایش دهد.
- [ ] هر tool request، approval، execution، stdout/stderr، exit code و result یک گروه trace مجزا داشته باشد.
- [ ] tool output از assistant response تفکیک شود؛ خروجی کامل حجیم به artifact منتقل شود.
- [ ] sequence و correlation ID برای هر tool call حفظ شود.

### CH-11 — Runtime load lifecycle و model status

- [ ] stateهای discovered، validating، preflight، starting، loading، initializing cache، warming، ready و failed پیاده شوند.
- [ ] model load event از process stdout/stderr و health checks واقعی گرفته شود.
- [ ] numeric percentage فقط اگر engine آن را ارائه کند نمایش داده شود.
- [ ] در نبود درصد واقعی، متن وضعیت و آخرین log نمایش داده شود.
- [ ] API control-plane restart نباید مدل فعال را unload کند.
- [ ] مدل Ready فقط پس از health و identity check واقعی اعلام شود.
- [ ] UI model status را از app/API status مستقل نشان دهد.

### CH-12 — Test matrix و release gate

- [ ] token streaming و tool-call streaming در Qwen/llama.cpp آزمایش شوند.
- [ ] حداقل دو چرخه مدل → ابزار → نتیجه → مدل به‌صورت E2E اجرا شود.
- [ ] approval و رد اجرا در همان timeline ثبت شوند.
- [ ] قطع شبکه و reconnect با Last-Event-ID بدون گم‌شدن event آزمایش شود.
- [ ] refresh مرورگر job را از دست ندهد.
- [ ] stop turn مدل را cancel کند، نه runtime را.
- [ ] tool timeout به retry کورکورانه منجر نشود.
- [ ] load percentage جعلی در هیچ حالت نمایش داده نشود.
- [ ] E2E assertion ترتیب eventها، tool_call_id و مدل فعال را بررسی کند.

**DoD:** کاربر پاسخ مدل را به‌صورت token stream ببیند؛ پیشرفت سطح‌بالا و دلیل اقدام بعدی را دریافت کند؛ tool call، approval، فرمان و نتیجه واقعی را دنبال کند؛ مدل پس از دریافت نتیجه tool ادامه دهد؛ و کل turn با refresh/reconnect قابل بازیابی باشد.

مرجع اجرای کامل: docs/CHAT-STREAMING-AND-EXECUTION-TRACE.md.
