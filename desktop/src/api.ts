import { invoke } from "@tauri-apps/api/core";

const API_BASE = import.meta.env.VITE_MNA_API_BASE ?? "http://127.0.0.1:1240";
const TOKEN_STORAGE_KEY = "mna.controlToken";

let cachedToken: string | null = null;

function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

/**
 * Resolves the per-install control token for the Rust Core.
 *
 * Priority: build-time env override -> manually stored token (Settings) -> Tauri shell
 * (which reads `<data_dir>/control.token`). The token is never logged.
 */
export async function resolveControlToken(force = false): Promise<string> {
  if (cachedToken !== null && !force) return cachedToken;
  const envToken = (import.meta.env.VITE_MNA_CONTROL_TOKEN as string | undefined)?.trim();
  if (envToken) {
    cachedToken = envToken;
    return envToken;
  }
  if (!force) {
    const stored = window.localStorage.getItem(TOKEN_STORAGE_KEY)?.trim();
    if (stored) {
      cachedToken = stored;
      return stored;
    }
  }
  if (isTauri()) {
    try {
      const token = await invoke<string>("control_token");
      if (typeof token === "string" && token.trim()) {
        cachedToken = token.trim();
        return cachedToken;
      }
    } catch {
      // Shell command unavailable; fall through to unauthenticated request.
    }
  }
  cachedToken = "";
  return "";
}

export function setControlToken(token: string | null): void {
  const trimmed = token?.trim() ?? "";
  cachedToken = trimmed;
  if (trimmed) {
    window.localStorage.setItem(TOKEN_STORAGE_KEY, trimmed);
  } else {
    window.localStorage.removeItem(TOKEN_STORAGE_KEY);
  }
}

export function hasStoredControlToken(): boolean {
  return Boolean(window.localStorage.getItem(TOKEN_STORAGE_KEY)?.trim());
}

export type ApiProblem = {
  title?: string;
  detail?: string;
  code?: string;
  trace_id?: string;
  retryable?: boolean;
  details?: unknown;
  field_errors?: Record<string, string>;
};

export class ApiError extends Error {
  readonly status: number;
  readonly code: string;
  readonly traceId?: string;
  readonly problem?: ApiProblem;

  constructor(status: number, problem: ApiProblem | null) {
    const message = problem?.detail ?? problem?.title ?? "HTTP " + status;
    super(message);
    this.name = "ApiError";
    this.status = status;
    this.code = problem?.code ?? "http_error";
    this.traceId = problem?.trace_id;
    this.problem = problem ?? undefined;
  }
}

export type ApiHealth = {
  status: string;
  service: string;
  version: string;
  language: string;
  persistence: string;
};

export type Session = {
  id: string;
  title: string;
  status: string;
  created_at: number;
  updated_at: number;
  version: number;
};

export type DomainEvent = {
  seq: number;
  id: string;
  session_id: string | null;
  job_id: string | null;
  type: string;
  payload: Record<string, unknown> | null;
  created_at: number;
};

export type SessionEvent = DomainEvent;

export type RuntimeStatus = {
  runtime_base: string;
  health_http_status: number | null;
  reachable: boolean;
  models: string[];
  configured_model: string;
  error: string | null;
};

export type ChatReply = {
  session_id: string;
  message: string;
  model: string;
  prompt_tokens?: number | null;
  completion_tokens?: number | null;
  finish_reason?: string | null;
};

export type Job = {
  id: string;
  session_id: string | null;
  name: string;
  status: string;
  kind: string;
  input_json: string;
  result_json: string | null;
  error: string | null;
  attempts: number;
  version: number;
  lease_owner: string | null;
  lease_expires_at: number | null;
  heartbeat_at: number | null;
  checkpoint_json: string | null;
  max_attempts: number;
  next_run_at: number | null;
  cancel_requested: number;
  created_at: number;
  updated_at: number;
};

export type Approval = {
  id: string;
  session_id: string;
  job_id: string | null;
  server_name: string;
  tool_name: string;
  arguments_json: string;
  arguments_hash: string;
  schema_hash: string;
  workspace_scope: string;
  status: string;
  expires_at: number;
  created_at: number;
  decided_at: number | null;
  decision_actor: string | null;
};

export type ApprovalDecisionResult = {
  approval_id: string;
  status: string;
  decided_at: number;
  decision_actor: string;
  job_resumed: boolean;
};

export type ToolDescriptor = {
  name: string;
  action: string;
  description: string;
  args_schema: Record<string, unknown>;
};

export type PolicyEvaluation = {
  tool: string;
  action: string;
  decision: "allow" | "ask" | "deny";
  rule_id: string;
  reason: string;
  hard_deny: boolean;
  canonical_target: string | null;
};

export type Receipt = {
  id: string;
  session_id: string | null;
  job_id: string | null;
  approval_id: string | null;
  step_key: string | null;
  server_name: string;
  tool_name: string;
  arguments_json: string;
  arguments_hash: string;
  status: string;
  result_json: string | null;
  error: string | null;
  exit_code: number | null;
  started_at: number;
  finished_at: number;
};

export type ToolExecution = {
  status: string;
  ok: boolean;
  outcome: { ok: boolean; content: unknown; summary: string; exit_code: number | null };
  receipt: Receipt;
};

export type DatabaseStatus = {
  schema_version: number;
  persistence: string;
  counts: Record<string, number>;
};

export type Diagnostics = Record<string, unknown>;

async function request<T>(path: string, init?: RequestInit, allowRetry = true): Promise<T> {
  const token = await resolveControlToken();
  const headers: Record<string, string> = {
    "Content-Type": "application/json",
    ...((init?.headers as Record<string, string> | undefined) ?? {}),
  };
  if (token) headers.Authorization = "Bearer " + token;
  const response = await fetch(API_BASE + path, { ...init, headers });
  if (response.status === 401 && allowRetry) {
    // The token file may have rotated while the app was open; re-resolve once.
    cachedToken = null;
    const refreshed = await resolveControlToken(true);
    if (refreshed && refreshed !== token) return request<T>(path, init, false);
  }
  if (!response.ok) {
    const problem = (await response.json().catch(() => null)) as ApiProblem | null;
    throw new ApiError(response.status, problem);
  }
  return response.json() as Promise<T>;
}

function query(params: Record<string, string | number | boolean | undefined | null>): string {
  const search = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== null && value !== "") search.set(key, String(value));
  }
  const encoded = search.toString();
  return encoded ? "?" + encoded : "";
}

export const api = {
  health: () => request<ApiHealth>("/api/v1/system/health"),
  database: () => request<DatabaseStatus>("/api/v1/system/database"),
  diagnostics: () => request<Diagnostics>("/api/v1/system/diagnostics"),
  runtime: () => request<RuntimeStatus>("/api/v1/runtime/status"),

  sessions: () => request<Session[]>("/api/v1/sessions"),
  session: (id: string) =>
    request<{ session: Session; events: SessionEvent[] }>("/api/v1/sessions/" + encodeURIComponent(id)),
  createSession: (title: string) =>
    request<Session>("/api/v1/sessions", {
      method: "POST",
      body: JSON.stringify({ title }),
    }),
  updateSession: (id: string, patch: { title?: string; status?: string }) =>
    request<Session>("/api/v1/sessions/" + encodeURIComponent(id), {
      method: "PATCH",
      body: JSON.stringify(patch),
    }),
  sessionEvents: (id: string, afterSeq = 0, limit = 500) =>
    request<SessionEvent[]>(
      "/api/v1/sessions/" + encodeURIComponent(id) + "/events" + query({ after_seq: afterSeq, limit }),
    ),
  chat: (sessionId: string, message: string, effort: "default" | "off" | "low" | "high" | "xhigh") =>
    request<ChatReply>("/api/v1/sessions/" + encodeURIComponent(sessionId) + "/chat", {
      method: "POST",
      body: JSON.stringify({ message, effort }),
    }),

  jobs: (filters: { session_id?: string; status?: string; limit?: number } = {}) =>
    request<Job[]>("/api/v1/jobs" + query(filters)),
  job: (id: string) => request<Job>("/api/v1/jobs/" + encodeURIComponent(id)),
  createJob: (input: {
    name: string;
    session_id?: string;
    kind?: string;
    input?: Record<string, unknown>;
    max_attempts?: number;
  }) =>
    request<Job>("/api/v1/jobs", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  transitionJob: (id: string, to: string, expectedVersion?: number) =>
    request<Job>("/api/v1/jobs/" + encodeURIComponent(id) + "/transition", {
      method: "POST",
      body: JSON.stringify({ to, expected_version: expectedVersion }),
    }),
  cancelJob: (id: string) =>
    request<Job>("/api/v1/jobs/" + encodeURIComponent(id) + "/cancel", { method: "POST" }),
  jobEvents: (id: string, afterSeq = 0, limit = 500) =>
    request<DomainEvent[]>(
      "/api/v1/jobs/" + encodeURIComponent(id) + "/events" + query({ after_seq: afterSeq, limit }),
    ),

  approvals: (filters: { session_id?: string; job_id?: string; status?: string; limit?: number } = {}) =>
    request<Approval[]>("/api/v1/approvals" + query(filters)),
  approval: (id: string) => request<Approval>("/api/v1/approvals/" + encodeURIComponent(id)),
  createApproval: (input: {
    session_id: string;
    job_id?: string;
    server_name: string;
    tool_name: string;
    arguments: Record<string, unknown>;
    schema_hash?: string;
    workspace_scope?: string;
    ttl_seconds?: number;
  }) =>
    request<Approval>("/api/v1/approvals", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  decideApproval: (
    id: string,
    decision: "approved" | "rejected",
    options: { actor?: string; argumentsHash?: string } = {},
  ) =>
    request<ApprovalDecisionResult>("/api/v1/approvals/" + encodeURIComponent(id) + "/decision", {
      method: "POST",
      body: JSON.stringify({
        decision,
        actor: options.actor,
        arguments_hash: options.argumentsHash,
      }),
    }),

  tools: () => request<{ tools: ToolDescriptor[] }>("/api/v1/tools"),
  executeTool: (input: {
    tool: string;
    arguments?: Record<string, unknown>;
    session_id?: string;
    job_id?: string;
    approval_id?: string;
  }) =>
    request<ToolExecution>("/api/v1/tools/execute", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  policyEvaluate: (input: {
    tool: string;
    arguments?: Record<string, unknown>;
    target?: string;
    command?: string;
  }) =>
    request<PolicyEvaluation>("/api/v1/policy/evaluate", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  receipts: (filters: { session_id?: string; job_id?: string; limit?: number } = {}) =>
    request<Receipt[]>("/api/v1/receipts" + query(filters)),
  events: (filters: { after_seq?: number; session_id?: string; job_id?: string; limit?: number } = {}) =>
    request<DomainEvent[]>("/api/v1/events" + query(filters)),
};

export { API_BASE };
