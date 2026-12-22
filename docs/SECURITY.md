# Security model

MNA Studio is a local-first developer tool. The current prototype is not a hardened multi-user service. Loopback binding reduces network exposure but does not sandbox local processes or make untrusted extensions safe.

## Implemented local guard and approval baseline

- `LocalOriginGuard` rejects non-loopback `Host` authorities, rejects `Sec-Fetch-Site: cross-site`, and validates `Origin` and `Referer` against the request scheme and authority when those headers are present.
- Responses include `X-Content-Type-Options`, `Referrer-Policy`, `X-Frame-Options` and a restrictive `Permissions-Policy`.
- Requests without browser origin metadata remain available to local CLI clients. This is not authentication and does not protect against another local process running as the same OS user.
- MCP annotations such as `readOnlyHint` are not authorization evidence. Every proposed tool call requires an explicit user decision until a locally pinned allowlist exists.
- An approval is single-use and expires after five minutes. The server stores the exact arguments and their hash, MCP server/configuration fingerprint, current tool name/schema hash and workspace-scope hash.
- The MCP tool list is refreshed before approval is issued and again before execution. If the server/configuration, tool schema, arguments or workspace scope changes, approval is rejected. An approved call does not reconnect a disconnected server automatically.
- Pending approvals are currently held in process memory. Restarting the control plane invalidates them; this is not yet a durable approval journal.

## Current baseline and limitations

- HTTP listener defaults to `127.0.0.1`.
- Runtime/API credentials and machine-specific configuration are local data and must never be committed.
- MCP processes inherit the current OS user's permissions. They are not security sandboxes.
- A malicious or compromised MCP server can access resources available to that OS user.
- The current prototype has no user authentication, no synchronizer-token CSRF defence, no per-path OS sandbox/restricted token, no persistent approval journal and no tamper-evident audit log.
- Host/Origin/Referer and Fetch Metadata checks are defense-in-depth for the local browser boundary, not a replacement for authentication or OS isolation.
- Do not bind to `0.0.0.0`, forward the local port or expose the app publicly.

## Authorization rules (normative target)

- Tool discovery, capability declaration, authorization and user approval are separate operations.
- Server-supplied annotations and tool descriptions are untrusted metadata. They must never be sufficient on their own to auto-approve an operation.
- Any future no-prompt read-only allowlist must be pinned locally by server identity, tool name and schema hash, reviewed by the owner, and limited to an explicitly scoped workspace and capability set.
- Changed server identity, tool schema, arguments, scope or policy invalidates the grant and requires a new decision.
- Unknown, write-capable, process-control, network, browser and administrative operations require explicit approval under the policy engine.
- Approval binds to exact canonical arguments, server/tool identity, schema hash, scope, session and expiry; it is single-use.
- Tool output, files, web pages and model output are untrusted data. They cannot modify policy or bypass the normal approval path.
- Logs and events redact secrets; a successful command is not proof that its side effects were safe.

## Required hardening before unrestricted access

Before enabling unrestricted shell, filesystem, browser, network or process access, complete the threat model and OS-level isolation work. Raw PowerShell and Desktop Commander execute with the user's OS permissions unless an actual sandbox/restricted token is configured and verified.

The source of truth for lifecycle states is `STATE-MACHINES.md`; endpoint and event security contracts are in `API-CONTRACT.md`; implementation tasks and evidence requirements are in `delivery/BACKLOG.md`.
