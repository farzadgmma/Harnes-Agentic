import json
import sys


def respond(request_id, result):
    sys.stdout.write(
        json.dumps(
            {"jsonrpc": "2.0", "id": request_id, "result": result},
            separators=(",", ":"),
        )
        + "\n"
    )
    sys.stdout.flush()


TOOLS = [
    {
        "name": "echo",
        "description": "Returns the supplied text as a test result.",
        "inputSchema": {
            "type": "object",
            "properties": {"text": {"type": "string"}},
            "required": ["text"],
            "additionalProperties": False,
        },
    }
]

for line in sys.stdin:
    try:
        request = json.loads(line)
    except json.JSONDecodeError:
        continue
    method = request.get("method")
    request_id = request.get("id")
    if method == "notifications/initialized" or request_id is None:
        continue
    if method == "initialize":
        respond(
            request_id,
            {
                "protocolVersion": "2024-11-05",
                "capabilities": {"tools": {"listChanged": False}},
                "serverInfo": {"name": "mna-echo-fixture", "version": "1.0.0"},
            },
        )
    elif method == "tools/list":
        respond(request_id, {"tools": TOOLS})
    elif method == "tools/call":
        params = request.get("params", {})
        if params.get("name") == "echo":
            text = params.get("arguments", {}).get("text", "")
            respond(
                request_id,
                {
                    "content": [{"type": "text", "text": "echo:" + str(text)}],
                    "isError": False,
                },
            )
        else:
            respond(request_id, {"content": [], "isError": True})
    elif method == "shutdown":
        respond(request_id, {})
    else:
        sys.stdout.write(
            json.dumps(
                {
                    "jsonrpc": "2.0",
                    "id": request_id,
                    "error": {"code": -32601, "message": "Method not found"},
                },
                separators=(",", ":"),
            )
            + "\n"
        )
        sys.stdout.flush()
