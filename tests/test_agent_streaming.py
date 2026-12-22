from __future__ import annotations

import asyncio
import json

import app.agent as agent_module
import app.streaming as streaming_module
from app.streaming import StreamingAgentService


class FakeStreamResponse:
    status_code = 200

    def __init__(self, lines):
        self.lines = lines

    async def __aenter__(self):
        return self

    async def __aexit__(self, *args):
        return None

    async def aiter_lines(self):
        for line in self.lines:
            yield line

    async def aread(self):
        return b""


class FakeStreamingClient:
    def __init__(self, captured, lines):
        self.captured = captured
        self.lines = lines

    async def __aenter__(self):
        return self

    async def __aexit__(self, *args):
        return None

    def stream(self, method, url, *, json, headers):
        self.captured.update({"method": method, "url": url, "payload": json, "headers": headers})
        return FakeStreamResponse(self.lines)


def sse_line(chunk):
    return "data: " + json.dumps(chunk, ensure_ascii=False)


def assistant_chunk(delta, finish_reason=None):
    return {
        "choices": [{
            "delta": delta,
            "finish_reason": finish_reason,
        }]
    }


def configure(monkeypatch, tmp_path, client_factory, tools=None):
    monkeypatch.setattr(agent_module, "SESSIONS_DIR", tmp_path)
    monkeypatch.setattr(streaming_module, "load_config", lambda: {
        "runtime": {
            "engine": "llama.cpp",
            "base_url": "http://127.0.0.1:1235/v1",
            "model_name": "qwen4",
            "temperature": 0.2,
            "api_key": "",
        },
        "permissions": {"allow_network_tools": False, "max_tool_rounds": 12},
    })
    monkeypatch.setattr(streaming_module, "runtime_key", lambda: "test-key")
    monkeypatch.setattr(streaming_module.httpx, "AsyncClient", client_factory)
    monkeypatch.setattr(
        streaming_module.mcp_manager,
        "all_tools",
        lambda **kwargs: tools or [],
    )


def collect(generator):
    async def run():
        return [event async for event in generator]
    return asyncio.run(run())


def test_streaming_emits_visible_deltas_and_never_exposes_private_reasoning(monkeypatch, tmp_path):
    captured = {}
    lines = [
        sse_line(assistant_chunk({"reasoning_content": "private model reasoning"})),
        sse_line(assistant_chunk({"content": "Visible answer: "})),
        sse_line(assistant_chunk({"content": "<thi"})),
        sse_line(assistant_chunk({"content": "nk>private thought</think>done"})),
        "data: [DONE]",
    ]
    configure(
        monkeypatch,
        tmp_path,
        lambda **kwargs: FakeStreamingClient(captured, lines),
    )

    service = StreamingAgentService()
    session = service.create_session("stream test")
    events = collect(service.stream_send(session["id"], "hello"))

    assert captured["payload"]["stream"] is True
    assert captured["url"] == "http://127.0.0.1:1235/v1/chat/completions"
    assert captured["headers"]["Authorization"] == "Bearer test-key"
    assert any(event["type"] == "model.reasoning" for event in events)
    deltas = [event["payload"]["text"] for event in events if event["type"] == "model.token_delta"]
    visible = "".join(deltas)
    assert visible == "Visible answer: done"
    assert "private model reasoning" not in json.dumps(events)
    assert "private thought" not in json.dumps(events)
    assert events[-1]["type"] == "turn.completed"


def test_streaming_tool_call_creates_argument_bound_approval(monkeypatch, tmp_path):
    captured = {}
    tool_payload = {
        "type": "function",
        "function": {
            "name": "get_powershell_info",
            "description": "Read PowerShell version information",
            "parameters": {"type": "object", "properties": {}},
        },
    }
    lines = [
        sse_line(assistant_chunk({
            "content": "I will inspect the PowerShell environment before answering.",
            "tool_calls": [{
                "index": 0,
                "id": "call-abc",
                "type": "function",
                "function": {"name": "get_powershell_info", "arguments": "{\"mode\":"},
            }],
        })),
        sse_line(assistant_chunk({
            "tool_calls": [{
                "index": 0,
                "function": {"arguments": "\"read-only\"}"},
            }],
        })),
        "data: [DONE]",
    ]
    configure(
        monkeypatch,
        tmp_path,
        lambda **kwargs: FakeStreamingClient(captured, lines),
        tools=[tool_payload],
    )

    async def security_context(name):
        assert name == "get_powershell_info"
        return {
            "server_fingerprint": "server-1",
            "schema_hash": "schema-1",
            "workspace_hash": "workspace-1",
        }

    monkeypatch.setattr(streaming_module.mcp_manager, "tool_security_context", security_context)
    service = StreamingAgentService()
    session = service.create_session("tool approval")
    events = collect(service.stream_send(session["id"], "inspect powershell"))

    approval_event = next(event for event in events if event["type"] == "approval.required")
    approval = approval_event["payload"]["approval"]
    assert approval["tool"] == "get_powershell_info"
    assert approval["arguments"] == {"mode": "read-only"}
    assert approval["id"] in service.pending
    assert any(event["type"] == "tool.proposed" for event in events)
    assert captured["payload"]["stream"] is True


def test_approved_tool_result_is_redacted_in_trace_then_model_continues(monkeypatch, tmp_path):
    captured = {}
    tool_payload = {
        "type": "function",
        "function": {
            "name": "inspect_env",
            "description": "Read a small environment summary",
            "parameters": {"type": "object", "properties": {}},
        },
    }
    first_lines = [
        sse_line(assistant_chunk({
            "tool_calls": [{
                "index": 0,
                "id": "call-env",
                "type": "function",
                "function": {"name": "inspect_env", "arguments": "{}"},
            }],
        })),
        "data: [DONE]",
    ]
    second_lines = [
        sse_line(assistant_chunk({"content": "The inspection completed successfully."})),
        "data: [DONE]",
    ]
    clients = [first_lines, second_lines]

    def client_factory(**kwargs):
        return FakeStreamingClient(captured, clients.pop(0))

    configure(monkeypatch, tmp_path, client_factory, tools=[tool_payload])

    async def security_context(name):
        return {
            "server_fingerprint": "server-1",
            "schema_hash": "schema-1",
            "workspace_hash": "workspace-1",
        }

    async def call_approved(name, args, context):
        return {"status": "ok", "api_key": "do-not-show-this"}

    monkeypatch.setattr(streaming_module.mcp_manager, "tool_security_context", security_context)
    monkeypatch.setattr(streaming_module.mcp_manager, "call_approved", call_approved)

    service = StreamingAgentService()
    session = service.create_session("tool continuation")
    initial = collect(service.stream_send(session["id"], "inspect"))
    approval = next(event["payload"]["approval"] for event in initial if event["type"] == "approval.required")

    continued = collect(service.stream_decide(approval["id"], True))
    serialized = json.dumps(continued, ensure_ascii=False)

    assert any(event["type"] == "tool.started" for event in continued)
    completion = next(event for event in continued if event["type"] == "tool.completed")
    assert "[REDACTED]" in completion["payload"]["preview"]
    assert "do-not-show-this" not in serialized
    assert any(event["type"] == "turn.completed" for event in continued)
    stored = service.get_session(session["id"])
    assert stored["messages"][-1]["role"] == "assistant"
    assert stored["messages"][-1]["content"] == "The inspection completed successfully."



def test_streaming_off_effort_disables_qwen_thinking_without_conflicting_kwargs(monkeypatch, tmp_path):
    captured = {}
    lines = [
        sse_line(assistant_chunk({"content": "done"})),
        "data: [DONE]",
    ]
    configure(
        monkeypatch,
        tmp_path,
        lambda **kwargs: FakeStreamingClient(captured, lines),
    )

    service = StreamingAgentService()
    session = service.create_session("off effort test")
    events = collect(service.stream_send(session["id"], "hello", effort="off"))

    assert captured["payload"]["chat_template_kwargs"] == {"enable_thinking": False}
    assert events[-1]["type"] == "turn.completed"
