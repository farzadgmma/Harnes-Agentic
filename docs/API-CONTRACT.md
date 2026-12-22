---
title: "MNA Studio — Versioned API and Event Contract"
doc_id: DOC-API-CONTRACT
doc_type: specification
status: Target
owner: "شرکت مبتکران نیک افزار"
lang: en
version: 1.0.0
last_reviewed: 2026-12-19
related:
  - PLATFORM-ARCHITECTURE.md
  - STATE-MACHINES.md
  - CHAT-STREAMING-AND-EXECUTION-TRACE.md
  - SECURITY.md
---

# MNA Studio — Versioned API and Event Contract

> **Status:** Target contract. The routes below define the destination API; they are not a claim that every route exists in the current build.

## 0. Implemented v1 slice

The first implementation exposes `GET /api/v1/system/health`, `GET /api/v1/system/info` and `GET /api/v1/system/diagnostics`. The unversioned `GET /api/health` route remains as a compatibility alias and returns the same build version. `POST /api/v1/system/shutdown` is a local operator-only lifecycle route; it requires the per-install `X-MNA-Control-Key`, disconnects the current instance's MCP processes, and terminates only that control-plane process. It must not stop or recursively terminate the inference runtime. These endpoints are a deliberately small initial slice; the other `/api/v1/*` routes below remain target contracts until implemented and tested.

## 1. Separate planes

| Plane | Purpose | Default boundary |
|---|---|---|
| MNA Control API | UI, projects, sessions, jobs, approvals, policies, model catalog and diagnostics | Loopback, default port `1234` |
| Local Inference API | OpenAI-compatible model requests served by an inference engine | Loopback, engine-specific port (current Qwen baseline was `1235`) |
| Tool/MCP adapters | Local processes and software connectors | Independently supervised, least privilege |

The browser must use the MNA Control API. Model inference requests are routed through a runtime adapter; the browser must not infer runtime state from Control API health. An active model process must not be stopped merely because the web control plane restarts.

## 2. Versioning and compatibility

- All new platform routes live under `/api/v1/`.
- OpenAI-compatible inference routes (`/v1/models`, `/v1/chat/completions`) belong to the selected model runtime, not to MNA's Control API namespace.
- Existing unversioned `/api/*` routes remain temporary compatibility routes during migration.
- Compatibility routes must call the same domain service as their `/api/v1/*` counterpart; no duplicate business logic.
- Deprecated routes return `Deprecation`, `Sunset` and `Link` headers with a documented removal window.
- Breaking request/response changes require a new API version or a versioned schema and migration note.

## 3. Canonical route families

### System and diagnostics

- `GET /api/v1/system/health`
- `GET /api/v1/system/info` — app version, commit/build ID, schema version and runtime-independent health.
- `GET /api/v1/system/diagnostics` — redacted diagnostics; never secrets.

### Model catalog and runtime lifecycle

- `GET /api/v1/models`
- `POST /api/v1/models/scan`
- `GET /api/v1/models/{model_id}`
- `GET /api/v1/runtimes`
- `GET /api/v1/runtimes/{runtime_id}/capabilities`
- `POST /api/v1/runtimes/{runtime_id}/load`
- `POST /api/v1/runtimes/{runtime_id}/unload`
- `GET /api/v1/runtimes/{runtime_id}/status`
- `GET /api/v1/runtimes/{runtime_id}/events` (SSE where supported)

A load request records requested settings separately from engine-accepted/effective settings. Unsupported parameters are never silently dropped. Numeric progress is emitted only when the engine provides a real percentage; otherwise return a lifecycle state and log reference.

### Projects and sessions

- `GET/POST /api/v1/projects`
- `GET/PATCH /api/v1/projects/{project_id}`
- `GET/POST /api/v1/sessions`
- `GET/PATCH /api/v1/sessions/{session_id}`
- `GET /api/v1/sessions/{session_id}/messages`

Every session has an explicit model ID, runtime ID, project scope, mode, permission profile and settings version. An unresolved model/runtime rejects submit; it never silently selects a default model.

### Turns and durable Jobs

- `POST /api/v1/sessions/{session_id}/turns` — accepts a message and returns `202 Accepted`, `turn_id`, `job_id` and an event URL.
- `GET /api/v1/turns/{turn_id}` — turn projection/status.
- `POST /api/v1/turns/{turn_id}/cancel` — cancels the request/job at a safe boundary; never terminates the model server.
- `GET /api/v1/jobs/{job_id}` — durable Job state and latest sequence.
- `GET /api/v1/jobs/{job_id}/events` — SSE stream with replay support.
- `POST /api/v1/jobs/{job_id}/pause`
- `POST /api/v1/jobs/{job_id}/resume`
- `POST /api/v1/jobs/{job_id}/cancel`
- `POST /api/v1/jobs/{job_id}/retry` — explicit new attempt, not blind replay.

SSE clients use `Last-Event-ID`. Each durable event is persisted before broadcast. Reconnect replays events; it must never re-execute a tool side effect.

### Approvals and tools

- `GET /api/v1/approvals`
- `POST /api/v1/approvals/{approval_id}/decision`
- `GET /api/v1/tools`
- `GET /api/v1/tool-servers`
- `POST /api/v1/tool-servers/{server_id}/connect`
- `POST /api/v1/tool-servers/{server_id}/disconnect`
- `POST /api/v1/tools/{tool_id}/validate` (schema/permission preflight)

An approval decision references a server-generated approval ID. It must not permit the client to replace tool arguments after approval.

### Context and observability

- `GET /api/v1/context/budget-preview`
- `GET /api/v1/context/sessions/{session_id}`
- `GET /api/v1/context/jobs/{job_id}`
- `GET /api/v1/observability/traces/{trace_id}`
- `GET /api/v1/observability/jobs/{job_id}`

## 4. Turn request contract

A turn request carries:

- `message` and optional attachment/artifact references;
- `model_id` and `runtime_id` (required);
- `mode` and `profile_id`;
- request-level generation settings (not silently persisted as a load profile);
- `idempotency_key`;
- optional client correlation ID.

The server resolves session, project, model, runtime, adapter capability, policy and effective context budget before inference. The response to the initial POST is a Job/Turn reference, not the final assistant message.

## 5. Event envelope

Minimum fields: `event_id`, `job_id`, `sequence`, optional `turn_id`/`step_id`/`tool_call_id`, `trace_id`, `type`, `schema_version`, `source`, `occurred_at`, and structured `payload`.

Event source is one of `harness`, `model_adapter`, `runtime_adapter`, `tool_adapter` or `policy`. Secret values, private prompts and raw hidden reasoning must never be placed in event payloads.

## 6. Error contract

Use RFC 9457 Problem Details (`application/problem+json`) with stable extension fields:

- `code` — stable machine-readable error identifier;
- `trace_id` — correlation to logs/events;
- `retryable` — whether a retry may be considered;
- `details` — safe, redacted structured details;
- `field_errors` — optional field-level validation errors.

Examples: `model.not_found`, `runtime.unavailable`, `runtime.setting_unsupported`, `context.budget_blocked`, `approval.stale`, `tool.arguments_invalid`, `tool.unknown_outcome`, `job.invalid_transition`.

## 7. Security contract

- Loopback bind by default. Non-loopback access requires explicit authentication, Origin/Host validation, CSRF controls and an approved exposure profile.
- CORS is not an authorization mechanism.
- Secret tokens are never returned by diagnostics or ordinary configuration endpoints.
- Mutating routes enforce policy at the server; UI-disabled controls are not a security boundary.
- Approvals bind to immutable arguments and scope as defined in `STATE-MACHINES.md`.
- Tool results, model output, file contents and browser pages are untrusted data.

## 8. Legacy route mapping

| Legacy route family | Canonical target | Migration rule |
|---|---|---|
| `POST /api/chat` | `POST /api/v1/sessions/{id}/turns` | UI migrates to Job/SSE flow; old route remains only as a compatibility adapter |
| `/api/health` | `GET /api/v1/system/health` | Same health service |
| `/api/models*` | `/api/v1/models*` | Preserve response during transition; mark deprecated |
| `/api/tools*` | `/api/v1/tools*` and `/api/v1/tool-servers*` | Split discovery from permission and execution |
| `/api/runtime*` | `/api/v1/runtimes*` | Expose engine capability and actual runtime status |

## 9. Related documents

- `STATE-MACHINES.md` — durable states and transition invariants.
- `PLATFORM-ARCHITECTURE.md` — domain boundaries and deployment topology.
- `CHAT-STREAMING-AND-EXECUTION-TRACE.md` — detailed chat and UI event requirements.
