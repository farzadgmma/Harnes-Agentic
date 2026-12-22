from __future__ import annotations

import asyncio
import hashlib
import json
import os
import re
import shutil
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from .config import ROOT, load_config, save_config


def _stable_hash(value: Any) -> str:
    payload = json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"), default=str)
    return hashlib.sha256(payload.encode("utf-8")).hexdigest()


@dataclass
class MCPProcess:
    name: str
    config: dict[str, Any]
    process: asyncio.subprocess.Process | None = None
    tools: list[dict[str, Any]] = field(default_factory=list)
    state: str = "disconnected"
    error: str | None = None
    next_id: int = 1
    lock: asyncio.Lock = field(default_factory=asyncio.Lock)
    stderr_task: asyncio.Task | None = None
    stderr_tail: list[str] = field(default_factory=list)
    server_info: dict[str, Any] = field(default_factory=dict)
    connected_config_hash: str | None = None

    async def _read_message(self, timeout: float = 120.0) -> dict[str, Any]:
        if not self.process or not self.process.stdout:
            raise RuntimeError("MCP process is not running")

        async def read_valid() -> dict[str, Any]:
            for _ in range(10000):
                line = await self.process.stdout.readline()
                if not line:
                    raise RuntimeError("MCP server closed stdout")
                try:
                    payload = json.loads(line.decode("utf-8", errors="replace").strip())
                    if isinstance(payload, dict) and "jsonrpc" in payload:
                        return payload
                except json.JSONDecodeError:
                    continue
            raise RuntimeError("MCP server emitted too many non-JSON lines before responding.")

        return await asyncio.wait_for(read_valid(), timeout=timeout)

    async def _request(self, method: str, params: dict[str, Any] | None = None) -> dict[str, Any]:
        if not self.process or not self.process.stdin:
            raise RuntimeError("MCP process is not connected")
        request_id = self.next_id
        self.next_id += 1
        packet = {"jsonrpc": "2.0", "id": request_id, "method": method, "params": params or {}}
        async with self.lock:
            self.process.stdin.write((json.dumps(packet, ensure_ascii=False) + "\n").encode("utf-8"))
            await self.process.stdin.drain()
            while True:
                response = await self._read_message()
                if response.get("id") == request_id:
                    if response.get("error"):
                        raise RuntimeError(str(response["error"]))
                    return response.get("result", {})

    async def _stderr_reader(self):
        if not self.process or not self.process.stderr:
            return
        while True:
            line = await self.process.stderr.readline()
            if not line:
                break
            self.stderr_tail.append(line.decode("utf-8", errors="replace").rstrip())
            self.stderr_tail = self.stderr_tail[-40:]

    @staticmethod
    def _resolve_command(command: str, args: list[str]) -> tuple[str, list[str]]:
        if command == "mna-python":
            return sys.executable, args
        if os.name == "nt" and command.lower() in ("npx", "npx.cmd"):
            node = shutil.which("node.exe") or shutil.which("node")
            if not node:
                raise FileNotFoundError("Node.js 20+ is required for npx-based MCP servers.")
            npx_cli = Path(node).parent / "node_modules" / "npm" / "bin" / "npx-cli.js"
            if not npx_cli.is_file():
                raise FileNotFoundError(f"Unable to locate npm's npx-cli.js next to Node.js: {npx_cli}")
            return node, [str(npx_cli), *args]
        return command, args

    async def connect(self) -> dict[str, Any]:
        await self.disconnect()
        configured_command = str(self.config.get("command", "")).strip()
        if not configured_command:
            raise ValueError("MCP command is required")
        configured_args = self.config.get("args", [])
        if not isinstance(configured_args, list):
            raise ValueError("MCP args must be an array")
        command, args = self._resolve_command(configured_command, [str(item) for item in configured_args])

        env = os.environ.copy()
        env.setdefault("MNA_ROOT", str(ROOT))
        env.setdefault("MNA_DATA_DIR", str(ROOT / "data"))
        if configured_command.lower() in ("npx", "npx.cmd"):
            env.setdefault("npm_config_loglevel", "silent")
        for key, value in (self.config.get("env") or {}).items():
            expanded = str(value).replace("${MNA_ROOT}", str(ROOT)).replace("${MNA_DATA_DIR}", str(ROOT / "data"))
            env[str(key)] = expanded
        cwd_value = self.config.get("cwd") or str(ROOT)
        cwd = str(cwd_value).replace("${MNA_ROOT}", str(ROOT)).replace("${MNA_DATA_DIR}", str(ROOT / "data"))

        try:
            self.process = await asyncio.create_subprocess_exec(
                command, *args,
                cwd=cwd, env=env,
                stdin=asyncio.subprocess.PIPE,
                stdout=asyncio.subprocess.PIPE,
                stderr=asyncio.subprocess.PIPE,
            )
            self.stderr_task = asyncio.create_task(self._stderr_reader())
            result = await self._request("initialize", {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": {"name": "MNA Studio", "version": "0.2.0"},
            })
            self.server_info = result.get("serverInfo") or {}
            if self.process and self.process.stdin:
                self.process.stdin.write((json.dumps({
                    "jsonrpc": "2.0", "method": "notifications/initialized", "params": {},
                }) + "\n").encode("utf-8"))
                await self.process.stdin.drain()
            tool_result = await self._request("tools/list", {})
            self.tools = tool_result.get("tools", [])
            self.connected_config_hash = _stable_hash(self.config)
            self.state = "connected"
            self.error = None
            return {
                "name": self.name,
                "state": self.state,
                "tool_count": len(self.tools),
                "server_info": result.get("serverInfo", {}),
            }
        except Exception as exc:
            self.state = "error"
            self.error = str(exc)
            if self.stderr_tail:
                self.error += "\n" + "\n".join(self.stderr_tail[-6:])
            await self.disconnect(keep_error=True)
            self.state = "error"
            raise RuntimeError(self.error) from exc

    async def disconnect(self, keep_error: bool = False):
        if self.process and self.process.returncode is None:
            self.process.terminate()
            try:
                await asyncio.wait_for(self.process.wait(), 4)
            except asyncio.TimeoutError:
                self.process.kill()
                await self.process.wait()
        self.process = None
        self.tools = []
        self.server_info = {}
        self.connected_config_hash = None
        if not keep_error:
            self.state = "disconnected"
            self.error = None

    async def call_tool(self, name: str, arguments: dict[str, Any]) -> dict[str, Any]:
        if self.state != "connected":
            await self.connect()
        return await self._request("tools/call", {"name": name, "arguments": arguments})


class MCPManager:
    def __init__(self):
        self.servers: dict[str, MCPProcess] = {}

    def _configured(self):
        return load_config().get("mcp_servers", [])

    async def connect_all(self):
        jobs = [
            self.connect_server(item["name"])
            for item in self._configured()
            if item.get("enabled", True) and item.get("auto_start", False)
        ]
        if jobs:
            await asyncio.gather(*jobs, return_exceptions=True)

    async def connect_server(self, name: str):
        item = next((entry for entry in self._configured() if entry.get("name") == name), None)
        if not item:
            raise KeyError(f"Unknown MCP server: {name}")
        instance = self.servers.get(name) or MCPProcess(name=name, config=item)
        instance.config = item
        self.servers[name] = instance
        return await instance.connect()

    async def disconnect_server(self, name: str):
        if name in self.servers:
            await self.servers[name].disconnect()

    async def disconnect_all(self):
        await asyncio.gather(*(server.disconnect() for server in self.servers.values()), return_exceptions=True)

    def server_status(self):
        result = []
        for item in self._configured():
            process = self.servers.get(item.get("name", ""))
            safe_args = list(item.get("args", []))
            for index, arg in enumerate(safe_args):
                value = str(arg)
                if value.lower() in ("--api-key", "--token", "--password", "--secret") and index + 1 < len(safe_args):
                    safe_args[index + 1] = "[REDACTED]"
                elif any(value.lower().startswith(prefix + "=") for prefix in ("--api-key", "--token", "--password", "--secret")):
                    safe_args[index] = value.split("=", 1)[0] + "=[REDACTED]"
            safe_env = {
                key: ("[REDACTED]" if any(word in key.lower() for word in ("key", "token", "secret", "password")) else value)
                for key, value in (item.get("env") or {}).items()
            }
            result.append({
                **item,
                "args": safe_args,
                "env": safe_env,
                "state": process.state if process else "disconnected",
                "tool_count": len(process.tools) if process else 0,
                "error": process.error if process else None,
            })
        return result

    def all_tools(self, allow_network: bool = True):
        result = []
        for server_name, server in self.servers.items():
            if server.state != "connected":
                continue
            if not allow_network and str(server.config.get("category", "local")).lower() == "network":
                continue
            for tool in server.tools:
                result.append({
                    "type": "function",
                    "function": {
                        "name": f"{server_name}__{tool['name']}",
                        "description": tool.get("description", ""),
                        "parameters": tool.get("inputSchema") or {"type": "object", "properties": {}},
                    },
                })
        return result

    async def call(self, full_name: str, arguments: dict[str, Any]):
        if "__" not in full_name:
            raise ValueError("Invalid MCP tool identifier")
        server_name, tool_name = full_name.split("__", 1)
        if server_name not in self.servers:
            await self.connect_server(server_name)
        return await self.servers[server_name].call_tool(tool_name, arguments)

    def tool_meta(self, full_name: str):
        if "__" not in full_name:
            return {}
        server_name, tool_name = full_name.split("__", 1)
        server = self.servers.get(server_name)
        return next((item for item in server.tools if item.get("name") == tool_name), {}) if server else {}

    @staticmethod
    def _session_safe_candidate(server_name: str, server: MCPProcess, tool: dict[str, Any]) -> bool:
        """Conservative opt-in classifier for session-scoped auto-approval.

        MCP annotations are hints, not security boundaries. This deliberately accepts
        only local, no-argument, explicitly read-only tools and rejects operational
        verbs even when a server incorrectly marks them as read-only.
        """
        if server.state != "connected":
            return False
        if str(server.config.get("category", "local")).lower() != "local":
            return False

        annotations = tool.get("annotations") or {}
        if annotations.get("readOnlyHint") is not True:
            return False
        if annotations.get("destructiveHint") is True or annotations.get("openWorldHint") is True:
            return False

        tool_name = str(tool.get("name") or "")
        description = str(tool.get("description") or "")
        identity = f"{server_name} {tool_name}".lower()
        forbidden_name = re.compile(
            r"(?:^|[^a-z])(?:run|exec|execute|command|shell|terminal|write|edit|delete|remove|"
            r"create|update|install|uninstall|download|upload|send|deploy|kill|restart|shutdown|"
            r"format|patch|modify|move|copy|rename|service|registry)(?:$|[^a-z])",
            re.IGNORECASE,
        )
        forbidden_description = re.compile(
            r"\b(?:write|edit|delete|remove|create|update|install|uninstall|download|upload|"
            r"send|deploy|kill|restart|shutdown|format|patch|modify|move|copy|rename|execute|"
            r"launch|terminate)\b",
            re.IGNORECASE,
        )
        if forbidden_name.search(identity) or forbidden_description.search(description):
            return False

        schema = tool.get("inputSchema") or {}
        properties = schema.get("properties") or {}
        required = schema.get("required") or []
        # No arguments means the model cannot redirect a supposedly read-only tool
        # to arbitrary paths, hosts, commands, or resources.
        if properties or required:
            return False
        return True

    def is_session_safe_tool(self, full_name: str) -> bool:
        if "__" not in full_name:
            return False
        server_name, tool_name = full_name.split("__", 1)
        server = self.servers.get(server_name)
        if not server:
            return False
        tool = next((item for item in server.tools if item.get("name") == tool_name), None)
        return bool(tool and self._session_safe_candidate(server_name, server, tool))

    async def session_safe_tool_catalog(self) -> dict[str, dict[str, str]]:
        """Snapshot currently connected safe tools with server/schema/workspace bindings."""
        grants: dict[str, dict[str, str]] = {}
        for server_name, server in list(self.servers.items()):
            for tool in list(server.tools):
                full_name = f"{server_name}__{tool.get('name', '')}"
                if not self._session_safe_candidate(server_name, server, tool):
                    continue
                try:
                    context = await self.tool_security_context(full_name)
                    refreshed = self.tool_meta(full_name)
                    if self._session_safe_candidate(server_name, server, refreshed):
                        grants[full_name] = context
                except (RuntimeError, ValueError, KeyError):
                    continue
        return grants

    async def tool_security_context(self, full_name: str) -> dict[str, str]:
        if "__" not in full_name:
            raise ValueError("Invalid MCP tool identifier")
        server_name, tool_name = full_name.split("__", 1)
        server = self.servers.get(server_name)
        if not server or server.state != "connected" or not server.process or server.process.returncode is not None:
            raise RuntimeError("The MCP server is not connected; a new tool proposal is required.")
        configured = next((item for item in self._configured() if item.get("name") == server_name), None)
        if configured is None or _stable_hash(configured) != server.connected_config_hash:
            raise RuntimeError("The MCP server configuration changed after connection; reconnect before approving tools.")
        tool_result = await server._request("tools/list", {})
        server.tools = tool_result.get("tools", [])
        tool = next((item for item in server.tools if item.get("name") == tool_name), None)
        if tool is None:
            raise RuntimeError("The MCP tool is no longer advertised by the connected server.")
        workspace = Path(load_config().get("workspace", str(ROOT / "workspace"))).expanduser().resolve()
        identity = {"config": configured, "server_info": server.server_info, "server_name": server_name}
        return {
            "server_fingerprint": _stable_hash(identity),
            "schema_hash": _stable_hash({"name": tool_name, "inputSchema": tool.get("inputSchema") or {}}),
            "workspace_hash": _stable_hash(os.path.normcase(str(workspace))),
        }

    async def call_approved(self, full_name: str, arguments: dict[str, Any], expected_context: dict[str, str]):
        current_context = await self.tool_security_context(full_name)
        if any(current_context.get(key) != expected_context.get(key) for key in ("server_fingerprint", "schema_hash", "workspace_hash")):
            raise RuntimeError("Approval context changed immediately before execution; tool was not called.")
        server_name, tool_name = full_name.split("__", 1)
        server = self.servers[server_name]
        if not server.process or server.process.returncode is not None or server.state != "connected":
            raise RuntimeError("The approved MCP process disconnected; tool was not retried or reconnected.")
        return await server._request("tools/call", {"name": tool_name, "arguments": arguments})

    def save_server(self, value: dict[str, Any]):
        cfg = load_config()
        servers = [item for item in cfg.get("mcp_servers", []) if item.get("name") != value.get("name")]
        servers.append(value)
        cfg["mcp_servers"] = servers
        save_config(cfg)

    def delete_server(self, name: str):
        cfg = load_config()
        cfg["mcp_servers"] = [item for item in cfg.get("mcp_servers", []) if item.get("name") != name]
        save_config(cfg)


mcp_manager = MCPManager()


def import_mcp_config(path: str) -> list[dict[str, Any]]:
    source = Path(path).expanduser()
    data = json.loads(source.read_text(encoding="utf-8-sig"))
    raw = data.get("mcpServers", data.get("servers", {}))
    if isinstance(raw, list):
        return raw
    servers = []
    for name, value in raw.items():
        servers.append({
            "name": name,
            "command": value.get("command", ""),
            "args": value.get("args", []),
            "cwd": value.get("cwd"),
            "env": value.get("env", {}),
            "category": value.get("category") or ("network" if any(term in name.lower() for term in ("exa", "browser", "web", "search", "context7", "playwright")) else "local"),
            "enabled": value.get("enabled", True),
            "auto_start": value.get("auto_start", False),
            "approval_mode": value.get("approval_mode", "ask"),
        })
    return servers
