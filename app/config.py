from __future__ import annotations
import json, os, secrets
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
DATA_DIR = Path(os.environ.get("MNA_DATA_DIR", ROOT / "data")).expanduser().resolve()
CONFIG_FILE = DATA_DIR / "config.json"
KEY_FILE = DATA_DIR / "runtime.key"
SESSIONS_DIR = DATA_DIR / "sessions"
LOGS_DIR = DATA_DIR / "logs"

def defaults() -> dict[str, Any]:
    return {
        "brand": "شرکت مبتکران نیک افزار",
        "product_name": "MNA Studio",
        "host": "127.0.0.1",
        "port": 1234,
        "workspace": str(ROOT / "workspace"),
        "model_roots": [],
        "runtime": {"engine":"llama.cpp","base_url":"http://127.0.0.1:1235/v1","server_path":"","model_path":"","model_name":"local-model","api_key":"","port":1235,"context_size":32768,"parallel":1,"gpu_layers":0,"threads":8,"batch_size":512,"ubatch_size":128,"cpu_moe":False,"moe_cache_mib":512,"lazy_mode":True,"load_mode":"auto","flash_attention":"auto","extra_args":[]},
        "permissions": {"auto_approve_read_only":True,"require_approval_for_write":True,"require_approval_for_terminal":True,"allow_network_tools":True,"max_tool_rounds":12},
        "mcp_servers":[]
    }

def ensure_dirs() -> None:
    for path in (DATA_DIR,SESSIONS_DIR,LOGS_DIR): path.mkdir(parents=True,exist_ok=True)
    if not CONFIG_FILE.exists(): CONFIG_FILE.write_text(json.dumps(defaults(),ensure_ascii=False,indent=2),encoding="utf-8")
    if not KEY_FILE.exists(): KEY_FILE.write_text(secrets.token_urlsafe(32),encoding="utf-8")

def load_config() -> dict[str,Any]:
    ensure_dirs()
    try:
        value=json.loads(CONFIG_FILE.read_text(encoding="utf-8")); base=defaults()
        for key,item in value.items():
            if key in ("runtime","permissions") and isinstance(item,dict): base[key].update(item)
            else: base[key]=item
        return base
    except (OSError,json.JSONDecodeError): return defaults()

def save_config(value: dict[str,Any]) -> None:
    DATA_DIR.mkdir(parents=True,exist_ok=True)
    temp=CONFIG_FILE.with_suffix(".tmp")
    temp.write_text(json.dumps(value,ensure_ascii=False,indent=2),encoding="utf-8")
    temp.replace(CONFIG_FILE)

def runtime_key() -> str:
    ensure_dirs()
    return KEY_FILE.read_text(encoding="utf-8").strip()

def public_config(value: dict[str,Any]) -> dict[str,Any]:
    import copy
    safe=copy.deepcopy(value)
    safe.get("runtime",{}).pop("api_key",None)
    for server in safe.get("mcp_servers",[]):
        args=list(server.get("args",[]))
        for index,arg in enumerate(args):
            item=str(arg)
            if item.lower() in ("--api-key","--token","--password","--secret") and index+1<len(args):
                args[index+1]="[REDACTED]"
            elif any(item.lower().startswith(prefix+"=") for prefix in ("--api-key","--token","--password","--secret")):
                args[index]=item.split("=",1)[0]+"=[REDACTED]"
        server["args"]=args
        env=server.get("env",{})
        for key in list(env):
            if any(word in key.lower() for word in ("key","token","secret","password")):
                env[key]="[REDACTED]"
    return safe