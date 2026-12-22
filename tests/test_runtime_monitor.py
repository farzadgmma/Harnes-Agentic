from __future__ import annotations

from fastapi.testclient import TestClient

from app.runtime import extract_reasoning_efforts, parse_recent_throughput, parse_slot_activity


def test_prefill_progress_is_computed_from_live_slot_counters():
    result = parse_slot_activity([{
        "id": 0,
        "is_processing": True,
        "n_prompt_tokens": 1000,
        "n_prompt_tokens_processed": 375,
        "n_decoded": 0,
        "params": {"n_predict": -1},
    }])
    assert result["state"] == "processing"
    assert result["phase"] == "prompt"
    assert result["prompt_progress_percent"] == 37.5
    assert result["generation_progress_percent"] is None


def test_unbounded_generation_never_reports_a_fabricated_percentage():
    result = parse_slot_activity([{
        "id": 0,
        "is_processing": True,
        "n_prompt_tokens": 120,
        "n_prompt_tokens_processed": 120,
        "n_decoded": 81,
        "params": {"n_predict": -1},
    }])
    assert result["phase"] == "generation"
    assert result["generation_tokens"] == 81
    assert result["generation_target"] is None
    assert result["generation_progress_percent"] is None


def test_bounded_generation_percentage_uses_the_requested_token_target():
    result = parse_slot_activity([{
        "is_processing": True,
        "n_prompt_tokens": 30,
        "n_prompt_tokens_processed": 30,
        "n_decoded": 25,
        "params": {"n_predict": 100},
    }])
    assert result["generation_progress_percent"] == 25.0


def test_idle_or_missing_slots_do_not_show_active_progress():
    idle = parse_slot_activity([{"id": 0, "is_processing": False}])
    missing = parse_slot_activity(None)
    assert idle["state"] == "idle"
    assert idle["prompt_progress_percent"] is None
    assert missing["state"] == "unavailable"


def test_effort_values_are_detected_from_the_active_chat_template():
    template = "{%- if reasoning_effort is not none and reasoning_effort not in ('xhigh', 'high', 'low', 'off') -%}"
    assert extract_reasoning_efforts(template) == ["xhigh", "high", "low", "off"]
    assert extract_reasoning_efforts("no effort parameter here") == []


def test_throughput_parser_returns_only_rates_and_uses_distinct_prompt_and_generation_lines(tmp_path):
    log = tmp_path / "runtime.log"
    log.write_text(
        "I slot print_timing: prompt eval time = 2000.00 ms / 40 tokens (20.00 ms per token, 20.00 tokens per second)\n"
        "I slot print_timing: eval time = 5000.00 ms / 25 tokens (200.00 ms per token, 5.00 tokens per second)\n",
        encoding="utf-8",
    )
    result = parse_recent_throughput(log)
    assert result == {"last_prompt_tokens_per_second": 20.0, "last_generation_tokens_per_second": 5.0}
    assert all(isinstance(value, float) for value in result.values())


def test_live_runtime_endpoint_returns_redacted_monitor_payload(monkeypatch):
    import app.main as main

    async def fake_live_status():
        return {
            "runtime": {"health": "ready", "running": True, "model_name": "test.gguf", "context_size": 8192},
            "activity": {"state": "idle", "prompt_progress_percent": None},
            "resources": {"cpu_percent": 13.5, "ram_available_bytes": 123456},
            "throughput": {"last_prompt_tokens_per_second": 20.0},
            "capabilities": {"reasoning_efforts": ["low", "high", "xhigh", "off"], "gpu_utilization_available": False},
        }

    monkeypatch.setattr(main.runtime_manager, "live_status", fake_live_status)
    client = TestClient(main.app)
    response = client.get("/api/runtime/live", headers={"Host": "127.0.0.1:80"})
    assert response.status_code == 200
    body = response.json()
    assert body["runtime"]["model_name"] == "test.gguf"
    assert body["capabilities"]["reasoning_efforts"] == ["low", "high", "xhigh", "off"]
    assert "runtime.key" not in response.text
    assert "Authorization" not in response.text


def test_chat_request_accepts_only_template_safe_effort_values():
    from app.main import ChatRequest
    from pydantic import ValidationError

    base = {"session_id": "test", "message": "سلام"}
    for effort in ("default", "low", "high", "xhigh", "off"):
        assert ChatRequest(**base, effort=effort).effort == effort
    try:
        ChatRequest(**base, effort="medium")
    except ValidationError:
        pass
    else:
        raise AssertionError("Unsupported effort must be rejected at the API boundary.")
