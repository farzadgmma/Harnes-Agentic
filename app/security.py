from __future__ import annotations

import ipaddress
import json
from urllib.parse import urlsplit
from typing import Any, Callable

from starlette.responses import Response


_SECURITY_HEADERS = (
    (b"x-content-type-options", b"nosniff"),
    (b"referrer-policy", b"no-referrer"),
    (b"x-frame-options", b"DENY"),
    (b"permissions-policy", b"camera=(), microphone=(), geolocation=()"),
)


def _authority(value: str, scheme: str) -> tuple[str, int] | None:
    try:
        parsed = urlsplit("//" + value)
        hostname = parsed.hostname
        if not hostname or parsed.username is not None or parsed.password is not None:
            return None
        if parsed.path or parsed.query or parsed.fragment:
            return None
        port = parsed.port
        if port is None:
            port = 443 if scheme == "https" else 80
        host = hostname.rstrip(".").lower()
        try:
            host = ipaddress.ip_address(host).compressed
        except ValueError:
            pass
        return host, port
    except (ValueError, TypeError):
        return None


def _is_loopback_host(authority: str, scheme: str) -> bool:
    parsed = _authority(authority, scheme)
    if parsed is None:
        return False
    host, _port = parsed
    if host == "localhost":
        return True
    try:
        return ipaddress.ip_address(host).is_loopback
    except ValueError:
        return False


def _url_matches_request(value: str, *, scheme: str, host_header: str, allow_path: bool) -> bool:
    try:
        parsed = urlsplit(value)
        if parsed.scheme.lower() != scheme.lower() or not parsed.netloc:
            return False
        if parsed.username is not None or parsed.password is not None:
            return False
        if not allow_path and (parsed.path not in ("", "/") or parsed.query or parsed.fragment):
            return False
        candidate = _authority(parsed.netloc, parsed.scheme.lower())
        incoming = _authority(host_header, scheme.lower())
        return candidate is not None and candidate == incoming
    except (ValueError, TypeError):
        return False


class LocalOriginGuard:
    """Reject non-loopback hosts and cross-origin browser requests for the local API."""

    def __init__(self, app: Callable[..., Any]):
        self.app = app

    async def __call__(self, scope: dict[str, Any], receive: Callable[..., Any], send: Callable[..., Any]) -> None:
        if scope.get("type") != "http":
            await self.app(scope, receive, send)
            return

        headers = {key.lower(): value for key, value in scope.get("headers", [])}
        host_raw = headers.get(b"host", b"").decode("latin-1").strip()
        scheme = str(scope.get("scheme", "http")).lower()
        origin = headers.get(b"origin")
        referer = headers.get(b"referer")
        fetch_site = headers.get(b"sec-fetch-site", b"").decode("latin-1").strip().lower()

        reason: str | None = None
        if not host_raw or not _is_loopback_host(host_raw, scheme):
            reason = "The local service only accepts loopback Host values."
        elif fetch_site == "cross-site":
            reason = "Cross-site browser requests are not accepted."
        elif origin is not None:
            origin_value = origin.decode("latin-1").strip()
            if not _url_matches_request(origin_value, scheme=scheme, host_header=host_raw, allow_path=False):
                reason = "The request Origin does not match the local service origin."
        if reason is None and referer is not None:
            referer_value = referer.decode("latin-1").strip()
            if not _url_matches_request(referer_value, scheme=scheme, host_header=host_raw, allow_path=True):
                reason = "The request Referer does not match the local service origin."

        if reason is not None:
            body = {"type": "about:blank", "title": "Forbidden", "status": 403, "detail": reason}
            response = Response(
                content=json.dumps(body, ensure_ascii=False),
                status_code=403,
                media_type="application/problem+json",
                headers={name.decode("ascii"): value.decode("ascii") for name, value in _SECURITY_HEADERS},
            )
            await response(scope, receive, send)
            return

        async def send_with_security(message: dict[str, Any]) -> None:
            if message.get("type") == "http.response.start":
                existing = {key.lower() for key, _value in message.get("headers", [])}
                additions = [(key, value) for key, value in _SECURITY_HEADERS if key not in existing]
                message = {**message, "headers": list(message.get("headers", [])) + additions}
            await send(message)

        await self.app(scope, receive, send_with_security)
