# Security model

MNA Studio is a local developer tool, not a hardened multi-user service.

## Defaults
- HTTP listener binds to 127.0.0.1.
- The model runtime API key is generated locally and stored under data/runtime.key.
- Runtime config, MCP definitions, sessions and logs remain under data/ and are Git-ignored.
- MCP tools become available only after their server is connected.
- Auto-approval is limited to tools whose server explicitly marks them read-only, and only when the local policy enables read-only auto-approval.
- Unknown and write-capable tools require an explicit approval decision in the chat UI.

## Limitations
- MCP processes inherit the current OS user's permissions. They are not security sandboxes.
- A malicious or compromised MCP server can access anything available to that OS user.
- This release does not yet include user authentication, CSRF tokens, a full origin policy, per-path sandbox enforcement or tamper-resistant audit logs.
- MCP annotations are server-supplied hints, not proof of safety.
- Do not bind to 0.0.0.0, forward this port or expose the app publicly.
- Never commit API keys, browser profiles, credentials or private MCP environment variables.

Before enabling unrestricted shell, filesystem, browser or network access, add OS-level isolation, scoped workspaces, secret redaction, a durable approval journal and a reviewed threat model.
