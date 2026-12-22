from __future__ import annotations

import asyncio
from types import SimpleNamespace

import pytest

import app.mcp_manager as mcp_module
from app.mcp_manager import MCPManager, _stable_hash


class FakeConnectedServer:
    def __init__(self, config):
        self.config = config
        self.state = "connected"
        self.process = SimpleNamespace(returncode=None)
        self.server_info = {"name": "fake-mcp", "version": "1.0"}
        self.connected_config_hash = _stable_hash(config)
        self.tools = []

    async def _request(self, method, params):
        assert method == "tools/list"
        return {"tools": self.tools}


def test_security_context_refreshes_tool_list_and_binds_server_schema_and_scope(monkeypatch, tmp_path):
    server_config = {
        "name": "demo",
        "command": "python",
        "args": ["server.py"],
        "cwd": str(tmp_path),
        "env": {},
        "category": "local",
    }
    settings = {"workspace": str(tmp_path / "workspace"), "mcp_servers": [server_config]}
    monkeypatch.setattr(mcp_module, "load_config", lambda: settings)

    server = FakeConnectedServer(server_config)
    server.tools = [
        {"name": "read", "inputSchema": {"type": "object", "properties": {"path": {"type": "string"}}}},
        {"name": "list", "inputSchema": {"type": "object", "properties": {"path": {"type": "string"}}}},
    ]
    manager = MCPManager()
    manager.servers["demo"] = server
    monkeypatch.setattr(manager, "_configured", lambda: settings["mcp_servers"])

    read_context = asyncio.run(manager.tool_security_context("demo__read"))
    list_context = asyncio.run(manager.tool_security_context("demo__list"))
    assert read_context["server_fingerprint"] == list_context["server_fingerprint"]
    assert read_context["schema_hash"] != list_context["schema_hash"]

    server.tools[0]["inputSchema"]["properties"]["path"]["minLength"] = 1
    changed_schema = asyncio.run(manager.tool_security_context("demo__read"))
    assert changed_schema["schema_hash"] != read_context["schema_hash"]

    settings["workspace"] = str(tmp_path / "another-workspace")
    changed_scope = asyncio.run(manager.tool_security_context("demo__read"))
    assert changed_scope["workspace_hash"] != changed_schema["workspace_hash"]

    settings["mcp_servers"][0]["command"] = "other-python"
    with pytest.raises(RuntimeError, match="configuration changed"):
        asyncio.run(manager.tool_security_context("demo__read"))
