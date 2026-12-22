from __future__ import annotations

import json
import re
import time
import uuid
from typing import Any, AsyncIterator

import httpx

from .agent import (
    APPROVAL_TTL_SECONDS,
    SECURITY_CONTEXT_FIELDS,
    SYSTEM_PROMPT,
    VALID_EFFORTS,
    AgentService,
    _canonical_hash,
    chat_template_kwargs_for_effort,
)
from .config import load_config, runtime_key
from .mcp_manager import mcp_manager


_SECRET_KEY = re.compile(r"(?:api[_-]?key|token|password|secret|authorization|private[_-]?key)", re.I)
_BEARER_VALUE = re.compile(r"(?i)\bBearer\s+[A-Za-z0-9._~+/-]+=*")
_PRIVATE_OPEN = ("<think>", "<analysis>", "<reasoning>")
_PRIVATE_CLOSE = ("</think>", "</analysis>", "</reasoning>")


def _event(event_type: str, **payload: Any) -> dict[str, Any]:
    return {"type": event_type, "at": time.time(), "payload": payload}


def _redact(value: Any, key: str = "") -> Any:
    if key and _SECRET_KEY.search(key):
        return "[REDACTED]"
    if isinstance(value, dict):
        return {str(k): _redact(v, str(k)) for k, v in value.items()}
    if isinstance(value, list):
        return [_redact(v) for v in value]
    if isinstance(value, tuple):
        return [_redact(v) for v in value]
    if isinstance(value, str):
        return _BEARER_VALUE.sub("Bearer [REDACTED]", value)
    return value


def _safe_preview(value: Any, limit: int = 4000) -> str:
    try:
        rendered = json.dumps(_redact(value), ensure_ascii=False, indent=2, default=str)
    except (TypeError, ValueError):
        rendered = str(value)
    return rendered[:limit]


class _VisibleTextFilter:
    """Remove common hidden-reasoning tags even when they are split across SSE chunks."""

    def __init__(self) -> None:
        self.buffer = ""
        self.hidden = False
        self.keep = max(*(len(x) for x in _PRIVATE_OPEN), *(len(x) for x in _PRIVATE_CLOSE)) - 1

    def feed(self, chunk: str) -> str:
        self.buffer += chunk
        visible: list[str] = []
        while self.buffer:
            tags = _PRIVATE_CLOSE if self.hidden else _PRIVATE_OPEN
            matches = [(self.buffer.find(tag), tag) for tag in tags if self.buffer.find(tag) >= 0]
            if matches:
                position, tag = min(matches, key=lambda item: item[0])
                if self.hidden:
                    self.buffer = self.buffer[position + len(tag):]
                    self.hidden = False
                else:
                    visible.append(self.buffer[:position])
                    self.buffer = self.buffer[position + len(tag):]
                    self.hidden = True
                continue
            if len(self.buffer) <= self.keep:
                break
            cut = len(self.buffer) - self.keep
            if not self.hidden:
                visible.append(self.buffer[:cut])
            self.buffer = self.buffer[cut:]
            break
        return "".join(visible)

    def flush(self) -> str:
        remainder = "" if self.hidden else self.buffer
        self.buffer = ""
        return remainder


class StreamingAgentService(AgentService):
    """Streaming adapter over the existing approval-bound local agent service."""

    def __init__(self) -> None:
        super().__init__()
        self.active_sessions: set[str] = set()
        # Volatile, session-scoped grants. Server restarts revoke them by design.
        self.session_safe_grants: dict[str, dict[str, dict[str, str]]] = {}

    async def enable_session_safe_tools(self, sid: str) -> list[str]:
        self.get_session(sid)
        grants = await mcp_manager.session_safe_tool_catalog()
        self.session_safe_grants[sid] = grants
        return sorted(grants)

    def disable_session_safe_tools(self, sid: str) -> None:
        self.session_safe_grants.pop(sid, None)

    async def stream_send(
        self,
        sid: str,
        message: str,
        effort: str = "default",
        effective_effort: str | None = None,
    ) -> AsyncIterator[dict[str, Any]]:
        if not message.strip():
            yield _event("error", message="Message cannot be empty.")
            return
        if sid in self.active_sessions:
            yield _event("error", message="This session already has an active turn.")
            return
        effort = str(effort or "default").lower()
        if effort not in VALID_EFFORTS:
            yield _event("error", message="Unsupported reasoning effort.")
            return
        try:
            session = self.get_session(sid)
            effective_effort = str(
                effective_effort or (effort if effort != "default" else "template-default")
            ).lower()
            if effective_effort not in VALID_EFFORTS | {"template-default", "unknown-default"}:
                yield _event("error", message="Invalid effective reasoning effort.")
                return
        except (KeyError, ValueError) as exc:
            yield _event("error", message=str(exc))
            return

        self.active_sessions.add(sid)
        try:
            session["messages"].append({
                "role": "user",
                "content": message,
                "requested_effort": effort,
                "effective_effort": effective_effort,
            })
            if len(session["messages"]) == 1:
                session["title"] = message[:72]
            session["updated_at"] = time.time()
            self._save(session)
            yield _event("turn.accepted", session_id=sid)
            yield _event("model.reasoning", summary="در حال تحلیل درخواست و آماده‌سازی پاسخ قابل‌نمایش.")
            async for item in self._run_stream(session, effort=effort, effective_effort=effective_effort):
                yield item
        finally:
            self.active_sessions.discard(sid)

    async def _run_stream(
        self,
        session: dict[str, Any],
        rounds: int = 0,
        effort: str = "default",
        effective_effort: str = "template-default",
    ) -> AsyncIterator[dict[str, Any]]:
        config = load_config()
        runtime = config["runtime"]
        base_url = str(runtime.get("base_url", "")).rstrip("/")
        if not base_url:
            yield _event("error", message="No local model endpoint is configured.")
            return

        tools = mcp_manager.all_tools(
            allow_network=bool(config.get("permissions", {}).get("allow_network_tools", True))
        )
        payload: dict[str, Any] = {
            "model": runtime.get("model_name", "local-model"),
            "messages": [{"role": "system", "content": SYSTEM_PROMPT}, *session["messages"]],
            "temperature": float(runtime.get("temperature", 0.2)),
            "stream": True,
            "parallel_tool_calls": False,
        }
        runtime_engine = str(runtime.get("engine", "llama.cpp")).lower()
        if effort != "default" and runtime_engine in ("llama.cpp", "llama_cpp"):
            payload["chat_template_kwargs"] = chat_template_kwargs_for_effort(effort)
        if tools:
            payload.update({"tools": tools, "tool_choice": "auto"})

        yield _event(
            "model.request_started",
            model=runtime.get("model_name", "local-model"),
            effort=effective_effort,
        )

        visible_filter = _VisibleTextFilter()
        content_parts: list[str] = []
        tool_deltas: dict[int, dict[str, Any]] = {}
        usage: dict[str, Any] | None = None
        reasoning_seen = False
        endpoint = f"{base_url}/chat/completions"
        headers = {"Authorization": f"Bearer {runtime.get('api_key') or runtime_key()}"}

        try:
            async with httpx.AsyncClient(timeout=httpx.Timeout(300.0, connect=8.0)) as client:
                async with client.stream("POST", endpoint, json=payload, headers=headers) as response:
                    if response.status_code >= 400:
                        body = (await response.aread()).decode("utf-8", "replace")
                        yield _event("error", message=f"Model API returned {response.status_code}: {body[:1000]}")
                        return

                    async for line in response.aiter_lines():
                        if not line or not line.startswith("data:"):
                            continue
                        data = line[5:].strip()
                        if data == "[DONE]":
                            break
                        try:
                            chunk = json.loads(data)
                        except json.JSONDecodeError:
                            continue
                        if isinstance(chunk.get("usage"), dict):
                            usage = chunk["usage"]
                        for choice in chunk.get("choices", []):
                            delta = choice.get("delta") or {}
                            reasoning = delta.get("reasoning_content") or delta.get("reasoning")
                            if reasoning and not reasoning_seen:
                                reasoning_seen = True
                                yield _event(
                                    "model.reasoning",
                                    summary="مدل درخواست را تحلیل می‌کند؛ ابزارهای پیشنهادی، تأییدها، خروجی‌ها و مراحل قابل مشاهده در گزارش اجرا ثبت می‌شوند.",
                                )

                            content = delta.get("content")
                            if isinstance(content, str) and content:
                                visible = visible_filter.feed(content)
                                if visible:
                                    content_parts.append(visible)
                                    yield _event("model.token_delta", text=visible)

                            for tool_delta in delta.get("tool_calls") or []:
                                index = int(tool_delta.get("index", 0))
                                current = tool_deltas.setdefault(index, {
                                    "id": "",
                                    "type": "function",
                                    "function": {"name": "", "arguments": ""},
                                })
                                if tool_delta.get("id"):
                                    current["id"] = tool_delta["id"]
                                if tool_delta.get("type"):
                                    current["type"] = tool_delta["type"]
                                function_delta = tool_delta.get("function") or {}
                                if function_delta.get("name"):
                                    current["function"]["name"] += function_delta["name"]
                                if function_delta.get("arguments"):
                                    current["function"]["arguments"] += function_delta["arguments"]

            final_fragment = visible_filter.flush()
            if final_fragment:
                content_parts.append(final_fragment)
                yield _event("model.token_delta", text=final_fragment)
        except (httpx.HTTPError, OSError, ValueError) as exc:
            yield _event("error", message=f"Model stream failed: {type(exc).__name__}: {str(exc)[:500]}")
            return

        visible_content = "".join(content_parts)
        assistant_message: dict[str, Any] = {
            "role": "assistant",
            "content": visible_content,
            "requested_effort": effort,
            "effective_effort": effective_effort,
        }

        calls: list[dict[str, Any]] = []
        for index in sorted(tool_deltas):
            current = tool_deltas[index]
            name = str(current["function"]["name"]).strip()
            raw_arguments = current["function"]["arguments"] or "{}"
            try:
                arguments = json.loads(raw_arguments)
            except json.JSONDecodeError:
                yield _event("error", message=f"The model returned invalid JSON arguments for tool {name or 'unknown'}.")
                return
            if not name or not isinstance(arguments, dict):
                yield _event("error", message="The model returned an invalid tool call.")
                return
            calls.append({
                "id": current["id"] or str(uuid.uuid4()),
                "type": "function",
                "function": {"name": name, "arguments": json.dumps(arguments, ensure_ascii=False)},
            })

        if calls:
            if len(calls) > 1:
                yield _event("error", message="The model returned multiple tool calls despite sequential execution being configured. No tool was run.")
                return
            assistant_message["tool_calls"] = calls

        session["messages"].append(assistant_message)
        session["updated_at"] = time.time()
        self._save(session)

        if not calls:
            yield _event("turn.completed", message=visible_content, usage=usage)
            return

        if rounds >= int(config.get("permissions", {}).get("max_tool_rounds", 12)):
            limit_message = "Tool-round limit reached. Review the results and continue in a new turn."
            yield _event("turn.completed", message=limit_message, usage=usage)
            return

        call = calls[0]
        name = call["function"]["name"]
        arguments = json.loads(call["function"]["arguments"])
        security_context = await mcp_manager.tool_security_context(name)
        session_grant = self.session_safe_grants.get(session["id"], {}).get(name)
        if (
            session_grant
            and not arguments
            and mcp_manager.is_session_safe_tool(name)
            and all(
                security_context.get(field) == session_grant.get(field)
                for field in SECURITY_CONTEXT_FIELDS
            )
        ):
            yield _event("tool.auto_approved", tool=name, scope="this-session", reason="Local, no-argument, explicitly read-only tool covered by the session grant.")
            yield _event("tool.started", tool=name, automatic=True)
            try:
                result = await mcp_manager.call_approved(name, arguments, session_grant)
                tool_status = "tool.completed"
            except Exception as exc:
                result = {"error": f"{type(exc).__name__}: {str(exc)[:1000]}"}
                tool_status = "tool.failed"
            tool_content = result if isinstance(result, str) else json.dumps(result, ensure_ascii=False, default=str)
            session["messages"].append({
                "role": "tool",
                "tool_call_id": call["id"],
                "content": tool_content[:24000],
            })
            session["updated_at"] = time.time()
            self._save(session)
            yield _event(
                tool_status,
                tool=name,
                preview=_safe_preview(result),
                automatic=True,
                next_step="ابزار مجازِ فقط‌خواندنی اجرا شد؛ مدل در حال ادامه است.",
            )
            async for event in self._run_stream(
                session,
                rounds + 1,
                effort,
                effective_effort,
            ):
                yield event
            return

        approval_id = str(uuid.uuid4())
        arguments_hash = _canonical_hash(arguments)
        self.pending[approval_id] = {
            "session_id": session["id"],
            "tool_call_id": call["id"],
            "name": name,
            "arguments": arguments,
            "arguments_hash": arguments_hash,
            "security_context": security_context,
            "rounds": rounds,
            "effort": effort,
            "effective_effort": effective_effort,
            "created_at": time.time(),
            "expires_at": time.time() + APPROVAL_TTL_SECONDS,
        }
        yield _event("tool.proposed", tool=name, arguments=_redact(arguments))
        yield _event(
            "approval.required",
            approval={
                "id": approval_id,
                "tool": name,
                "arguments": _redact(arguments),
                "reason": "Explicit approval is required. Approval is bound to these exact arguments, tool schema, server identity, workspace scope and a five-minute expiry.",
                "expires_in_seconds": APPROVAL_TTL_SECONDS,
            },
        )

    async def stream_decide(
        self,
        approval_id: str,
        approve: bool,
        trust_safe_for_session: bool = False,
    ) -> AsyncIterator[dict[str, Any]]:
        item = self.pending.pop(approval_id, None)
        if not item:
            yield _event("error", message="Approval request expired or does not exist.")
            return
        sid = item["session_id"]
        if sid in self.active_sessions:
            self.pending[approval_id] = item
            yield _event("error", message="This session already has an active turn.")
            return
        self.active_sessions.add(sid)
        try:
            session = self.get_session(sid)
            if approve:
                if time.time() >= float(item["expires_at"]):
                    yield _event("error", message="Approval expired. Ask the agent to propose the tool call again.")
                    return
                if _canonical_hash(item["arguments"]) != item["arguments_hash"]:
                    yield _event("error", message="Approval arguments changed. The tool call was not executed.")
                    return
                original_context = item["security_context"]
                current_context = await mcp_manager.tool_security_context(item["name"])
                if any(
                    current_context.get(field) != original_context.get(field)
                    for field in SECURITY_CONTEXT_FIELDS
                ):
                    yield _event("error", message="Approval is stale because the server, tool schema or workspace scope changed.")
                    return

                # The one-time action must be valid and context-bound before the
                # broader, still-restricted session grant is enabled.
                if trust_safe_for_session:
                    granted = await self.enable_session_safe_tools(sid)
                    yield _event(
                        "session.safe_auto_approval_enabled",
                        count=len(granted),
                        tools=granted,
                        scope="current-session-only",
                        note="Only connected local tools explicitly annotated read-only, with no arguments and no operational verbs. Writes and terminal commands still require approval.",
                    )

                yield _event("approval.decided", approved=True, tool=item["name"])
                yield _event("tool.started", tool=item["name"])
                try:
                    result = await mcp_manager.call_approved(item["name"], item["arguments"], original_context)
                    tool_status = "tool.completed"
                except Exception as exc:
                    result = {"error": f"{type(exc).__name__}: {str(exc)[:1000]}"}
                    tool_status = "tool.failed"
            else:
                yield _event("approval.decided", approved=False, tool=item["name"])
                result = "Execution was rejected by the user."
                tool_status = "tool.completed"

            tool_content = result if isinstance(result, str) else json.dumps(result, ensure_ascii=False, default=str)
            session["messages"].append({
                "role": "tool",
                "tool_call_id": item["tool_call_id"],
                "content": tool_content[:24000],
            })
            session["updated_at"] = time.time()
            self._save(session)
            yield _event(
                tool_status,
                tool=item["name"],
                preview=_safe_preview(result),
                next_step="مدل در حال دریافت نتیجه و ادامه‌ی کار است.",
            )
            async for event in self._run_stream(
                session,
                item["rounds"] + 1,
                item.get("effort", "default"),
                item.get("effective_effort", "template-default"),
            ):
                yield event
        finally:
            self.active_sessions.discard(sid)


streaming_agent_service = StreamingAgentService()
