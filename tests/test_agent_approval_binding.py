from __future__ import annotations

import asyncio
import json
from typing import Any

import pytest

from app import agent as agent_module
from app.agent import AgentService


class FakeResponse:
    status_code = 200
    text = ""

    def json(self):
        return {
            "choices": [{
                "message": {
                    "role": "assistant",
                    "content": None,
                    "tool_calls": [{
                        "id": "call-binding-1",
                        "type": "function",
                        "function": {
                            "name": "testserver__read_file",
                            "arguments": json.dumps({"path": "workspace/readme.txt"}),
                        },
                    }],
                }
            }]
        }


class FakeFinalResponse:
    status_code = 200
    text = ""

    def json(self):
        return {"choices": [{"message": {"role": "assistant", "content": "The proposal was rejected."}}]}


class FakeAsyncClient:
    def __init__(self, responses):
        self.responses = responses

    async def __aenter__(self):
        return self

    async def __aexit__(self, *args):
        return None

    async def post(self, *args, **kwargs):
        return next(self.responses)


class FakeMCP:
    def __init__(self):
        self.calls: list[tuple[str, dict[str, Any]]] = []
        self.server_fingerprint = "server-v1"
        self.schema_hash = "schema-v1"
        self.workspace_hash = "workspace-v1"

    def all_tools(self, allow_network=True):
        return [{"type": "function", "function": {"name": "testserver__read_file", "parameters": {"type": "object"}}}]

    async def tool_security_context(self, name):
        return {
            "server_fingerprint": self.server_fingerprint,
            "schema_hash": self.schema_hash,
            "workspace_hash": self.workspace_hash,
        }

    async def call(self, name, arguments):
        self.calls.append((name, arguments))
        return {"content": [{"type": "text", "text": "read"}]}

    async def call_approved(self, name, arguments, expected_context):
        if expected_context != await self.tool_security_context(name):
            raise RuntimeError("stale approval")
        return await self.call(name, arguments)


def _create_pending_approval(monkeypatch, tmp_path):
    fake_mcp = FakeMCP()
    responses = iter([FakeResponse(), FakeFinalResponse()])
    monkeypatch.setattr(agent_module.httpx, "AsyncClient", lambda **kwargs: FakeAsyncClient(responses))
    monkeypatch.setattr(agent_module, "load_config", lambda: {
        "runtime": {"base_url": "http://127.0.0.1:1235/v1", "model_name": "test"},
        "permissions": {
            "auto_approve_read_only": True,
            "allow_network_tools": True,
            "max_tool_rounds": 12,
        },
    })
    monkeypatch.setattr(agent_module, "runtime_key", lambda: "test-key")
    monkeypatch.setattr(agent_module, "SESSIONS_DIR", tmp_path)
    monkeypatch.setattr(agent_module, "mcp_manager", fake_mcp)
    service = AgentService()
    session = service.create_session("approval binding test")
    pending = asyncio.run(service.send(session["id"], "Read the file."))
    assert pending["status"] == "approval_required"
    return service, fake_mcp, pending["approval"]["id"]


@pytest.mark.parametrize("change", ["server", "schema", "workspace", "arguments", "expiry"])
def test_approval_cannot_execute_after_bound_context_changes(monkeypatch, tmp_path, change):
    service, fake_mcp, approval_id = _create_pending_approval(monkeypatch, tmp_path)
    item = service.pending[approval_id]
    if change == "server":
        fake_mcp.server_fingerprint = "server-v2"
    elif change == "schema":
        fake_mcp.schema_hash = "schema-v2"
    elif change == "workspace":
        fake_mcp.workspace_hash = "workspace-v2"
    elif change == "arguments":
        item["arguments"]["path"] = "workspace/other.txt"
    elif change == "expiry":
        item["expires_at"] = 0

    with pytest.raises(ValueError):
        asyncio.run(service.decide(approval_id, approve=True))
    assert fake_mcp.calls == []
    assert approval_id not in service.pending


def test_rejected_approval_never_calls_mcp(monkeypatch, tmp_path):
    service, fake_mcp, approval_id = _create_pending_approval(monkeypatch, tmp_path)
    result = asyncio.run(service.decide(approval_id, approve=False))
    assert result["status"] == "complete"
    assert fake_mcp.calls == []
    with pytest.raises(KeyError):
        asyncio.run(service.decide(approval_id, approve=True))
