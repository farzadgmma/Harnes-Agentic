# Risk Register

Scoring: Likelihood (L) and Impact (I) each 1–5; Score = L×I. Review at every milestone.

| ID | Risk | L | I | Score | Mitigation | Owner | Status |
|---|---|---|---|---|---|---|---|
| R-001 | Rust core accidentally stops/restarts running local model (PID 8656 on 1235) | 1 | 5 | 5 | Runtime gateway is API-only; no process management in Rust core; tests bind ephemeral ports; live calls read-only | Core | Mitigated (design) |
| R-002 | Auth token leaks via logs/diagnostics/responses | 2 | 5 | 10 | Never log header; redaction; token file outside repo; tests assert token absent in diagnostics | Security | Open |
| R-003 | Overwriting pre-existing dirty working tree | 2 | 5 | 10 | Only add new files / rewrite Rust core files intentionally; do not reset/stash; document changes | Eng | Mitigated |
| R-004 | Approval bypass or argument substitution | 2 | 5 | 10 | Canonical args hash, immutable binding, server-side policy, single-use, expiry, tests | Security | Implementing |
| R-005 | Path traversal / symlink escape in file tools | 3 | 5 | 15 | Canonicalize root and target, reject symlink escape, tests for `..`, absolute, symlink | Security | Implementing |
| R-006 | Shell tool hangs/leaks process or kills unrelated process | 3 | 4 | 12 | Owned child handle, timeout, kill only child, output cap, no shell PID reuse assumptions | Tools | Implementing |
| R-007 | Duplicate tool side effects after crash/restart | 2 | 5 | 10 | Receipts + checkpoints; only resume safe steps; reconciliation for uncertain effects | Worker | Implementing |
| R-008 | Unbounded agent/tool loop | 2 | 4 | 8 | Hard step budget persisted; cancellation checks between steps | Agent | Implementing |
| R-009 | SQLite lock contention / corruption | 2 | 4 | 8 | WAL, busy_timeout, single writer pattern, transactions | DB | Mitigated |
| R-010 | Cargo online fetch unavailable / offline build failure | 3 | 3 | 9 | Locked dependencies; use cached crates; retry online with explicit PATH | Build | Open |
| R-011 | `cargo test` compiles for long / timeout in tool environment | 3 | 2 | 6 | Background runs, check output file, limit test scope | Build | Open |
| R-012 | Feature-parity claims unsupported by live research | 3 | 4 | 12 | Mark unverified; do not claim parity; final report distinguishes verified | Product | Open |
| R-013 | Streaming to llama.cpp incompatible with local server/version | 2 | 3 | 6 | Contract test with mock runtime; one live read-only smoke | Runtime | Open |
| R-014 | Windows file locking prevents atomic rename/delete | 2 | 3 | 6 | Retry with backoff, clear errors, no forced deletes | Tools | Open |
| R-015 | Prompt injection via tool/file output drives dangerous action | 3 | 4 | 12 | Tool output labeled untrusted; policy evaluates actual action args; approval required for side effects | Security | Designing |
| R-016 | Legacy Python and Rust core share DB/file paths | 2 | 3 | 6 | Separate `studio-rust.sqlite3` in `MNA_DATA_DIR`; no Python data migration without approval | Migration | Mitigated |
| R-017 | Tauri packaging without sidecar/auth breaks in production | 3 | 3 | 9 | Packaging milestone M8; health wait + token provisioning | Desktop | Deferred |
| R-018 | Uncommitted work lost by git operations | 1 | 5 | 5 | No destructive git commands; stage only intended files if committing | Eng | Mitigated |
| R-020 | Download without caller-provided SHA-256 cannot prove cryptographic integrity | 3 | 4 | 12 | Require a caller-provided SHA-256 at download creation; reject missing/blank/malformed digests; verify before promotion and refuse legacy unverified rows; keep size/Content-Range validation and never overclaim integrity | Model Studio | Mitigated |
| R-021 | Configured stdio MCP server runs with user privileges and environment values are persisted without OS sandboxing/encryption | 3 | 5 | 15 | Connect only by explicit authenticated action; never auto-connect; approve each `mcp_call`; manage/stop only owned children; redact responses; do not put secrets in MCP env until protected secret references exist | MCP | Open |

## Status update — 2026-12-21 after Rust hardening slice

- R-002 (token leak): **Mitigated** — diagnostics redaction tested; token not logged; runtime key only boolean in diagnostics. Windows token file relies on profile ACLs (documented).
- R-004 (approval bypass/substitution): **Mitigated** — wrong hash, tampered args, replay decision, and single-use approval all covered by integration tests.
- R-005 (path traversal/symlink escape): **Mitigated** — canonicalization-based confinement with unit + integration tests (`..`, absolute outside paths, non-existent targets).
- R-006 (shell hang/leak/unrelated kill): **Mitigated** — owned child with `kill_on_drop`, timeout, output cap; destructive process-kill commands hard-denied; approved shell test passes.
- R-007 (duplicate side effects after crash): **Mitigated** — expired-lease recovery test with pre-existing receipt proves the approved write is not re-run; per-step receipt idempotency + checkpoints.
- R-008 (unbounded loop): **Mitigated** — `max_steps` persisted and enforced; budget test passes (2 model calls, `step_budget_exceeded`).
- R-010/R-011 (cargo offline/long build): **Resolved** — online build/test works; full workspace test ~3–4 min cold, incremental fast.
- R-013 (streaming compatibility): **Partially verified** — mock OpenAI-compatible SSE passes; live llama.cpp streaming on 1235 not re-tested this session.
- R-015 (prompt injection): **Partially mitigated** — tool outputs labeled untrusted, policy evaluates actual args, side effects need approval; no model-based injection defense claimed.
- R-016 (shared paths): **Mitigated** — Rust uses `studio-rust.sqlite3`; Python untouched.
- New risk R-019: legacy scripts/UI break due to mandatory token (tracked T-020) — Likelihood 4, Impact 2, score 8; mitigation: update callers, document token path.

## Status update — 2026-12-21 after M6.1–M6.4 partial slices

- Latest configured `workit check test --full` passed (evidence `0374587b-36c1-4042-a0e3-64ea90509fe3`): 12 unit + 32 integration + 2 runtime-service tests, desktop build, Python compileall/51 pytest passes, docs validation and isolated renderer reproducibility.
- R-020 was **Open** at that checkpoint: SHA-256 was verified only when supplied; response length/size checks are not a substitute for a cryptographic digest.
- R-021 remains **Open**: stdio MCP runs a configured command with the user's privileges and no OS sandbox; environment values are persisted in SQLite. Connect is explicit, tool calls require approval, responses redact secrets and only manager-owned children are stopped, but these do not provide process isolation or secret encryption.
- The M6 tests use ephemeral loopback services and did not call or manage the live inference server or legacy Python process. Final read-only recheck found PID 8656 absent/no listener on 1235 and PID 24872 present; no restart was attempted. Current-source release build passed (`c85306f8-122d-41e7-b765-36d1a1182e9b`); live QA remains blocked pending user restoration.
- R-020 was **Open** at that checkpoint — download creation permitted an absent expected SHA-256; configured loopback tests proved mismatch rejection, size/Range validation, safe redirect policy and atomic promotion when inputs permitted, but no cryptographic verification was possible without a trusted digest.

## Status update — 2026-12-22 after M6 download integrity and evidence matrix

- R-020 is **Mitigated**: `POST /api/v1/downloads` requires a valid 64-character hex `expected_sha256`; missing, blank or malformed values return a validation error and are not persisted. Promotion verifies the digest, refuses legacy unverified rows, and keeps size/Content-Range validation. Integration tests cover missing/empty rejection, wrong-checksum cleanup, and verified atomic promotion/catalog registration.
- The 146-task backlog now has a generated evidence matrix (`docs/delivery/EVIDENCE-MATRIX.md` and `docs/delivery/evidence-matrix.csv`) with explicit statuses and code/test references. This measures evidence coverage; it does not close remaining implementation gaps or milestones.
- Latest configured check evidence `200dfd66-8be9-4136-bceb-768d911b1677` (47 Rust tests) and current-source release evidence `c3b8e769-403f-448a-8e9e-5b142a3bbbe9` passed after the mandatory-SHA change.
