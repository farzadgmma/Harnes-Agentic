# MNA Studio execution baseline — 2026-12-19

## Scope and state

This record captures the first code implementation pass against the M0/M1 delivery plan. Repository validation, isolated live validation and the currently running application are tracked separately. No commit, push or production deployment was performed.

## Source baseline

- Repository: `E:\AI-Research\Harnes-Agentic`, branch `main`.
- Baseline commit before this implementation pass: `61f671990f9e688bfc42ed54cc11e1dd43f7a241deb0d544e35294cda254794b`.
- Source package and FastAPI version: `0.2.0`, loaded from `pyproject.toml`.
- Current source tree is modified and not committed.
- Existing control-plane instances on ports `1234` and `8765` still serve the old `0.1.0` build. They were deliberately left running.
- Qwen inference on loopback port `1235` responded to `/v1/models`; its listener PID remained `25940` after the isolated lifecycle test. Its model, context and parallel settings were not changed.
- Blender MCP listener on port `8000` remained unchanged.

## Automated verification evidence

| Check | Result |
|---|---|
| Baseline repository tests | 12 passed |
| Current compile check | Passed |
| Current pytest suite | 26 passed, 5 warnings |
| Requirements/backlog renderer | 89 requirements, 146 tasks, 7 milestones rendered |
| Documentation validator | Passed; DAG acyclic, references complete, links and whitespace clean |
| `git diff --check` | Exit 0; Git reports LF-to-CRLF working-copy warnings only |
| Local CI (`tools/ci.ps1`) | Passed, exit 0 |
| JavaScript syntax (`node --check static/app.js`) | Passed, exit 0 |
| Stop-script parse check | 0 PowerShell parser errors |
| Metadata archive | ZIP and SHA-256 round-trip verification passed; 4 metadata files |
| Isolated API lifecycle smoke | Passed on port `1236`, build `0.2.0` |
| Live PowerShell MCP approval smoke | Passed; explicit approval required before the read-only tool executed |

The five pytest warnings are existing Starlette/httpx TestClient and FastAPI `on_event` deprecation warnings; the suite did not fail.

## Implemented in this pass

- Added loopback Host validation, same-origin Origin/Referer checks when present, cross-site Fetch Metadata rejection and baseline response security headers.
- Added versioned system health, build info and redacted diagnostics endpoints, retaining `/api/health` as a compatibility alias.
- Added an authenticated, per-install control-plane shutdown route. It disconnects MCP processes belonging to that application instance and exits that process without recursively terminating child processes or unloading the model runtime.
- Replaced MCP annotation-based implicit authorization. Every proposed tool call now requires an explicit user decision.
- Bound each pending approval to canonical arguments, server/configuration fingerprint, live tool name/schema, workspace scope, a five-minute expiry and single-use semantics. The live schema is refreshed before approval and again before execution. An approved call does not reconnect a disconnected MCP server.
- Changed the default and current local configuration to disable read-only auto-approval; the UI keeps this option disabled until a locally pinned allowlist exists.
- Added local PowerShell CI and expanded GitHub Actions checks for compilation, tests and documentation generation/validation.
- Added a redacted metadata-only backup utility. It intentionally excludes transcript bodies, runtime credentials, logs, caches, process IDs and live restore operations.
- Reworked `Stop-MNAStudio.ps1` so it uses the authenticated shutdown route, has no recursive `taskkill /T` fallback, and verifies the configured inference listener remains on the same PID.

## Isolated live-test evidence

- Started the new `0.2.0` source on loopback port `1236` with MCP auto-start disabled. Health, info and diagnostics returned successfully. Diagnostics saw the existing inference runtime as ready/running and five configured MCP servers as disconnected in this isolated instance.
- Authenticated shutdown returned `shutting_down` and `model_runtime=left_running`. Port `1236` closed; the original listeners on `1234`, `8765`, `8000` and Qwen port `1235` remained present. Qwen PID stayed `25940`.
- In a separate short-lived Python harness, connected the actual configured `windows-powershell` MCP server. The model response was stubbed to propose `get_powershell_info`; the Agent returned `approval_required` even though the tool declares `readOnlyHint=true`. After explicit approval, the real MCP subprocess returned PowerShell `5.1.26100.10248` and the turn completed. The MCP subprocess and temporary test session were cleaned up afterward.
- The isolated API shutdown test did not replace or restart the existing app on `1234`; the old app remains live and does not yet expose the new authenticated shutdown endpoint.

## Not yet complete

- Activate the `0.2.0` source as the primary control plane on port `1234`. This is intentionally pending because that existing process is the parent of the Qwen process; do not use recursive process-tree termination.
- The secondary old control-plane instance on `8765` is not migrated.
- Full real-Qwen prompt/tool-call/streaming verification against the new app has not been performed; the approval smoke used a stubbed model response and a real PowerShell MCP server.
- Desktop Commander live connector currently reports an error in the existing `1234` instance; this pass did not repair or restart it.
- Durable approvals, durable Jobs/Event Store, SSE replay, SQLite session migration and OS-level process/filesystem isolation remain future implementation work.
- The archive is a metadata snapshot, not a full session transcript backup or a tested in-place application restore.

## Operational decision

Keep the original control-plane processes and Qwen runtime unchanged until the `0.2.0` primary-instance cutover has a reviewed process-ownership plan and a verified rollback. Repository code, automated checks, isolated API shutdown and a real local PowerShell MCP approval path are validated independently; they do not imply that the primary local UI has already been upgraded.
