# MNA Studio — Live Chat, Model Telemetry & Agent Execution Trace

> Product owner: شرکت مبتکران نیک افزار
> Scope: Model Playground, Agent Workbench, streaming inference, MCP execution, Windows terminal, durable activity timeline
> Status: Required product and engineering specification; implementation is not complete
> Baseline inspected: 2026-12-19
> Related: EXECUTION-PLAN.md, PRODUCT-EXECUTION-SPEC.md, MODEL-STUDIO-TECHNICAL.md, AGENT-RUNTIME-AND-MEMORY.md

این سند رفتار دقیق چت زنده و اجرای چندمرحله‌ای Agent را تعریف می‌کند. معیار محصول این نیست که کاربر یک پیام بفرستد و پس از چند دقیقه فقط جواب نهایی را ببیند. کاربر باید در تمام مدت بداند مدل و runtime کدام‌اند، درخواست در چه مرحله‌ای است، Agent چه اقدام قابل مشاهده‌ای انجام می‌دهد، کدام ابزار فراخوانی شده، نتیجه چه بوده و چرا مرحله بعدی آغاز شده است.

## 1. Baseline واقعی کد فعلی

در زمان بررسی:

- app/agent.py درخواست OpenAI-compatible را با stream=false می‌فرستد.
- endpoint فعلی POST /api/chat فقط پس از پایان اجرای Agent یک JSON کامل برمی‌گرداند.
- AgentService._run یک حلقه‌ی ساده‌ی inference/tool-call دارد و برای دور بعد خودش را دوباره فراخوانی می‌کند.
- approvalهای معلق در حافظه‌ی process نگهداری می‌شوند.
- static/app.js منتظر پاسخ کامل /api/chat می‌ماند و سپس کل transcript را render می‌کند.
- پاسخ‌های tool در renderChat عملاً از متن گفتگو حذف می‌شوند؛ tool call فقط با عبارت کلی Requesting tool نمایش داده می‌شود.
- چت فعلی فقط نام/مسیر مدل runtime را به‌صورت label نشان می‌دهد؛ انتخاب واقعی مدل و runtime در سطح session در UI وجود ندارد.
- در چت فعلی event stream، token streaming، activity timeline، prefill telemetry یا process output زنده وجود ندارد.
- اطلاعات مدل فعال در Overview از مدل شناخته‌شده توسط runtime می‌آید؛ این معادل model selector برای هر گفتگو نیست.

بنابراین فقدان اطلاعاتی که کاربر گزارش کرده، با کد فعلی سازگار است و با یک CSS tweak حل نمی‌شود. این یک کار backend + protocol + persistence + frontend است.

## 2. تجربه مورد انتظار

در هر turn، کاربر باید سه سطح اطلاعات ببیند:

### 2.1 Model status

- نام دقیق مدل، quantization/format و model ID که واقعاً به runtime ارسال می‌شود.
- engine/runtime instance، host/port و health state.
- وضعیت مدل: discovered، loading، warming، ready، busy، unloading، offline یا error.
- context مؤثر، parallel slots و inference profile جاری.
- تنظیمات درخواست: effort/thinking، sampling و max output در صورت پشتیبانی.
- زمان انتظار، زمان اولین token، prompt tokens، output tokens، prefill duration و decode throughput، وقتی runtime این metricها را واقعاً ارائه کند.
- لاگ‌های load و inference به‌صورت محدود و قابل بازکردن؛ secret و مسیرهای حساس باید redact شوند.

### 2.2 Assistant progress and user-facing rationale

در طول کار باید statusهای کوتاه و قابل فهم نمایش داده شوند، برای نمونه:

1. «در حال بررسی ساختار پروژه و پیدا کردن فایل‌های مرتبط.»
2. «سه فایل مرتبط پیدا شد؛ حالا تنظیمات و تست‌های موجود را بررسی می‌کنم.»
3. «برای اطمینان از baseline، تست‌های مرتبط را اجرا می‌کنم.»
4. «فرمان اجرا شد؛ نتیجه موفق بود و حالا تغییرات لازم را اعمال می‌کنم.»
5. «تغییرات اعمال شد؛ در حال اجرای تست و بررسی diff نهایی هستم.»

این سطح شفافیت، گزارش پیشرفت و خلاصه دلیل اقدام است؛ نه انتشار زنجیره‌ی تفکر خصوصی و خام مدل. raw hidden chain-of-thought، tokenهای داخلی مثل think یا reasoning_content و promptهای محرمانه نباید مستقیماً به UI، export یا log کاربر نشت کنند. در عوض UI باید خلاصه‌ی مرحله، اقدام پیشنهادی، ابزار انتخاب‌شده، نتیجه واقعی و تصمیم بعدی را نمایش دهد. منبع هر progress event باید مشخص باشد: harness-generated یا model-provided status summary.

اگر مدل یا adapter قابلیت ارائه progress summary ساخت‌یافته نداشته باشد، Harness باید status واقعی مرحله را از orchestrator بسازد؛ نباید متن ساختگی را به‌عنوان فکر مدل معرفی کند.

### 2.3 Tool and terminal execution trace

هر فراخوانی ابزار باید یک کارت/مرحله مستقل با وضعیت واقعی داشته باشد:

- نام server و tool؛
- عنوان انسانی عملیات؛
- arguments قابل بررسی، پس از redact کردن secret؛
- project/workspace و working directory؛
- risk class و approval state؛
- زمان شروع، مدت اجرا و timeout؛
- process/PID و exit code، اگر adapter آن‌ها را ارائه کند؛
- stdout و stderr جداگانه، به‌صورت streaming یا preview؛
- نتیجه کامل به‌عنوان artifact، با preview در chat؛
- correlation ID و link به اجرای متناظر؛
- اقدام بعدی Agent پس از دیدن نتیجه.

مکالمه نباید صرفاً بگوید «در حال اجرای دستور». دستور واقعی، وضعیت اجرا و نتیجه‌ی واقعی باید قابل مشاهده باشند؛ البته فرمان‌های دارای secret باید redacted شوند.

## 3. Turn lifecycle و activity projection

Job state machine مرجع واحد چرخه‌ی پایدار اجرا است. هر Turn به یک Job متصل می‌شود و state پایدار آن از STATE-MACHINES.md خوانده می‌شود؛ ماشین مستقل دیگری برای Turn تعریف نمی‌کنیم.

موارد زیر activity phase/event هستند، نه stateهای terminal و نه ماشین state مستقل:

| Activity phase/event | توضیح | نمایش UI |
|---|---|---|
| resolving | resolve کردن session، project، model، runtime و policy | Preparing |
| context_building | retrieval و ساخت context pack | Gathering context |
| model_prefill | prefill واقعی runtime در صورت وجود telemetry | Processing prompt |
| model_generating | دریافت token delta | Generating |
| model_progress_summary | خلاصه‌ی امن و قابل ارائه از مرحله/اقدام | Progress update |
| tool_proposed | tool call parse و validate شده | Tool requested |
| approval_required | side effect منتظر approval معتبر است | Approval required |
| tool_running | اجرای adapter | Running tool |
| tool_output | stdout/stderr یا progress ابزار | Receiving output |
| reconciling | تعیین نتیجه‌ی side effect مبهم | Reconciling |
| context_updated | persist نتیجه، artifact و evidence برای round بعد | Updating context |
| verification | اجرای تست و بررسی acceptance criteria | Verifying |

Runtime loading lifecycle از runtime events و Runtime API می‌آید؛ با turn activity یکی نیست. عدد درصد فقط زمانی نمایش داده می‌شود که engine آن را واقعاً گزارش کند.

### 3.1 چرخه چندمرحله‌ای اجباری

1. پیام و درخواست کاربر persist شود و یک Job/Turn پایدار ایجاد شود.
2. session، project، model، runtime، profile، mode و policy resolve شوند.
3. وضعیت واقعی Runtime و context build به UI ارسال شود.
4. Context Fabric شواهد لازم را با path/line/hash بازیابی کند.
5. مدل پاسخ عادی را به‌صورت token streaming تولید کند.
6. Harness خروجی را با protocol adapter همان مدل parse کند.
7. progress summary امن و user-facing در timeline ثبت شود؛ hidden chain-of-thought خام افشا نشود.
8. tool call validate و توسط Policy بررسی شود.
9. approval در صورت نیاز به همان server/tool/schema/argument hash/scope متصل شود.
10. پس از approval، ابزار اجرا و stdout/stderr/exit status/receipt persist شود.
11. نتیجه با همان tool_call_id به context دور بعد افزوده شود.
12. مدل دوباره فراخوانی شود و می‌تواند ابزار بعدی، اصلاح، تست یا پایان را انتخاب کند.
13. پیش از پایان، acceptance criteria، diff، تست‌ها و side effect واقعی بررسی شوند.
14. پاسخ نهایی و evidence با Job/Turn ثبت شوند.

Tool call پایان turn نیست. چرخه تا stop condition معتبر، محدودیت بودجه/گام/زمان یا approval موردنیاز ادامه پیدا می‌کند.

## 4. Streaming API و event protocol

### 4.1 قرارداد API پیشنهادی

تمام مسیرهای جدید زیر /api/v1 هستند. routeهای legacy فقط در دوره‌ی مهاجرت و با deprecation مشخص باقی می‌مانند؛ UI جدید نباید به route قدیمی وابسته باشد. مرجع کامل request/response، typed errors و compatibility map سند API-CONTRACT.md است.

- POST /api/v1/sessions/{session_id}/turns
  - ورودی: message، model_id، runtime_id، mode، profile، settings، attachment refs و idempotency_key.
  - خروجی سریع: turn_id، job_id و events_url.
- GET /api/v1/jobs/{job_id}/events
  - رویدادهای SSE را با sequence پایدار منتشر کند؛ Last-Event-ID برای resume پشتیبانی شود.
- GET /api/v1/jobs/{job_id}
  - وضعیت durable Job، آخرین sequence و Turnهای وابسته را برگرداند.
- POST /api/v1/jobs/{job_id}/cancel
  - Job/turn فعال را در safe boundary لغو کند؛ runtime اصلی نباید terminate شود.
- POST /api/v1/approvals/{approval_id}/decision
  - تصمیم را ثبت کند و همان Job را ادامه دهد؛ Job جدید نسازد.
- GET /api/v1/runtimes/{runtime_id}/events
  - رخدادهای load/unload/health را منتشر کند.

Sequence برای هر Job monotonic است؛ event می‌تواند turn_id و tool_call_id داشته باشد تا چند Turn/step در یک Job قابل ردیابی باشند. Schemaهای canonical در API-CONTRACT.md نگهداری می‌شوند.

### 4.2 Event envelope

هر event حداقل شامل این فیلدها باشد:

- event_id: شناسه‌ی یکتا و پایدار؛
- sequence: ترتیب monotonic در همان job؛
- job_id، turn_id و session_id؛
- job_id و trace_id، در صورت وجود؛
- type و schema_version؛
- created_at به UTC؛
- state؛
- source: harness، model_adapter یا tool_adapter؛
- payload؛
- redaction metadata و provenance.

تکرار event در reconnect باید با event_id قابل deduplicate باشد. ترتیب sequence در UI حفظ شود. payload نباید secret، API key یا محتوای prompt داخلی را افشا کند.

### 4.3 Event types حداقلی

- turn.accepted
- turn.state_changed
- context.build_started / context.build_completed
- model.request_started
- model.prefill_started / model.prefill_completed
- model.token_delta
- model.progress_summary
- model.metrics
- model.tool_call_delta
- tool.proposed
- approval.required / approval.decided
- tool.started
- tool.stdout_delta / tool.stderr_delta
- tool.completed / tool.failed / tool.unknown
- context.updated
- verification.started / verification.completed
- turn.completed / turn.failed / turn.cancelled
- runtime.load_started / runtime.load_log / runtime.ready / runtime.failed

Token delta و tool-call delta باید قابلیت partial chunks و ordering را حفظ کنند. مدل‌هایی که streaming tool-call را پشتیبانی نمی‌کنند، باید به fallback کامل parse شوند.

### 4.4 Persistence و reconnect

- رویدادهای مهم پیش از broadcast در SQLite event store پایدار شوند.
- UI با Last-Event-ID از آخرین sequence تأییدشده ادامه دهد.
- disconnect مرورگر job را cancel نکند.
- replay باید idempotent باشد؛ ابزار side-effecting دوباره اجرا نشود.
- eventهای حجیم مانند stdout کامل به Artifact Store منتقل شوند و فقط preview/offset به stream برسد.
- حذف یا retention رویدادها باید policy مشخص و export قابل حسابرسی داشته باشد.

## 5. مدل، runtime و telemetry

### 5.1 Model selector و per-session identity

Header هر چت باید انتخاب صریح Model و Runtime داشته باشد. نامی که از path مدل حدس زده شده، جایگزین Model ID نیست.

هر session/turn باید موارد زیر را ثبت کند:

- logical model id و provider/runtime model id؛
- model path یا remote endpoint alias با secret حذف‌شده؛
- quantization، shard manifest و checksum metadata؛
- engine و version؛
- runtime instance id؛
- profile version؛
- model capability fingerprint؛
- requested settings و effective settings.

اگر مدل عوض شد، event و تغییر model در session history ثبت شود. درخواست بدون model/runtime معتبر نباید silently به local-model یا مدل قبلی route شود.

### 5.2 Effort و thinking capability

- UI فقط کنترل‌هایی را نشان دهد که capability adapter تأیید کرده است.
- reasoning effort می‌تواند عددی، preset یا unsupported باشد.
- درخواست، مقدار مؤثر و پاسخ runtime در trace ثبت شوند.
- Qwen و DeepSeek باید adapter/prompt template و mapping مستقل داشته باشند.
- نبود قابلیت native به معنی اختراع slider و ارسال پارامتر بی‌اثر نیست.
- tokenهای reasoning داخلی را raw در UI stream نکن؛ به جای آن status summaries، tool trace و خروجی نهایی را stream کن.

### 5.3 Runtime load telemetry

چرخه load باید به مراحل واقعی تقسیم شود:

1. validate model manifest/shards؛
2. resource preflight؛
3. spawn runtime؛
4. executable startup؛
5. weight mapping/loading؛
6. KV/cache allocation؛
7. backend/device initialization؛
8. warmup؛
9. health/model identity check؛
10. ready.

داده‌های load باید از process stdout/stderr و health/metrics واقعی استخراج شوند. اگر runtime درصد load ارائه نمی‌کند، UI باید «در حال بارگذاری؛ درصد دقیق در دسترس نیست» نشان دهد، نه درصد جعلی.

UI باید PID، port، engine build، active model ID، start time، last health check و load error را نمایش دهد. Restart کردن API control plane نباید باعث unload ناخواسته‌ی مدل شود.

### 5.4 Inference telemetry

در صورت پشتیبانی runtime، این metrics را per-request ذخیره کن:

- time_to_first_token؛
- prompt_eval_count؛
- prompt_eval_duration؛
- generation token count؛
- generation duration؛
- tokens_per_second؛
- finish_reason؛
- context/cache metrics؛
- queue wait؛
- retry count؛
- runtime health before/after.

عدم وجود metric باید با null/unknown مشخص شود، نه صفر یا مقدار تخمینی بدون برچسب.

## 6. Agent Activity UI

صفحه چت باید یک timeline عمودی از پیام‌ها و رویدادها داشته باشد:

- User message؛
- assistant progress summary؛
- model response stream؛
- plan/task update؛
- tool request card؛
- approval card؛
- tool execution card؛
- stdout/stderr preview؛
- verification card؛
- final response.

هر کارت قابل expand/collapse باشد. Eventهای مرتبط با یک tool call در یک گروه قرار گیرند. متن‌های progress باید از پاسخ نهایی متمایز باشند.

### 6.1 Composer و کنترل اجرای زنده

- send، stop، retry، regenerate و continue؛
- status فعلی model و runtime؛
- selected model و runtime؛
- model capability-aware effort/thinking control؛
- Chat/Ask/Plan/Build/Debug/Review mode؛
- ابزارهای فعال و permission scope؛
- وضعیت context budget؛
- request latency و token usage؛
- حفظ draft و session state هنگام refresh.

### 6.2 Tool card

کارت ابزار باید حداقل نام server/tool، خلاصه عملیات، args redacted، approval، started/ended time، duration، exit status، output preview، artifact link و next-step status داشته باشد.

stdout/stderr نباید به عنوان محتوای assistant نمایش داده شود. نقش‌ها و منشأ هر محتوا باید واضح باشند.

## 7. خطاها، cancellation و concurrency

- connect timeout، queue timeout، prefill timeout، generation timeout و tool timeout جدا باشند.
- قطع SSE نباید job را لغو کند؛ reconnect همان turn_id را ادامه دهد.
- Stop generation فقط درخواست جاری مدل را متوقف کند؛ ابزار فعال باید cancellation semantics خودش را داشته باشد.
- اجرای ابزار بعد از timeout به وضعیت unknown/reconcileable برود تا side effect بررسی شود.
- جلوگیری از ارسال همزمان دو turn به یک session مگر concurrency policy صریح داشته باشیم.
- parallel tool calls فقط برای ابزارهای مستقل، safe، idempotent و resource-compatible مجاز باشند.
- model runtime تک‌اسلاته نباید با درخواست‌های موازی ناخواسته overload شود.
- event queue bounded باشد؛ backpressure نباید باعث مصرف نامحدود RAM شود.
- browser refresh، API restart و مدل disconnect باید state مشخص داشته باشند.

## 8. امنیت و مرز اعتماد

- raw prompt، system prompt، secrets و hidden reasoning به activity timeline ارسال نشوند.
- arguments قبل از نمایش و persistence از نظر secret redaction بررسی شوند.
- approval باید به tool/server، args hash، scope، session، turn و expiry متصل باشد.
- edit کردن args بعد از approval، approval قبلی را باطل کند.
- tool output و model output داده‌ی غیرقابل اعتماد هستند؛ محتوای آن‌ها policy را تغییر نمی‌دهد.
- status summary نباید به‌عنوان فرمان shell اجرا شود.
- stdout/stderr و artifactهای حجیم با cap، retention و redaction مدیریت شوند.
- event API روی loopback بماند و برای دسترسی remote auth/CSRF/threat model لازم است.

## 9. تست پذیرش اجباری

### Chat streaming

- [ ] اولین token پیش از پایان پاسخ کامل در UI ظاهر شود.
- [ ] stream بدون token loss یا duplicate render شود.
- [ ] stop generation کار کند و runtime را terminate نکند.
- [ ] reconnect با Last-Event-ID رویدادها را از دست ندهد.
- [ ] پاسخ نهایی به‌درستی از progress event تفکیک شود.

### Multi-step Agent

- [ ] مدل یک progress summary ارائه کند یا harness وضعیت واقعی اقدام را نمایش دهد.
- [ ] Agent حداقل دو چرخه model → tool → result → model را کامل کند.
- [ ] هر tool call به نام، args hash و result مشخص متصل باشد.
- [ ] approval برای ابزار write/terminal دقیق و args-bound باشد.
- [ ] tool result در context گام بعدی مدل قرار گیرد.
- [ ] timeline ترتیب صحیح فراخوانی‌ها و خروجی را حفظ کند.
- [ ] هیچ tool output به اشتباه نقش assistant یا final answer نگیرد.

### Model lifecycle and telemetry

- [ ] UI مدل و runtime واقعی را نشان دهد.
- [ ] Load events از process/health واقعی دریافت شوند.
- [ ] درصد load فقط از منبع معتبر نمایش داده شود.
- [ ] Model ID UI با مدل گزارش‌شده از runtime تطبیق کند.
- [ ] TTFT، prefill و decode metrics، در صورت پشتیبانی، قابل مشاهده باشند.
- [ ] API reconnect باعث reload مدل نشود.

### Reliability

- [ ] refresh مرورگر job را از بین نبرد.
- [ ] restart control plane event replay و session restore را حفظ کند.
- [ ] timeout ابزار باعث retry کورکورانه نشود.
- [ ] cancellation و duplicate submit با idempotency کنترل شوند.
- [ ] هیچ secret یا raw hidden chain-of-thought در log، stream یا export نباشد.

## 10. اجرای مرحله‌ای

### Sprint CH-0 — Baseline and protocol design

- [ ] version source/process ثبت شود.
- [ ] request/response فعلی و مدل‌ها/engine capabilities ثبت شوند.
- [ ] event schema و state machine نهایی شوند.
- [ ] test fixture برای model streaming و tool-call streaming ساخته شود.

### Sprint CH-1 — Durable turn + SSE

- [ ] Turn/Job/Event persistence و sequence ایجاد شود.
- [ ] API برای create turn، query state، SSE replay و cancel ساخته شود.
- [ ] idempotency و reconnect tests اضافه شوند.

### Sprint CH-2 — Streaming model adapter

- [ ] llama.cpp streaming adapter پیاده شود.
- [ ] partial content و tool-call delta parsing تست شود.
- [ ] usage/timing/finish_reason و errors ثبت شوند.
- [ ] provider/model adapter contract برای تفاوت protocolها ایجاد شود.

### Sprint CH-3 — Agent orchestration loop

- [ ] recursive direct call به coordinator/state machine تبدیل شود.
- [ ] multi-round tool execution و context update پایدار شوند.
- [ ] policy/approval/timeout/reconciliation به eventها متصل شوند.
- [ ] tool results و progress summaries در timeline ذخیره شوند.

### Sprint CH-4 — Chat Activity UI

- [ ] message stream renderer و event timeline ساخته شود.
- [ ] model/runtime selector و capability-aware controls اضافه شوند.
- [ ] tool/approval/terminal cards و artifact preview پیاده شوند.
- [ ] loading/working/queued/error/offline و empty states کامل شوند.

### Sprint CH-5 — Runtime observability and recovery

- [ ] load lifecycle telemetry و process log stream؛
- [ ] inference metrics و context inspector؛
- [ ] browser/API restart recovery؛
- [ ] E2E stress, cancellation and duplicate-submit tests.

## 11. Release Definition of Done

MNA Studio فقط زمانی دارای Live Agent Harness محسوب می‌شود که:

1. کاربر مدل و runtime را پیش از ارسال هر turn انتخاب و مشاهده کند.
2. مدل/Runtime load state واقعی و بدون progress جعلی نمایش داده شود.
3. متن خروجی مدل به صورت token streaming نمایش داده شود.
4. status summaries مرحله‌ای قابل فهم در timeline ثبت شوند.
5. tool calls، approvals، command و خروجی واقعی ابزارها قابل مشاهده باشند.
6. پس از هر tool result، مدل واقعاً با context به‌روز شده ادامه دهد.
7. turnهای چندمرحله‌ای، trace و artifacts پایدار و قابل بازیابی باشند.
8. refresh مرورگر باعث از دست‌رفتن job نشود.
9. UI و log هیچ raw private chain-of-thought یا secret را نمایش ندهند.
10. آزمون‌های E2E و recovery با شواهد قابل تکرار سبز باشند.

تا قبل از این DoD، قابلیت باید با عبارت «prototype / partial» معرفی شود، نه Full Agent Harness یا parity با OpenCode.
