from __future__ import annotations

import asyncio
import json

import app.agent as agent_module
import app.streaming as streaming_module
from app.mcp_manager import MCPManager, MCPProcess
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


def assistant_chunk(delta):
    return {"choices": [{"delta": delta, "finish_reason": None}]}


def test_safe_candidate_requires_local_noarg_readonly_and_non_operational_tool():
    manager = MCPManager()
    safe_server = MCPProcess(
        name="windows-powershell",
        config={"category": "local"},
        state="connected",
        tools=[],
    )
    safe_tool = {
        "name": "get_powershell_info",
        "description": "Returns current host and PowerShell version information.",
        "inputSchema": {"type": "object", "properties": {}},
        "annotations": {
            "readOnlyHint": True,
            "destructiveHint": False,
            "openWorldHint": False,
        },
    }
    assert manager._session_safe_candidate("windows-powershell", safe_server, safe_tool)

    terminal_tool = {
        **safe_tool,
        "name": "run_powershell_command",
        "description": "Read-only command runner",
    }
    assert not manager._session_safe_candidate("windows-powershell", safe_server, terminal_tool)

    parameterized_tool = {
        **safe_tool,
        "inputSchema": {
            "type": "object",
            "properties": {"path": {"type": "string"}},
            "required": ["path"],
        },
    }
    assert not manager._session_safe_candidate("windows-powershell", safe_server, parameterized_tool)

    network_server = MCPProcess(
        name="remote-read",
        config={"category": "network"},
        state="connected",
        tools=[],
    )
    assert not manager._session_safe_candidate("remote-read", network_server, safe_tool)

    destructive_tool = {
        **safe_tool,
        "annotations": {"readOnlyHint": True, "destructiveHint": True},
    }
    assert not manager._session_safe_candidate("windows-powershell", safe_server, destructive_tool)


def configure(monkeypatch, tmp_path, client_factory, tools):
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
    monkeypatch.setattr(streaming_module.mcp_manager, "all_tools", lambda **kwargs: tools)


def collect(generator):
    async def run():
        return [event async for event in generator]
    return asyncio.run(run())


def test_session_safe_grant_auto_executes_only_bound_readonly_tool_and_continues(monkeypatch, tmp_path):
    captured = {}
    safe_tool = {
        "type": "function",
        "function": {
            "name": "local__get_powershell_info",
            "description": "Returns current host information.",
            "parameters": {"type": "object", "properties": {}},
        },
    }
    first_lines = [
        sse_line(assistant_chunk({
            "tool_calls": [{
                "index": 0,
                "id": "call-safe",
                "type": "function",
                "function": {"name": "local__get_powershell_info", "arguments": "{}"},
            }],
        })),
        "data: [DONE]",
    ]
    second_lines = [
        sse_line(assistant_chunk({"content": "PowerShell is available and ready."})),
        "data: [DONE]",
    ]
    clients = [first_lines, second_lines]

    def client_factory(**kwargs):
        return FakeStreamingClient(captured, clients.pop(0))

    configure(monkeypatch, tmp_path, client_factory, [safe_tool])
    context = {
        "server_fingerprint": "server-1",
        "schema_hash": "schema-1",
        "workspace_hash": "workspace-1",
    }
    calls = []

    async def security_context(name):
        assert name == "local__get_powershell_info"
        return context

    async def call_approved(name, arguments, expected_context):
        assert arguments == {}
        assert expected_context == context
        calls.append(name)
        return {"version": "5.1"}

    monkeypatch.setattr(streaming_module.mcp_manager, "tool_security_context", security_context)
    monkeypatch.setattr(streaming_module.mcp_manager, "is_session_safe_tool", lambda name: name == "local__get_powershell_info")
    monkeypatch.setattr(streaming_module.mcp_manager, "call_approved", call_approved)

    service = StreamingAgentService()
    session = service.create_session("safe session")
    service.session_safe_grants[session["id"]] = {
        "local__get_powershell_info": context,
    }
    events = collect(service.stream_send(session["id"], "Check the PowerShell version."))

    types = [event["type"] for event in events]
    assert "tool.auto_approved" in types
    assert "approval.required" not in types
    assert "tool.started" in types
    assert "tool.completed" in types
    assert types[-1] == "turn.completed"
    assert calls == ["local__get_powershell_info"]
    assert service.get_session(session["id"])["messages"][-1]["content"] == "PowerShell is available and ready."


def test_session_safe_grant_does_not_auto_approve_terminal_or_nonempty_arguments(monkeypatch, tmp_path):
    captured = {}
    tool = {
        "type": "function",
        "function": {
            "name": "local__get_powershell_info",
            "description": "Returns current host information.",
            "parameters": {"type": "object", "properties": {}},
        },
    }
    lines = [
        sse_line(assistant_chunk({
            "tool_calls": [{
                "index": 0,
                "id": "call-extra",
                "type": "function",
                "function": {
                    "name": "local__get_powershell_info",
                    "arguments": "{\"unexpected\":\"value\"}",
                },
            }],
        })),
        "data: [DONE]",
    ]
    configure(monkeypatch, tmp_path, lambda **kwargs: FakeStreamingClient(captured, lines), [tool])
    context = {
        "server_fingerprint": "server-1",
        "schema_hash": "schema-1",
        "workspace_hash": "workspace-1",
    }

    async def security_context(name):
        return context

    monkeypatch.setattr(streaming_module.mcp_manager, "tool_security_context", security_context)
    monkeypatch.setattr(streaming_module.mcp_manager, "is_session_safe_tool", lambda name: True)

    def must_not_execute(*args, **kwargs):
        raise AssertionError("Untrusted arguments must not be auto-executed.")

    monkeypatch.setattr(streaming_module.mcp_manager, "call_approved", must_not_execute)
    service = StreamingAgentService()
    session = service.create_session("unsafe arguments")
    service.session_safe_grants[session["id"]] = {
        "local__get_powershell_info": context,
    }
    events = collect(service.stream_send(session["id"], "Check the version with extra args."))

    assert any(event["type"] == "approval.required" for event in events)
    assert not any(event["type"] == "tool.auto_approved" for event in events)


def test_session_safe_auto_approval_is_volatile_and_revocable(monkeypatch, tmp_path):
    monkeypatch.setattr(agent_module, "SESSIONS_DIR", tmp_path)
    service = StreamingAgentService()
    session = service.create_session("permission scope")
    grants = {"local__get_powershell_info": {
        "server_fingerprint": "server-1",
        "schema_hash": "schema-1",
        "workspace_hash": "workspace-1",
    }}

    async def catalog():
        return grants

    monkeypatch.setattr(streaming_module.mcp_manager, "session_safe_tool_catalog", catalog)
    enabled = asyncio.run(service.enable_session_safe_tools(session["id"]))
    assert enabled == ["local__get_powershell_info"]
    assert session["id"] in service.session_safe_grants

    service.disable_session_safe_tools(session["id"])
    assert session["id"] not in service.session_safe_grants
    assert StreamingAgentService().session_safe_grants == {}


def test_stale_approval_cannot_enable_session_safe_mode(monkeypatch, tmp_path):
    service = StreamingAgentService()
    session = service.create_session("stale trust grant")
    approval_id = "stale-approval"
    original = {
        "server_fingerprint": "server-v1",
        "schema_hash": "schema-v1",
        "workspace_hash": "workspace-v1",
    }
    changed = {
        "server_fingerprint": "server-v2",
        "schema_hash": "schema-v1",
        "workspace_hash": "workspace-v1",
    }
    arguments = {}
    service.pending[approval_id] = {
        "session_id": session["id"],
        "tool_call_id": "call-stale",
        "name": "local__get_powershell_info",
        "arguments": arguments,
        "arguments_hash": streaming_module._canonical_hash(arguments),
        "security_context": original,
        "rounds": 0,
        "effort": "default",
        "effective_effort": "high",
        "created_at": 1.0,
        "expires_at": 9999999999.0,
    }
    catalog_calls = []

    async def changed_context(name):
        return changed

    async def catalog():
        catalog_calls.append(True)
        return {"local__get_powershell_info": changed}

    monkeypatch.setattr(streaming_module.mcp_manager, "tool_security_context", changed_context)
    monkeypatch.setattr(streaming_module.mcp_manager, "session_safe_tool_catalog", catalog)
    events = collect(service.stream_decide(approval_id, True, trust_safe_for_session=True))

    assert any(event["type"] == "error" for event in events)
    assert not any(event["type"] == "session.safe_auto_approval_enabled" for event in events)
    assert catalog_calls == []
    assert session["id"] not in service.session_safe_grants
