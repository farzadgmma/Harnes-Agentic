# MNA Studio — Product Parity & Engineering Specification

> **Owner:** شرکت مبتکران نیک افزار
> **Product:** MNA Studio
> **Document type:** Product requirements and verifiable engineering specification
> **Status:** Target specification; not a claim of implemented functionality
> **Baseline:** 2026-12-19
> **Companion plan:** docs/EXECUTION-PLAN.md

این سند مرز محصول نهایی را دقیق می‌کند. هدف صرفاً ساخت یک پنل چت یا launcher مدل نیست؛ MNA Studio باید دو محصول را در یک پلتفرم منسجم ترکیب کند:

- Model Studio در سطح قابلیت‌های اصلی LM Studio: مدیریت مدل، runtime، تنظیمات بارگذاری، playground و API serving محلی.
- Agent Development Workbench در سطح قابلیت‌های اصلی OpenCode: پروژه، ابزارها، ترمینال، تغییر فایل، plan، task، session، delegation، approval، history و اجرای طولانی.
- یک لایه‌ی Context Fabric مستقل که اجازه دهد مدل‌های کوچک روی مخزن‌های بزرگ به‌صورت مرحله‌ای و قابل ممیزی کار کنند.

## 1. اصول تعریف محصول

1. MNA Studio نباید ادعا کند تمام قابلیت‌های محصولات دیگر را دارد، مگر اینکه feature matrix و تست پذیرش آن قابلیت را تأیید کند.
2. parity به معنی کپی UI یا کپی کد نیست؛ یعنی تحقق workflow و outcome معادل با طراحی مستقل و قابل توسعه.
3. سه لایه‌ی product control plane، model runtime و agent execution از هم جدا باشند.
4. API و UI نباید model process را به اشتباه معادل وضعیت application server بگیرند.
5. هر load parameter باید مقدار درخواستی، مقدار تأییدشده، مقدار مؤثر و دلیل عدم اعمال احتمالی را جدا نشان دهد.
6. کیفیت و سرعت با benchmark اندازه‌گیری می‌شود، نه با labelهایی مثل Ultra، Infinite، Turbo یا AI Memory.
7. همه‌ی قابلیت‌های سنگین باید برای hardwareهای متفاوت profile داشته باشند؛ یک preset واحد برای همه‌ی سیستم‌ها وجود ندارد.
8. مسیر نصب پیش‌فرض امن باشد و مدل‌های چندصد گیگابایتی را بدون consent دانلود نکند.

## 2. مرزهای محصول و ماژول‌های مستقل

### 2.1 Model Studio

مسئولیت‌ها:
- مدیریت Model Catalog و محل ذخیره‌ی مدل‌ها؛
- دانلود، ادامه‌ی دانلود، verify و مدیریت نسخه/quantization؛
- تشخیص format و architecture؛
- مدیریت runtime engineها و capabilityها؛
- بررسی hardware و تخمین منابع؛
- ساخت load profile و اجرای runtime؛
- مدیریت inference endpoint و API key؛
- Chat Playground برای آزمایش مستقیم مدل؛
- آمار، log، latency، usage و عیب‌یابی.

### 2.2 Agent Workbench

مسئولیت‌ها:
- project/workspace و repository awareness؛
- چت با مدل و tool calling؛
- file explorer، code search، editor و diff؛
- terminal، process و shell session؛
- MCP registry و مدیریت capability؛
- plan، task graph و progress timeline؛
- approval و permission policy؛
- subagent/delegation؛
- durable jobs، checkpoint و recovery؛
- Git status/diff/commit integration با approval؛
- browser automation و artifact management.

### 2.3 Context Fabric

مسئولیت‌ها:
- نگهداری corpus کامل پروژه خارج prompt؛
- parsing، indexing و content hashing؛
- lexical، symbol، dependency و semantic retrieval؛
- context budgeting و context packing؛
- hierarchical memory و compaction؛
- provenance و stale-summary invalidation؛
- evaluation و اندازه‌گیری کیفیت retrieval.

### 2.4 Platform Services

- local API gateway؛
- SQLite persistence و migrations؛
- event bus؛
- durable job worker؛
- MCP supervisor؛
- policy/approval engine؛
- secrets provider؛
- telemetry/logging؛
- bootstrap/update/backup/restore.

## 3. Model Studio — الزامات قابلیت در سطح LM Studio

### 3.1 Model Library و catalog

- [ ] افزودن چند مسیر محلی از driveهای مختلف.
- [ ] scan غیرمخرب فایل‌ها و metadata بدون load کردن وزن‌ها.
- [ ] پشتیبانی از GGUF split shards و سایر formatها از طریق inspectorهای مستقل.
- [ ] نمایش نام canonical، architecture، parameter count، quantization، size، context metadata، tokenizer و chat template در صورت وجود.
- [ ] تشخیص فایل ناقص، shard missing، checksum mismatch، duplicate و inaccessible path.
- [ ] فیلتر بر اساس architecture، format، parameter size، quantization، tags و runtime compatibility.
- [ ] ثبت publisher/source، license، revision و download URL.
- [ ] دانلود resumable، checksum verified، محدودیت فضای آزاد و کنترل temp directory.
- [ ] توقف/ادامه/لغو دانلود و reconcile بعد از restart.
- [ ] حذف از catalog از حذف فایل اصلی جدا باشد.
- [ ] metadata ناموجود به‌صورت unknown نمایش داده شود، نه مقدار حدسی.

### 3.2 Model acquisition

سیستم دریافت مدل باید:
1. از منابع مجاز و مشخص repository metadata را بخواند.
2. پیش از دانلود، اندازه‌ی کل فایل‌ها، فضای آزاد، مقصد و نیاز موقت را نمایش دهد.
3. امکان انتخاب quantization و artifact دقیق را بدهد.
4. فایل را به مسیر انتخابی کاربر دانلود کند؛ مسیر C به‌صورت پنهانی استفاده نشود.
5. shardها را با manifest و hash بررسی کند.
6. پس از restart بتواند download را از checkpoint معتبر ادامه دهد.
7. مدل‌های gated، license-restricted یا دارای شرایط خاص را شفاف نشان دهد.
8. هیچ فایل اجرایی یا مدل ناشناخته‌ای را بدون verification و هشدار اجرا نکند.

### 3.3 Model Inspector

نمایش داده‌ها:
- فایل‌ها و shardهای مدل؛
- تعداد پارامتر کل و active در صورت اعلام معتبر سازنده؛
- architecture و layer topology؛
- MoE experts، shared experts، routed experts و active experts؛
- attention type، KV heads، head dimension و sequence constraints؛
- tokenizer، vocabulary و special tokens؛
- chat template یا prompt encoder موردنیاز؛
- multimodal processors در صورت وجود؛
- format/quantization و engine support status؛
- منشأ هر مقدار: metadata، model card، runtime یا estimate.

### 3.4 Runtime Engine Registry

معماری باید engine-agnostic باشد، اما هر engine یک capability matrix دقیق دارد.

هر adapter باید ارائه کند:
- version و build info؛
- model architecture support؛
- format support؛
- quantization/kernel support؛
- CPU/GPU backend و vendor؛
- load/offload modes؛
- streaming، cancellation و tool calling؛
- context، parallel slots و batching؛
- API compatibility؛
- limitations، known unsupported settings و error mapping.

Engine انتخابی بر اساس قابلیت واقعی مدل و hardware باشد؛ صرف اینکه endpoint OpenAI-compatible است، به معنای پشتیبانی کامل از chat template، vision، reasoning format یا tools نیست.

### 3.5 Load Configuration — سطح جزئیات مورد انتظار

پنل بارگذاری باید به جای چند input ساده، یک configuration workspace با validation، explanation، estimate و effective state باشد.

**A. Model and runtime**
- model artifact و revision؛
- runtime engine و build؛
- executable/runtime path؛
- endpoint host/port؛
- API key reference؛
- startup/shutdown policy؛
- model alias و instance name.

**B. Context and sequence**
- requested context length؛
- runtime-accepted context؛
- architecture/training context limit؛
- maximum prompt tokens؛
- output reserve؛
- parallel sequences/slots؛
- context shifting؛
- prefix/prompt cache؛
- sliding-window/chunked attention در صورت پشتیبانی.

**C. Device placement**
- CPU threads و batch threads؛
- GPU device selection؛
- GPU layers یا tensor placement؛
- tensor split و split mode؛
- main GPU؛
- CPU/GPU operation offload؛
- pinned host memory در صورت پشتیبانی؛
- NUMA policy؛
- backend kernel availability.

**D. Memory and quantization**
- weight quantization format؛
- per-tensor/per-expert precision در مدل‌های mixed precision؛
- K cache type؛
- V cache type؛
- KV offload؛
- CPU-resident weights؛
- GPU-resident weights؛
- MoE expert cache capacity؛
- hot/cold expert placement؛
- mmap؛
- lazy loading؛
- memory mapping policy؛
- OS page-cache estimates؛
- swap/pagefile pressure warning.

**E. Inference performance**
- prompt batch؛
- micro-batch/ubatch؛
- continuous batching؛
- flash attention؛
- speculative decoding/draft model؛
- parallel tool calls؛
- prefill/decode scheduling؛
- graph/kernel cache؛
- warmup؛
- keep-alive؛
- request queue policy.

**F. Advanced model features**
- RoPE parameters؛
- sliding window؛
- model-specific attention configuration؛
- MoE routing/cache policy؛
- LoRA adapters؛
- multimodal projector/vision encoder؛
- custom prompt encoder؛
- reasoning effort؛
- structured outputs/JSON schema؛
- model-specific sampler settings.

تمام گزینه‌ها باید به صورت capability-driven ساخته شوند. UI اجازه ندهد تنظیم ناسازگار با engine انتخاب شود. تنظیمات تخصصی hidden به‌صورت Advanced قابل دسترس باشند، اما validation آنها حذف نشود.

### 3.6 Resource Planner و Load Preview

قبل از start، گزارش جداگانه برای موارد زیر تولید شود:

| Resource | مقدار مورد نیاز | مقدار در دسترس | confidence |
|---|---:|---:|---|
| Dedicated VRAM | estimate/actual | detected | level |
| Shared GPU memory | estimate/actual | OS-reported | level |
| System RAM | estimate/actual | detected | level |
| File-backed mapped pages | range | storage/page-cache | level |
| Disk capacity | file + temp + cache | free space | exact/estimate |
| Pagefile | projected pressure | configured | warning |

قواعد:
- اندازه‌ی فایل مدل با resident memory یکسان نیست.
- active parameters با total model weights یکسان نیست.
- mmap تضمین نمی‌کند صفحات فقط روی SSD باقی بمانند.
- lazy loading تضمین نمی‌کند هر token بدون disk fault اجرا شود.
- shared GPU memory، VRAM فیزیکی نیست و سرعت آن معادل VRAM نیست.
- planner باید lower/expected/upper estimate ارائه دهد.
- شروع load فقط بعد از بررسی headroom و هشدارهای مهم مجاز باشد.
- preflight نباید model weights را به شکل ناخواسته load کند.

### 3.7 Runtime lifecycle

وضعیت‌های قابل نمایش:
- stopped، validating، starting، loading weights، warming up، ready، busy، degraded، stopping، exited و failed.

موارد لازم:
1. هر runtime instance شناسه‌ی پایدار دارد.
2. process ownership و process tree قابل مشاهده‌اند.
3. restart کنترل‌شده و عدم ساخت instance تکراری تضمین شود.
4. runtime health از API health مستقل باشد.
5. log با filter، search، download و secret redaction ارائه شود.
6. requested/effective parameters مقایسه شوند.
7. queue، active requestها، slots و request duration نمایش داده شوند.
8. cancel یک request به معنای kill کردن runtime نباشد.
9. crash runtime به session history یا job record صدمه نزند.
10. log و metrics قابل export باشند.

### 3.8 Local API Server

این بخش از الزامات اصلی محصول است، نه یک endpoint فرعی.

- [ ] API server مستقل از Web UI و Agent Workbench lifecycle داشته باشد.
- [ ] شروع/توقف server بدون restart کل MNA امکان‌پذیر باشد.
- [ ] OpenAI-compatible Chat Completions برای engineهای واقعاً سازگار.
- [ ] OpenAI-compatible Responses API در صورت پشتیبانی adapter.
- [ ] endpointهای models، health، usage و runtime status.
- [ ] SSE streaming و cancellation.
- [ ] authentication با local API keys.
- [ ] key rotation و revocation.
- [ ] model aliases و route به runtime instance مناسب.
- [ ] request queue، concurrency limit و backpressure.
- [ ] per-client rate limit و usage accounting.
- [ ] request logs با redaction و retention.
- [ ] structured outputs/function calling در صورت پشتیبانی واقعی engine.
- [ ] multimodal endpoints فقط در صورت پشتیبانی واقعی model+adapter.
- [ ] امکان bind به loopback به صورت پیش‌فرض؛ LAN exposure فقط با auth و هشدار جدا.
- [ ] API docs و curl/PowerShell/Python examples.
- [ ] API server باید بعد از بسته شدن browser tab همچنان کار کند.

### 3.9 Chat Playground

- [ ] مدل/instance selection؛
- [ ] system prompt و prompt presets؛
- [ ] sampler controls و model defaults؛
- [ ] live streaming و stop generation؛
- [ ] regenerate، continue و edit message؛
- [ ] context usage و prompt preview؛
- [ ] tokenization preview در صورت tokenizer معتبر؛
- [ ] JSON/structured output؛
- [ ] tool definitions و tool call visualization؛
- [ ] text/image/audio modalities در صورت پشتیبانی؛
- [ ] compare two runtime profiles؛
- [ ] session export/import؛
- [ ] copy/share sanitized request؛
- [ ] request timing و tokens/sec؛
- [ ] errors با علت، نه spinner دائمی.

**Model Studio acceptance:** یک مدل supported باید از catalog انتخاب، preflight شود، با profile ذخیره‌شده load شود، از Playground پاسخ دهد و از API server بیرونی نیز با streaming و authentication قابل استفاده باشد. بعد از restart اپ، instance و endpoint state به‌درستی reconcile شوند.

## 4. Agent Workbench — الزامات در سطح OpenCode

### 4.1 Project and workspace

- چند پروژه مستقل با workspace root مجزا؛
- افزودن/حذف/جابجایی workspace با policy؛
- repository detection و Git branch/status؛
- project instructions و scoped memory؛
- file tree، hidden file policy و ignore rules؛
- full text search و symbol search؛
- file preview و editor؛
- file diff و patch review؛
- workspace snapshot و recovery.

### 4.2 Session and conversation

- چند session موازی برای هر پروژه؛
- session title، tags، search، archive و export؛
- transcript append-only؛
- message edit و regenerate با حفظ history/version؛
- streaming؛
- attachments و artifact references؛
- model/profile انتخابی per session؛
- context inspector؛
- restore session بعد از restart.

### 4.3 Plan and task orchestration

هر task شامل:
- goal و acceptance criteria؛
- assumptions و scope؛
- ordered/parallel steps؛
- dependency edges؛
- owner/agent؛
- status و timestamps؛
- evidence و artifacts؛
- approval gates؛
- checkpoint و next action.

Agent باید پیش از تغییرات بزرگ plan قابل فهم تولید کند و پیشرفت واقعی را از روی receipt و test ثبت کند.

### 4.4 Tool system

- built-in filesystem tools؛
- terminal/process tools؛
- Git tools؛
- browser tools؛
- MCP tools؛
- project search/index tools؛
- diagnostics tools؛
- artifact tools.

Tool registry نیازمند schema validation، capability labels، version، server health، permission policy، timeout و bounded output است. Tool output untrusted است و هیچ دستور داخل آن نباید به‌عنوان policy معتبر تلقی شود.

### 4.5 Terminal and process manager

- shell selection per platform؛
- interactive sessions و long-running commands؛
- process list و process tree؛
- terminal output streaming؛
- send input، interrupt، graceful stop و forced terminate؛
- working directory و environment profile؛
- timeout و output limit؛
- command history و execution receipt؛
- permission/approval exact args؛
- process survival across browser disconnect؛
- session reconnect و cleanup policy.

برای Windows، PowerShell دسترسی همان user را دارد؛ این capability یک sandbox نیست. policy باید read/write/terminal/process/network/admin را از هم تفکیک کند. فرمان‌های تغییردهنده بدون approval مجاز نباشند.

### 4.6 File operations and diff

1. قبل از edit فایل واقعی دوباره خوانده و hash شود.
2. patch مبتنی بر source جاری ساخته شود.
3. preview diff و scope changes ارائه شود.
4. approval قبل از write بر حسب policy.
5. atomic replace و backup برای عملیات پرریسک.
6. بعد از write، hash و diff ثبت شود.
7. test/lint/typecheck مناسب اجرا شود.
8. failed patch rollback یا recovery path داشته باشد.

### 4.7 MCP management

- add/import/export؛
- enable/disable؛
- connect/disconnect/restart؛
- tool discovery؛
- schema view؛
- env/secret references؛
- health/latency/error logs؛
- permission per tool؛
- network/local classification؛
- compatibility/version checks؛
- duplicate-name protection؛
- startup backoff؛
- process cleanup؛
- per-server resource limits.

### 4.8 Subagents and delegation

- parent/child task graph؛
- delegation brief با scope دقیق؛
- جداکردن session/context هر child؛
- capability inheritance با محدودیت؛
- مدل و tool budget مستقل؛
- concurrency محدود بر اساس hardware؛
- structured child result؛
- parent validation؛
- cancel/pause/resume cascade policy؛
- loop/cycle detection؛
- artifact sharing با references، نه prompt dump.

### 4.9 Long-running autonomous jobs

- job queue durable؛
- worker leases و heartbeats؛
- checkpointهای atomic؛
- pause/resume/cancel؛
- approval wait state؛
- restart recovery؛
- reconciliation برای unknown tool result؛
- event replay؛
- browser disconnect independent؛
- no duplicate non-idempotent execution؛
- job monitoring UI.

### 4.10 Agent Workbench acceptance

یک سناریوی end-to-end:
1. کاربر repository را باز می‌کند.
2. Agent هدف را می‌گیرد و plan می‌سازد.
3. از جست‌وجوی پروژه برای جمع‌آوری source استفاده می‌کند.
4. فایل را با provenance و hash می‌خواند.
5. یک patch پیشنهاد می‌دهد و diff نمایش داده می‌شود.
6. برای command یا write لازم approval exact می‌گیرد.
7. testها را اجرا و نتیجه را ثبت می‌کند.
8. job را pause یا browser را disconnect می‌کند.
9. app/worker restart می‌شود.
10. job از آخرین checkpoint معتبر recover می‌شود.
11. نتیجه‌ی نهایی شامل files changed، tests، failures و unresolved items است.

## 5. Advanced Model Execution — معماری عملکرد برای سخت‌افزار محدود

این بخش باید با چند روش مهندسی قابل ترکیب پیاده‌سازی شود. هیچ روش منفردی وزن‌های یک مدل را حذف نمی‌کند یا هزینه‌ی محاسباتی را از بین نمی‌برد.

### 5.1 سه راهبرد اجرای مدل

**Resident execution**
- وزن‌ها در RAM/VRAM قرار می‌گیرند.
- latency پایین‌تر و throughput بالاتر.
- محدود به حافظه‌ی واقعی و مدل/quantization سازگار.

**Memory-mapped / lazy execution**
- فایل وزن‌ها از storage map می‌شود.
- OS صفحات موردنیاز را به page cache می‌آورد.
- فشار حافظه با reclaim مدیریت می‌شود.
- page fault و random I/O می‌توانند latency شدید بسازند.
- mmap معادل «مدل در SSD اجرا می‌شود» نیست.

**Hybrid / sparse expert execution**
- بخش‌های مشترک و hot weights در RAM/VRAM؛
- expertهای پرتکرار cache؛
- expertهای سرد در storage یا host memory؛
- routing-aware prefetch؛
- asynchronous I/O و transfer overlap؛
- eviction با درنظرگرفتن reuse likelihood، هزینه‌ی load و memory budget؛
- اندازه‌گیری cache hit، miss، fault، read amplification و stall time.

Hybrid execution فقط وقتی قابل استفاده است که runtime، format و architecture از آن پشتیبانی کنند. اضافه‌کردن checkbox بدون backend اجرایی فایده ندارد.

### 5.2 MoE expert cache scheduler

هدف: کاهش انتظار برای دریافت expertهای مورد نیاز هر لایه.

ورودی‌ها:
- router output یا قابل‌دسترسی‌ترین پیش‌بینی مسیر؛
- expert access frequency؛
- recent access window؛
- expert byte size و quantization؛
- storage latency و throughput؛
- PCIe/host transfer capability؛
- VRAM/RAM headroom؛
- batch concurrency.

الگوریتم پیشنهادی:
1. ثبت routing frequency به تفکیک layer و expert.
2. ساخت hot set با decay زمانی، نه فقط LRU ساده.
3. پیش‌بینی expertهای محتمل برای batch بعدی در صورت پشتیبانی معماری.
4. prefetch در پس‌زمینه، بدون مسدودکردن compute.
5. نگهداری expertهای مشترک/hot در سریع‌ترین memory tier.
6. eviction بر اساس cost-aware reuse score؛
7. کنترل cache thrash با hysteresis؛
8. جلوگیری از prefetch بیش از headroom؛
9. اندازه‌گیری prefetch usefulness و wasted bytes؛
10. fallback به اجرای ترتیبی در فشار حافظه.

معیار موفقیت فقط cache hit ratio نیست؛ باید end-to-end token latency و tail latency بهتر شود.

### 5.3 Placement planner

برای هر tensor/layer/expert، decision بگیرد:
- device placement؛
- quantization؛
- residency class؛
- expected reuse؛
- load latency؛
- transfer cost؛
- eviction priority.

Planner باید memory budget را با reserve برای activations، KV، buffers، graph/workspace و OS تعیین کند. آخرین گیگابایت RAM/VRAM نباید به وزن‌ها اختصاص یابد.

### 5.4 Quantization policy

- model-supported quantization فقط؛
- per-layer/per-tensor/per-expert precision در صورت امکان؛
- calibration/evaluation قبل از انتشار profile؛
- بررسی quality/performance/memory trade-off؛
- عدم معرفی quantization ناشناخته به‌عنوان lossless؛
- profileها شامل quantizer version و source revision؛
- verify کردن checksum و tensor coverage؛
- مدل‌هایی که custom mixed precision دارند باید quantizer سازگار داشته باشند.

### 5.5 IO-aware inference

- storage benchmark با sequential و random reads؛
- read queue depth و outstanding I/O؛
- memory-mapped page-fault monitoring؛
- async prefetch؛
- pinned buffers فقط در صورت پشتیبانی؛
- transfer/compute overlap؛
- file fragmentation awareness؛
- page-cache pressure و working-set tracking؛
- جلوگیری از concurrent downloads هنگام inference؛
- storage temperature و thermal throttling در صورت available بودن.

### 5.6 CPU/GPU scheduling

- backend detection per vendor/driver;
- kernel capability per quantization;
- GPU layer/tensor split؛
- CPU MoE execution؛
- CPU threads و batch threads؛
- NUMA awareness؛
- prompt prefill و token decode scheduling جدا؛
- batch size با هدف latency و memory؛
- continuous batching فقط در صورت سود واقعی و slot capacity؛
- fallback وقتی kernel ناسازگار است.

### 5.7 Speculative decoding

- draft model یا model-native draft head فقط اگر architecture/runtime پشتیبانی کند؛
- acceptance rate و wasted compute اندازه‌گیری شود؛
- draft memory در planner حساب شود؛
- برای workloadهای short/long جدا benchmark شود؛
- speculative path به عنوان optimization اختیاری باشد، نه default کور.

### 5.8 Optimization acceptance

برای هر optimization baseline و optimized run روی prompt، output، model hash و hardware یکسان اجرا شود. سنجه‌ها:
- time-to-first-token؛
- prompt processing tokens/sec؛
- decode tokens/sec؛
- p50/p95/p99 latency؛
- peak VRAM/RAM/pagefile؛
- SSD bytes read و IOPS؛
- page fault؛
- expert cache hit/miss؛
- output quality regression؛
- crash/OOM rate.

بهینه‌سازی فقط وقتی پذیرفته شود که بهبود repeatable باشد و افت کیفیت یا پایداری در حد policy مصوب بماند.

## 6. سخت‌افزار و امکان‌پذیری DeepSeek-V4.1-Flash

### 6.1 مرز میان مشخصات مدل و ادعای پشتیبانی MNA

DeepSeek-V4.1-Flash یک research target برای بررسی inference محلی و sparse/MoE execution است؛ ذکر این مدل در سند به معنی وجود runtime سازگار یا قابل اجرا بودن آن در MNA نیست.

در model card عمومی، revision مورخ بررسی‌شده، معماری ۵۵۲B پارامتر backbone و ۱۹۶B پارامتر Engram را جداگانه گزارش می‌کند؛ ساختار Transformer شامل ۴۰ لایه (۲۰ encoder و ۲۰ decoder) است؛ تعداد پارامترهای فعال‌شده در هر token حدود ۸B در prefill و ۱۶B در decode اعلام شده؛ context تا ۱M token و برای مدل Instruct مقدار reasoning effort پیوسته‌ی integer 1..100 اعلام شده است. این‌ها مشخصات منتشرشده‌ی مدل هستند و معادل نیاز حافظه، سرعت یا قابلیت runtime محلی نیستند.

منابع، revision و تفسیر هر عدد در سند research مستقل ثبت شده‌اند: [DEEPSEEK-V4.1-FLASH.md](research/DEEPSEEK-V4.1-FLASH.md). عددهای متغیر repository مانند تعداد shardها و حجم دقیق checkpoint باید از همان revision و artifact مورد آزمایش خوانده شوند؛ در مشخصات محصول hard-code نمی‌شوند.
### 6.2 چرا Active Parameters معادل Model Residency نیست

فعال بودن تعداد محدودی expert در هر token می‌تواند محاسبات همان token را کاهش دهد؛ اما به این معنی نیست که کل checkpoint کوچک شده یا همه‌ی وزن‌های موردنیاز در حافظه‌ی GPU/CPU قرار می‌گیرند.

برای ارزیابی باید این موارد جداگانه اندازه‌گیری شوند:
- کل وزن‌ها و فرمت واقعی checkpoint؛
- وزن‌های resident، mmap/file-backed و expertهای بارگذاری‌شده؛
- peak VRAM، host RAM، page cache و pagefile؛
- اندازه و محل KV cache، activation و scratch buffers؛
- نرخ دسترسی تصادفی SSD، page fault، expert swap و bandwidth؛
- prefill، time-to-first-token، decode throughput و latency tail؛
- کیفیت خروجی در برابر reference output.

SSD، RAM و VRAM قابل جمع‌زدن به یک pool هم‌سرعت نیستند. هیچ الگوریتمی هزینه‌ی انتقال داده، bandwidth یا ظرفیت فیزیکی را حذف نمی‌کند؛ فقط می‌تواند زمان‌بندی، locality، sparsity و cache را بهتر کند.

### 6.3 ارزیابی سیستم 32GB RAM + 8GB VRAM

منبع تصمیم و چک‌لیست آزمایش: [DEEPSEEK-V4.1-FLASH.md](research/DEEPSEEK-V4.1-FLASH.md).

این سخت‌افزار در حال حاضر پیکربندی پشتیبانی‌شده و تأییدشده برای اجرای تعاملی DeepSeek-V4.1-Flash نیست. در عین حال، بدون PoC واقعی برای runtime، quantization، expert streaming و offload، نباید حکم قطعی درباره‌ی همه‌ی پیاده‌سازی‌های ممکن صادر کرد.

نتیجه‌ی مهندسی فعلی:
1. اگر checkpoint کامل از مجموع حافظه‌ی قابل استفاده بزرگ‌تر باشد، کل وزن‌ها هم‌زمان resident نخواهند بود.
2. sparse activation به‌تنهایی مشکل residency و انتقال expertها را حل نمی‌کند.
3. mmap/lazy loading و page cache سیاست‌های دسترسی به فایل‌اند، نه حافظه‌ی SSD قابل کنترل با درصد دلخواه.
4. inference reference لزوماً production serving engine یا backend سازگار با llama.cpp/Vulkan نیست.
5. حتی اگر اجرای فنی با paging ممکن شود، سرعت تعاملی و کیفیت باید جداگانه سنجیده شوند.

تا قبل از benchmark قابل تکرار روی سخت‌افزار و runtime مشخص، وضعیت این ترکیب سخت‌افزاری research/unverified باقی می‌ماند. README، UI و ماتریس سازگاری نباید ادعای پشتیبانی محلی یا اجرای روان داشته باشند.

### 6.4 Research track برای مدل‌های بسیار بزرگ

- [ ] revision مدل، model card، inference source و license ثبت و pin شود.
- [ ] prompt encoder/tokenizer و checkpoint conversion با checksum و tensor coverage اعتبارسنجی شوند.
- [ ] runtime/backend سازگار شناسایی یا prototype مستقل ساخته شود.
- [ ] expert working-set و residency با trace واقعی اندازه‌گیری شود.
- [ ] SSD random I/O، page fault، cache hit، prefetch و expert eviction ثبت شوند.
- [ ] benchmark روی سخت‌افزار هدف با parallel=1 و contextهای مرحله‌ای انجام شود.
- [ ] کیفیت خروجی با prompt set ثابت و reference output سنجیده شود.
- [ ] crash، OOM، page thrashing، latency tail و recovery آزموده شوند.
- [ ] نتیجه با evidence در سه سطح viable / experimental / infeasible ثبت شود.

هیچ وعده‌ی 1M native context، سرعت تعاملی یا پشتیبانی محلی تا عبور از این تحقیق و acceptance criteria داده نشود.

## 7. Virtual Project Context — هدف یک میلیون توکن کاری

### 7.1 معنی دقیق هدف

MNA Studio باید بتواند روی پروژه‌ای کار کند که corpus آن ممکن است معادل میلیون‌ها یا ده‌ها میلیون token باشد، حتی اگر مدل انتخابی فقط 8K context داشته باشد.

این قابلیت **VPC / Context Fabric** است، نه بزرگ‌کردن context window مدل و نه شبیه‌سازی کامل attention یک‌میلیون‌توکنی.

مدل در هر turn فقط context pack محدود و ساخته‌شده برای همان درخواست را دریافت می‌کند. سیستم در چند round با retrieval، verification و checkpoint، بخش‌های مختلف corpus را بازیابی می‌کند.

### 7.2 قابلیت‌هایی که باید شبیه تجربه‌ی context بزرگ شوند

- حفظ هدف و محدودیت‌ها در طول job؛
- یافتن دقیق file/symbol/decision مرتبط حتی پس از صدها turn؛
- حفظ روابط بین فایل‌ها و artifactها؛
- بازیابی نتایج تست و تصمیم‌های قبلی؛
- مرور corpus در چند مرحله با query decomposition؛
- اجتناب از تکرار کار انجام‌شده؛
- تشخیص اطلاعات متناقض یا stale؛
- اثبات منشأ هر snippet و decision؛
- بازسازی context پس از restart.

این workflow می‌تواند تجربه‌ی کار روی corpus بزرگ را بهبود دهد، اما تضمین نمی‌کند هر ارتباطی که در full-context attention دیده می‌شد از retrieval هم کشف شود.

### 7.3 Context Pack pipeline

1. Resolve active task، project و constraints.
2. Query decomposition برای taskهای مبهم یا چندموضوعی.
3. exact lookup برای identifier/path/hash.
4. lexical retrieval با FTS5/BM25.
5. dependency/symbol graph traversal.
6. semantic retrieval در صورت نصب embedding model.
7. ranking و reranking با relevance، freshness، provenance و diversity.
8. source reopen و hash verification.
9. token budget allocation بر اساس context window واقعی.
10. prompt packing با tool schemas مرتبط.
11. duplicate/overlap elimination.
12. uncertainty report و missing evidence.
13. post-response reconciliation و ثبت evidence.

### 7.4 Adaptive compaction algorithm

Compaction باید بر اساس pressure و نوع task تصمیم بگیرد، نه فقط یک threshold ثابت.

ورودی‌ها:
- effective context limit؛
- actual tokenizer usage؛
- output reserve؛
- protected instructions؛
- tool schema size؛
- complete-turn boundaries؛
- active plan state؛
- open approvals؛
- uncommitted edits؛
- artifact references؛
- summary provenance و freshness.

ترتیب عملیات:
1. calculate actual working budget؛
2. remove redundant tool definitions from next request؛
3. summarize oversized tool output while retaining full artifact؛
4. compact old complete turns into episodic summary؛
5. preserve recent complete turns؛
6. retain exact user constraints, decisions and pending approvals؛
7. extract facts into project memory with source refs؛
8. invalidate stale summaries if source hashes changed؛
9. validate summary coverage against source events؛
10. rebuild prompt and re-count tokens؛
11. if still over budget, reduce retrieval set by ranked priority؛
12. if safe fit is impossible, stop and report required action instead of silently dropping constraints.

### 7.5 Anti-loss guarantees

- source transcript append-only؛
- summary has source range and hash؛
- every retrieved code snippet has current filesystem verification؛
- memory deletion or conflict is auditable؛
- unresolved decisions remain unresolved; they are not guessed;
- approval state survives compaction;
- compaction and active job changes cannot race without a version check;
- full original tool output is stored outside prompt;
- summaries are regenerable from source.

### 7.6 Evaluation against long-context baselines

برای datasetهای کوچک و متوسطی که full context در آن‌ها قابل ارسال است:
1. full-context answer به‌عنوان baseline؛
2. VPC answer با model context محدود؛
3. exact retrieval recall؛
4. answer factuality؛
5. source coverage؛
6. missing dependency detection؛
7. contradiction detection؛
8. repeated work rate؛
9. compaction loss؛
10. latency و tokens consumed.

موفقیت با نسبت taskهای درست و evidence coverage تعریف شود؛ عبارت «8K برابر 1M native context است» مجاز نیست.

## 8. Enterprise UI / UX Specification

### 8.1 Visual system

- طراحی باید حس ابزار مهندسی حرفه‌ای و production-grade داشته باشد.
- hierarchy واضح بین application shell، workspaces، panels و detail views.
- typography و spacing system با tokens ثابت.
- رنگ‌ها برای status و severity معنی‌دار باشند؛ رنگ بنفش یا glow نباید جایگزین hierarchy شود.
- تراکم اطلاعات قابل تنظیم باشد: comfortable و compact.
- data table، log viewer، diff viewer، code editor و chart سبک و consistent باشند.
- light/dark theme با contrast قابل قبول.
- RTL/LTR و فارسی/انگلیسی درست.
- accessibility، keyboard navigation و focus states.
- responsive layout در عرض کم؛ panelهای مهم بدون clipping.
- loading، empty، stale، offline، warning و error states واضح.

### 8.2 Information architecture

Navigation سطح اول:
- Overview
- Models
- Runtime & API
- Playground
- Agent Workbench
- Projects
- Tools & MCP
- Jobs
- Context & Memory
- Observability
- Settings

### 8.3 Overview dashboard

نمایش:
- مدل‌های active؛
- runtime/API health جداگانه؛
- CPU/RAM/GPU/VRAM/storage؛
- active jobs و waiting approvals؛
- MCP connection health؛
- storage/cache usage؛
- recent errors؛
- recent sessions و artifacts.

### 8.4 Model detail layout

پنل‌های اصلی:
- Summary؛
- Architecture/metadata؛
- Files/shards؛
- Compatibility؛
- Resource estimate؛
- Load profiles؛
- Runtime logs؛
- API endpoints؛
- benchmark history.

Load workflow باید step-based باشد:
1. select model;
2. select compatible engine;
3. capability validation;
4. resource preflight;
5. configure advanced settings;
6. confirm load;
7. monitor phases;
8. inspect effective configuration.

### 8.5 Agent Workbench layout

- left: projects/sessions;
- center: chat + plan/task timeline;
- right: context/tool/approval inspector؛
- bottom or separate pane: terminal/process and artifacts;
- editor/diff as resizable workspace panels.

هر tool execution باید arguments، permission، approval، status، duration، result و artifact links داشته باشد.

### 8.6 Screenshot acceptance

- هیچ label یا field نباید از viewport خارج شود.
- عدد requested context به جای effective context نمایش داده نشود.
- loading state پایان‌ناپذیر نباشد؛ timeout و failure واضح.
- resource estimates و unsupported features از هم متمایز شوند.
- user بتواند panelها را collapse، resize و reopen کند.
- keyboard shortcutها مستند باشند.

## 9. One-command install, launch and portability

### 9.1 User experience goal

کاربر GitHub repository را clone کند و با یک فرمان مشخص نصب/راه‌اندازی انجام دهد. فرمان باید قابل خواندن، قابل تکرار، قابل عیب‌یابی و امن باشد؛ نه یک shell one-liner مبهم که هر چیزی را از اینترنت اجرا کند.

### 9.2 Windows bootstrap

Deliverables:
- bootstrap.ps1؛
- start-mna.ps1؛
- stop-mna.ps1؛
- doctor.ps1؛
- mna.ps1 یا CLI؛
- dependency manifest/lock؛
- uninstall/cleanup guide؛
- signed/checksummed release assets در صورت امکان.

Bootstrap stages:
1. detect Windows version and architecture؛
2. detect Python/Node/Git versions؛
3. check available disk/RAM؛
4. clone or update repository into user-selected directory؛
5. create project virtualenv؛
6. install locked dependencies؛
7. set data root outside source tree if configured؛
8. generate local runtime secret؛
9. detect existing model engines؛
10. detect model directories without downloading weights؛
11. validate configured MCPs and optional dependencies؛
12. initialize database and migrations؛
13. run doctor and health checks؛
14. launch API/UI and report exact local URL.

### 9.3 One-command target

نمونه‌ی UX هدف بعد از انتشار script پایدار:

~~~powershell
git clone https://github.com/farzadgmma/Harnes-Agentic.git
cd Harnes-Agentic
.\bootstrap.ps1
~~~

پس از bootstrapهای اولیه، فرمان update/start باید کوتاه‌تر باشد؛ CLI نهایی می‌تواند فرمان‌های mna install، mna start، mna status، mna doctor، mna models و mna stop را ارائه کند.

این نمونه فعلاً target behavior است، نه ادعای آماده‌بودن bootstrap نهایی. قبل از RC باید روی Windows پاک و حساب کاربری غیر-admin آزمایش شود. دستور pipe-to-exec از URL خام به‌عنوان روش پیش‌فرض توصیه نمی‌شود.

### 9.4 Cross-platform

- Windows first-class؛
- Linux/macOS فقط با test matrix جدا؛
- runtime binary و GPU backend per platform؛
- shell scripts و PowerShell script؛
- data root و model paths portable؛
- no absolute device paths in tracked config؛
- local secrets regenerate on new device؛
- restore config without copying API keys automatically.

### 9.5 One-command acceptance

روی VM یا سیستم تست پاک:
1. فقط prerequisites رسمی نصب باشند.
2. کاربر یک دستور documented اجرا کند.
3. setup بدون نیاز به ویرایش source code کامل شود.
4. UI و health endpoint ready شوند.
5. local model path را انتخاب یا scan کند.
6. هیچ مدل سنگینی خودکار دانلود نشود.
7. MCPهای core نصب و smoke شوند.
8. بعد restart نیز data/sessionها باقی بمانند.
9. update و rollback تست شوند.

## 10. API, security and operational requirements

### 10.1 API boundaries

- Web control API؛
- Model Runtime API؛
- Local Inference API؛
- Agent/Job API؛
- MCP/Tool API؛
- Context/Memory API.

هر route دارای version، auth requirement، request schema، response schema، timeout و error contract باشد.

### 10.2 Security

- loopback bind by default؛
- API keys redacted؛
- per-tool approval؛
- exact argument binding؛
- path scope؛
- network egress policy؛
- process timeout و output caps؛
- no arbitrary auto-approve default؛
- secrets never in prompt/log؛
- audit every policy change؛
- backup encryption option؛
- safe update and rollback؛
- dependency and license scan.

### 10.3 Operational diagnostics

یک فرمان doctor باید:
- source/build version؛
- API listener و health؛
- runtime process و endpoint؛
- model id و effective context؛
- hardware inventory؛
- storage headroom؛
- MCP states و stderr tails؛
- database schema/migrations؛
- last failed jobs؛
- secret redaction status؛
- test diagnostics را جمع کند.

خروجی doctor باید قابل export باشد ولی secrets، absolute private paths و tokens را طبق policy redact کند.

## 11. Definition of Done محصول نهایی

MNA Studio فقط وقتی به release هدف نزدیک شده تلقی می‌شود که همه‌ی این workflowها پاس شوند:

**Model Studio**
- مدل‌ها کشف و بررسی شوند؛
- load config capability-driven باشد؛
- preflight estimate معتبر باشد؛
- runtime effective config نشان داده شود؛
- مدل از Playground پاسخ دهد؛
- مدل از API مستقل قابل استفاده باشد؛
- streaming، cancellation، API key و logs کار کنند.

**Agent Workbench**
- project-aware chat؛
- plan/task graph؛
- filesystem و editor/diff؛
- PowerShell terminal؛
- MCP registry؛
- approval exact args؛
- tool receipts؛
- subagent delegation؛
- long-running job؛
- restart recovery.

**Context Fabric**
- indexing و incremental update؛
- hybrid retrieval؛
- source provenance؛
- WCB dynamic budget؛
- memory planes؛
- loss-audited compaction؛
- retrieval evaluation.

**Portability and operations**
- one-command setup on clean Windows;
- doctor/status/stop/update؛
- backup/restore؛
- no secrets in Git;
- documented supported hardware and engine matrix;
- reproducible release evidence.

## 12. Feature status policy

برای هر قابلیت در roadmap و UI یکی از این labelها لازم است:
- planned؛
- prototype؛
- implemented؛
- integrated؛
- verified؛
- experimental؛
- unsupported؛
- blocked.

"Enterprise-ready"، "LM Studio parity"، "OpenCode parity"، "1M context equivalent" و "DeepSeek local support" تنها پس از عبور از acceptance testهای تعریف‌شده قابل استفاده‌اند.

## 13. Research and acceptance references

- DeepSeek official announcement: https://www.deepseek.com/en/news/deepseek-v4-1-flash/
- DeepSeek V4.1 Flash model card: https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash
- Official model inference reference: https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash/tree/main/inference
- Existing MNA architecture: docs/PLATFORM-ARCHITECTURE.md
- Context design: docs/VIRTUAL-CONTEXT-ARCHITECTURE.md
- Algorithms: docs/ALGORITHM-REFERENCE.md
- Agent runtime/memory: docs/AGENT-RUNTIME-AND-MEMORY.md
- Security boundaries: docs/SECURITY.md
- Execution phases: docs/EXECUTION-PLAN.md

**اصل نهایی:** هیچ الگوریتمی قوانین فیزیک، ظرفیت حافظه، bandwidth یا هزینه‌ی محاسباتی را نقض نمی‌کند. کار مهندسی حرفه‌ای این است که محدودیت‌ها را اندازه‌گیری کند، کار را بهتر زمان‌بندی کند، داده‌ی تکراری را حذف کند، از sparsity و compression واقعی استفاده کند و تجربه‌ای بسازد که با سخت‌افزار موجود بهترین عملکرد ممکن را داشته باشد.
## 14. Chat Experience & Full Agent Harness — Detailed UX and Runtime Contract

این بخش یک الزام سطح اول محصول است. یک چت ساده که فقط textarea و send button دارد، Agent Harness محسوب نمی‌شود. MNA باید بین «گفتگو مستقیم با مدل» و «واگذاری کار به Agent با ابزارها و پروژه» تفاوت معماری و UX واضح داشته باشد.

### 14.1 دو محیط گفتگو، یک موتور مشترک

**Model Playground / Chat**
- گفتگو مستقیم با یک runtime/model انتخاب‌شده؛
- کنترل‌های sampling و model-specific reasoning؛
- امکان فعال‌کردن structured output یا tool calling در صورت پشتیبانی؛
- نمایش usage، latency و context usage؛
- بدون دسترسی خودکار به workspace یا shell مگر کاربر صریحاً ابزار را فعال کند.

**Agent Workbench**
- گفتگو در scope یک Project/Workspace؛
- plan و task execution؛
- filesystem، code search، Git، terminal، browser و MCP؛
- approval و audit؛
- durable jobs، checkpoint و recovery؛
- امکان delegation/subagents در نسخه‌ای که این قابلیت verified شده باشد.

UI می‌تواند هر دو را در یک صفحه با mode switch ارائه کند، اما رفتار و permission boundary آن‌ها باید مستقل و قابل مشاهده باشد.

### 14.2 Header دائمی چت — انتخاب مدل اجباری و صریح

در بالای هر گفتگو باید این اطلاعات و کنترل‌ها دیده شوند:

1. **Model selector:** انتخاب از Model Catalog و runtimeهای فعال؛ نام کامل مدل، quantization/format و alias.
2. **Runtime selector:** انتخاب runtime instance/engine؛ اگر یک مدل چند instance دارد، هر instance جدا نمایش داده شود.
3. **Model status:** Ready / Loading / Busy / Offline / Error؛ status مدل از status برنامه مستقل باشد.
4. **Profile selector:** load profile یا inference profile جاری؛ تغییر profile باید نشان دهد نیازمند reload هست یا فقط request-level است.
5. **Context indicator:** context window مؤثر، working budget، tokens consumed، output reserve و confidence سطح تخمین.
6. **Mode selector:** Chat، Ask/Read-only Agent، Plan، Build/Agent؛ mode فقط وقتی نمایش داده شود که orchestration/policy مربوطه فعال باشد.
7. **Tool access indicator:** ابزارهای فعال برای همین session/turn، تعدادشان و permission scope.
8. **New chat / session switcher:** ایجاد و جابه‌جایی session بدون از دست‌رفتن conversation state.

هیچ چتی نباید بدون Model ID و Runtime ID معلوم submit شود. اگر مدل خاموش یا در حال load است، composer باید disabled یا به flow روشن‌کردن مدل هدایت شود؛ درخواست نباید به مدل تصادفی route شود.

### 14.3 Reasoning / Effort / Thinking controls

**زمان تحویل:** selector مدل/runtime و حداقل Effort/Thinking مبتنی بر capability در M2 الزامی است
برای DeepSeek-V4.1-Flash، model card مقدار integer 1..100 را برای Instruct توصیف می‌کند؛ MNA فقط وقتی این کنترل را نشان می‌دهد که adapter همان پارامتر را واقعاً پشتیبانی و validate کند. این بازه را به مدل‌های دیگر تعمیم نده. (Backlog: MNA-CHAT-001 و MNA-CHAT-002). Playground کامل و کنترل‌های پیشرفته‌ی generation در milestoneهای بعدی تکمیل می‌شوند.

کنترل Effort باید per-model capability-driven باشد، نه یک slider تزئینی مشترک برای همه مدل‌ها.

**گروه تنظیمات:**
- Thinking mode: Off / Chat / Thinking، فقط در صورت پشتیبانی prompt format و runtime.
- Reasoning effort: مقدار عددی یا presetهای مدل، همراه توضیح هزینه/کیفیت.
- مدل‌هایی که بازه عددی دارند باید min/max/step/default را از adapter capability بدهند.
- اگر مدل فقط low/medium/high دارد، UI همان مقادیر واقعی را نشان دهد.
- اگر مدل اصلاً چنین کنترلی ندارد، control با عبارت «Not supported by this model/runtime» حذف یا غیرفعال شود؛ مقدار ساختگی ارسال نشود.
- تغییر Effort باید در request metadata ثبت شود و response effective settings آن را گزارش کند، در صورت امکان.
- برای DeepSeek V4.1، reasoning effort با semantics رسمی همان prompt encoder و بازه 1–100 پیاده شود؛ این قرارداد را نباید به Qwen یا همه مدل‌ها تعمیم داد.
- زنجیره‌ی تفکر خصوصی و خام مدل (hidden chain-of-thought، reasoning tokens داخلی و promptهای داخلی) در UI، log یا event stream افشا نشود. UI به‌جای آن باید progress summary امن و قابل ارائه، وضعیت واقعی orchestrator، متن عادی streaming، فراخوانی ابزار، approval، stdout/stderr، نتیجه و verification را جداگانه نمایش دهد.

کنترل‌های generation دیگر:
- temperature؛
- top_p؛
- top_k در صورت پشتیبانی؛
- min_p / typical_p / repetition penalty در صورت پشتیبانی؛
- max output tokens؛
- stop sequences؛
- seed؛
- structured output / JSON schema؛
- streaming؛
- request timeout.

برای هر setting وضعیت applied / accepted / unsupported / ignored / failed نمایش داده شود. Request-level setting نباید بی‌خبر load profile پایدار را تغییر دهد.

### 14.4 Composer و message workflow

Composer حرفه‌ای باید شامل:
- multiline editor با keyboard shortcuts؛
- drag/drop و attachment picker برای فایل‌های مجاز؛
- image/document input فقط وقتی model modality و processor آن را پشتیبانی کنند؛
- slash commands برای model/profile/project/tool operations؛
- mention کردن فایل‌ها، symbolها، sessionها و artifacts؛
- ارسال، stop generation، regenerate، edit/resend و continue؛
- draft preservation هنگام تغییر session یا refresh؛
- indication برای mode و active tools؛
- خطای واضح برای context overflow، unsupported modality و model offline.

Message timeline باید:
- user/assistant/tool/system eventها را از هم متمایز کند؛
- reasoning status را با final answer اشتباه نگیرد؛
- tool calls را به‌صورت expandable card با name، arguments، approval، execution status و result نمایش دهد؛
- duration و token usage را per turn نشان دهد؛
- error و retry را به همان request متصل کند؛
- artifact را link کند، نه اینکه log حجیم را کامل وارد متن chat کند؛
- source citations و file provenance را قابل بازکردن نشان دهد.

### 14.5 Session controls و history

هر session باید موارد زیر را ذخیره کند:
- model id، runtime id و engine build؛
- load profile reference و request-level settings؛
- mode و permission scope؛
- project/workspace id و root version؛
- system/project instructions version؛
- context policy version؛
- active tools و tool schema versions؛
- transcript و event sequence؛
- summary references و memory references؛
- current job/plan/checkpoint ids.

قابلیت‌های session:
- rename، archive، duplicate/fork و delete با policy؛
- search در متن، tool result و artifact metadata؛
- export/import sanitized؛
- ادامه دادن با مدل دیگر با نمایش واضح model switch؛
- fork conversation از یک turn مشخص؛
- pin کردن پاسخ، decision یا artifact به project memory با confirmation؛
- session compare؛
- session recovery بعد از restart.

### 14.6 Context inspector در خود چت

پنل Context نباید صرفاً درصد مبهم نشان دهد. باید budget را به اجزای واقعی تقسیم کند:

| بخش | مقدار قابل نمایش |
|---|---|
| Model context limit | مقدار مؤثر runtime/model |
| Protected instructions | tokens یا estimate + source |
| Project instructions | tokens + version |
| Tool schemas | tokens و نام ابزارهای انتخاب‌شده |
| Recent conversation | tokens و محدوده turnها |
| Retrieved project evidence | tokens، path، lines، hash |
| Memory and summaries | tokens، source refs و freshness |
| Output reserve | مقدار رزرو شده |
| Safety/estimation margin | مقدار و confidence |
| Final working budget | سقف قابل ارسال و مقدار استفاده‌شده |

قابلیت‌های تعاملی:
- preview کردن context pack نهایی؛
- مشاهده اینکه چرا یک فایل/خاطره بازیابی شده؛
- pin/unpin کردن evidence؛
- حذف مورد از context جاری بدون حذف source؛
- مشاهده stale memory و invalidation reason؛
- compact now با preview و audit؛
- نمایش context overflow علت‌دار.

### 14.7 Harness control panel و execution modes

Modeهای اولیه:

| Mode | هدف | ابزار پیش‌فرض | اثر جانبی |
|---|---|---|---|
| Chat | پاسخ مستقیم مدل | هیچ ابزار workspace | فقط transcript |
| Ask | بررسی/پاسخ با read-only tools | search/read/list | بدون write |
| Plan | ساخت task graph و طرح اجرا | read-only inspection | بدون write تا approval |
| Build | اجرای plan و تغییر پروژه | tools انتخاب‌شده | approval برای write/terminal |
| Debug | بررسی log/process/test | read-only و اجرای محدود test | approval برای تغییر |
| Review | review diff، امنیت و کیفیت | read/search/test | بدون write پیش‌فرض |

Mode صرفاً prompt system نیست. باید به policy engine، ابزارهای مجاز، output schema و job lifecycle وصل باشد. اگر Build انتخاب شده ولی هیچ write-capability مجاز نیست، UI باید محدودیت را صریح نشان دهد.

Harness panel باید نمایش دهد:
- Current objective و current phase؛
- Plan/task tree و dependencies؛
- Active step و agent owner؛
- Model/runtime در حال استفاده؛
- context budget و memory retrieval summary؛
- tool availability و approval queue؛
- execution timeline و trace id؛
- task budget: max steps، wall-clock deadline، token budget و tool budget؛
- pause/resume/cancel controls؛
- retry/resume policy؛
- final verification status.

### 14.8 Harness runtime — mandatory turn lifecycle

هر نوبت Agent از یک orchestrator state machine عبور کند:

1. **Resolve session:** project، model، runtime، profile، mode، policy و settings version.
2. **Understand objective:** goal، constraints، ambiguity و acceptance criteria.
3. **Plan:** در صورت نیاز plan بساز یا plan موجود را update کن.
4. **Context build:** retrieval و memory را با budget واقعی انجام بده.
5. **Capability selection:** فقط ابزارهای لازم و مجاز را انتخاب کن.
6. **Prompt encode:** protocol-specific encoder و chat template مدل را انتخاب کن.
7. **Inference:** request را با timeout، cancellation و usage tracking ارسال کن.
8. **Parse response:** text، reasoning metadata، structured output و tool calls را بدون از دست دادن protocol semantics parse کن.
9. **Policy check:** tool name، args، scope، approval binding، risk و idempotency بررسی شوند.
10. **Approval wait:** برای عملیات لازم، job به waiting_approval برود و request به user نمایش داده شود.
11. **Execute:** tool با timeout، output cap، process tracking و execution receipt اجرا شود.
12. **Reconcile:** نتیجه و side effectها بررسی شوند؛ timeout مساوی failed یا success قطعی نیست.
13. **Context update:** tool result به artifact/transcript افزوده، summaryهای مرتبط invalidate و context pack بعدی ساخته شود.
14. **Verify:** فایل، test، Git diff یا نتیجه‌ی ابزار بررسی شود.
15. **Continue or finish:** با stop condition، budget و acceptance criteria تصمیم گرفته شود.
16. **Persist:** event، trace، artifacts، checkpoint و status به صورت durable نوشته شوند.

هر مرحله باید trace span، timestamp، duration، status و error code داشته باشد. Browser disconnect یا UI refresh نباید چرخه را از بین ببرد.

### 14.9 Model protocol adapters و tool calling

- OpenAI-compatible payload تنها protocol داخلی همه مدل‌ها فرض نشود.
- adapter برای chat template، tokenizer، reasoning markers، tool-call syntax، streaming parser و output parser تعریف شود.
- ابزارهای native DeepSeek V4.1 نیازمند encoder/parser سازگار با protocol همان خانواده‌اند؛ صرف ارسال standard OpenAI tool schema کافی فرض نشود.
- Qwen و مدل‌های دیگر بر اساس template واقعی GGUF/runtime و capabilities خودشان تنظیم شوند.
- parser باید partial streaming tool calls را مدیریت کند.
- malformed tool call به اجرای ابزار منجر نشود؛ validation error به مدل/کاربر بازگردد.
- نام toolها namespace دار و collision-safe باشند.
- tool result به همان call id متصل شود.
- reasoning content، final content و tool call مستقل parse شوند.
- schema/version ابزار در transcript metadata حفظ شود.
- مدل نباید بتواند با متن عادی approval را شبیه‌سازی کند؛ فقط policy service تصمیم می‌گیرد.

### 14.10 Approval, permission و safety UI

Approval card باید دقیقاً شامل:
- tool/server؛
- عملیات و توضیح کوتاه؛
- arguments کامل و قابل بازبینی؛
- working directory/project scope؛
- path/network/process scope؛
- timeout و output cap؛
- side-effect warning؛
- args hash؛
- approval expiry؛
- گزینه‌های approve once / reject / edit request؛
- ثبت نتیجه در audit.

Approve once برای همان args و همان tool call معتبر است. گزینه‌های approve session یا trust server فقط در policy پیشرفته و با scope، expiration و توضیح ریسک جداگانه قابل تعریف‌اند؛ default نیستند.

### 14.11 Tool registry و tool access UX

- ابزارها در گروه Filesystem، Search، Terminal، Git، Browser، MCP، Runtime، Context و Project دسته‌بندی شوند.
- per-session و per-project enable/disable؛
- per-tool allow/deny و read/write capabilities؛
- مشاهده‌ی schema و مثال args؛
- health و server provenance؛
- tool call dry-run برای عملیات پشتیبانی‌شده؛
- concurrency limits و dependency handling؛
- tool result truncation با full artifact reference؛
- ابزار unavailable نباید در prompt آن turn advertise شود.
- tool schemaهای عظیم نباید همه در هر پیام فرستاده شوند؛ انتخاب relevance-based و cached schema با version باشد.

### 14.12 Chat & Harness acceptance tests

1. ایجاد چت جدید با model selector اجباری؛
2. تغییر مدل میان دو turn با ثبت model/runtime جدید؛
3. نمایش Effort control فقط برای مدل‌های پشتیبانی‌شده؛
4. verify مقدار واقعی Effort در raw request و adapter receipt؛
5. نمایش unsupported برای مدل بدون effort API؛
6. Chat mode بدون ابزار workspace؛
7. Ask mode فقط read-only tools؛
8. Plan mode بدون اجرا کردن write tools؛
9. Build mode با approval دقیق؛
10. stop streaming request بدون kill کردن runtime؛
11. context inspector با budget و evidence واقعی؛
12. session persist و recovery پس از restart؛
13. tool call streaming و parsing بدون corruption؛
14. changed-args approval replay fail شود؛
15. job pause/resume/cancel و reconnect؛
16. trace و artifact قابل جست‌وجو و export باشند.

**Release gate این بخش:** چت فاقد model/runtime selection، فاقد capability-aware reasoning controls یا فاقد مسیر مشاهده و کنترل ابزارها، نسخه‌ی کامل Chat/Agent Harness محسوب نمی‌شود.

## 15. Creative & Engineering Tool Ecosystem

MNA Studio must be a unified AI engineering and creative production workbench. A project may combine code, 3D scenes, game engines, video timelines, compositing, audio and rendered deliverables.

### 15.1 Connector categories

**Software engineering**
- filesystem, terminal, process and Git;
- GitHub/GitLab/Bitbucket;
- LSP and DAP for language intelligence/debugging;
- build/test/lint/typecheck and package managers;
- browser automation and documentation retrieval;
- Docker/Compose and CI/CD;
- SQL/NoSQL databases;
- observability, security scanning and SBOM.

**3D, CAD and game development**
- Blender;
- Cinema 4D;
- Maya and 3ds Max;
- Houdini;
- Unreal Engine;
- Unity;
- Substance Painter/Designer;
- ZBrush;
- FreeCAD, Rhino/Grasshopper, Fusion 360 and OpenSCAD;
- USD/glTF/FBX/Alembic asset tools.

**Video, VFX and audio**
- After Effects;
- Premiere Pro;
- DaVinci Resolve;
- Photoshop and Illustrator;
- Audition and Media Encoder;
- Nuke, Fusion and Natron;
- OBS Studio;
- FFmpeg/FFprobe;
- OpenTimelineIO, OpenColorIO/ACES, OpenImageIO and OpenEXR;
- Reaper, Ardour and supported audio automation.

Not every listed application has a vendor-native MCP. Integration may be Vendor-native MCP, Community MCP, MNA adapter over official SDK/API/CLI, or file/interchange pipeline. The registry must report the actual integration type and supported version; never invent vendor endorsement.

### 15.2 Connector Registry and Tool Broker

1. Detect installed application, version, edition, executable, extension path and active project when possible.
2. Keep connector manifests with source, version, hash, capabilities, transport and permission scope.
3. Support lifecycle states: discovered, installed, configured, connected, capability-verified, security-reviewed, certified, degraded and unsupported.
4. Load tools lazily by project type, current task and selected application.
5. Never send every installed tool schema to the model on every turn.
6. Present a compact tool catalog first; retrieve exact schema only after selecting a tool.
7. Keep each connector's schema version and capability fingerprint in trace metadata.
8. Isolate server failures; one DCC process must not crash MNA or other connectors.
9. Support optional integration packs and machine-portable logical connector profiles.
10. Do not auto-install or enable all MCPs by default.

### 15.3 Cross-application workflows

The Agent must be able to create a durable workflow DAG such as:
- inspect brief and source assets;
- create a 3D asset in Blender;
- export a verified USD/glTF artifact;
- import the asset into Unreal or Unity;
- create animation or camera preview;
- render frames/passes;
- composite in After Effects, Nuke or Resolve Fusion;
- edit the final video in Premiere or Resolve;
- mix audio and captions;
- export, probe and validate the deliverable.

Each stage carries project identity, input/output artifacts, checksums, app version, timeout, resource reservation, approval and recovery checkpoint. Missing applications must cause a clear blocker or alternative path, not fabricated success.

### 15.4 Coding harness requirements

The coding workbench must use shared LSP/DAP/process/build adapters rather than an isolated MCP for every language:
- Python: Pyright/basedpyright, Ruff, pytest, mypy and debugpy;
- TypeScript/JavaScript: TypeScript language server, ESLint, Prettier, Vitest/Jest and Playwright;
- C/C++: clangd, CMake, Ninja and LLDB/GDB;
- C#: Roslyn/OmniSharp, .NET SDK and test/debug tools;
- Rust: rust-analyzer, Cargo, Clippy and rustfmt;
- Go: gopls, go test and Delve;
- Java/Kotlin: JDT LS, Gradle/Maven and JUnit;
- PHP/Ruby/Swift/SQL/PowerShell and shader languages through matching language servers and toolchains.

Project detection should activate only the relevant language services. Each project gets a reproducible engineering profile for build/test/lint commands, toolchains, language servers, terminal scopes, Git permissions, test environment and deployment targets.

### 15.5 DCC and creative security

Risk classes:
- Read-only inspection;
- reversible edit;
- destructive edit;
- arbitrary script/code execution;
- external network/publish/render side effect.

Arbitrary Python in Blender, ExtendScript in Adobe applications, Houdini scripts, MaxScript, shell and similar execution require explicit approval. Scene or timeline changes must return a diff/receipt and use save-copy or native undo/checkpoint where possible. Source media is read-only by default. External asset or media upload requires separate network permission.

### 15.6 Creative and engineering UI

The Integration Catalog must group connectors by Coding, 3D/CAD, Game Engines, Video Editing, Compositing/VFX, Motion Graphics, Audio, Image/Vector, Render/Asset Pipeline and Database/Cloud/DevOps.

Every card shows:
- vendor-native, community, MNA adapter or interchange classification;
- installed state and detected application version;
- adapter version/source and trust status;
- supported and unsupported capabilities;
- permission scope and requested access;
- last connection/test result;
- configure, connect, disconnect, update and uninstall actions.

A project panel must show active apps, assets, dependencies, running jobs, render progress, tool calls, approvals and artifact lineage.

### 15.7 Acceptance requirements

- discover installed applications and exact versions without modifying them;
- configure a connector only after approval;
- pass harmless read-only smoke test;
- create and save a temporary project artifact;
- prove source files remain unchanged unless a specific write is approved;
- show an inspectable diff/receipt for scene or timeline mutation;
- survive app restart and MNA UI disconnect where the app/runtime permits;
- run a short render/export and validate its output;
- pause/cancel/recover a durable render or multi-app workflow;
- install/restore the logical connector profile on another machine without copying local secrets.

For detailed application coverage, integration levels, security policy, certification tests and staged delivery, see [Creative & Engineering Tool Ecosystem](CREATIVE-ENGINEERING-ECOSYSTEM.md).



## 16. Live Chat Streaming, Progress Narrative & Execution Event Contract

این بخش قرارداد اجرایی لازم برای تبدیل Chat به یک محیط زنده و تبدیل Agent به یک Harness چندمرحله‌ای است. جزئیات event schema، state machine، API، reconnect، telemetry، UI و test matrix در سند مستقل زیر آمده است:

[Live Chat, Model Telemetry & Agent Execution Trace](CHAT-STREAMING-AND-EXECUTION-TRACE.md)

### 16.1 الزام تجربه کاربر

هنگام ارسال یک prompt، صفحه نباید تا پایان کل کار خالی یا ثابت بماند. کاربر باید هم‌زمان این اطلاعات را دریافت کند:

1. مدل و Runtime انتخاب‌شده و وضعیت واقعی آن‌ها؛
2. وضعیت ساخت context و آماده شدن درخواست؛
3. tokenهای پاسخ عادی مدل به‌صورت streaming؛
4. progress summary کوتاه درباره مرحله جاری و اقدام بعدی؛
5. plan/task updateها؛
6. ابزار درخواست‌شده، server، arguments، scope و approval؛
7. وضعیت اجرای ابزار، stdout/stderr، exit status و مدت اجرا؛
8. دریافت نتیجه توسط مدل و ادامه‌ی تحلیل سطح‌بالا؛
9. verification و پاسخ نهایی.

### 16.2 مرز reasoning و transparency

شفافیت مورد نیاز با نمایش زنجیره‌ی تفکر خصوصی خام یکی نیست. MNA باید گزارش اقدام و خلاصه‌ی قابل ارائه‌ی دلیل کار را نشان دهد، نه raw hidden chain-of-thought یا tokenهای خصوصی مدل. progress eventها باید source-tagged باشند و اگر مدل native progress channel ندارد، Harness فقط وضعیت واقعی orchestrator را گزارش کند.

### 16.3 معماری پیشنهادی

- TurnCoordinator و state machine به‌جای recursive request/response؛
- durable event store با sequence و replay؛
- SSE subscription برای نمایش مرحله‌ای؛
- model adapter با streaming parser و per-model protocol capabilities؛
- Tool Broker با approval و execution receipts؛
- Runtime telemetry برای load/health/prefill/decode؛
- Activity Timeline برای پیام، progress، tool، approval، artifact و verification؛
- idempotency، cancellation، timeout reconciliation و browser reconnect.

### 16.4 Acceptance gate

این قابلیت فقط زمانی complete است که token streaming، حداقل دو دور model/tool/model، tool output قابل مشاهده، approval دقیق، event replay، runtime telemetry و E2E recovery اثبات شده باشند. نمایش animation یا spinner به‌تنهایی هیچ‌یک از این معیارها را برآورده نمی‌کند.
