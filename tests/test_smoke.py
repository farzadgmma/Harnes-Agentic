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
        '{"mcpServers":{"example":{"command":"python","args":["server.py"],"env":{"MODE":"test"}}}}',
        encoding="utf-8",
    )
    rows = import_mcp_config(str(path))
    assert rows[0]["name"] == "example"
    assert rows[0]["command"] == "python"
    assert rows[0]["auto_start"] is False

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
            name="files",
            config={"category": "local"},
            state="connected",
            tools=[{"name": "read_file", "inputSchema": {"type": "object"}}],
        ),
        "web": MCPProcess(
            name="exa-web",
            config={"category": "network"},
            state="connected",
            tools=[{"name": "web_search", "inputSchema": {"type": "object"}}],
        ),
    }
    local_only = manager.all_tools(allow_network=False)
    assert [item["function"]["name"] for item in local_only] == ["files__read_file"]
    all_tools = manager.all_tools(allow_network=True)
    assert len(all_tools) == 2
