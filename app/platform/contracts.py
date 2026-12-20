from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any, Protocol


@dataclass(frozen=True)
class Capability:
    name: str
    supported: bool
    description: str = ""
    options: tuple[str, ...] = ()
    evidence: str = "discovered"


@dataclass(frozen=True)
class SettingResolution:
    key: str
    requested: Any
    effective: Any | None
    status: str
    reason: str = ""

    def __post_init__(self) -> None:
        if self.status not in {"applied", "accepted", "unsupported", "ignored", "failed"}:
            raise ValueError(f"Invalid setting resolution status: {self.status}")


@dataclass
class RuntimeCapabilities:
    adapter_id: str
    version: str | None = None
    capabilities: dict[str, Capability] = field(default_factory=dict)
    devices: list[dict[str, Any]] = field(default_factory=list)
    raw_evidence: dict[str, Any] = field(default_factory=dict)

    def supports(self, capability: str) -> bool:
        item = self.capabilities.get(capability)
        return bool(item and item.supported)


@dataclass
class LoadIntent:
    model_id: str
    context_size: int
    parallel_slots: int = 1
    gpu_layers: int | str = "auto"
    device_ids: list[str] = field(default_factory=list)
    split_mode: str = "layer"
    tensor_split: list[float] = field(default_factory=list)
    kv_cache_type_k: str = "f16"
    kv_cache_type_v: str = "f16"
    kv_cache_on_gpu: bool = True
    storage_mode: str = "auto"
    cpu_threads: int | None = None
    batch_size: int | None = None
    micro_batch_size: int | None = None
    advanced: dict[str, Any] = field(default_factory=dict)


@dataclass
class ResourceEstimate:
    confidence: str
    gpu_bytes: int | None = None
    host_ram_bytes: int | None = None
    storage_bytes: int | None = None
    kv_cache_bytes: int | None = None
    headroom_bytes: int | None = None
    warnings: list[str] = field(default_factory=list)
    assumptions: list[str] = field(default_factory=list)


@dataclass
class RuntimeLoadResult:
    instance_id: str
    status: str
    endpoint: str | None = None
    effective_settings: list[SettingResolution] = field(default_factory=list)
    pid: int | None = None
    started_at: float | None = None


class RuntimeAdapter(Protocol):
    adapter_id: str

    async def discover(self, refresh: bool = False) -> RuntimeCapabilities: ...
    async def estimate(self, intent: LoadIntent) -> ResourceEstimate: ...
    async def load(self, intent: LoadIntent) -> RuntimeLoadResult: ...
    async def unload(self, instance_id: str) -> dict[str, Any]: ...
    async def status(self, instance_id: str | None = None) -> dict[str, Any]: ...


@dataclass(frozen=True)
class ToolCapability:
    name: str
    scope: str
    risk: str
    description: str = ""


class ToolAdapter(Protocol):
    adapter_id: str

    async def connect(self) -> dict[str, Any]: ...
    async def list_tools(self) -> list[dict[str, Any]]: ...
    async def invoke(self, name: str, arguments: dict[str, Any], execution_id: str) -> dict[str, Any]: ...
    async def disconnect(self) -> None: ...
