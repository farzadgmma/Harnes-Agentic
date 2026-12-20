import json
import subprocess
import sys
from pathlib import Path

from app.runtime import discover_models
from app.mcp_manager import import_mcp_config, MCPManager, MCPProcess


def test_discover_gguf_and_group_shards(tmp_path: Path):
    (tmp_path / "single.gguf").write_bytes(b"1" * 64)
    (tmp_path / "split-00001-of-00002.gguf").write_bytes(b"2" * 32)
    (tmp_path / "split-00002-of-00002.gguf").write_bytes(b"3" * 32)
    rows = discover_models(str(tmp_path))
    assert len(rows) == 2
    split = next(row for row in rows if row["name"] == "split")
    assert split["sharded"] is True
    assert split["size_bytes"] == 64


def test_import_mcp_json(tmp_path: Path):
    path = tmp_path / "servers.json"
    path.write_text(
        '{"mcpServers":{"example":{"command":"python","args":["server.py"],"env":{"MODE":"test"},"auto_start":true,"category":"local"}}}',
        encoding="utf-8",
    )
    rows = import_mcp_config(str(path))
    assert rows[0]["name"] == "example"
    assert rows[0]["command"] == "python"
    assert rows[0]["auto_start"] is True
    assert rows[0]["category"] == "local"

    path.write_text(
        '{"mcpServers":{"exa-web":{"command":"node","args":[]}}}',
        encoding="utf-8",
    )
    network_rows = import_mcp_config(str(path))
    assert network_rows[0]["category"] == "network"


def test_network_tools_are_filtered_by_policy():
    manager = MCPManager()
    manager.servers = {
        "files": MCPProcess(
            name="files", config={"category": "local"}, state="connected",
            tools=[{"name": "read_file", "inputSchema": {"type": "object"}}],
        ),
        "web": MCPProcess(
            name="exa-web", config={"category": "network"}, state="connected",
            tools=[{"name": "web_search", "inputSchema": {"type": "object"}}],
        ),
    }
    local_only = manager.all_tools(allow_network=False)
    assert [item["function"]["name"] for item in local_only] == ["files__read_file"]
    assert len(manager.all_tools(allow_network=True)) == 2


def test_bundled_powershell_mcp_stdio_protocol():
    script = Path(__file__).resolve().parents[1] / "mcp" / "windows_powershell" / "server.py"
    payload = "\n".join([
        json.dumps({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2024-11-05"}}),
        json.dumps({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}}),
        "",
    ])
    result = subprocess.run(
        [sys.executable, str(script)], input=payload, text=True,
        capture_output=True, timeout=10,
    )
    assert result.returncode == 0
    responses = [json.loads(line) for line in result.stdout.splitlines() if line.strip()]
    assert responses[0]["result"]["serverInfo"]["name"] == "mna-windows-powershell"
    assert {tool["name"] for tool in responses[1]["result"]["tools"]} == {
        "get_powershell_info", "run_powershell_command"
    }
