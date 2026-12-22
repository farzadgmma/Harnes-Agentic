# MNA Studio — Creative & Engineering Tool Ecosystem

> **Owner:** شرکت مبتکران نیک افزار
> **Product:** MNA Studio
> **Document type:** Integration architecture, application catalog, adapter strategy and acceptance tests
> **Status:** Target architecture; each adapter must be certified before being labelled supported
> **Companion documents:** docs/EXECUTION-PLAN.md, docs/PRODUCT-EXECUTION-SPEC.md

## 1. مأموریت

MNA Studio باید یک محیط یکپارچه برای **AI Software Engineering** و **AI Creative Production** باشد. کاربر نباید برای کدنویسی، طراحی سه‌بعدی، انیمیشن، تدوین ویدیو، کامپوزیت، صدا و مدیریت خروجی‌ها چند harness مستقل را به هم بچسباند.

Agent باید بتواند با توجه به پروژه و برنامه کاری، ابزار تخصصی مناسب را انتخاب کند:

- خواندن و تغییر کد و اجرای build/test؛
- کنترل IDE و debugging؛
- مدیریت Git، issue و CI/CD؛
- ساخت و اصلاح sceneهای سه‌بعدی؛
- مدل‌سازی، rigging، animation، materials و rendering؛
- ساخت بازی و ابزارهای Real-time؛
- تدوین timeline، caption، transition و export؛
- compositing، VFX، tracking و motion graphics؛
- مدیریت صدا، mix، mastering و subtitle؛
- تبدیل، بررسی و جابه‌جایی assetها بین نرم‌افزارها؛
- کنترل render farm و jobهای طولانی.

**MCP تنها مسیر اتصال نیست.** هر ابزار ممکن است از MCP، SDK/API رسمی، scripting API، CLI، plugin/extension، LSP/DAP یا file-based interchange استفاده کند. Harness باید abstraction واحد بسازد و تفاوت transportها را پشت adapter پنهان کند.

## 2. سیاست اتصال و سطح اعتماد

هر integration یکی از چهار سطح را می‌گیرد:

| سطح | تعریف | سیاست |
|---|---|---|
| A — Vendor-native | MCP یا API داخلی و مستندشده توسط سازنده | اولویت اول؛ بازبینی version و permission الزامی |
| B — Community MCP | پروژه عمومی مستقل با نگهداری و استفاده قابل بررسی | pin نسخه/commit، sandbox و certification |
| C — MNA Adapter | adapter اختصاصی مبتنی بر SDK/API/CLI رسمی | برای نرم‌افزارهای بدون MCP و workflow تخصصی |
| D — Interchange/Batch | تبادل فایل، command line و job pipeline | مناسب import/export/render، نه کنترل تعاملی scene |

وضعیت هر integration:
- discovered؛ installed؛ configured؛ connected؛ capability-verified؛ version-verified؛ security-reviewed؛ certified؛ degraded؛ unsupported.

وجود نام نرم‌افزار در catalog به معنی نصب بودن آن نیست. وجود process نیز به معنی MCP سالم نیست. هر connector باید handshake و smoke test مشخصی را پاس کند.

## 3. معماری Creative & Engineering Tool Fabric

### 3.1 اجزای اصلی

1. **Application Discovery:** شناسایی نرم‌افزارهای نصب‌شده، نسخه، edition، executable، plugin path و active project.
2. **Connector Registry:** شناسه، سازنده، adapter، version، transport، capabilities، license و health.
3. **MCP/Protocol Gateway:** مدیریت stdio، HTTP، SSE/streamable HTTP، WebSocket یا socket bridgeهای محلی.
4. **Tool Broker:** انتخاب ابزارهای مرتبط با task و بارگذاری schema فقط در زمان نیاز.
5. **Policy & Approval Service:** scope، permission، args hash، expiration و audit.
6. **Project Asset Graph:** ارتباط میان source code، scene، footage، audio، texture، model، render و خروجی.
7. **Workflow Orchestrator:** زنجیره‌سازی گام‌های چندنرم‌افزاری به شکل DAG و job قابل بازیابی.
8. **Artifact Store:** نگهداری فایل‌ها، خروجی‌های میانی، previewها، screenshotها، logs و manifests.
9. **Interchange Layer:** استانداردهای باز برای جابه‌جایی asset بین ابزارها.
10. **Observability:** مدت اجرا، resource، process، render progress، failure و provenance.

### 3.2 قرارداد مشترک هر adapter

هر adapter باید این موارد را ارائه کند:
- adapter id، version و vendor؛
- application name/version/edition؛
- platform و hardware requirements؛
- transport و authentication؛
- active project/document/session؛
- capabilities و unsupported features؛
- tool schemas و annotations؛
- resources/prompts در صورت وجود؛
- health، latency و reconnect؛
- timeout، cancellation و progress؛
- output artifacts و checksums؛
- permission scope و side effects؛
- undo/rollback یا recovery capability؛
- logs و diagnostics؛
- version compatibility matrix.

### 3.3 Tool Broker و جلوگیری از انفجار context

وجود چند صد ابزار در ecosystem به معنی ارسال همه schemaها در هر prompt نیست.

1. ابزارها بر اساس intent، project type، active app و current step دسته‌بندی شوند.
2. ابتدا فقط tool index خلاصه به مدل ارائه شود.
3. schema کامل پس از انتخاب ابزار دریافت شود.
4. schemaها بر اساس connector version cache شوند.
5. ابزارهای غیرمرتبط از prompt حذف شوند.
6. ابزار unavailable یا permission-denied advertise نشود.
7. wrapper با عملیات محدود بر اجرای آزاد کد اولویت داشته باشد.
8. تعداد ابزارهای فعال هر turn و token budget آنها در Context Inspector دیده شود.
9. Tool Broker با dependency graph فقط ابزارهای لازم گام بعدی را انتخاب کند.
10. tool selection، schema version و علت انتخاب در trace ثبت شوند.

**قانون:** اتصال ۳۰۰ ابزار و ارسال ۳۰۰ schema در هر turn قابل قبول نیست؛ prompt را بزرگ، کند و مستعد انتخاب اشتباه می‌کند.

## 4. Software Engineering Ecosystem

**Milestone split (normative):**
- **M2 minimum coding slice:** workspace file read/write within scope, PowerShell execution with approval, Git status/diff, and build/test runners. This is split into MNA-TOOL-010 (workspace filesystem), MNA-TOOL-011 (PowerShell), MNA-TOOL-012 (Git status/diff) and MNA-TOOL-013 (build/test runner), all required for the first usable Agent Alpha.
- **M5 advanced pack:** LSP/DAP, IDE integrations, broad language toolchains, LSP/DAP and editor/debugger integration (MNA-CE-001), language/toolchain profiles (MNA-CE-007), Docker/Compose and CI/CD (MNA-CE-008), and database adapters (MNA-CE-009).
- M2 does not claim full parity across all languages or IDEs; each adapter has its own version and certification evidence.

این بخش حداقل قابلیت‌های یک Harness برنامه‌نویسی حرفه‌ای را مشخص می‌کند. دسته‌ها باید مستقل فعال/غیرفعال و برای هر پروژه profile شوند.

### 4.1 Core development tools — ضروری

| دسته | قابلیت | مسیر اتصال |
|---|---|---|
| Filesystem | read/write/list/search/move/diff/hash و file watch | built-in MNA adapter |
| Terminal | PowerShell، CMD، WSL، Bash و zsh | process/terminal adapter و shell MCP |
| Git | status، diff، log، branch، commit، merge، worktree و blame | Git CLI/library + guarded adapter |
| GitHub | repositories، issues، PRs، checks، releases و code search | GitHub MCP/API |
| GitLab / Bitbucket | repository، merge request، pipeline و issue | provider adapters |
| Browser | navigation، DOM، screenshot، forms، network inspection و testing | Playwright MCP/adapter |
| Documentation | library/API/SDK/CLI reference retrieval | Context7 و provider docs |
| Web research | official docs، issue، source و package/release discovery | Exa/search adapters |
| Build & Test | test runner، lint، typecheck، compile، package و coverage | language/build adapters |
| Debugging | breakpoints، stack، variables، attach/launch و debug console | DAP adapters |
| Language intelligence | symbols، references، diagnostics، rename و completion | LSP clients |
| Patch & Review | unified diff، apply/revert و test evidence | built-in MNA |
| Artifact | log، report، test output، binary metadata و screenshot | built-in MNA |

### 4.2 Language and framework coverage

پشتیبانی باید بر اساس LSP، DAP، compiler/toolchain و ecosystem project اضافه شود؛ نه با MCP جداگانه برای هر زبان، مگر workflow ویژه‌ای نیاز باشد.

**اولویت زبان‌ها:**
- Python: Pyright/basedpyright، Ruff، pytest، mypy و debugpy.
- JavaScript/TypeScript: TypeScript language server، ESLint، Prettier، Vitest/Jest، Playwright و Node.js.
- C/C++: clangd، CMake، Ninja، clang-format و LLDB/GDB.
- C#: Roslyn/OmniSharp، .NET SDK، MSBuild، xUnit/NUnit و debugger.
- Rust: rust-analyzer، Cargo، Clippy، rustfmt و LLDB/GDB.
- Go: gopls، go test، go vet، gofmt و Delve.
- Java/Kotlin: JDT language server، Gradle/Maven، JUnit و debugger.
- PHP: intelephense، Composer، PHPUnit و PHPStan.
- Ruby: Ruby LSP، Bundler و RSpec.
- Swift: SourceKit-LSP، SwiftPM و LLDB.
- SQL: dialect-aware formatter/linter، schema inspection و query explain.
- PowerShell: PowerShell Editor Services، PSScriptAnalyzer و Pester.
- Web: HTML/CSS/JSON/YAML/Markdown language services و schema validation.
- Shader: HLSL، GLSL، Slang، shader compiler و GPU validation.

Language support بر اساس project detection فعال شود. سیستم نباید همه LSPها را برای هر پروژه start کند.

### 4.3 IDE and editor integrations

- VS Code و VS Code forks: workspace، task، diagnostics و extension/CLI interfaces.
- Visual Studio: solution/project build، test و debugger.
- JetBrains: IntelliJ، PyCharm، WebStorm، Rider، CLion و GoLand از طریق CLI، protocol یا plugin adapterهای verifyشده.
- Neovim/Emacs: LSP/DAP و terminal interoperability.
- Browser devtools: DOM، console، network و performance.

MNA باید editor-agnostic بماند؛ پروژه نباید به IDE خاص قفل شود.

### 4.4 Build, test and CI/CD

- GitHub Actions، GitLab CI، Azure Pipelines و Jenkins؛
- Docker، Compose، BuildKit و OCI images؛
- Kubernetes، Helm و kubectl؛
- package managers/registries مانند npm، PyPI، NuGet، Maven، Cargo و Go modules؛
- artifact registries؛
- deployment tools با approval؛
- test result ingestion و coverage reports؛
- local CI runner؛
- infrastructure tooling در صورت نیاز.

عملیات deploy، publish، release و infrastructure write نیازمند approval جداگانه و environment واضح (dev/staging/prod) هستند.

### 4.5 Database and backend development

- SQLite، PostgreSQL، MySQL/MariaDB، SQL Server، Redis، MongoDB، Elasticsearch/OpenSearch و S3-compatible object storage.

Connector باید query read-only را از write/migration/admin جدا کند. Schema، EXPLAIN، transaction state و migration plan قابل مشاهده باشند. Query حجیم یا destructive بدون approval اجرا نشود.

### 4.6 Observability and security tooling

- Sentry و error tracking؛
- OpenTelemetry traces/metrics/logs؛
- Prometheus/Grafana؛
- structured application logs؛
- vulnerability/dependency scanners؛
- secret scanners؛
- static analysis و code quality؛
- SBOM generation؛
- license compliance؛
- container/image scanning؛
- performance profiling.

گزارش scan باید به commit، dependency lockfile و artifact دقیق متصل باشد. secret نباید در prompt یا logs چاپ شود.

### 4.7 Engineering workflow profile

برای هر پروژه profile قابل ذخیره:
- repository root و branches؛
- language/framework detection؛
- package manager و lockfiles؛
- build/test/lint/typecheck commands؛
- LSP/DAP adapters؛
- project instructions و code style؛
- MCP/tool permissions؛
- test environment؛
- environment variables به شکل secret references؛
- deployment targets؛
- required reviewers/approval gates.

## 5. 3D, CAD and Real-time Creation Ecosystem

Blender vertical slice in M5; broader Cinema 4D, Unreal, Unity, Houdini, Maya, 3ds Max and CAD coverage is M6 and remains version/capability-specific.

### 5.1 Blender — M5 vertical slice (MNA-CE-002)

این integration پس از آماده‌شدن connector foundation در M3 و در M5 به‌صورت vertical slice محدود و قابل certification تحویل می‌شود؛ اتصال MCP به‌تنهایی به معنی supported بودن Blender نیست.

**Integration path:** Blender Lab MCP server/add-on برای نسخه‌های سازگار، به‌علاوه MNA adapter برای headless Blender Python/CLI tasks.

قابلیت‌های هدف:
- inspect/open/save scene؛
- objects، collections، transforms و hierarchy؛
- mesh creation/editing و modifiers؛
- UV unwrap و texture links؛
- materials و shader nodes؛
- cameras، lights و render settings؛
- rigging، armatures، animation keyframes؛
- geometry nodes؛
- simulations در صورت پشتیبانی؛
- render preview و screenshot؛
- render queue و batch render؛
- asset import/export؛
- project validation و missing-file checks.

**امنیت:**
- Blender Lab integration آزمایشی است و هشدار می‌دهد که کد تولیدشده بدون guard اجرا می‌شود.
- DCC bridge در حساب محدود یا محیط ایزوله اجرا شود.
- عملیات typed و محدود قبل از arbitrary Python ارائه شوند.
- اجرای arbitrary code نیازمند approval و risk label مستقل باشد.
- raw TCP bridge بدون authentication به LAN expose نشود.
- پیش از تغییرات scene، checkpoint یا save-copy ایجاد شود.

مراجع:
- https://www.blender.org/lab/mcp-server/
- https://github.com/bpy-dev/blender-mcp

### 5.2 Cinema 4D

**Integration path:** MCP داخلی Maxon برای نسخه‌ای که آن را فراهم می‌کند.

قابلیت‌ها:
- object و scene inspection؛
- generators، splines و deformers؛
- materials، shaders و node graphs؛
- animation، cameras و lights؛
- render settings/queue؛
- asset browser و scene management؛
- Python فقط با scope محدود و approval جداگانه.

Maxon access groups، local audit log، on/off control و permission جدا برای Python را مستند کرده است. MNA باید این محدودیت‌ها را حفظ کند و همه‌ی گروه‌ها را خودکار فعال نکند.

مراجع:
- https://www.maxon.net/en/cinema-4d/features/mcp-server
- https://help.maxon.net/c4d/2027/en-us/Content/html/MCPADAPTERPREFS-MCPADAPTERPREFS_GROUP_SERVER.html

### 5.3 Unreal Engine

**Integration path:** Epic Unreal MCP plugin/editor server برای نسخه‌ی دقیق engine.

قابلیت‌ها:
- project و level inspection؛
- actor spawn/modify/delete؛
- Blueprints و Widget Blueprints؛
- materials و material graphs؛
- Sequencer؛
- Niagara و PCG؛
- MetaSounds؛
- profiling و automation tests؛
- asset import و content browser؛
- build/package workflows.

Epic در مستندات نسخه 5.9 این MCP را Experimental اعلام می‌کند. Adapter باید وضعیت آزمایشی را نشان دهد و version و plugin capabilities را دقیق بررسی کند.

مرجع:
- https://dev.epicgames.com/documentation/unreal-engine/unreal-mcp-in-unreal-editor

### 5.4 Unity

**Integration path:** Unity CLI MCP با فرمان unity mcp و Unity Pipeline package، در نسخه‌های سازگار.

قابلیت‌ها:
- project و scene hierarchy؛
- GameObjects/components؛
- script creation/editing؛
- Console diagnostics؛
- Editor execution و play mode؛
- build settings؛
- automated tests؛
- package و asset management.

Unity سرور قدیمی MCP داخل AI Assistant package را deprecated کرده و مسیر فعلی مستندشده Unity CLI MCP است. MNA نباید مسیر deprecated را خودکار configure کند.

مراجع:
- https://docs.unity.com/en-us/unity-cli/replace-mcp-server-unity-cli
- https://unity.com/resources/a-beginners-guide-to-unity-cli-and-the-pipeline-package

### 5.5 Houdini

**Integration path:** ابتدا قابلیت‌های سازنده برای نسخه نصب‌شده verify شود؛ در غیر این صورت MNA adapter روی Houdini Python HOM، hython و batch CLI ساخته شود.

قابلیت‌های هدف:
- node graph و parameter inspection؛
- SOPs، DOPs، LOPs/USD و VOPs؛
- procedural modeling؛
- simulation setup/cache؛
- PDG/TOPs task graphs؛
- APEX rigging و character workflows؛
- Karma/Mantra render submission؛
- cache validation و farm scheduling.

وضعیت Houdini integration باید per-version باشد. Announcement یا demo محدود را full MCP parity معرفی نکن.

### 5.6 سایر DCC و CAD

Adapter slot و compatibility check برای:
- Autodesk Maya: scene، DAG/DG، Python/MEL، rigging، animation، Bifrost و render.
- Autodesk 3ds Max: MaxScript/Python، modifiers، materials، cameras، animation و batch render.
- Substance 3D Painter/Designer: project/material/texture export، baking و resource management.
- ZBrush: tool/mesh/project handoff از راه automation یا file workflows موجود.
- FreeCAD: parametric CAD، document tree، sketches، constraints و export.
- Rhino/Grasshopper: geometry، parametric graph و scripted operations.
- Fusion 360: CAD/CAM project و API/automation در صورت پشتیبانی.
- OpenSCAD: source-based parametric modeling و CLI render.
- SketchUp: model/document automation در صورت پشتیبانی.
- 3D asset tools: glTF، USD، FBX، Alembic، OBJ و mesh validation.

برای نرم‌افزاری که MCP نگهداری‌شده ندارد MCP جعلی معرفی نکن؛ تا زمان connector معتبر از C-level MNA adapter یا D-level interchange استفاده کن.

## 6. Video, VFX, Motion Graphics and Audio Ecosystem

### 6.1 Adobe After Effects — M6 extended ecosystem

**Integration path:** verified community MCP bridge or MNA adapter using supported Adobe scripting/extension interfaces for the installed version.

قابلیت‌های هدف:
- project و composition inspection؛
- footage، layers و precompositions؛
- transform/opacity/effect controls؛
- keyframes، expressions و text animators؛
- masks، shape layers و motion graphics؛
- 2D/3D cameras و lights؛
- markers و time remapping؛
- render queue؛
- output modules و Adobe Media Encoder handoff؛
- missing footage/fonts/plugin validation؛
- project save و checkpoint.

الزامات:
- read-only inspection از composition edit جدا باشد؛
- هر layer change یک diff/receipt بدهد؛
- قبل از تغییرات گروهی undo/save checkpoint ثبت شود؛
- plugin و font dependencies در diagnostics بیایند؛
- اجرای آزاد ExtendScript/JavaScript کد اجرایی محسوب شود و approval بخواهد.

### 6.2 Adobe Premiere Pro — M6 extended ecosystem

**Integration path:** verified Premiere MCP bridge با CEP/UXP یا scripting bridge پشتیبانی‌شده در نسخه نصب‌شده.

قابلیت‌های هدف:
- project/bin/media inspection؛
- sequence و track inspection؛
- clip selection، insert/overwrite و trimming؛
- ripple/roll edits؛
- markers و metadata؛
- transitions و effects؛
- captions/subtitles؛
- audio levels و tracks؛
- proxy و relink workflows؛
- XML/AAF interchange در صورت پشتیبانی؛
- export preset و render queue؛
- Premiere/Media Encoder handoff.

الزامات:
- timeline mutation با edit decision list یا operation diff preview شود؛
- ripple-delete مخرب نیازمند approval صریح باشد؛
- source media به‌صورت پیش‌فرض read-only باشد؛
- edit decision و source in/out timecode حفظ شود؛
- render output دارای manifest و checksum باشد.

### 6.3 Adobe Photoshop, Illustrator, Audition and Media Encoder

Adapterهای جداگانه بساز؛ یک Adobe server همه‌کاره با دسترسی نامحدود نساز.

- Photoshop: document/layers، masks، adjustments، smart objects، export و batch actions.
- Illustrator: artboards، vector objects، paths، text، styles و SVG/PDF export.
- Audition: multitrack session، clips، markers، effects، automation، mixdown و loudness analysis در صورت پشتیبانی.
- Media Encoder: queue inspection، format presets، target paths، progress و output verification.

سازگاری Adobe bridge باید با نسخه‌ی فعلی application، scripting model، extension model و licensing بررسی شود. Community server صرفاً به‌خاطر هدف‌گرفتن Adobe، Adobe-supported محسوب نمی‌شود.

### 6.4 DaVinci Resolve — M6 extended ecosystem

**Integration path:** Resolve Scripting API از طریق MCP server/adapter بررسی‌شده.

قابلیت‌های هدف:
- project lifecycle؛
- media pool و bins؛
- timeline/track/clip operations؛
- markers و editorial metadata؛
- primary color grading؛
- Fusion compositions؛
- Fairlight audio؛
- subtitles و captions؛
- render settings و deliver queue؛
- media relinking؛
- project archive/backup؛
- source-safe media analysis.

Adapter باید Free و Studio edition و capability واقعی scripting/automation را تشخیص دهد. MCPهایی که ابزارهای زیادی ارائه می‌دهند همچنان باید از Tool Broker و permission policy عبور کنند.

### 6.5 Compositing, VFX and motion tools

Connector profiles برای نرم‌افزارهای زیر، هرجا API یا scripting قابل استفاده است:
- Nuke: node graphs، read/write nodes، roto، tracking، gizmos و render.
- Blackmagic Fusion: node graph، comp، tools و render.
- Natron: node graph و Python automation.
- Flame: project/sequence و automation در صورت پشتیبانی.
- OBS Studio: scenes، sources، media control و recording از طریق WebSocket API.
- FFmpeg/FFprobe: transcode، probe، trim، concat، filter graph، subtitles، mux/demux و validation.
- OpenTimelineIO: timeline interchange و editorial metadata.
- OpenColorIO/ACES: color management configuration و transform verification.
- OpenImageIO/OpenEXR: image sequence inspection، conversion و metadata.
- GStreamer: streaming/transcode pipelines در صورت نیاز.

CLI یا library integration یک adapter معتبر است، حتی اگر MCP وجود نداشته باشد.

### 6.6 Audio and speech workflow

ابزارهای هدف:
- Adobe Audition؛
- Reaper از طریق ReaScript/extensions در صورت پشتیبانی؛
- Ardour؛
- Audacity automation در صورت پشتیبانی؛
- FFmpeg audio filters؛
- subtitle/transcription providers که کاربر پیکربندی کرده است؛
- loudness، peak، sample rate و channel analysis.

Workflow:
1. ingest audio/video؛
2. inspect streams و metadata؛
3. silence/scene/transcript analysis؛
4. align subtitles؛
5. edit/mix و اعمال processing تأییدشده؛
6. render به codec/container درخواستی؛
7. validate duration، loudness، channel layout و synchronization؛
8. deliver assets and report.

### 6.7 Video/creative acceptance

- [ ] Harness نرم‌افزارهای نصب‌شده و نسخه دقیق آنها را تشخیص دهد.
- [ ] هر bridge یک read-only connection smoke test بگذراند.
- [ ] active project/document identity بررسی شود.
- [ ] scene/timeline change بر اساس risk class preview و approval شود.
- [ ] source media به‌صورت پیش‌فرض overwrite نشود.
- [ ] render jobs بعد از UI disconnect باقی بمانند و progress داشته باشند.
- [ ] outputها probe و checksum شوند.
- [ ] cross-app workflow بتواند native project یا interchange artifact را منتقل کند.
- [ ] export ناقص یا fail شده به‌عنوان success تحویل نشود.

## 7. Cross-Application Asset and Workflow Fabric

### 7.1 Standard interchange formats

در صورت تناسب، پشتیبانی شود:
- USD/OpenUSD برای scene composition، layers، references و asset exchange؛
- glTF/GLB برای runtime 3D assets؛
- FBX برای DCC interchange؛
- Alembic برای baked geometry/animation caches؛
- OBJ برای mesh exchange ساده؛
- EXR/OpenEXR برای HDR image sequences؛
- PNG/JPEG/TIFF برای image interchange؛
- OpenTimelineIO برای editorial timeline exchange؛
- EDL/XML/AAF در editorهای سازگار؛
- WAV/AIFF/FLAC برای audio intermediates؛
- VTT/SRT/ASS برای subtitles؛
- ACES/OpenColorIO configs برای color workflows.

این‌ها format تبادل‌اند، نه MCP server. هر import/export باید version، metadata، color space، frame rate، timecode، units، scale، coordinate system و missing dependencies را validate کند.

### 7.2 Project asset graph

هر asset node باید نگهداری کند:
- stable asset id؛
- project id و source path؛
- application/document owner؛
- file hash و size؛
- format/version؛
- dependency references؛
- color space، frame rate، duration، resolution، units یا scale در صورت ارتباط؛
- provenance و generating job؛
- parent/source asset relationship؛
- derived outputs؛
- license/usage metadata در صورت وجود.

Asset graph باید بتواند پاسخ دهد:
- کدام scene از این texture استفاده می‌کند؟
- کدام comp/sequence به این footage ارجاع دارد؟
- این render از کدام نسخه پروژه آمده است؟
- کدام build این asset را تولید کرده است؟
- بعد از تغییر source، چه چیزی باید دوباره render شود؟

### 7.3 Workflow graph

نمونه workflow چندنرم‌افزاری:

1. بررسی brief و assetهای پروژه؛
2. ساخت/اصلاح geometry در Blender؛
3. export با USD یا glTF و metadata؛
4. import در Unreal یا Unity؛
5. تولید animation/camera preview؛
6. render frames یا passes؛
7. compositing در After Effects/Nuke/Resolve Fusion؛
8. تدوین timeline نهایی در Premiere/Resolve؛
9. mix audio و captions؛
10. export، probe و validate تحویل نهایی.

هر مرحله connector، مدل/profile، timeout، artifact input/output و approval boundary مستقل دارد. Orchestrator فرض نمی‌کند همه نرم‌افزارها روی هر دستگاه نصب باشند.

### 7.4 Render and batch-job architecture

- local render queue مستقل از chat request lifecycle؛
- durable queue و checkpoint برای frame ranges/batches؛
- concurrency cap به تفکیک application؛
- GPU/CPU/disk budget reservation؛
- progress بر اساس frame، sequence، clip یا unit؛
- pause/resume در صورت پشتیبانی engine؛
- cancellation با cleanup policy؛
- retry frame fail شده فقط وقتی idempotent باشد؛
- partial render manifest؛
- render-node discovery به‌عنوان extension آینده؛
- process survival بعد از UI disconnect؛
- post-render validation و checksum.

### 7.5 Creative job safety

- قبل از bulk edit از project file checkpoint بگیر؛
- source media به‌صورت پیش‌فرض read-only باشد؛
- render output از source جدا باشد؛
- دانلود external asset نیازمند license/source provenance باشد؛
- plugin/script کد اجرایی تلقی شود؛
- arbitrary code در DCC approval جداگانه بخواهد؛
- media خصوصی پروژه به provider خارجی ارسال نشود مگر کاربر صریحاً فعال کند؛
- network permission برای پروژه local-only به‌صورت پیش‌فرض غیرفعال باشد؛
- tool output و scene metadata ورودی untrusted برای Agent باشند؛
- recovery plan برای project خراب یا render ناقص وجود داشته باشد.

## 8. Application discovery, installation and configuration UX

### 8.1 Discovery

در first run و on-demand تشخیص بده:
- product و version؛
- executable path و edition؛
- install source؛
- plugin/extension directory؛
- scripting/CLI entry points؛
- MCP endpoint/transport در حال اجرا؛
- active project در صورت امکان و به شکل read-only؛
- supported adapter و minimum version؛
- license/subscription limitations در صورت معلوم بودن.

Discovery باید read-only باشد. هیچ plugin نصب یا سروری بی‌صدا enable نشود.

### 8.2 Integration catalog UI

فیلترها:
- Coding؛
- 3D/CAD؛
- Game Engines؛
- Animation؛
- Video Editing؛
- Compositing/VFX؛
- Motion Graphics؛
- Audio؛
- Image/Vector؛
- Render/Asset Pipeline؛
- Database/Cloud/DevOps.

هر integration card نشان دهد:
- Vendor-native / Community / MNA Adapter / Interchange؛
- installed/not installed؛
- detected app version؛
- connector version و source؛
- supported و unsupported capabilities؛
- trust/security status؛
- permissions requested؛
- last health test؛
- configure/connect/disconnect/update actions.

### 8.3 Install policy

- هر MCP نصب نشود؛
- ابزارها به optional packs تقسیم شوند؛
- package identity، source، version، permissions و license review شود؛
- نسخه یا commit دقیق pin شود؛
- npm/PyPI/Git source و executable نمایش داده شود؛
- temp/cache/data path از system drive جدا و قابل تنظیم باشد؛
- signature/checksum در صورت وجود validate شود؛
- update پس از backup/health check باشد؛
- uninstall فقط فایل‌های متعلق به همان connector را پاک کند؛
- connector manifest برای restore روی سیستم دیگر نگهداری شود.

Packs پیشنهادی:
1. Core Engineering؛
2. Python & Data؛
3. Web Frontend؛
4. Backend & Database؛
5. GitHub & CI/CD؛
6. Blender 3D؛
7. Adobe Creative؛
8. DaVinci Resolve؛
9. Unreal/Unity؛
10. Houdini/DCC؛
11. Audio & Video Pipeline؛
12. CAD/Technical Design.

Packها installation profile هستند، نه یک server با دسترسی نامحدود.

### 8.4 System portability

Setup manifest باید logical integration ids و desired capabilities ذخیره کند، نه مسیر absolute دستگاه. روی دستگاه دیگر:
1. application را discover کن؛
2. version را مقایسه کن؛
3. executable و plugin path را resolve کن؛
4. فقط با approval نصب/configure کن؛
5. capabilities را validate کن؛
6. missing apps و alternatives را گزارش بده؛
7. connector پشتیبانی‌نشده را نصب‌شده جا نزن.

## 9. Integration Security Model

### 9.1 Risk classes

| Class | Example | Default |
|---|---|---|
| R0 Read | inspect scene، list files، read logs و timeline | auto-approve فقط با scope محدود و آزموده |
| R1 Reversible edit | create object، adjust layer، add marker | preview/undo و policy |
| R2 Destructive edit | delete assets، ripple-delete، overwrite project | explicit approval |
| R3 Code execution | Python، ExtendScript، MaxScript، HOM، Blueprint script یا PowerShell | explicit approval و scope ایزوله |
| R4 External side effect | network upload، publish، deploy یا cloud render | explicit approval و destination review |

### 9.2 Isolation and policy

- MCP server با least-privilege OS identity اجرا شود.
- project workspace و path allowlist داشته باشد.
- arbitrary Python یا shell به‌صورت پیش‌فرض unrestricted نباشد.
- network egress غیرضروری مسدود باشد.
- bridgeها loopback و authenticated باشند.
- raw TCP bridge به LAN expose نشود مگر auth و threat review انجام شده باشد.
- plugin/script version pin و verify شود.
- output caps، timeout و process-tree handling اجرا شود.
- secret reference ذخیره شود، نه secret value.
- tool receipt، args hash، actor، project، connector و result ثبت شوند.
- approval expire و به args دقیق متصل باشد.
- native undo و project snapshot به‌عنوان recovery aid باشند.
- application undo معادل rollback side effect خارجی نیست.

### 9.3 Security-specific cautions

- Blender Lab هشدار می‌دهد کد تولیدشده بدون guard اجرا می‌شود؛ arbitrary Python باید محدود و جداگانه تأیید شود.
- Cinema 4D access groups و Python permission مستقل دارد؛ default محدود حفظ شود.
- Unreal MCP در نسخه مستندشده Experimental است؛ status آزمایشی نمایش داده شود.
- Adobe/Resolve/Blender community bridgeها third-party code هستند؛ source و dependency بررسی شوند.
- annotation مثل readOnlyHint اثبات read-only بودن ابزار نیست. رفتار واقعی باید بررسی و test شود.

## 10. Certification Test Matrix

هر connector به test record اتوماتیک و دستی نیاز دارد.

### 10.1 Common connector tests

- identity و version detection؛
- MCP initialize/tools/list یا API handshake؛
- capability discovery و schema comparison؛
- read-only smoke روی fixture دورریختنی؛
- permission-denied test؛
- malformed argument rejection؛
- timeout و cancellation؛
- disconnect/reconnect؛
- large output truncation و artifact storage؛
- secret redaction؛
- duplicate server prevention؛
- port exposure restriction؛
- application crash نباید MNA را crash کند؛
- application restart باید safe reconnect کند؛
- connector update compatibility.

### 10.2 Creative application tests

Blender/Cinema4D/Maya/3dsMax/Houdini:
- inspect empty test scene؛
- create primitive/object در temporary project؛
- change reversible transform؛
- save copy؛
- render preview کوچک؛
- verify output و scene metadata؛
- restore/undo temporary scene.

Unreal/Unity:
- inspect disposable project/scene؛
- create test actor/GameObject؛
- modify harmless property؛
- run small editor automation test؛
- build minimal test target در صورت امکان؛
- clean temporary project.

After Effects/Premiere/Resolve:
- inspect disposable project؛
- add temporary layer/clip/marker؛
- save copy؛
- create short low-resolution preview؛
- verify frames/audio/timecode؛
- verify source media unchanged؛
- clean temporary project.

FFmpeg/OBS/audio:
- probe fixture؛
- transcode short segment؛
- validate codec، duration، stream layout و checksum؛
- test cancellation و partial output cleanup.

### 10.3 Engineering tests

- Git read/diff و patch apply/revert روی disposable repo؛
- LSP diagnostics و symbol query؛
- DAP attach/launch روی sample app؛
- language-specific test/lint/typecheck؛
- browser E2E روی local fixture؛
- database read-only query و transaction rollback؛
- Docker build/test با disposable context؛
- CI status retrieval؛
- issue/PR creation فقط در test repository بعد از permission؛
- secrets/dependency scan روی fixture.

### 10.4 Connector release gate

Connector فقط وقتی certified است که:
- supported app/version matrix اعلام شده باشد؛
- install/config steps قابل تکرار باشند؛
- least-privilege requirements مستند باشد؛
- common contract tests پاس شوند؛
- domain smoke test موفق باشد؛
- destructive operation approval/recovery داشته باشد؛
- schema و package version pin شده باشند؛
- logs فاقد secret باشند؛
- uninstall/rollback مستند باشد؛
- known limitations ثبت شده باشند.
