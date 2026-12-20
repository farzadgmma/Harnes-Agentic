from __future__ import annotations

import base64
import json
import os
import platform
import subprocess
import sys
import time
from pathlib import Path
from typing import Any

SERVER_INFO = {"name": "mna-windows-powershell", "version": "0.1.0"}
MAX_TIMEOUT = 120
MAX_OUTPUT = 16000

TOOLS = [
    {
        "name": "get_powershell_info",
        "description": "Read the Windows PowerShell executable, version and working directory. This tool does not change the system.",
        "inputSchema": {"type": "object", "properties": {}, "additionalProperties": False},
        "annotations": {"title": "Get PowerShell information", "readOnlyHint": True, "destructiveHint": False, "openWorldHint": False},
    },
    {
        "name": "run_powershell_command",
        "description": "Run a PowerShell command as the current Windows user. Supports a working directory, timeout and bounded output. This tool can change files and system state; require human approval before use.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "command": {"type": "string"},
                "working_directory": {"type": ["string", "null"]},
                "timeout_seconds": {"type": "integer", "minimum": 1, "maximum": 120, "default": 60},
                "max_output_chars": {"type": "integer", "minimum": 500, "maximum": 16000, "default": 12000},
            },
            "required": ["command"],
            "additionalProperties": False,
        },
        "annotations": {"title": "Run PowerShell command", "readOnlyHint": False, "destructiveHint": True, "openWorldHint": False},
    },
]


def powershell_executable() -> str:
    configured = os.environ.get("MNA_POWERSHELL_EXE", "").strip()
    if configured:
        return configured
    return str(Path(os.environ.get("SystemRoot", r"C:\Windows")) / "System32" / "WindowsPowerShell" / "v1.0" / "powershell.exe")


def get_powershell_info() -> dict[str, Any]:
    if os.name != "nt":
        raise RuntimeError("The bundled PowerShell MCP server currently requires Windows.")
    executable = powershell_executable()
    result = subprocess.run(
        [executable, "-NoProfile", "-NonInteractive", "-Command", "$PSVersionTable.PSVersion.ToString()"],
        capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=15,
    )
    if result.returncode != 0:
        raise RuntimeError(result.stderr.strip() or "PowerShell version check failed.")
    return {
        "shell": executable,
        "version": result.stdout.strip(),
        "working_directory": os.environ.get("MNA_POWERSHELL_CWD") or os.getcwd(),
        "platform": platform.platform(),
        "architecture": platform.machine(),
    }


def run_powershell(arguments: dict[str, Any]) -> dict[str, Any]:
    if os.name != "nt":
        raise RuntimeError("The bundled PowerShell MCP server currently requires Windows.")
    command = arguments.get("command")
    if not isinstance(command, str) or not command.strip():
        raise ValueError("command must be a non-empty string.")
    if len(command) > 100000:
        raise ValueError("command is too large.")
    timeout = max(1, min(MAX_TIMEOUT, int(arguments.get("timeout_seconds", 60))))
    limit = max(500, min(MAX_OUTPUT, int(arguments.get("max_output_chars", 12000))))
    working = arguments.get("working_directory") or os.environ.get("MNA_POWERSHELL_CWD") or os.getcwd()
    work_path = Path(working).expanduser()
    if not work_path.is_absolute():
        raise ValueError("working_directory must be an absolute path.")
    if not work_path.is_dir():
        raise FileNotFoundError(f"Working directory does not exist: {work_path}")
    escaped = str(work_path).replace("'", "''")
    script = "$ErrorActionPreference = 'Continue'; $ProgressPreference = 'SilentlyContinue';\n"
    script += f"Set-Location -LiteralPath '{escaped}';\n" + command
    encoded = base64.b64encode(script.encode("utf-16le")).decode("ascii")
    started = time.monotonic()
    try:
        result = subprocess.run(
            [powershell_executable(), "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand", encoded],
            cwd=str(work_path), capture_output=True, text=True, encoding="utf-8",
            errors="replace", timeout=timeout,
        )
        return {
            "stdout": result.stdout[-limit:],
            "stderr": result.stderr[-limit:],
            "exit_code": result.returncode,
            "duration_ms": round((time.monotonic() - started) * 1000),
            "timed_out": False,
            "output_truncated": len(result.stdout) > limit or len(result.stderr) > limit,
        }
    except subprocess.TimeoutExpired as exc:
        stdout = exc.stdout or ""
        stderr = exc.stderr or ""
        if isinstance(stdout, bytes):
            stdout = stdout.decode("utf-8", errors="replace")
        if isinstance(stderr, bytes):
            stderr = stderr.decode("utf-8", errors="replace")
        return {
            "stdout": str(stdout)[-limit:],
            "stderr": str(stderr)[-limit:],
            "exit_code": None,
            "duration_ms": round((time.monotonic() - started) * 1000),
            "timed_out": True,
            "output_truncated": len(str(stdout)) > limit or len(str(stderr)) > limit,
        }


def tool_result(name: str, arguments: dict[str, Any]) -> dict[str, Any]:
    if name == "get_powershell_info":
        value = get_powershell_info()
        is_error = False
    elif name == "run_powershell_command":
        value = run_powershell(arguments)
        is_error = bool(value.get("timed_out")) or value.get("exit_code") not in (0, None)
    else:
        raise ValueError(f"Unknown tool: {name}")
    return {"content": [{"type": "text", "text": json.dumps(value, ensure_ascii=False, indent=2)}], "isError": is_error}


def reply(request_id: Any, result: dict[str, Any] | None = None, error: dict[str, Any] | None = None) -> None:
    message: dict[str, Any] = {"jsonrpc": "2.0", "id": request_id}
    if error is not None:
        message["error"] = error
    else:
        message["result"] = result or {}
    sys.stdout.write(json.dumps(message, ensure_ascii=False) + "\n")
    sys.stdout.flush()


def handle(message: dict[str, Any]) -> None:
    method = message.get("method")
    request_id = message.get("id")
    params = message.get("params") or {}
    if method in ("notifications/initialized", "notifications/cancelled", "notifications/progress"):
        return
    try:
        if method == "initialize":
            reply(request_id, {
                "protocolVersion": params.get("protocolVersion", "2024-11-05"),
                "capabilities": {"tools": {}},
                "serverInfo": SERVER_INFO,
            })
        elif method == "ping":
            reply(request_id, {})
        elif method == "tools/list":
            reply(request_id, {"tools": TOOLS})
        elif method == "tools/call":
            reply(request_id, tool_result(str(params.get("name", "")), params.get("arguments") or {}))
        elif request_id is not None:
            reply(request_id, error={"code": -32601, "message": f"Method not found: {method}"})
    except Exception as exc:
        if request_id is not None:
            reply(request_id, error={"code": -32000, "message": str(exc)})


def main() -> int:
    for raw in sys.stdin:
        line = raw.strip()
        if not line:
            continue
        try:
            message = json.loads(line)
            if isinstance(message, dict):
                handle(message)
        except json.JSONDecodeError:
            continue
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
