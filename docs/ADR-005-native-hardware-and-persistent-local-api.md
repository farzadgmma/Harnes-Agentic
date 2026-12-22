# ADR-005: Native hardware inventory and persistent local inference API

- Status: Accepted for implementation
- Date: 2026-12-20

## Decision

MNA Studio adds a read-only Rust sidecar for host inventory and backend device discovery. It binds only to 127.0.0.1:1237. CPU, RAM and physical disk details come from sysinfo; GPU identity and VRAM totals/free memory come from the configured llama.cpp executable's --list-devices output. Windows WMI AdapterRAM is not authoritative VRAM.

The Python RuntimeManager remains the authority for model lifecycle, configuration, launch arguments, health, model metadata, API keys and OpenAI-compatible endpoint details. The Rust process does not start, stop or reconfigure the model.

## Placement semantics

- GPU layer offload is an engine/backend setting. Auto Fit is preferred where supported.
- CPU MoE and host-memory/cache values are settings and live process observations, not exact weight-placement percentages.
- GGUF metadata and average-size-per-layer calculations can only supply a heuristic layer estimate. Real layer tensors and MoE experts are uneven; runtime logs and measured VRAM are authoritative.
- SSD is model-file storage and mmap-backed access. Windows controls file-page residency in RAM. It is not an independent SSD tensor-memory pool.

## API lifetime

The llama-server is a separate OS process bound to loopback. Closing the MNA Studio browser tab does not stop the model API. The API stops when the runtime is unloaded, the process/machine exits, or the machine sleeps. API credentials are not returned by default; a user-triggered reveal action uses a no-store response.

## Rust migration boundary

The first Rust component is inventory-only. Python/FastAPI continues to own UI/API, model orchestration, MCP and agent behavior. Further migration of process orchestration, persistence or execution services requires separate ADRs, tests and rollback plans.
