import asyncio
import struct
from pathlib import Path

import pytest

from app.domains.context.engine import (
    ContextPolicy,
    estimate_tokens,
    plan_context_budget,
    select_complete_turns,
    should_compact,
)
from app.domains.jobs.state import JobStatus, can_transition, validate_transition
from app.platform.database import connect_database, initialize_database
from app.runtime import read_gguf_metadata


def test_context_budget_respects_8k_window():
    policy = ContextPolicy(reserved_output_tokens=1024, safety_margin_ratio=0.15)
    budget = plan_context_budget(8192, policy)
    assert budget.total_allocated == 8192
    assert budget.prompt_limit > 0
    assert budget.recent_history_budget > 0
    assert budget.confidence == "conservative-byte-estimate"
    assert should_compact(int(budget.prompt_limit * 0.9), budget, policy)


def test_context_token_estimator_is_conservative_for_utf8():
    english = estimate_tokens("model context memory")
    persian = estimate_tokens("مدیریت حافظه و کانتکست مدل")
    assert english > 0
    assert persian > 0
    with pytest.raises(ValueError):
        estimate_tokens("text", bytes_per_token=0)


def test_context_selector_keeps_complete_turn_boundaries():
    turns = [
        {"id": "old", "token_estimate": 500},
        {"id": "middle", "token_estimate": 350},
        {"id": "latest", "token_estimate": 400},
    ]
    selected = select_complete_turns(turns, 800)
    assert [row["id"] for row in selected] == ["middle", "latest"]


def test_job_state_machine_rejects_terminal_replay():
    assert can_transition(JobStatus.QUEUED, JobStatus.RUNNING)
    assert can_transition(JobStatus.WAITING_APPROVAL, JobStatus.RUNNING)
    assert not can_transition(JobStatus.COMPLETED, JobStatus.RUNNING)
    with pytest.raises(ValueError):
        validate_transition(JobStatus.CANCELLED, JobStatus.RUNNING)


def test_sqlite_schema_initializes_with_wal_and_foreign_keys(tmp_path: Path):
    db_path = tmp_path / "studio.sqlite3"
    first = initialize_database(db_path)
    second = initialize_database(db_path)
    assert first["schema_version"] == 1
    assert second["schema_version"] == 1

    connection = connect_database(db_path)
    try:
        assert connection.execute("PRAGMA foreign_keys").fetchone()[0] == 1
        tables = {
            row["name"]
            for row in connection.execute(
                "SELECT name FROM sqlite_master WHERE type='table'"
            )
        }
        assert {"projects", "sessions", "messages", "jobs", "job_events", "approvals", "audit_events"} <= tables
    finally:
        connection.close()


def test_gguf_metadata_reader_reads_header_without_tensor_payload(tmp_path: Path):
    path = tmp_path / "mini.gguf"

    def gguf_string(value: str) -> bytes:
        encoded = value.encode("utf-8")
        return struct.pack("<Q", len(encoded)) + encoded

    payload = b"GGUF" + struct.pack("<IQQ", 3, 0, 4)
    payload += gguf_string("general.architecture") + struct.pack("<I", 8) + gguf_string("llama")
    payload += gguf_string("llama.block_count") + struct.pack("<I", 4) + struct.pack("<I", 32)
    payload += gguf_string("llama.attention.head_count") + struct.pack("<I", 4) + struct.pack("<I", 32)
    payload += gguf_string("llama.attention.head_count_kv") + struct.pack("<I", 4) + struct.pack("<I", 8)
    path.write_bytes(payload)

    metadata = read_gguf_metadata(str(path))
    assert metadata["architecture"] == "llama"
    assert metadata["block_count"] == 32
    assert metadata["attention.head_count"] == 32
    assert metadata["attention.head_count_kv"] == 8
