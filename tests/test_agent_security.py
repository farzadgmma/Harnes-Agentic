import asyncio
import json
from typing import Any

from app import agent as agent_module
from app.agent import AgentService
from app.config import public_config


class FakeResponse:
    status_code = 200
    text = ""

    def __init__(self, data: dict[str, Any]):
        self._data = data

    def json(self):
        return self._data


class FakeAsyncClient:
    def __init__(self, responses):
        self.responses = responses

    async def __aenter__(self):
        return self

    async def __aexit__(self, *args):
        return None

    async def post(self, *args, **kwargs):
        return FakeResponse(next(self.responses))


class FakeMCP:
    def __init__(self):
        self.calls = []

    def all_tools(self, allow_network=True):
        return [{
            "type": "function",
            "function": {
                "name": "testserver__write_file",
                "description": "Write a file for test",
                "parameters": {"type": "object", "properties": {"path": {"type": "string"}}},
            },
        }]

    def tool_meta(self, name):
        return {
            "inputSchema": {"type": "object", "properties": {"path": {"type": "string"}}},
            "annotations": {"readOnlyHint": True, "destructiveHint": False},
        }

    async def tool_security_context(self, name):
        return {
            "server_fingerprint": "connector-v1",
            "schema_hash": "schema-v1",
            "workspace_hash": "workspace-v1",
        }

    async def call(self, name, arguments):
        self.calls.append((name, arguments))
        return {"content": [{"type": "text", "text": "created"}]}

    async def call_approved(self, name, arguments, expected_context):
        assert expected_context == await self.tool_security_context(name)
        return await self.call(name, arguments)


def test_read_only_annotation_does_not_bypass_explicit_approval(monkeypatch, tmp_path):
    async def scenario():
        responses = iter([
            {"choices": [{"message": {
                "role": "assistant",
                "content": None,
                "tool_calls": [{
                    "id": "call-test-1",
                    "type": "function",
                    "function": {
                        "name": "testserver__write_file",
                        "arguments": json.dumps({"path": "workspace/result.txt"}),
                    },
                }],
            }}]},
            {"choices": [{"message": {
                "role": "assistant", "content": "The approved tool completed."
            }}]},
        ])
        monkeypatch.setattr(
            agent_module.httpx, "AsyncClient",
            lambda **kwargs: FakeAsyncClient(responses),
        )
        monkeypatch.setattr(agent_module, "load_config", lambda: {
            "runtime": {
                "base_url": "http://127.0.0.1:1235/v1",
                "model_name": "test",
            },
            "permissions": {
                "auto_approve_read_only": True,
                "allow_network_tools": True,
                "max_tool_rounds": 12,
            },
        })
        monkeypatch.setattr(agent_module, "runtime_key", lambda: "test-key")
        monkeypatch.setattr(agent_module, "SESSIONS_DIR", tmp_path)
        fake_mcp = FakeMCP()
        monkeypatch.setattr(agent_module, "mcp_manager", fake_mcp)

        service = AgentService()
        session = service.create_session("approval test")
        pending = await service.send(session["id"], "Create a small test file.")

        assert pending["status"] == "approval_required"
        assert pending["approval"]["tool"] == "testserver__write_file"
        assert fake_mcp.calls == []

        completed = await service.decide(pending["approval"]["id"], approve=True)

        assert completed["status"] == "complete"
        assert completed["message"] == "The approved tool completed."
        assert len(fake_mcp.calls) == 1
        assert fake_mcp.calls[0][1] == {"path": "workspace/result.txt"}

    asyncio.run(scenario())


def test_public_config_redacts_secrets():
    config = {
        "runtime": {"api_key": "runtime-secret"},
        "mcp_servers": [{
            "name": "private",
            "args": ["--token", "do-not-leak"],
            "env": {"API_KEY": "do-not-leak", "MODE": "safe"},
        }],
    }
    safe = public_config(config)
    assert "api_key" not in safe["runtime"]
    assert safe["mcp_servers"][0]["env"]["API_KEY"] == "[REDACTED]"
    assert safe["mcp_servers"][0]["env"]["MODE"] == "safe"
    assert safe["mcp_servers"][0]["args"][1] == "[REDACTED]"
    assert config["mcp_servers"][0]["env"]["API_KEY"] == "do-not-leak"
