from __future__ import annotations

import asyncio
import hmac
import json
import os
import platform
import socket
import struct
from pathlib import Path
from typing import Any, Literal

import psutil
from fastapi import FastAPI, Header, HTTPException
from fastapi.responses import FileResponse, JSONResponse, StreamingResponse
from fastapi.staticfiles import StaticFiles
from pydantic import BaseModel, Field

from .agent import agent_service
from .streaming import streaming_agent_service
from .build_info import APP_VERSION, get_build_info
from .security import LocalOriginGuard
from .config import CONTROL_KEY_FILE, ROOT, ensure_dirs, load_config, public_config, save_config
from .mcp_manager import import_mcp_config, mcp_manager
from .runtime import discover_models, read_gguf_metadata, runtime_manager

ensure_dirs()
app = FastAPI(
    title="MNA Studio",
    description="Local-first Model Studio and Agent Harness by شرکت مبتکران نیک افزار",
    version=APP_VERSION,
)
app.add_middleware(LocalOriginGuard)
STATIC = ROOT / "static"
if STATIC.exists():
    app.mount("/assets", StaticFiles(directory=STATIC), name="assets")


class ChatRequest(BaseModel):
    session_id: str
    message: str = Field(min_length=1, max_length=100000)
    effort: Literal["default", "low", "high", "xhigh", "off"] = "default"


class ModelLoadRequest(BaseModel):
    model_path: str
    parameters: dict[str, Any] = Field(default_factory=dict)


class ModelEstimateRequest(BaseModel):
    model_path: str
    parameters: dict[str, Any] = Field(default_factory=dict)


class RuntimeProfileRequest(BaseModel):
    name: str = Field(min_length=1, max_length=64)
    parameters: dict[str, Any] = Field(default_factory=dict)


class ConfigRequest(BaseModel):
    config: dict[str, Any]


class MCPServerRequest(BaseModel):
    name: str
    command: str
    args: list[str] = Field(default_factory=list)
    cwd: str | None = None
    env: dict[str, str] = Field(default_factory=dict)
    category: str = "local"
    enabled: bool = True
    auto_start: bool = False
    approval_mode: str = "ask"


class ImportRequest(BaseModel):
    path: str


class ApprovalRequest(BaseModel):
    approve: bool
    trust_safe_for_session: bool = False


class SessionApprovalModeRequest(BaseModel):
    enabled: bool


def _sse_response(events):
    async def event_body():
        try:
            async for event in events:
                yield "data: " + json.dumps(event, ensure_ascii=False, default=str) + "\n\n"
        except Exception as exc:
            error = {"type": "error", "at": 0, "payload": {"message": f"{type(exc).__name__}: {str(exc)[:500]}" }}
            yield "data: " + json.dumps(error, ensure_ascii=False) + "\n\n"
        yield "data: [DONE]\n\n"

    return StreamingResponse(
        event_body(),
        media_type="text/event-stream",
        headers={
            "Cache-Control": "no-cache, no-transform",
            "X-Accel-Buffering": "no",
            "Connection": "keep-alive",
        },
    )


@app.on_event("startup")
async def startup():
    ensure_dirs()
    if os.environ.get("MNA_SKIP_MCP_AUTOSTART") == "1":
        app.state.mcp_startup_task = None
    else:
        app.state.mcp_startup_task = asyncio.create_task(mcp_manager.connect_all())


@app.on_event("shutdown")
async def shutdown():
    await mcp_manager.disconnect_all()


@app.get("/")
async def index():
    return FileResponse(STATIC / "index.html")


@app.get("/api/health", include_in_schema=False)
@app.get("/api/v1/system/health")
async def health():
    return {"status": "ok", **get_build_info()}


@app.post("/api/v1/system/shutdown", include_in_schema=False)
async def request_control_plane_shutdown(x_mna_control_key: str | None = Header(default=None, alias="X-MNA-Control-Key")):
    try:
        expected = CONTROL_KEY_FILE.read_text(encoding="utf-8").strip()
    except OSError as exc:
        raise HTTPException(503, "Local shutdown control is not initialized.") from exc
    if not x_mna_control_key or not hmac.compare_digest(x_mna_control_key, expected):
        raise HTTPException(403, "Invalid local shutdown credential.")
    await mcp_manager.disconnect_all()
    asyncio.get_running_loop().call_later(0.35, os._exit, 0)
    return JSONResponse(status_code=202, content={"status": "shutting_down", "model_runtime": "left_running"})


@app.get("/api/v1/system/info")
async def system_build_info():
    return {
        **get_build_info(),
        "python_version": platform.python_version(),
        "platform": platform.system(),
    }


@app.get("/api/v1/system/diagnostics")
async def system_diagnostics():
    configured = load_config().get("mcp_servers", [])
    servers = mcp_manager.server_status()
    runtime = await runtime_manager.status()
    return {
        **get_build_info(),
        "checks": {
            "api": "ok",
            "runtime": {"health": runtime.get("health"), "running": bool(runtime.get("running"))},
            "mcp": {
                "configured": len(configured),
                "connected": sum(1 for server in servers if server.get("state") == "connected"),
            },
        },
    }


@app.get("/api/system")
async def system_info():
    mem = psutil.virtual_memory()
    return {
        "platform": platform.platform(),
        "python": platform.python_version(),
        "cpu": platform.processor(),
        "logical_cpus": psutil.cpu_count(),
        "memory_total": mem.total,
        "memory_available": mem.available,
        "workspace": load_config().get("workspace"),
        "hostname": socket.gethostname(),
    }


@app.get("/api/system/resources")
async def system_resources():
    return await asyncio.to_thread(runtime_manager.resources)


@app.get("/api/runtime/capabilities")
async def runtime_capabilities(refresh: bool = False):
    return runtime_manager.capabilities(force=refresh)


@app.get("/api/runtime/live")
@app.get("/api/v1/runtime/live")
async def runtime_live_status():
    return await runtime_manager.live_status()


@app.get("/api/runtime/hardware")
async def runtime_hardware(refresh: bool = False):
    return await asyncio.to_thread(runtime_manager.resources, force_refresh=refresh)


@app.get("/api/runtime/access")
async def runtime_access():
    return await runtime_manager.api_access(reveal_key=False)


@app.post("/api/runtime/access/reveal")
async def reveal_runtime_api_key(body: dict[str, Any]):
    if body.get("reveal") is not True:
        raise HTTPException(400, "An explicit reveal=true action is required.")
    status = await runtime_manager.status()
    if not status.get("running") or status.get("health") != "ready":
        raise HTTPException(409, "The local model API is not ready.")
    payload = await runtime_manager.api_access(reveal_key=True)
    return JSONResponse(payload, headers={"Cache-Control": "no-store, private", "Pragma": "no-cache", "X-Content-Type-Options": "nosniff"})


@app.get("/api/config")
async def get_config():
    return public_config(load_config())


@app.put("/api/config")
async def put_config(request: ConfigRequest):
    current = load_config()
    incoming = request.config
    for key in ("brand", "product_name", "workspace", "model_roots", "runtime", "permissions"):
        if key in incoming:
            if key in ("runtime", "permissions") and isinstance(incoming[key], dict):
                current[key].update(incoming[key])
            else:
                current[key] = incoming[key]
    save_config(current)
    return public_config(current)


@app.get("/api/models")
async def models():
    cfg = load_config()
    results = []
    for root in cfg.get("model_roots", []):
        results.extend(discover_models(root))
    configured = cfg.get("runtime", {}).get("model_path")
    for item in results:
        item["active"] = item["path"] == configured
        item["size_gb"] = round(item.pop("size_bytes") / (1024**3), 2)
        try:
            meta = read_gguf_metadata(item["path"])
            item["layers"] = meta.get("block_count")
            item["architecture"] = meta.get("architecture")
            item["expert_count"] = meta.get("expert_count")
        except (OSError, ValueError, struct.error):
            item["layers"] = None
    return {"models": results, "roots": cfg.get("model_roots", [])}


@app.post("/api/models/scan")
async def scan_models(body: dict[str, str]):
    root = body.get("root", "").strip()
    if not root:
        raise HTTPException(400, "A model folder path is required.")
    found = discover_models(root)
    cfg = load_config()
    roots = cfg.setdefault("model_roots", [])
    if root not in roots:
        roots.append(root)
        save_config(cfg)
    for item in found:
        try:
            meta = read_gguf_metadata(item["path"])
            item["layers"] = meta.get("block_count")
            item["architecture"] = meta.get("architecture")
            item["expert_count"] = meta.get("expert_count")
        except (OSError, ValueError, struct.error):
            item["layers"] = None
    return {"models": found, "count": len(found)}


@app.post("/api/models/estimate")
async def estimate_model(request: ModelEstimateRequest):
    try:
        return runtime_manager.estimate(request.model_path, request.parameters)
    except Exception as exc:
        raise HTTPException(400, str(exc)) from exc


@app.post("/api/models/load")
async def load_model(request: ModelLoadRequest):
    try:
        return await runtime_manager.load(request.model_path, request.parameters)
    except Exception as exc:
        raise HTTPException(400, str(exc)) from exc


@app.post("/api/models/unload")
async def unload_model():
    return await runtime_manager.unload()


@app.get("/api/models/status")
async def model_status():
    return await runtime_manager.status()


@app.get("/api/runtime/profiles")
async def runtime_profiles():
    return {"profiles": runtime_manager.list_profiles()}


@app.post("/api/runtime/profiles")
async def save_runtime_profile(request: RuntimeProfileRequest):
    try:
        return runtime_manager.save_profile(request.name, request.parameters)
    except Exception as exc:
        raise HTTPException(400, str(exc)) from exc


@app.delete("/api/runtime/profiles/{name}")
async def delete_runtime_profile(name: str):
    return runtime_manager.delete_profile(name)


@app.post("/api/runtime/connect")
async def connect_runtime(body: dict[str, str]):
    url = body.get("base_url", "").strip().rstrip("/")
    if not url.startswith(("http://127.0.0.1", "http://localhost", "http://[::1]")):
        raise HTTPException(400, "For local-first safety, use a loopback OpenAI-compatible endpoint.")
    cfg = load_config()
    cfg["runtime"].update({
        "engine": "openai-compatible",
        "base_url": url,
        "model_name": body.get("model_name", "local-model"),
        "api_key": body.get("api_key", "").strip(),
    })
    save_config(cfg)
    return {"status": "configured", "base_url": url}


@app.get("/api/mcp/servers")
async def mcp_servers(wait: bool = False):
    task = getattr(app.state, "mcp_startup_task", None)
    if wait and task and not task.done():
        await task
    return {"servers": mcp_manager.server_status()}


@app.post("/api/mcp/import")
async def import_servers(request: ImportRequest):
    try:
        entries = import_mcp_config(request.path)
        cfg = load_config()
        current = {x.get("name"): x for x in cfg.get("mcp_servers", [])}
        for item in entries:
            current[item["name"]] = item
        cfg["mcp_servers"] = list(current.values())
        save_config(cfg)
        return {"imported": len(entries), "servers": mcp_manager.server_status()}
    except Exception as exc:
        raise HTTPException(400, str(exc)) from exc


@app.post("/api/mcp/servers")
async def save_mcp_server(request: MCPServerRequest):
    if not request.name.strip() or not request.command.strip():
        raise HTTPException(400, "Server name and command are required.")
    mcp_manager.save_server(request.model_dump())
    return {"status": "saved", "servers": mcp_manager.server_status()}


@app.post("/api/mcp/servers/{name}/connect")
async def connect_mcp_server(name: str):
    try:
        return await mcp_manager.connect_server(name)
    except Exception as exc:
        raise HTTPException(400, str(exc)) from exc


@app.post("/api/mcp/servers/{name}/disconnect")
async def disconnect_mcp_server(name: str):
    await mcp_manager.disconnect_server(name)
    return {"status": "disconnected"}


@app.delete("/api/mcp/servers/{name}")
async def delete_mcp_server(name: str):
    await mcp_manager.disconnect_server(name)
    mcp_manager.delete_server(name)
    return {"status": "deleted"}


@app.get("/api/mcp/tools")
async def mcp_tools():
    return {"tools": mcp_manager.all_tools()}


@app.get("/api/sessions")
async def sessions():
    return {"sessions": agent_service.list_sessions()}


@app.post("/api/sessions")
async def create_session(body: dict[str, str] | None = None):
    return agent_service.create_session((body or {}).get("title", "New session"))


@app.get("/api/sessions/{sid}")
async def get_session(sid: str):
    try:
        return agent_service.get_session(sid)
    except (KeyError, ValueError) as exc:
        raise HTTPException(404, str(exc)) from exc


@app.post("/api/chat")
async def chat(request: ChatRequest):
    try:
        live = await runtime_manager.live_status()
        capabilities = live.get("capabilities", {})
        supported = capabilities.get("reasoning_efforts", [])
        if request.effort != "default" and (not capabilities.get("reasoning_effort_available") or request.effort not in supported):
            raise HTTPException(400, f"The active model does not support reasoning effort '{request.effort}'.")
        effective_effort = (
            capabilities.get("reasoning_effort_default")
            if request.effort == "default"
            else request.effort
        ) or "unknown-default"
        return await agent_service.send(
            request.session_id,
            request.message,
            request.effort,
            effective_effort=effective_effort,
        )
    except HTTPException:
        raise
    except Exception as exc:
        raise HTTPException(400, str(exc)) from exc


@app.post("/api/chat/stream")
async def chat_stream(request: ChatRequest):
    try:
        live = await runtime_manager.live_status()
        capabilities = live.get("capabilities", {})
        supported = capabilities.get("reasoning_efforts", [])
        if request.effort != "default" and (
            not capabilities.get("reasoning_effort_available") or request.effort not in supported
        ):
            raise HTTPException(400, f"The active model does not support reasoning effort '{request.effort}'.")
        effective_effort = (
            capabilities.get("reasoning_effort_default")
            if request.effort == "default"
            else request.effort
        ) or "unknown-default"
        return _sse_response(
            streaming_agent_service.stream_send(
                request.session_id,
                request.message,
                request.effort,
                effective_effort=effective_effort,
            )
        )
    except HTTPException:
        raise
    except Exception as exc:
        raise HTTPException(400, str(exc)) from exc


@app.get("/api/sessions/{sid}/approval-mode")
async def get_session_approval_mode(sid: str):
    try:
        agent_service.get_session(sid)
    except (KeyError, ValueError) as exc:
        raise HTTPException(404, str(exc)) from exc
    tools = sorted(streaming_agent_service.session_safe_grants.get(sid, {}))
    return {"enabled": sid in streaming_agent_service.session_safe_grants, "tools": tools, "scope": "current-session-only"}


@app.post("/api/sessions/{sid}/approval-mode")
async def set_session_approval_mode(sid: str, request: SessionApprovalModeRequest):
    try:
        if request.enabled:
            tools = await streaming_agent_service.enable_session_safe_tools(sid)
        else:
            streaming_agent_service.disable_session_safe_tools(sid)
            tools = []
        return {"enabled": request.enabled, "tools": tools, "count": len(tools), "scope": "current-session-only"}
    except (KeyError, ValueError) as exc:
        raise HTTPException(404, str(exc)) from exc
    except Exception as exc:
        raise HTTPException(400, str(exc)) from exc


@app.post("/api/approvals/{pid}/stream")
async def decide_approval_stream(pid: str, request: ApprovalRequest):
    return _sse_response(
        streaming_agent_service.stream_decide(
            pid,
            request.approve,
            trust_safe_for_session=request.trust_safe_for_session,
        )
    )


@app.post("/api/approvals/{pid}")
async def decide_approval(pid: str, request: ApprovalRequest):
    try:
        return await agent_service.decide(pid, request.approve)
    except Exception as exc:
        raise HTTPException(400, str(exc)) from exc


@app.get("/api/workspace")
async def workspace():
    cfg = load_config()
    root = Path(cfg.get("workspace", str(ROOT / "workspace"))).expanduser()
    root.mkdir(parents=True, exist_ok=True)
    rows = []
    for path in sorted(root.iterdir(), key=lambda p: (not p.is_dir(), p.name.lower()))[:300]:
        rows.append({
            "name": path.name,
            "path": str(path),
            "type": "directory" if path.is_dir() else "file",
            "size": path.stat().st_size if path.is_file() else None,
        })
    return {"root": str(root.resolve()), "items": rows}


@app.get("/api/logs/runtime")
async def runtime_logs():
    path = ROOT / "data" / "logs" / "model-runtime.log"
    return {"lines": path.read_text(encoding="utf-8", errors="replace").splitlines()[-200:] if path.exists() else []}


if __name__ == "__main__":
    import uvicorn

    cfg = load_config()
    uvicorn.run("app.main:app", host=cfg.get("host", "127.0.0.1"), port=int(os.environ.get("MNA_PORT", cfg.get("port", 1234))), reload=False)
