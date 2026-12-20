from __future__ import annotations
import asyncio, os, subprocess, time
from pathlib import Path
from typing import Any
import httpx
from .config import KEY_FILE, LOGS_DIR, load_config, runtime_key

def discover_models(root: str) -> list[dict[str, Any]]:
    base=Path(root).expanduser()
    if not base.exists() or not base.is_dir(): return []
    found={}
    for path in base.rglob("*.gguf"):
        name=path.name
        if "-00001-of-" in name:
            key=name.split("-00001-of-")[0]
            found[str(path)]={"name":key,"path":str(path),"format":"GGUF (sharded)","size_bytes":sum(p.stat().st_size for p in path.parent.glob(key+"-*-of-*.gguf")),"sharded":True}
        elif "-000" not in name:
            found[str(path)]={"name":path.stem,"path":str(path),"format":"GGUF","size_bytes":path.stat().st_size,"sharded":False}
    return sorted(found.values(),key=lambda item:item["name"].lower())

class RuntimeManager:
    def __init__(self):
        self.process: subprocess.Popen | None=None; self.started_at=None; self.model_path=None
        self.log_path=LOGS_DIR / "model-runtime.log"

    def _executable(self, configured: str | None) -> str:
        import shutil
        choices=[configured,os.environ.get("MNA_LLAMA_SERVER"),shutil.which("llama-server.exe" if os.name=="nt" else "llama-server"),shutil.which("llama-server")]
        for candidate in choices:
            if candidate and Path(candidate).is_file(): return str(candidate)
        raise FileNotFoundError("llama-server executable not found. Set Runtime > llama-server path.")

    async def load(self, model_path: str, parameters: dict[str, Any] | None=None) -> dict[str, Any]:
        cfg=load_config(); params={**cfg["runtime"],**(parameters or {})}; model=Path(model_path).expanduser().resolve()
        if model.is_dir():
            candidates=discover_models(str(model))
            if not candidates: raise FileNotFoundError(f"No GGUF model found in {model}")
            model=Path(candidates[0]["path"])
        if not model.is_file() or model.suffix.lower()!=".gguf": raise ValueError("The first runtime supports GGUF models through llama.cpp.")
        if "-000" in model.name and "-00001-of-" not in model.name: raise ValueError("Choose the first shard (*-00001-of-*.gguf), not a later shard.")
        if self.process and self.process.poll() is None: await self.unload()
        executable=self._executable(params.get("server_path")); port=int(params.get("port",1235)); key=runtime_key()
        args=[executable,"--model",str(model),"--ctx-size",str(max(2048,int(params.get("context_size",32768)))),"--parallel",str(max(1,int(params.get("parallel",1)))),"--gpu-layers",str(int(params.get("gpu_layers",0))),"--threads",str(max(1,int(params.get("threads",8)))),"--batch-size",str(max(32,int(params.get("batch_size",512)))),"--ubatch-size",str(max(32,int(params.get("ubatch_size",128)))),"--host","127.0.0.1","--port",str(port),"--api-key-file",str(KEY_FILE)]
        if params.get("cpu_moe"): args += ["--cpu-moe","--moe-cache-mib",str(int(params.get("moe_cache_mib",512)))]
        if params.get("lazy_mode"): args += ["--lazy-mode","on"]
        if params.get("load_mode"): args += ["--load-mode",str(params["load_mode"])]
        if params.get("flash_attention") in ("auto","on","off"): args += ["--flash-attn",str(params["flash_attention"])]
        args += [str(x) for x in params.get("extra_args",[]) if isinstance(x,str) and x.strip()]
        temp=(LOGS_DIR.parent/"tmp").resolve(); temp.mkdir(parents=True,exist_ok=True)
        env=os.environ.copy(); env["TEMP"]=str(temp); env["TMP"]=str(temp)
        self.log_path.parent.mkdir(parents=True,exist_ok=True)
        log=self.log_path.open("a",encoding="utf-8",errors="replace"); log.write(f"\n[{time.strftime('%Y-%m-%d %H:%M:%S')}] Starting model: {model}\n"); log.flush()
        try:
            flags=subprocess.CREATE_NEW_PROCESS_GROUP if os.name=="nt" else 0
            self.process=subprocess.Popen(args,cwd=str(model.parent),env=env,stdout=log,stderr=subprocess.STDOUT,stdin=subprocess.DEVNULL,creationflags=flags)
        except Exception: log.close(); raise
        self.started_at=time.time(); self.model_path=str(model); base_url=f"http://127.0.0.1:{port}/v1"; deadline=time.monotonic()+180; last_error="model server is starting"
        async with httpx.AsyncClient(timeout=3.0) as client:
            while time.monotonic()<deadline:
                if self.process.poll() is not None: raise RuntimeError(f"llama-server exited with code {self.process.returncode}; inspect {self.log_path}")
                try:
                    response=await client.get(f"http://127.0.0.1:{port}/health",headers={"Authorization":f"Bearer {key}"})
                    if response.status_code<500:
                        cfg["runtime"].update({**params,"engine":"llama.cpp","base_url":base_url,"model_path":str(model),"server_path":executable,"port":port})
                        from .config import save_config
                        save_config(cfg); return {"status":"ready","model_path":str(model),"base_url":base_url,"pid":self.process.pid}
                except Exception as exc: last_error=str(exc)
                await asyncio.sleep(1.5)
        raise TimeoutError(f"Model server did not become ready: {last_error}. Inspect {self.log_path}")

    async def unload(self) -> dict[str, Any]:
        if self.process and self.process.poll() is None:
            self.process.terminate()
            try: await asyncio.to_thread(self.process.wait,12)
            except subprocess.TimeoutExpired: self.process.kill(); await asyncio.to_thread(self.process.wait,5)
        old_pid=self.process.pid if self.process else None
        self.process=None; self.started_at=None; self.model_path=None
        return {"status":"stopped","pid":old_pid}

    async def status(self) -> dict[str, Any]:
        cfg=load_config(); rt=cfg["runtime"]; running=bool(self.process and self.process.poll() is None); health="unknown"
        url=str(rt.get("base_url","")).rstrip("/")
        if url:
            try:
                async with httpx.AsyncClient(timeout=1.5) as client:
                    response=await client.get(url.rsplit("/v1",1)[0]+"/health",headers={"Authorization":f"Bearer {runtime_key()}"})
                    health="ready" if response.status_code<500 else "unavailable"
            except Exception: health="unavailable" if running else "offline"
        return {"running":running,"pid":self.process.pid if running and self.process else None,"model_path":self.model_path or rt.get("model_path"),"base_url":rt.get("base_url"),"health":health,"uptime_seconds":int(time.time()-self.started_at) if self.started_at else 0}

runtime_manager=RuntimeManager()
