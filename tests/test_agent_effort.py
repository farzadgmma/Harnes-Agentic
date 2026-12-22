from __future__ import annotations

import asyncio
import json

import pytest

import app.agent as agent_module
from app.agent import AgentService


class FakeResponse:
    status_code = 200
    text = ""

    def json(self):
        return {"choices": [{"message": {"role": "assistant", "content": "done"}}]}


class CaptureClient:
    def __init__(self, captured):
        self.captured = captured

    async def __aenter__(self):
        return self

    async def __aexit__(self, *args):
        return None

    async def post(self, url, *, json, headers):
        self.captured.update({"url": url, "payload": json, "headers": headers})
        return FakeResponse()


@pytest.mark.parametrize("effort", ["low", "high", "xhigh", "off"])
def test_selected_effort_is_passed_to_llama_cpp_chat_template(monkeypatch, tmp_path, effort):
    captured = {}
    monkeypatch.setattr(agent_module.httpx, "AsyncClient", lambda **kwargs: CaptureClient(captured))
    monkeypatch.setattr(agent_module, "load_config", lambda: {
        "runtime": {
            "engine": "llama.cpp",
            "base_url": "http://127.0.0.1:1235/v1",
            "model_name": "qwen4",
            "temperature": 0.2,
            "api_key": "",
        },
        "permissions": {"allow_network_tools": False, "max_tool_rounds": 12},
    })
    monkeypatch.setattr(agent_module, "runtime_key", lambda: "test-key")
    monkeypatch.setattr(agent_module, "SESSIONS_DIR", tmp_path)
    monkeypatch.setattr(agent_module.mcp_manager, "all_tools", lambda **kwargs: [])

    service = AgentService()
    session = service.create_session("effort test")
    result = asyncio.run(service.send(session["id"], "سلام", effort=effort))

    assert result["status"] == "complete"
    expected = {"enable_thinking": False} if effort == "off" else {"reasoning_effort": effort}
    assert captured["payload"]["chat_template_kwargs"] == expected
    assert captured["url"] == "http://127.0.0.1:1235/v1/chat/completions"
    assert captured["headers"]["Authorization"] == "Bearer test-key"


def test_default_effort_leaves_the_model_template_default_unchanged(monkeypatch, tmp_path):
    captured = {}
    monkeypatch.setattr(agent_module.httpx, "AsyncClient", lambda **kwargs: CaptureClient(captured))
    monkeypatch.setattr(agent_module, "load_config", lambda: {
        "runtime": {"engine": "llama.cpp", "base_url": "http://127.0.0.1:1235/v1", "model_name": "qwen4"},
        "permissions": {"allow_network_tools": False},
    })
    monkeypatch.setattr(agent_module, "runtime_key", lambda: "test-key")
    monkeypatch.setattr(agent_module, "SESSIONS_DIR", tmp_path)
    monkeypatch.setattr(agent_module.mcp_manager, "all_tools", lambda **kwargs: [])

    service = AgentService()
    session = service.create_session("default effort")
    asyncio.run(service.send(session["id"], "hello", effort="default"))
    assert "chat_template_kwargs" not in captured["payload"]


def test_invalid_effort_is_rejected_before_any_model_request(monkeypatch, tmp_path):
    def should_not_create_client(**kwargs):
        raise AssertionError("Model API must not be called for invalid effort.")

    monkeypatch.setattr(agent_module.httpx, "AsyncClient", should_not_create_client)
    monkeypatch.setattr(agent_module, "SESSIONS_DIR", tmp_path)
    service = AgentService()
    session = service.create_session("invalid effort")
    with pytest.raises(ValueError, match="Unsupported reasoning effort"):
        asyncio.run(service.send(session["id"], "hello", effort="medium"))
