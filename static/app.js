const $=id=>document.getElementById(id);
const state={view:"overview",config:null,models:[],selectedModel:null,hardware:null,runtimeAccess:null,sessionId:null,session:null,tools:[],busy:false,effort:"default",monitorBusy:false,safeAutoApproval:false};
async function api(path,options={}){const res=await fetch(path,{headers:{"Content-Type":"application/json",...(options.headers||{})},...options});const data=await res.json().catch(()=>({detail:res.statusText}));if(!res.ok)throw new Error(data.detail||data.message||"Request failed");return data}
function toast(message,type=""){const el=document.createElement("div");el.className="toast "+type;el.textContent=message;$("toasts").append(el);setTimeout(()=>el.remove(),4200)}
function go(view){state.view=view;document.querySelectorAll(".view").forEach(x=>x.classList.toggle("active",x.id==="view-"+view));document.querySelectorAll(".nav-item").forEach(x=>x.classList.toggle("active",x.dataset.view===view));$("crumb").textContent=({overview:"Overview",agent:"Agent workspace",models:"Models & Runtime",mcp:"Tools & MCP",files:"Files",settings:"Settings"})[view]||view;document.querySelector(".sidebar").classList.remove("open");if(view==="agent"){loadSessions();refreshAgentMonitor()}if(view==="models")loadModels();if(view==="mcp")loadMcp();if(view==="files")loadFiles();if(view==="settings")loadSettings()}
document.querySelectorAll("[data-view]").forEach(b=>b.addEventListener("click",()=>go(b.dataset.view)));document.querySelectorAll("[data-go]").forEach(b=>b.addEventListener("click",()=>go(b.dataset.go)));$("openNav").onclick=()=>$("openNav").parentElement.parentElement.previousElementSibling?.classList.add("open");$("openNav").onclick=()=>document.querySelector(".sidebar").classList.add("open");$("closeNav").onclick=()=>document.querySelector(".sidebar").classList.remove("open");
async function refreshOverview(){try{const [sys,rt,servers,tools]=await Promise.all([api("/api/system"),api("/api/models/status"),api("/api/mcp/servers"),api("/api/mcp/tools")]);$("sysPlatform").textContent=sys.platform;$("sysCpu").textContent=(sys.cpu||"CPU")+" · "+sys.logical_cpus+" logical cores";$("sysWorkspace").textContent=sys.workspace;$("workspacePath").textContent=sys.workspace;$("dashMemory").textContent=(sys.memory_available/1073741824).toFixed(1)+" GB";$("dashCpu").textContent=(sys.memory_total/1073741824).toFixed(1)+" GB total memory · "+sys.logical_cpus+" threads";$("dashRuntime").textContent=rt.health==="ready"?"Ready":"Offline";$("dashModel").textContent=rt.model_path||"No active model detected";$("runtimeLabel").textContent=rt.health==="ready"?"Model runtime ready":"No model connected";$("runtimePill").classList.toggle("online",rt.health==="ready");$("dashTools").innerHTML=tools.tools.length+' <small>tools</small>';$("dashServers").textContent=servers.servers.filter(x=>x.state==="connected").length+" MCP servers connected";$("chatModel").textContent=rt.health==="ready"?(rt.model_path.split(/[\\/]/).pop()):"No model";$("chatToolCount").textContent=tools.tools.length+" tools";$("apiPulse").style.background="var(--green)";$("apiState").textContent="Local core connected";state.tools=tools.tools}catch(e){$("apiState").textContent="Local core unavailable";$("apiPulse").style.background="var(--red)"}}
function formatGiB(bytes){return bytes!==null&&bytes!==undefined&&Number.isFinite(Number(bytes))?(Number(bytes)/1073741824).toFixed(1)+" GiB":"—"}
function formatRate(value){return value!==null&&value!==undefined&&Number.isFinite(Number(value))?Number(value).toFixed(2)+" tok/s":"—"}
function setMeter(valueId,barId,value,formatter){const el=$(valueId),bar=$(barId);if(value===null||value===undefined||!Number.isFinite(Number(value))){el.textContent="—";bar.style.width="0%";return}const n=Math.max(0,Math.min(100,Number(value)));el.textContent=formatter?formatter(n):n.toFixed(0)+"%";bar.style.width=n+"%"}
async function refreshAgentMonitor(){if(state.monitorBusy||state.view!=="agent")return;state.monitorBusy=true;try{
 const d=await api("/api/runtime/live"),r=d.runtime||{},res=d.resources||{},activity=d.activity||{},caps=d.capabilities||{},proc=r.process||res.runtime_process||{},throughput=d.throughput||{};
 const healthy=r.health==="ready"&&r.running,processing=activity.state==="processing";
 const status=$("monitorStatus");const loading=!!r.running&&!healthy;status.textContent=loading?"در حال بارگذاری":(healthy?(processing?"در حال پردازش":"آماده"):"آفلاین");status.className="monitor-state "+(loading||processing?"busy":(healthy?"online":"offline"));
 $("monitorModel").textContent=r.model_name||"مدلی شناسایی نشد";$("monitorHealth").textContent=String(r.health||"unknown");$("monitorContext").textContent=r.context_size?Number(r.context_size).toLocaleString("fa-IR")+" tokens":"—";$("monitorPid").textContent=r.pid??"—";
 const seconds=Number(r.uptime_seconds||0);$("monitorUptime").textContent=seconds?Math.floor(seconds/3600)+"h "+Math.floor(seconds%3600/60)+"m":"—";
 const track=$("monitorProgressBar").parentElement,bar=$("monitorProgressBar");
 track.classList.remove("indeterminate");bar.style.width="0%";
 if(loading){$("monitorActivityLabel").textContent="بارگذاری مدل";$("monitorProgressText").textContent="در حال آماده‌سازی";track.classList.add("indeterminate");bar.style.width="32%";$("monitorActivityDetail").textContent="فرایند مدل اجرا شده اما هنوز آماده پاسخ‌گویی نیست. این Backend درصد واقعی بارگذاری وزن‌ها را گزارش نمی‌کند."}
 else if(processing&&activity.phase==="prompt"&&activity.prompt_progress_percent!==null){$("monitorActivityLabel").textContent="ارزیابی ورودی";$("monitorProgressText").textContent=Number(activity.prompt_progress_percent).toLocaleString("fa-IR")+"٪";bar.style.width=Math.max(0,Math.min(100,Number(activity.prompt_progress_percent)))+"%";$("monitorActivityDetail").textContent=Number(activity.prompt_tokens_processed||0).toLocaleString("fa-IR")+" از "+Number(activity.prompt_tokens||0).toLocaleString("fa-IR")+" توکن ورودی پردازش شده است."}
 else if(processing){$("monitorActivityLabel").textContent="تولید پاسخ";$("monitorProgressText").textContent=Number(activity.generation_tokens||0).toLocaleString("fa-IR")+" توکن";track.classList.add("indeterminate");bar.style.width="32%";$("monitorActivityDetail").textContent=activity.generation_target?"هدف تولید: "+Number(activity.generation_target).toLocaleString("fa-IR")+" توکن":"تولید پاسخ سقف از پیش تعیین‌شده ندارد؛ درصد تکمیل قابل محاسبه نیست."}
 else if(state.busy){$("monitorActivityLabel").textContent="ارسال به Runtime";$("monitorProgressText").textContent="در انتظار";track.classList.add("indeterminate");bar.style.width="32%";$("monitorActivityDetail").textContent="درخواست ثبت شده؛ هنوز فعالیتی از Slot گزارش نشده است."}
 else{$("monitorActivityLabel").textContent="وضعیت Slot";$("monitorProgressText").textContent=activity.state==="unsupported"?"غیرفعال":"آماده";$("monitorActivityDetail").textContent=activity.state==="unsupported"?"این سرور endpoint مربوط به Slot را ارائه نمی‌کند.":"در حال حاضر درخواستی در حال پردازش نیست."}
 $("monitorTokens").textContent=Number(activity.generation_tokens||0).toLocaleString("fa-IR");
 setMeter("monitorCpu","monitorCpuBar",res.cpu_percent);
 setMeter("monitorRam","monitorRamBar",res.ram_used_percent,x=>x.toFixed(1)+"%");
 $("monitorRamFree").textContent=res.ram_available_bytes!==null&&res.ram_available_bytes!==undefined?formatGiB(res.ram_available_bytes):"?";
 const swapPercent=Number(res.swap_total_bytes)>0?Number(res.swap_used_bytes||0)*100/Number(res.swap_total_bytes):null;setMeter("monitorSwap","monitorSwapBar",swapPercent, x=>x.toFixed(1)+"%");
 $("monitorProcessRam").textContent=proc.rss_bytes?formatGiB(proc.rss_bytes):"—";$("monitorProcessCpu").textContent=proc.cpu_percent!==null&&proc.cpu_percent!==undefined&&Number.isFinite(Number(proc.cpu_percent))?Number(proc.cpu_percent).toFixed(1)+"%":"—";
 $("monitorPromptSpeed").textContent=formatRate(throughput.last_prompt_tokens_per_second);$("monitorGenerationSpeed").textContent=formatRate(throughput.last_generation_tokens_per_second);
 const disk=(res.disks||[]).find(x=>String(x.mount||"").toLowerCase().startsWith(String(r.model_volume||"").toLowerCase()))||(res.disks||[])[0];$("monitorDiskFree").textContent=disk?formatGiB(disk.free_bytes)+" آزاد ("+disk.mount+")":"—";
 const gpu=$("monitorGpu");gpu.replaceChildren();const devices=caps.gpu_devices||[];
 const totalGpuMiB=devices.reduce((sum,d)=>sum+Number(d.memory_total_mib||0),0);const freeGpuMiB=devices.reduce((sum,d)=>sum+Number(d.memory_free_mib||0),0);const gpuUsedPercent=totalGpuMiB>0?Math.max(0,Math.min(100,(totalGpuMiB-freeGpuMiB)*100/totalGpuMiB)):null;setMeter("monitorGpuMemory","monitorGpuMemoryBar",gpuUsedPercent,x=>x.toFixed(1)+"%");$("monitorGpuMemory").textContent=totalGpuMiB>0?Math.round(totalGpuMiB-freeGpuMiB).toLocaleString("fa-IR")+" / "+Math.round(totalGpuMiB).toLocaleString("fa-IR")+" MiB ? "+gpuUsedPercent.toFixed(1)+"%":"?";
 if(devices.length){devices.forEach(device=>{const line=document.createElement("div");line.className="monitor-note";line.textContent=String(device.name||device.id||"GPU")+" · "+(device.memory_free_mib!==undefined?Number(device.memory_free_mib).toLocaleString("fa-IR")+" / "+Number(device.memory_total_mib||0).toLocaleString("fa-IR")+" MiB آزاد":"حافظه گزارش نشده");gpu.append(line)})}else{const line=document.createElement("div");line.className="monitor-note";line.textContent="اطلاعات دستگاه GPU از llama.cpp در دسترس نیست.";gpu.append(line)}
 const note=document.createElement("div");note.className="monitor-note";note.textContent=caps.gpu_utilization_available?"درصد بار GPU از Backend گزارش می‌شود.":"درصد استفاده زنده GPU در این اجرای llama.cpp ارائه نمی‌شود؛ عددی حدس زده نشده است.";gpu.append(note);
 const effort=$("chatEffort"),allowed=new Set(caps.reasoning_efforts||[]);for(const option of effort.options){option.disabled=option.value!=="default"&&!allowed.has(option.value)}
 effort.disabled=!caps.reasoning_effort_available;effort.title=caps.reasoning_effort_available?"Effort از Chat Template مدل فعال خوانده شده است.":"این Runtime قابلیت Effort را اعلام نکرده است.";
 $("monitorUpdated").textContent="آخرین به‌روزرسانی: "+new Date(Number(d.generated_at||Date.now()/1000)*1000).toLocaleTimeString();
 }catch(e){$("monitorStatus").textContent="داده در دسترس نیست";$("monitorStatus").className="monitor-state offline";$("monitorActivityDetail").textContent=e.message||"ارتباط با مانیتور Runtime ناموفق بود."}finally{state.monitorBusy=false}}

function runtimeParameters(){
 return {server_path:$("llamaPath").value,context_size:+$("ctxSize").value,parallel:+$("parallel").value,
  gpu_layers:$("gpuFit").checked?"auto":+$("gpuLayers").value,gpu_layer_mode:$("gpuFit").checked?"auto":"manual",
  device:$("gpuDevice").value||"",fit:$("gpuFit").checked,fit_target_mib:768,
  threads:+$("threads").value,threads_batch:+$("threadsBatch").value,batch_size:+$("batchSize").value,ubatch_size:+$("ubatchSize").value,n_predict:+$("nPredict").value,
  cpu_moe:$("cpuMoe").checked,lazy_mode:$("lazyMode").checked?"on":"off",moe_cache_mib:+$("moeCache").value,moe_cache_fit:$("moeCacheFit").checked,flash_attention:$("flashAttention").value,
  cache_type_k:$("cacheTypeK").value,cache_type_v:$("cacheTypeV").value,offload_kv_cache:$("kvOffload").checked};
}
function bytesGiB(n){return n!==null&&n!==undefined?(Number(n)/1073741824).toFixed(1)+" GiB":"—"}
function updateLayerControl(){
 const n=Number(state.selectedModel?.layers||0),slider=$("gpuLayers");slider.max=String(Math.max(1,n));
 if(Number(slider.value)>n)slider.value=String(n);
 slider.disabled=$("gpuFit").checked||!n;
 $("gpuLayersValue").textContent=$("gpuFit").checked?"Auto":slider.value+" / "+(n||"?");
 $("gpuLayersHelp").textContent=n?("Model reports "+n+" layers; layer memory is uneven. Manual count is approximate."):"Layer metadata unavailable.";
}
async function loadHardware(force=false){
 try{
  let d;
  try{d=await api("/api/runtime/hardware"+(force?"?refresh=true":""));}
  catch(primaryError){
   const live=await api("/api/runtime/live"),r=live.resources||{},caps=live.capabilities||{};
   const modelPath=String(state.selectedModel?.path||state.config?.runtime?.model_path||"").toLowerCase();
   const disk=(r.disks||[]).find(x=>modelPath.startsWith(String(x.mount||"").toLowerCase()))||null;
   const gpu=(r.gpu_devices||[]).length?r.gpu_devices:(caps.gpu_devices||[]);
   d={cpu_name:(r.cpu_physical||"?")+"-core host CPU",cpu_physical:r.cpu_physical,cpu_logical:r.cpu_logical,
      ram_total_bytes:r.ram_total_bytes,ram_available_bytes:r.ram_available_bytes,ram_used_percent:r.ram_used_percent,
      gpu_devices:gpu,disks:r.disks||[],model_disk:disk,hardware_source:"legacy /api/runtime/live compatibility fallback",
      gpu_discovery_error:gpu.length?null:"GPU details unavailable from the current backend"};
  }
  state.hardware=d;
  const logicalThreads=Number(d.cpu_logical||0);
  if(logicalThreads>0){
   $("threads").max=String(logicalThreads);$("threadsBatch").max=String(logicalThreads);
   if(Number($("threads").value)>logicalThreads)$("threads").value=String(logicalThreads);
   if(Number($("threadsBatch").value)>logicalThreads)$("threadsBatch").value=String(logicalThreads);
   $("threadsHelp").textContent="Detected "+logicalThreads+" logical threads ("+Number(d.cpu_physical||0)+" physical cores); maximum is enforced.";
  }
  const g=d.gpu_devices||[];$("gpuDevice").replaceChildren();
  const first=document.createElement("option");first.value="";first.textContent=g.length?"Backend default":"No GPU detected";$("gpuDevice").append(first);
  g.forEach(x=>{const o=document.createElement("option");o.value=x.id;o.textContent=x.name+" · "+x.memory_total_mib+" MiB";$("gpuDevice").append(o)});
  if(state.config?.runtime?.device)$("gpuDevice").value=state.config.runtime.device;
  $("hardwareCpu").textContent=d.cpu_name||"Unavailable";
  $("hardwareCpuDetail").textContent=(d.cpu_physical||"?")+" physical cores · "+(d.cpu_logical||"?")+" logical threads";
  $("hardwareRam").textContent=bytesGiB(d.ram_total_bytes);
  $("hardwareRamDetail").textContent=bytesGiB(d.ram_available_bytes)+" free · "+Number(d.ram_used_percent||0).toFixed(1)+"% used";
  $("hardwareGpu").textContent=g[0]?.name||"Not detected";
  $("hardwareGpuDetail").textContent=g.length
   ?((g[0].memory_free_source==="Windows GPU Adapter Memory performance counter"
       ?g[0].memory_used_mib+" / "+g[0].memory_total_mib+" MiB in use · "+g[0].memory_free_mib+" MiB truly free"
       :g[0].memory_free_mib+" / "+g[0].memory_total_mib+" MiB backend-reported free · live total unavailable")
      +(g[0].qwen_dedicated_used_mib!==undefined?" · Qwen process "+g[0].qwen_dedicated_used_mib+" MiB":""))
   :(d.gpu_discovery_error||"Backend inventory unavailable");
  const disk=d.model_disk;$("hardwareDisk").textContent=disk?(disk.kind+" · "+disk.mount):"Not mapped";
  $("hardwareDiskDetail").textContent=disk?bytesGiB(disk.free_bytes)+" free of "+bytesGiB(disk.total_bytes):"Select a model";
  $("hardwareSource").textContent="Host source: "+(d.hardware_source||"fallback")+". VRAM source: "+(g[0]?.memory_free_source||"backend probe")+"; compute utilization is a separate metric.";
  updateLayerControl();
 }catch(e){$("hardwareSource").textContent=e.message}
}
async function loadRuntimeAccess(){
 try{
  let d;
  try{d=await api("/api/runtime/access");}
  catch(primaryError){
   const live=await api("/api/runtime/live"),rt=state.config?.runtime||{},liveRt=live.runtime||{};
   const modelPath=String(rt.model_path||liveRt.model_name||"local-model");
   d={running:!!liveRt.running,health:liveRt.health,pid:liveRt.pid,base_url:rt.base_url||"http://127.0.0.1:1235/v1",
      model_id:modelPath,model_name:modelPath.split(/[\\/]/).pop(),context_size:liveRt.context_size||rt.context_size||65536,
      output_limit_requested:rt.n_predict||16384,output_limit_effective:null,authentication:"Bearer API key required",
      browser_independent:true,legacy_backend:true,
      note:"Compatible fallback is active. The current control plane does not expose the secure key-reveal endpoint yet; the local model API remains a separate process."};
  }
  state.runtimeAccess=d;
  $("apiBaseUrl").textContent=d.base_url||"—";$("apiModelId").textContent=d.model_id||"—";
  $("apiAuthState").textContent=d.authentication||"—";
  $("apiLimits").textContent=Number(d.context_size||0).toLocaleString()+" context · "+(Number(d.output_limit_requested)===-1?"Unlimited output":Number(d.output_limit_requested||0).toLocaleString()+" max output");
  $("apiAccessStatus").textContent=d.running&&d.health==="ready"?"API READY":"API OFFLINE";
  $("apiAccessStatus").classList.toggle("online",!!(d.running&&d.health==="ready"));
  $("apiAccessNote").textContent=(d.note||"")+(d.output_limit_effective===-1?" Server default is unlimited (-1); generation ends when the model stops or the available context is exhausted.":"");
 }catch(e){$("apiAccessStatus").textContent="UNAVAILABLE";$("apiAccessNote").textContent=e.message}
}
async function updatePlacement(){
 if(!state.selectedModel)return;
 try{
  const params=runtimeParameters();
  const d=await api("/api/models/estimate",{method:"POST",body:JSON.stringify({model_path:state.selectedModel.path,parameters:params})});
  const p=d.placement||{},g=p.gpu||{},c=p.cpu_ram||{},s=p.storage||{},e=d.estimate||{};
  if(Number(d.metadata?.layers)>0){state.selectedModel.layers=Number(d.metadata.layers);updateLayerControl()}
  const layerCount=Number(d.metadata?.layers||0),configured=params.gpu_layers;
  $("placeGpuLayers").textContent=String(configured).toLowerCase()==="auto"?"Auto Fit (backend decides)":String(configured)+" / "+(layerCount||"?")+" configured"+(params.cpu_moe?" · MoE experts on CPU":"");
  $("placeGpuMemory").textContent=(g.free_vram_now_gib!==null&&g.free_vram_now_gib!==undefined?g.free_vram_now_gib.toFixed(2)+" GiB free now":"Live free VRAM unavailable")+(g.current_model_vram_gib>0?" · current Qwen "+g.current_model_vram_gib.toFixed(2)+" GiB":"")+(g.free_vram_gib!==null&&g.free_vram_gib!==undefined?" · after unload ~"+g.free_vram_gib.toFixed(2)+" GiB":"");
  $("placeCpuRam").textContent=(c.ram_available_gib!==undefined?c.ram_available_gib.toFixed(1)+" GiB RAM free":"RAM unavailable")+(params.cpu_moe?" · MoE expert weights CPU/mmap":"")+(c.runtime_process_rss_gib!==null&&c.runtime_process_rss_gib!==undefined?" · runtime RSS "+c.runtime_process_rss_gib.toFixed(1)+" GiB":"");
  $("placeCpuDetail").textContent=(c.cpu_name||"CPU")+" · "+(c.physical_cores||"?")+" cores"+(c.runtime_process_rss_gib!==null&&c.runtime_process_rss_gib!==undefined?" · "+c.runtime_process_rss_gib+" GiB runtime RSS":"")+(c.cpu_moe_enabled?" · CPU MoE cache "+c.moe_cache_mib+" MiB":"");
  $("placeStorage").textContent=(s.model_file_gib||d.model_size_gib||"?")+" GiB model";
  $("placeStorageDetail").textContent=(s.drive?.kind||"file-backed")+" · "+(s.drive?.mount||"unknown drive")+(s.drive?.free_bytes!==undefined?" · "+bytesGiB(s.drive.free_bytes)+" free":"");
  const kvGiB=Number(e.kv_cache_total_gib||0),ramFree=Number(c.ram_available_gib||0),ramAfterKv=ramFree-(params.offload_kv_cache?0:kvGiB);
  const reserveGiB=2;
  if(!params.offload_kv_cache&&kvGiB>0){
   $("kv256Warning").textContent="KV cache in RAM: about "+kvGiB.toFixed(2)+" GiB. Current free RAM: "+ramFree.toFixed(2)+" GiB; estimated remainder: "+ramAfterKv.toFixed(2)+" GiB. "+(ramAfterKv<reserveGiB?"WARNING: below the 2 GiB safety reserve. Free more RAM before loading.":"RAM reserve currently looks acceptable; monitor during model startup.");
  }else{
   $("kv256Warning").textContent="KV cache is configured for GPU offload. The planner subtracts the estimated cache from the GPU budget; actual fit is decided by llama.cpp.";
  }
  $("placementWarning").textContent=(params.cpu_moe?"MoE expert weights remain CPU-side; GPU layer count does not include a uniform share of all expert weights. ":"")+"Layer-average estimates are not tensor-accurate. Auto Fit and startup logs determine actual placement. mmap uses SSD-backed model files with OS-managed RAM page residency; SSD is not a separate tensor-memory pool.";
 }catch(e){$("placementWarning").textContent=e.message}
}
async function loadModels(){
 try{
  const cfg=await api("/api/config");state.config=cfg;const rt=cfg.runtime||{};
  $("llamaPath").value=rt.server_path||"";$("ctxSize").value=rt.context_size||65536;$("parallel").value=rt.parallel||1;
  $("gpuFit").checked=String(rt.gpu_layers).toLowerCase()==="auto"||rt.gpu_layer_mode==="auto"||!!rt.fit;
  $("gpuLayers").value=Number(rt.gpu_layers)||0;$("threads").value=rt.threads??16;$("threadsBatch").value=rt.threads_batch??rt.threads??16;$("batchSize").value=rt.batch_size||512;
  $("ubatchSize").value=rt.ubatch_size||128;$("nPredict").value=rt.n_predict??-1;$("cpuMoe").checked=!!rt.cpu_moe;
  $("lazyMode").checked=rt.lazy_mode!=="off"&&rt.lazy_mode!==false;$("moeCache").value=rt.moe_cache_mib??512;
  $("flashAttention").value=rt.flash_attention||"auto";$("cacheTypeK").value=rt.cache_type_k||"f16";$("cacheTypeV").value=rt.cache_type_v||"f16";
  $("kvOffload").checked=rt.offload_kv_cache!==false;$("moeCacheFit").checked=!!rt.moe_cache_fit;$("moeCache").disabled=$("moeCacheFit").checked;
  const [status,models]=await Promise.all([api("/api/models/status"),api("/api/models")]);
  $("modelStatusTag").textContent=status.health==="ready"?"RUNTIME READY":"RUNTIME OFFLINE";
  $("runtimeHealth").textContent=String(status.health||"unknown").toUpperCase();$("runtimeHealth").classList.toggle("online",status.health==="ready");
  renderModels(models.models);await Promise.all([loadHardware(),loadRuntimeAccess()]);updateLayerControl();updatePlacement();
 }catch(e){toast(e.message,"error")}
}

function renderModels(models){
 state.models=models;state.selectedModel=null;$("modelList").innerHTML="";
 if(!models.length){$("modelList").innerHTML='<div class="empty-state">No GGUF models detected. Scan a model directory.</div>';$("loadModel").disabled=true;return}
 models.forEach((m,i)=>{
  const row=document.createElement("div");row.className="model-item";row.dataset.index=i;
  row.innerHTML='<div class="item-glyph">◈</div><div class="item-main"><b></b><small></small></div><button class="item-action">Select</button>';
  row.querySelector("b").textContent=m.name;row.querySelector("small").textContent=m.format+" · "+(m.size_gb??(m.size_bytes/1073741824).toFixed(2))+" GB · "+(m.layers??"?")+" layers";
  row.querySelector("button").onclick=()=>{document.querySelectorAll(".model-item").forEach(x=>{x.classList.remove("selected");x.dataset.selected="false"});
   row.classList.add("selected");row.dataset.selected="true";state.selectedModel=m;$("loadModel").disabled=false;updateLayerControl();loadHardware();updatePlacement()};
  $("modelList").append(row);if(i===0)row.querySelector("button").click();
 });
}
$("scanModels").onclick=async()=>{const root=$("scanRoot").value.trim();if(!root)return toast("Enter a model folder path.","error");$("scanModels").disabled=true;$("scanModels").textContent="Scanning…";try{const res=await api("/api/models/scan",{method:"POST",body:JSON.stringify({root})});renderModels(res.models);toast("Found "+res.count+" GGUF model(s).","success")}catch(e){toast(e.message,"error")}finally{$("scanModels").disabled=false;$("scanModels").textContent="Scan"}};

$("loadModel").onclick=async()=>{
 const chosen=document.querySelector(".model-item[data-selected='true']");if(!chosen)return;
 const model=state.models[Number(chosen.dataset.index)],parameters=runtimeParameters();
 $("loadModel").disabled=true;$("loadModel").textContent="Loading model…";
 try{const result=await api("/api/models/load",{method:"POST",body:JSON.stringify({model_path:model.path,parameters})});
  toast("Runtime ready · PID "+result.pid,"success");await refreshOverview();await loadModels()}
 catch(e){toast(e.message,"error")}
 finally{$("loadModel").disabled=false;$("loadModel").textContent="▶ Load selected model"}
};
$("gpuFit").addEventListener("change",()=>{updateLayerControl();updatePlacement()});
$("gpuLayers").addEventListener("input",updateLayerControl);
["gpuLayers","gpuDevice","ctxSize","parallel","threads","threadsBatch","batchSize","ubatchSize","nPredict","cpuMoe","lazyMode","moeCache","flashAttention","cacheTypeK","cacheTypeV","kvOffload","moeCacheFit"].forEach(id=>$(id).addEventListener("change",updatePlacement));
$("moeCacheFit").addEventListener("change",()=>{$("moeCache").disabled=$("moeCacheFit").checked});
$("apply256kPreset").onclick=()=>{
 $("ctxSize").value="262144";$("nPredict").value="-1";$("parallel").value="1";
 $("gpuFit").checked=true;$("cpuMoe").checked=true;$("lazyMode").checked=true;
 $("cacheTypeK").value="q4_0";$("cacheTypeV").value="q4_0";$("kvOffload").checked=false;
 $("moeCacheFit").checked=true;$("moeCache").disabled=true;
 updateLayerControl();updatePlacement();
 toast("256K profile applied to the form only. Load is not started; review the RAM headroom warning first.","warning");
};
$("refreshHardware").onclick=()=>loadHardware(true);
$("copyApiBase").onclick=async()=>{try{await navigator.clipboard.writeText(state.runtimeAccess?.base_url||$("apiBaseUrl").textContent);toast("API URL copied.","success")}catch(e){toast(e.message,"error")}};
$("copyOpenCodeConfig").onclick=async()=>{try{
 const d=state.runtimeAccess||await api("/api/runtime/access");if(!d.running||d.health!=="ready")throw new Error("Local model API is not ready.");
 const config={"$schema":"https://opencode.ai/config.json","model":"mna-local/qwen-local","providers":{"mna-local":{
  "name":"MNA Studio Local","package":"@opencode/ai/providers/openai-compatible",
  "env":["MNA_LOCAL_API_KEY"],"settings":{"baseURL":d.base_url},
  "models":{"qwen-local":{"name":d.model_name||"Local Qwen","modelID":d.model_id,
   "limit":{"context":d.context_size||65536,"output":Number(d.output_limit_requested)>0?d.output_limit_requested:(d.context_size||65536)},
   "capabilities":{"input":["text"],"output":["text"]}}}
 }}};
 await navigator.clipboard.writeText(JSON.stringify(config,null,2));toast("OpenCode config copied; set MNA_LOCAL_API_KEY in the launch shell.","success");
 }catch(e){toast(e.message,"error")}};
async function revealApiKey(){const d=await api("/api/runtime/access/reveal",{method:"POST",body:JSON.stringify({reveal:true})});if(!d.api_key)throw new Error("API key not returned.");return d.api_key}
$("copyApiKey").onclick=async()=>{try{if(state.runtimeAccess?.legacy_backend)throw new Error("Secure key reveal needs the MNA control plane to be restarted safely. Use the local launcher command instead.");await navigator.clipboard.writeText(await revealApiKey());toast("API key copied to clipboard.","success")}catch(e){toast(e.message,"error")}};
$("copyOpenCodeCommand").onclick=async()=>{try{await navigator.clipboard.writeText("& 'E:\\AI-Research\\Harnes-Agentic\\tools\\start-opencode-local.ps1'");toast("Local OpenCode launcher command copied. It reads the API key locally and does not print it.","success")}catch(e){toast(e.message,"error")}};
$("unloadModel").onclick=async()=>{try{await api("/api/models/unload",{method:"POST"});toast("Runtime stopped.");await refreshOverview();await loadModels()}catch(e){toast(e.message,"error")}};
$("connectRuntime").onclick=async()=>{try{await api("/api/runtime/connect",{method:"POST",body:JSON.stringify({base_url:$("externalUrl").value,model_name:$("externalModel").value,api_key:$("externalKey").value})});toast("Local endpoint configured.","success");await refreshOverview()}catch(e){toast(e.message,"error")}};
async function loadMcp(){try{const [servers,tools,cfg]=await Promise.all([api("/api/mcp/servers"),api("/api/mcp/tools"),api("/api/config")]);state.config=cfg;renderMcp(servers.servers);$("mcpCount").textContent=servers.servers.length;$("permRead").checked=false;$("permWrite").checked=cfg.permissions.require_approval_for_write;$("permTerminal").checked=cfg.permissions.require_approval_for_terminal;$("permNetwork").checked=cfg.permissions.allow_network_tools;$("chatToolCount").textContent=tools.tools.length+" tools"}catch(e){toast(e.message,"error")}}
function renderMcp(servers){$("mcpList").innerHTML="";if(!servers.length){$("mcpList").innerHTML='<div class="empty-state">No MCP servers configured. Add one here or import an existing MCP configuration.</div>';return}servers.forEach(s=>{const row=document.createElement("div");row.className="mcp-item";const left=document.createElement("div");left.className="item-glyph";left.textContent="⌘";const main=document.createElement("div");main.className="item-main";const b=document.createElement("b");b.textContent=s.name;const small=document.createElement("small");small.textContent=s.command+" "+(s.args||[]).join(" ");const badge=document.createElement("span");badge.className="mcp-state "+(s.state==="connected"?"connected":"");badge.textContent=s.state+" · "+s.tool_count+" tools";main.append(b,small,badge);if(s.error){const err=document.createElement("small");err.textContent=s.error;err.style.color="#ef929c";main.append(err)}const actions=document.createElement("div");actions.className="mcp-actions";const btn=document.createElement("button");btn.className="item-action";btn.textContent=s.state==="connected"?"Disconnect":"Connect";btn.onclick=()=>mcpAction(s.name,s.state!=="connected");const del=document.createElement("button");del.className="item-action";del.textContent="Remove";del.onclick=()=>deleteMcp(s.name);actions.append(btn,del);row.append(left,main,actions);$("mcpList").append(row)})}
async function mcpAction(name,connect){try{await api("/api/mcp/servers/"+encodeURIComponent(name)+"/"+(connect?"connect":"disconnect"),{method:"POST"});toast(connect?"MCP server connected.":"MCP server disconnected.","success");await loadMcp();await refreshOverview()}catch(e){toast(e.message,"error");await loadMcp()}}
async function deleteMcp(name){if(!confirm("Remove MCP server "+name+" from configuration?"))return;try{await api("/api/mcp/servers/"+encodeURIComponent(name),{method:"DELETE"});await loadMcp();toast("Server removed.")}catch(e){toast(e.message,"error")}}
$("mcpForm").onsubmit=async e=>{e.preventDefault();try{const row={name:$("mcpName").value.trim(),command:$("mcpCommand").value.trim(),args:JSON.parse($("mcpArgs").value||"[]"),cwd:$("mcpCwd").value||null,env:JSON.parse($("mcpEnv").value||"{}"),category:$("mcpCategory").value,enabled:true,auto_start:$("mcpAuto").checked,approval_mode:"ask"};await api("/api/mcp/servers",{method:"POST",body:JSON.stringify(row)});e.target.reset();$("mcpArgs").value="[]";$("mcpEnv").value="{}";toast("MCP server saved.","success");await loadMcp()}catch(err){toast("Invalid MCP configuration: "+err.message,"error")}};
$("importMcp").onclick=async()=>{const path=prompt("Absolute path to an MCP JSON config file:", "E:\\AI-Research\\llama-mcp.json");if(!path)return;try{const r=await api("/api/mcp/import",{method:"POST",body:JSON.stringify({path})});toast("Imported "+r.imported+" MCP server definitions.","success");await loadMcp()}catch(e){toast(e.message,"error")}};
$("savePermissions").onclick=async()=>{try{const cfg=await api("/api/config");cfg.permissions={...cfg.permissions,auto_approve_read_only:false,require_approval_for_write:$("permWrite").checked,require_approval_for_terminal:$("permTerminal").checked,allow_network_tools:$("permNetwork").checked};await api("/api/config",{method:"PUT",body:JSON.stringify({config:cfg})});toast("Execution policy saved.","success")}catch(e){toast(e.message,"error")}};
async function loadFiles(){try{const d=await api("/api/workspace");$("fileRoot").textContent=d.root;$("workspacePath").textContent=d.root;$("fileList").innerHTML="";if(!d.items.length){$("fileList").innerHTML='<div class="empty-state">This workspace is empty.</div>';return}d.items.forEach(f=>{const row=document.createElement("div");row.className="file-item";const glyph=document.createElement("div");glyph.className="item-glyph";glyph.textContent=f.type==="directory"?"▰":"▤";const main=document.createElement("div");main.className="item-main";const b=document.createElement("b");b.textContent=f.name;const sm=document.createElement("small");sm.textContent=f.type+(f.size!==null?" · "+(f.size/1024).toFixed(1)+" KB":"");main.append(b,sm);row.append(glyph,main);$("fileList").append(row)})}catch(e){toast(e.message,"error")}}
$("refreshFiles").onclick=loadFiles;
async function loadSettings(){try{const cfg=await api("/api/config");state.config=cfg;$("brandName").value=cfg.brand;$("productName").value=cfg.product_name;$("workspaceInput").value=cfg.workspace;$("modelRoots").value=(cfg.model_roots||[]).join("\n")}catch(e){toast(e.message,"error")}}
$("saveSettings").onclick=async()=>{try{const cfg=await api("/api/config");cfg.brand=$("brandName").value;cfg.product_name=$("productName").value;cfg.workspace=$("workspaceInput").value;cfg.model_roots=$("modelRoots").value.split(/\r?\n/).map(x=>x.trim()).filter(Boolean);await api("/api/config",{method:"PUT",body:JSON.stringify({config:cfg})});toast("Settings saved.","success");await refreshOverview()}catch(e){toast(e.message,"error")}};
async function loadSessions(){try{const d=await api("/api/sessions");$("sessionCount").textContent=d.sessions.length;$("sessionList").innerHTML="";d.sessions.forEach(s=>{const b=document.createElement("button");b.className="session-item"+(s.id===state.sessionId?" active":"");b.textContent=s.title;b.dir=textDirection(s.title);b.onclick=()=>openSession(s.id);$("sessionList").append(b)});if(!state.sessionId){if(d.sessions.length)await openSession(d.sessions[0].id);else await newSession()}}catch(e){toast(e.message,"error")}}
async function newSession(){try{const s=await api("/api/sessions",{method:"POST",body:JSON.stringify({title:"New session"})});state.sessionId=s.id;state.session=s;state.safeAutoApproval=false;updateSafeApprovalToggle();renderChat();await loadSessions()}catch(e){toast(e.message,"error")}}
async function openSession(id){try{state.session=await api("/api/sessions/"+id);state.sessionId=id;renderChat();await refreshSessionApprovalMode(id);document.querySelectorAll(".session-item").forEach(x=>x.classList.toggle("active",x.textContent===state.session.title))}catch(e){toast(e.message,"error")}}
function renderChat(){const s=state.session;if(!s)return;$("chatTitle").textContent=s.title;applyDirection($("chatTitle"),s.title);$("messages").innerHTML="";if(!s.messages.length){$("messages").innerHTML='<div class="empty-chat"><div class="empty-orb">✳</div><h2>What are we building today?</h2><p>Ask your model to inspect a codebase, plan a change, or use a connected MCP tool.</p><div class="suggestions"><button data-prompt="Inspect the current workspace and summarize its structure.">Inspect workspace</button><button data-prompt="Explain which MCP tools are currently connected.">Review connected tools</button><button data-prompt="Help me plan a reliable local agent workflow.">Plan an agent workflow</button></div></div>'}else{s.messages.forEach(m=>{if(m.role==="tool")return;if(m.role==="assistant"&&m.tool_calls){m.tool_calls.forEach(call=>addMessage("assistant","Requesting tool: "+call.function.name+"\n"+call.function.arguments));return}addMessage(m.role,m.content||"")})}}
function textDirection(text){const first=String(text||"").match(/[A-Za-z\u0590-\u08FF]/);return first&&/[\u0590-\u08FF]/.test(first[0])?"rtl":"ltr"}
function applyDirection(element,text){const direction=textDirection(text);element.dir=direction;element.classList.toggle("rtl",direction==="rtl");return direction}
function addMessage(role,text){const wrap=document.createElement("div");wrap.className="message "+(role==="user"?"user":"assistant");const avatar=document.createElement("div");avatar.className="message-avatar";avatar.textContent=role==="user"?"F":"✳";const body=document.createElement("div");body.className="message-body";const name=document.createElement("div");name.className="message-role";name.textContent=role==="user"?"YOU":"MNA AGENT";const content=document.createElement("div");content.className="message-content";content.textContent=text;const direction=applyDirection(content,text);if(direction==="rtl")wrap.classList.add("rtl");body.append(name,content);wrap.append(avatar,body);$("messages").append(wrap);$("messages").scrollTop=$("messages").scrollHeight;return {wrap,content}}
function createActivityCard(label){const card=document.createElement("div");card.className="agent-activity";const dot=document.createElement("span");dot.className="activity-dot";const text=document.createElement("span");text.className="activity-text";text.textContent=label;const details=document.createElement("details");details.className="agent-audit-details";details.open=true;const heading=document.createElement("summary");heading.textContent="گزارش شفاف مراحل و اقدامات ایجنت";const audit=document.createElement("ol");audit.className="agent-audit-list";details.append(heading,audit);card.append(dot,text,details);$("messages").append(card);$("messages").scrollTop=$("messages").scrollHeight;return {element:card,text,audit}}
function appendAudit(ctx,title,detail=""){if(!ctx.activity?.audit)return;const row=document.createElement("li");const time=document.createElement("time");time.textContent=new Date().toLocaleTimeString();const label=document.createElement("b");label.textContent=title;row.append(time,label);if(detail){const pre=document.createElement("pre");pre.textContent=detail;row.append(pre)}ctx.activity.audit.append(row);while(ctx.activity.audit.children.length>80)ctx.activity.audit.firstElementChild.remove();$("messages").scrollTop=$("messages").scrollHeight}
function updateActivity(ctx,label,done=false){if(!ctx.activity)return;ctx.activity.text.textContent=label;ctx.activity.element.classList.toggle("done",done);ctx.activity.element.classList.toggle("failed",label.startsWith("خطا")||label.startsWith("Error"));if(ctx.activity.lastAuditLabel!==label){appendAudit(ctx,label);ctx.activity.lastAuditLabel=label}}
function addToolProposal(payload){const details=document.createElement("details");details.className="tool-trace";const summary=document.createElement("summary");summary.textContent="درخواست ابزار · "+String(payload.tool||"tool")+" · قبل از اجرا";const pre=document.createElement("pre");pre.textContent=JSON.stringify(payload.arguments||{},null,2);details.append(summary,pre);$("messages").append(details);$("messages").scrollTop=$("messages").scrollHeight}
function addToolTrace(payload,failed=false){const details=document.createElement("details");details.className="tool-trace"+(failed?" failed":"");const summary=document.createElement("summary");summary.textContent=(failed?"اجرای ابزار ناموفق":"خروجی ابزار دریافت شد")+" · "+String(payload.tool||"tool");const pre=document.createElement("pre");pre.textContent=String(payload.preview||"جزئیات خروجی موجود نیست");details.append(summary,pre);$("messages").append(details);$("messages").scrollTop=$("messages").scrollHeight}
function handleAgentEvent(event,ctx){const p=event.payload||{};switch(event.type){case "turn.accepted":updateActivity(ctx,"درخواست ثبت شد؛ در حال آماده‌سازی");break;case "model.request_started":updateActivity(ctx,"در حال ارسال درخواست به "+String(p.model||"مدل محلی")+" · تلاش استدلالی: "+String(p.effort||"پیش‌فرض"));break;case "model.reasoning":updateActivity(ctx,p.summary||"مدل ورودی را تحلیل می‌کند؛ مراحل بعدی و هر اقدام قابل مشاهده در گزارش اجرا ثبت می‌شود");break;case "session.safe_auto_approval_enabled":state.safeAutoApproval=true;updateSafeApprovalToggle();updateActivity(ctx,"مجوز محدود Session فعال شد؛ "+String(p.count||0)+" ابزار فقط‌خواندنی محلی مجاز شدند");toast("Session safe auto-approval enabled for "+String(p.count||0)+" read-only tool(s). Terminal and write tools still require approval.","success");break;case "tool.auto_approved":updateActivity(ctx,"تأیید خودکارِ محدود برای ابزار فقط‌خواندنی "+String(p.tool||"")+" اعمال شد");break;case "model.token_delta":if(!ctx.message){const m=addMessage("assistant","");ctx.message=m.content;ctx.wrap=m.wrap}ctx.message.textContent+=String(p.text||"");const dir=applyDirection(ctx.message,ctx.message.textContent);ctx.wrap.classList.toggle("rtl",dir==="rtl");$("messages").scrollTop=$("messages").scrollHeight;updateActivity(ctx,"مدل در حال تولید پاسخ است");ctx.seenText=true;break;case "tool.proposed":addToolProposal(p);updateActivity(ctx,"مدل درخواست ابزار "+String(p.tool||"")+" را داده است؛ پیش از اجرا نیازمند بررسی است");ctx.message=null;break;case "approval.required":updateActivity(ctx,"درخواست ابزار منتظر تأیید شماست");renderApproval(p.approval);break;case "approval.decided":updateActivity(ctx,p.approved?"تأیید دریافت شد؛ اجرای ابزار شروع می‌شود":"درخواست ابزار رد شد؛ مدل با این نتیجه ادامه می‌دهد");break;case "tool.started":updateActivity(ctx,"در حال اجرای ابزار "+String(p.tool||"")+"…");ctx.message=null;break;case "tool.completed":addToolTrace(p,false);updateActivity(ctx,p.next_step||"ابزار اجرا شد؛ مدل در حال ادامه است");ctx.message=null;ctx.seenText=false;break;case "tool.failed":addToolTrace(p,true);updateActivity(ctx,"خطا در اجرای ابزار "+String(p.tool||""));ctx.message=null;ctx.seenText=false;break;case "turn.completed":if(p.message&&!ctx.seenText){const m=addMessage("assistant",String(p.message));ctx.message=m.content;ctx.wrap=m.wrap}updateActivity(ctx,"پاسخ این مرحله کامل شد",true);break;case "error":updateActivity(ctx,"خطا: "+String(p.message||"خطای ناشناخته"));toast(String(p.message||"Agent stream failed"),"error");ctx.failed=true;break}}
async function consumeAgentStream(path, body, ctx) {
    const response = await fetch(path, {
        method: "POST",
        headers: {"Content-Type": "application/json"},
        body: JSON.stringify(body)
    });
    if (!response.ok) {
        const data = await response.json().catch(() => ({detail: response.statusText}));
        throw new Error(data.detail || data.message || "Request failed");
    }
    if (!response.body) throw new Error("Streaming response body is unavailable.");
    const reader = response.body.getReader();
    const decoder = new TextDecoder();
    let buffer = "";
    const dispatch = (frame) => {
        const data = frame.split("\n")
            .filter(line => line.startsWith("data:"))
            .map(line => line.slice(5).trimStart())
            .join("\n");
        if (!data || data === "[DONE]") return;
        try {
            handleAgentEvent(JSON.parse(data), ctx);
        } catch (error) {
            console.error("Invalid agent event", error);
        }
    };
    while (true) {
        const {value, done} = await reader.read();
        buffer += decoder.decode(value || new Uint8Array(), {stream: !done}).replace(/\r\n/g, "\n");
        let boundary;
        while ((boundary = buffer.indexOf("\n\n")) >= 0) {
            dispatch(buffer.slice(0, boundary));
            buffer = buffer.slice(boundary + 2);
        }
        if (done) break;
    }
    if (buffer.trim()) dispatch(buffer);
}
async function sendChat(text){if(state.busy||!text.trim())return;if(!state.sessionId)await newSession();state.busy=true;$("sendBtn").disabled=true;addMessage("user",text);$("chatInput").value="";const ctx={activity:createActivityCard("در حال آماده‌سازی درخواست…"),message:null,wrap:null,seenText:false,failed:false};try{await consumeAgentStream("/api/chat/stream",{session_id:state.sessionId,message:text,effort:$("chatEffort").value},ctx);state.session=await api("/api/sessions/"+state.sessionId);await loadSessions()}catch(e){updateActivity(ctx,"خطا: "+e.message);toast(e.message,"error")}finally{state.busy=false;$("sendBtn").disabled=false;$("chatInput").focus();refreshAgentMonitor()}}
function updateSafeApprovalToggle(){const button=$("safeApprovalToggle");if(!button)return;button.textContent=state.safeAutoApproval?"Safe auto · ON":"Approve safe · OFF";button.setAttribute("aria-pressed",String(state.safeAutoApproval));button.classList.toggle("active",state.safeAutoApproval);button.title="Session-scoped only: local, no-argument, explicitly read-only tools. Terminal, file-write and other mutating operations always ask."}
async function refreshSessionApprovalMode(id=state.sessionId){if(!id){state.safeAutoApproval=false;updateSafeApprovalToggle();return}try{const mode=await api("/api/sessions/"+id+"/approval-mode");state.safeAutoApproval=!!mode.enabled;updateSafeApprovalToggle()}catch(e){state.safeAutoApproval=false;updateSafeApprovalToggle()}}
async function setSessionApprovalMode(enabled){if(!state.sessionId)return;const result=await api("/api/sessions/"+state.sessionId+"/approval-mode",{method:"POST",body:JSON.stringify({enabled})});state.safeAutoApproval=!!result.enabled;updateSafeApprovalToggle();toast(enabled?"Safe auto-approval enabled for "+result.count+" eligible local read-only tool(s).":"Session auto-approval disabled.", "success")}
function renderApproval(a){const card=document.createElement("div");card.className="approval-card";const title=document.createElement("b");title.textContent="Approval required · "+a.tool;const p=document.createElement("p");p.textContent=a.reason;const direction=applyDirection(p,a.reason);applyDirection(title,title.textContent);if(direction==="rtl")card.classList.add("rtl");const meta=document.createElement("div");meta.className="approval-meta";meta.dir="ltr";meta.textContent=JSON.stringify(a.arguments,null,2);const actions=document.createElement("div");actions.className="approval-actions";const yes=document.createElement("button");yes.className="btn approve-btn";yes.textContent="Approve & execute";yes.onclick=()=>decide(a.id,true,yes,false);const safe=document.createElement("button");safe.className="btn approve-session-btn";safe.textContent="Approve + trust safe tools (this session)";safe.title="Approves this exact request and enables auto-approval only for local, no-argument, explicitly read-only tools in this session. Terminal, file-write and other mutating actions still ask.";safe.onclick=()=>decide(a.id,true,safe,true);const no=document.createElement("button");no.className="btn reject-btn";no.textContent="Reject";no.onclick=()=>decide(a.id,false,no,false);actions.append(yes,safe,no);card.append(title,p,meta,actions);$("messages").append(card);$("messages").scrollTop=$("messages").scrollHeight}
async function decide(id,approve,button,trustSafeForSession=false){if(state.busy)return;state.busy=true;$("sendBtn").disabled=true;const card=button.closest(".approval-card");if(card)card.querySelectorAll("button").forEach(x=>x.disabled=true);const ctx={activity:createActivityCard(approve?"در حال اجرای ابزار تأییدشده…":"در حال ثبت رد درخواست…"),message:null,wrap:null,seenText:false,failed:false};try{await consumeAgentStream("/api/approvals/"+id+"/stream",{approve,trust_safe_for_session:trustSafeForSession},ctx);state.session=await api("/api/sessions/"+state.sessionId);if(card)card.classList.add("resolved");await loadSessions()}catch(e){updateActivity(ctx,"خطا: "+e.message);toast(e.message,"error");if(card)card.querySelectorAll("button").forEach(x=>x.disabled=false)}finally{state.busy=false;$("sendBtn").disabled=false;refreshAgentMonitor()}}
$("chatForm").onsubmit=e=>{e.preventDefault();sendChat($("chatInput").value)};$("safeApprovalToggle").onclick=()=>setSessionApprovalMode(!state.safeAutoApproval).catch(e=>toast(e.message,"error"));updateSafeApprovalToggle();$("chatInput").addEventListener("input",e=>{e.target.dir=textDirection(e.target.value)});$("chatEffort").addEventListener("change",e=>{state.effort=e.target.value});$("chatInput").addEventListener("keydown",e=>{if(e.key==="Enter"&&!e.shiftKey){e.preventDefault();$("chatForm").requestSubmit()}});$("newSession").onclick=newSession;$("messages").addEventListener("click",e=>{const b=e.target.closest("[data-prompt]");if(b)sendChat(b.dataset.prompt)});
$("refreshAll").onclick=refreshOverview;
(async()=>{try{const health=await api("/api/health");const version=document.querySelector(".version span");if(version)version.textContent="v"+health.version+" | Local-first";await refreshOverview();await loadSessions()}catch(e){toast("Local app API is not reachable.","error")}})();

setInterval(()=>{if(state.view==="mcp")loadMcp();if(state.view==="agent")refreshAgentMonitor()},2000);
