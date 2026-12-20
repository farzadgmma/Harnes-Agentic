from __future__ import annotations
import asyncio, json, os
from dataclasses import dataclass, field
from typing import Any
from .config import load_config, save_config

@dataclass
class MCPProcess:
    name: str
    config: dict[str, Any]
    process: asyncio.subprocess.Process | None=None
    tools: list[dict[str, Any]]=field(default_factory=list)
    state: str="disconnected"
    error: str | None=None
    next_id: int=1
    lock: asyncio.Lock=field(default_factory=asyncio.Lock)
    stderr_task: asyncio.Task | None=None
    stderr_tail: list[str]=field(default_factory=list)

    async def _read_message(self,timeout:float=30.0)->dict[str,Any]:
        if not self.process or not self.process.stdout: raise RuntimeError("MCP process is not running")
        async def read_valid():
            for _ in range(20):
                line=await self.process.stdout.readline()
                if not line: raise RuntimeError("MCP server closed stdout")
                try:
                    data=json.loads(line.decode("utf-8",errors="replace").strip())
                    if isinstance(data,dict) and "jsonrpc" in data: return data
                except json.JSONDecodeError: continue
            raise RuntimeError("Too many non-JSON lines from MCP server stdout")
        return await asyncio.wait_for(read_valid(),timeout=timeout)

    async def _request(self,method:str,params:dict[str,Any]|None=None)->dict[str,Any]:
        if not self.process or not self.process.stdin: raise RuntimeError("MCP process is not connected")
        request_id=self.next_id; self.next_id+=1
        packet={"jsonrpc":"2.0","id":request_id,"method":method,"params":params or {}}
        async with self.lock:
            self.process.stdin.write((json.dumps(packet,ensure_ascii=False)+"\n").encode("utf-8")); await self.process.stdin.drain()
            while True:
                response=await self._read_message()
                if response.get("id")==request_id:
                    if response.get("error"): raise RuntimeError(str(response["error"]))
                    return response.get("result",{})

    async def _stderr_reader(self):
        if not self.process or not self.process.stderr: return
        while True:
            line=await self.process.stderr.readline()
            if not line: break
            self.stderr_tail.append(line.decode("utf-8",errors="replace").rstrip()); self.stderr_tail=self.stderr_tail[-40:]

    async def connect(self)->dict[str,Any]:
        await self.disconnect()
        command=str(self.config.get("command","")).strip()
        if not command: raise ValueError("MCP command is required")
        args=self.config.get("args",[])
        if not isinstance(args,list): raise ValueError("MCP args must be an array")
        env=os.environ.copy()
        for key,value in (self.config.get("env") or {}).items(): env[str(key)]=str(value)
        try:
            self.process=await asyncio.create_subprocess_exec(command,*[str(x) for x in args],cwd=self.config.get("cwd") or None,env=env,stdin=asyncio.subprocess.PIPE,stdout=asyncio.subprocess.PIPE,stderr=asyncio.subprocess.PIPE)
            self.stderr_task=asyncio.create_task(self._stderr_reader())
            result=await self._request("initialize",{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"MNA Studio","version":"0.1.0"}})
            if self.process and self.process.stdin:
                self.process.stdin.write((json.dumps({"jsonrpc":"2.0","method":"notifications/initialized","params":{}})+"\n").encode("utf-8")); await self.process.stdin.drain()
            tool_result=await self._request("tools/list",{}); self.tools=tool_result.get("tools",[])
            self.state="connected"; self.error=None
            return {"name":self.name,"state":self.state,"tool_count":len(self.tools),"server_info":result.get("serverInfo",{})}
        except Exception as exc:
            self.state="error"; self.error=str(exc)
            if self.stderr_tail: self.error+="\n"+"\n".join(self.stderr_tail[-6:])
            await self.disconnect(keep_error=True); self.state="error"; raise RuntimeError(self.error) from exc

    async def disconnect(self,keep_error:bool=False):
        if self.process and self.process.returncode is None:
            self.process.terminate()
            try: await asyncio.wait_for(self.process.wait(),4)
            except asyncio.TimeoutError: self.process.kill(); await self.process.wait()
        self.process=None; self.tools=[]
        if not keep_error: self.state="disconnected"; self.error=None

    async def call_tool(self,name:str,args:dict[str,Any])->dict[str,Any]:
        if self.state!="connected": await self.connect()
        return await self._request("tools/call",{"name":name,"arguments":args})

class MCPManager:
    def __init__(self): self.servers:dict[str,MCPProcess]={}
    def _configured(self): return load_config().get("mcp_servers",[])
    async def connect_all(self):
        for item in self._configured():
            if item.get("enabled",True) and item.get("auto_start",False):
                try: await self.connect_server(item["name"])
                except Exception: pass
    async def connect_server(self,name:str):
        item=next((x for x in self._configured() if x.get("name")==name),None)
        if not item: raise KeyError(f"Unknown MCP server: {name}")
        instance=self.servers.get(name) or MCPProcess(name=name,config=item); instance.config=item; self.servers[name]=instance
        return await instance.connect()
    async def disconnect_server(self,name:str):
        if name in self.servers: await self.servers[name].disconnect()
    async def disconnect_all(self):
        await asyncio.gather(*(x.disconnect() for x in self.servers.values()),return_exceptions=True)
    def server_status(self):
        result=[]
        for item in self._configured():
            process=self.servers.get(item.get("name",""))
            safe_args=list(item.get("args",[]))
            for index,arg in enumerate(safe_args):
                value=str(arg)
                if value.lower() in ("--api-key","--token","--password","--secret") and index+1<len(safe_args):
                    safe_args[index+1]="[REDACTED]"
                elif any(value.lower().startswith(prefix+"=") for prefix in ("--api-key","--token","--password","--secret")):
                    safe_args[index]=value.split("=",1)[0]+"=[REDACTED]"
            safe_env={key:("[REDACTED]" if any(word in key.lower() for word in ("key","token","secret","password")) else value) for key,value in (item.get("env") or {}).items()}
            result.append({**item,"args":safe_args,"env":safe_env,"state":process.state if process else "disconnected","tool_count":len(process.tools) if process else 0,"error":process.error if process else None})
        return result
    def all_tools(self, allow_network: bool = True):
        result=[]
        for server_name,server in self.servers.items():
            if server.state!="connected": continue
            if not allow_network and str(server.config.get("category","local")).lower()=="network": continue
            for tool in server.tools:
                result.append({"type":"function","function":{"name":f"{server_name}__{tool['name']}","description":tool.get("description",""),"parameters":tool.get("inputSchema") or {"type":"object","properties":{}}}})
        return result
    async def call(self,full_name:str,args:dict[str,Any]):
        if "__" not in full_name: raise ValueError("Invalid MCP tool identifier")
        server_name,tool_name=full_name.split("__",1)
        if server_name not in self.servers: await self.connect_server(server_name)
        return await self.servers[server_name].call_tool(tool_name,args)
    def tool_meta(self,full_name:str):
        if "__" not in full_name: return {}
        server_name,tool_name=full_name.split("__",1); server=self.servers.get(server_name)
        return next((x for x in server.tools if x.get("name")==tool_name),{}) if server else {}
    def save_server(self,value:dict[str,Any]):
        cfg=load_config(); rows=[x for x in cfg.get("mcp_servers",[]) if x.get("name")!=value.get("name")]; rows.append(value); cfg["mcp_servers"]=rows; save_config(cfg)
    def delete_server(self,name:str):
        cfg=load_config(); cfg["mcp_servers"]=[x for x in cfg.get("mcp_servers",[]) if x.get("name")!=name]; save_config(cfg)

mcp_manager=MCPManager()

def import_mcp_config(path:str)->list[dict[str,Any]]:
    from pathlib import Path
    data=json.loads(Path(path).expanduser().read_text(encoding="utf-8-sig")); raw=data.get("mcpServers",data.get("servers",{}))
    if isinstance(raw,list): return raw
    return [{"name":name,"command":v.get("command",""),"args":v.get("args",[]),"cwd":v.get("cwd"),"env":v.get("env",{}),"category":"network" if any(term in name.lower() for term in ("exa","browser","web","search")) else "local","enabled":True,"auto_start":False,"approval_mode":"ask"} for name,v in raw.items()]
