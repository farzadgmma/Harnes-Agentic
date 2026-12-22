from app.runtime import parse_backend_devices


def test_backend_device_parser_reports_actual_backend_vram():
    rows = parse_backend_devices(
        "Available devices:\n  Vulkan0: Radeon RX 580 Series (8192 MiB, 6007 MiB free)\n"
    )
    assert len(rows) == 1
    gpu = rows[0]
    assert gpu["id"] == "Vulkan0"
    assert gpu["backend"] == "Vulkan"
    assert gpu["memory_total_mib"] == 8192
    assert gpu["memory_free_mib"] == 6007
    assert gpu["memory_used_mib"] == 2185
    assert gpu["source"] == "llama.cpp --list-devices"


def test_backend_device_parser_ignores_invalid_rows():
    assert parse_backend_devices(
        "CPU: Generic CPU\nVulkan0: GPU (0 MiB, 0 MiB free)\nBad: GPU (1 MiB, 3 MiB free)\n"
    ) == []
