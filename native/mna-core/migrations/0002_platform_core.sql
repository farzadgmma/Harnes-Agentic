-- MNA Studio platform core: durable worker leases, checkpoints, receipts, policies, projects.
ALTER TABLE jobs ADD COLUMN kind TEXT NOT NULL DEFAULT 'generic';
ALTER TABLE jobs ADD COLUMN lease_owner TEXT NULL;
ALTER TABLE jobs ADD COLUMN lease_expires_at INTEGER NULL;
ALTER TABLE jobs ADD COLUMN heartbeat_at INTEGER NULL;
ALTER TABLE jobs ADD COLUMN checkpoint_json TEXT NULL;
ALTER TABLE jobs ADD COLUMN max_attempts INTEGER NOT NULL DEFAULT 3;
ALTER TABLE jobs ADD COLUMN next_run_at INTEGER NULL;
ALTER TABLE jobs ADD COLUMN cancel_requested INTEGER NOT NULL DEFAULT 0;

CREATE TABLE IF NOT EXISTS job_checkpoints (
    id TEXT PRIMARY KEY NOT NULL,
    job_id TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    step INTEGER NOT NULL,
    state_json TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_job_checkpoints_job_step ON job_checkpoints(job_id, step);

CREATE TABLE IF NOT EXISTS tool_receipts (
    id TEXT PRIMARY KEY NOT NULL,
    session_id TEXT NULL REFERENCES sessions(id) ON DELETE RESTRICT,
    job_id TEXT NULL REFERENCES jobs(id) ON DELETE RESTRICT,
    approval_id TEXT NULL REFERENCES approvals(id) ON DELETE RESTRICT,
    step_key TEXT NULL,
    server_name TEXT NOT NULL,
    tool_name TEXT NOT NULL,
    arguments_json TEXT NOT NULL,
    arguments_hash TEXT NOT NULL,
    status TEXT NOT NULL CHECK(status IN ('succeeded','failed','denied','uncertain')),
    result_json TEXT NULL,
    error TEXT NULL,
    exit_code INTEGER NULL,
    started_at INTEGER NOT NULL,
    finished_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_tool_receipts_job ON tool_receipts(job_id);
CREATE INDEX IF NOT EXISTS idx_tool_receipts_session ON tool_receipts(session_id);
CREATE UNIQUE INDEX IF NOT EXISTS idx_tool_receipts_idempotency
    ON tool_receipts(job_id, step_key) WHERE step_key IS NOT NULL;

CREATE TABLE IF NOT EXISTS policies (
    id TEXT PRIMARY KEY NOT NULL,
    priority INTEGER NOT NULL,
    tool_pattern TEXT NOT NULL,
    action_pattern TEXT NOT NULL DEFAULT '*',
    decision TEXT NOT NULL CHECK(decision IN ('allow','ask','deny')),
    reason TEXT NOT NULL DEFAULT '',
    hard_deny INTEGER NOT NULL DEFAULT 0,
    enabled INTEGER NOT NULL DEFAULT 1,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS projects (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    root_path TEXT NOT NULL UNIQUE,
    trusted INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
