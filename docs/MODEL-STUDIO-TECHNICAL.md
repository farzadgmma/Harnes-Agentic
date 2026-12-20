# Model Studio — Runtime Engineering and Resource Placement

## 1. Scope

Model Studio manages model artifacts, runtime capabilities, load profiles, resource estimates and runtime lifecycle. The first native adapter targets llama.cpp GGUF inference. Other local inference engines should be added through runtime adapter contracts, not UI-specific branches.

## 2. Model lifecycle

1. Scan configured model roots.
2. Group multipart/sharded files into one logical artifact.
3. Inspect metadata without reading tensor payloads.
4. Validate shard completeness, format, path access and file size.
5. Select runtime adapter and discover supported capabilities/devices.
6. Build a normalized load intent.
7. Estimate resource requirements and headroom.
8. Validate requested settings against model and engine capabilities.
9. Start runtime with an auditable launch configuration.
10. Wait for health and model readiness.
11. Record accepted/effective configuration and startup logs.
12. Monitor process health/resource usage; unload gracefully.

A failed load must produce a typed diagnostic with the rejected argument or resource constraint. Do not silently drop unsupported settings.

## 3. Resource model

MNA Studio deliberately separates four memory/storage behaviors.

### GPU / VRAM

Can contain:
- model layers/tensors selected for backend offload;
- GPU KV cache when supported/enabled;
- temporary compute/scratch buffers;
- backend allocator reservations and fragmentation.

GPU layer count is not an exact linear measure of memory. Tensor sizes vary across layers, quantization and model architecture. Runtime device reports and logs are more authoritative than a simple layer percentage.

### Host RAM / CPU

Can contain:
- CPU-resident tensors and model weights;
- CPU-resident MoE experts;
- host KV cache when GPU KV offload is disabled;
- batch and micro-batch buffers;
- runtime process allocations and OS overhead.

A process-specific RAM display should use process RSS/private bytes and be distinguished from total system available memory.

### SSD / model storage

Can contain:
- GGUF model shard files;
- cache and staging files;
- temporary conversions or downloaded artifacts;
- file-backed pages accessed through mmap/lazy loading.

An SSD is not a separately addressable share of model weights comparable to VRAM. mmap maps a file into virtual memory; the OS controls when mapped pages are resident in RAM and how they are paged. Lazy loading changes when particular tensors are read. Neither guarantees that a fixed percentage of weights remains exclusively on the SSD.

### OS page cache and pagefile

Page cache is managed by the operating system and can make disk-backed access faster. The pagefile/swap is a fallback for memory pressure, not a performance strategy. MNA Studio should monitor paging pressure and warn when active inference is likely to thrash.

## 4. llama.cpp load profile

The UI should provide Basic, Performance, Memory and Advanced groups, capability-gated by the installed binary.

### Basic
- model path and format;
- context size;
- parallel slots;
- GPU layers / automatic fit;
- number of CPU threads;
- load mode.

### Performance
- logical batch and physical micro-batch;
- batch-processing threads;
- Flash Attention;
- continuous batching;
- operation offload;
- warm-up.

### Memory
- device selection;
- split mode and tensor split;
- GPU fit and per-device margin;
- KV cache K/V data types;
- KV cache GPU offload;
- CPU MoE and number of CPU MoE layers;
- MoE cache size and CPU share;
- mmap / lazy mode / mlock where supported.

### Advanced
- RoPE scaling and frequency parameters;
- keep/context shift;
- LoRA adapters;
- metrics and slot diagnostics;
- custom flags only when validated by the binary's discovered help/capability report.

The installed executable is the authority for accepted flags. Different llama.cpp builds and backends can expose different options.

## 5. Resource estimation

Use model metadata when present:
- total model file bytes and quantization;
- architecture and transformer layers;
- embedding dimension and attention heads;
- KV heads and key/value head dimensions;
- expert count/usage for MoE;
- selected K/V cache types;
- context length and parallel slots.

Approximate KV cache:

~~~text
KV_bytes ≈ context_tokens
         × parallel_slots
         × transformer_layers
         × kv_heads
         × (key_head_dim × bytes_per_K
            + value_head_dim × bytes_per_V)
~~~

Actual memory depends on architecture details, cache layout, SWA/windowed attention, alignment, allocator overhead, backend implementation and runtime features. Therefore the estimate must state assumptions and confidence.

Approximate GPU layer placement from file-size ratio is only a heuristic. It cannot replace tensor-level metadata or backend allocation evidence.

The planner should calculate:
- estimated model-weight placement;
- KV cache estimate;
- batch/scratch allowance;
- backend reserve/headroom;
- remaining system RAM and available device memory;
- storage free space at the model/data/temp locations;
- warnings about paging or insufficient headroom.

## 6. Capability and setting resolution

Each requested setting should receive one resolution state:
- applied;
- accepted but effective value unavailable;
- unsupported;
- ignored with explanation;
- failed.

For example, UI may show GPU split options only if the backend reports multiple usable devices. It may still show a disabled row explaining why an option is unavailable. Keep user profiles portable by storing normalized load intent plus adapter-specific optional parameters, not a hard-coded command line as the only source of truth.

## 7. Model profiles

Profiles may be:
- global;
- per model;
- per runtime engine;
- per hardware device;
- task-oriented (coding, long-context analysis, tool-heavy agent, low-memory mode).

A profile includes model/runtime identity, normalized settings, resource assumptions, capability version and validation timestamp. On another computer, re-evaluate the profile against new hardware and engine capabilities before launch.

## 8. Multi-engine strategy

Planned adapters:
- llama.cpp server;
- LM Studio local server;
- Ollama;
- generic OpenAI-compatible local endpoint;
- optional vLLM or platform-specific engines where hardware supports them.

Not every engine supports every setting. The common Studio UI presents normalized concepts and displays engine-specific controls only when available.

## 9. Current implementation boundary

Current repository foundations include GGUF shard grouping, core metadata extraction, llama.cpp executable capability/device discovery, initial load parameter mapping and heuristic resource estimates. A full graphical load wizard, multi-engine adapter set, actual-versus-requested UI, reliable GPU telemetry and automated resource calibration remain in progress.
