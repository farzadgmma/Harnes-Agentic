from __future__ import annotations

import asyncio
import json
import os
import re
import shutil
import struct
import subprocess
import time
from pathlib import Path
from typing import Any

import httpx
import psutil

from .config import DATA_DIR, KEY_FILE, LOGS_DIR, load_config, runtime_key, save_config

KV_TYPES = {"f32": 4, "f16": 2, "bf16": 2, "f8_e4m3": 1, "q8_0": 1.0625, "q5_0": 0.6875, "q5_1": 0.6875, "q4_0": 0.5625, "q4_1": 0.625, "iq4_nl": 0.5625}
VALID_KV_TYPES = {"f32", "f16", "bf16", "f8_e4m3", "q8_0", "q5_0", "q5_1", "q4_0", "q4_1", "iq4_nl"}
GGUF_FIXED_TYPES = {0: ("<B", 1), 1: ("<b", 1), 2: ("<H", 2), 3: ("<h", 2), 4: ("<I", 4), 5: ("<i", 4), 6: ("<f", 4), 7: ("<?", 1), 10: ("<Q", 8), 11: ("<q", 8), 12: ("<d", 8)}
TARGET_META_SUFFIXES = (
    "block_count", "embedding_length", "attention.head_count",
    "attention.head_count_kv", "attention.key_length", "attention.value_length",
    "expert_count", "expert_used_count", "rope.freq_base",
)


def _read_gguf_string(stream) -> str:
    raw = stream.read(8)
    if len(raw) != 8:
        raise ValueError("Truncated GGUF string length")
    size = struct.unpack("<Q", raw)[0]
    if size > 16 * 1024 * 1024:
        raise ValueError("Unreasonable GGUF metadata string")
    data = stream.read(size)
    if len(data) != size:
        raise ValueError("Truncated GGUF string")
    return data.decode("utf-8", errors="replace")


def _skip_gguf_value(stream, value_type: int) -> Any:
    if value_type == 8:
        return _read_gguf_string(stream)
    if value_type == 9:
        raw = stream.read(12)
        if len(raw) != 12:
            raise ValueError("Truncated GGUF array header")
        element_type, count = struct.unpack("<IQ", raw)
        if count > 100_000_000:
            raise ValueError("Unreasonable GGUF array length")
        if element_type == 8:
            for _ in range(count):
                raw_len = stream.read(8)
                if len(raw_len) != 8:
                    raise ValueError("Truncated GGUF string array")
                stream.seek(struct.unpack("<Q", raw_len)[0], os.SEEK_CUR)
        elif element_type in GGUF_FIXED_TYPES:
            stream.seek(GGUF_FIXED_TYPES[element_type][1] * count, os.SEEK_CUR)
        else:
            raise ValueError(f"Unsupported GGUF array type {element_type}")
        return None
    if value_type not in GGUF_FIXED_TYPES:
        raise ValueError(f"Unsupported GGUF metadata type {value_type}")
    fmt, size = GGUF_FIXED_TYPES[value_type]
    raw = stream.read(size)
    if len(raw) != size:
        raise ValueError("Truncated GGUF metadata value")
    return struct.unpack(fmt, raw)[0]


def read_gguf_metadata(model_path: str) -> dict[str, Any]:
    """Read only small GGUF metadata fields; tensor payloads are never loaded."""
    path = Path(model_path)
    metadata: dict[str, Any] = {}
    with path.open("rb") as stream:
        if stream.read(4) != b"GGUF":
            return metadata
        header = stream.read(20)
        if len(header) != 20:
            return metadata
        version, _tensor_count, kv_count = struct.unpack("<IQQ", header)
        if version not in (2, 3) or kv_count > 1_000_000:
            return metadata
        for _ in range(kv_count):
            key = _read_gguf_string(stream)
            type_raw = stream.read(4)
            if len(type_raw) != 4:
                break
            value_type = struct.unpack("<I", type_raw)[0]
            wanted = key == "general.architecture" or any(key.endswith(suffix) for suffix in TARGET_META_SUFFIXES)
            value = _skip_gguf_value(stream, value_type)
            if wanted and value is not None:
                metadata[key] = value
    architecture = metadata.get("general.architecture")
    if architecture:
        metadata["architecture"] = architecture
        for suffix in TARGET_META_SUFFIXES:
            key = f"{architecture}.{suffix}"
            if key in metadata:
                metadata[suffix] = metadata[key]
    return metadata


def discover_models(root: str) -> list[dict[str, Any]]:
    base = Path(root).expanduser()
    if not base.exists() or not base.is_dir():
        return []
    found: dict[str, dict[str, Any]] = {}
    for path in base.rglob("*.gguf"):
        try:
            name = path.name
            if "-00001-of-" in name:
                key = name.split("-00001-of-")[0]
                total = sum(p.stat().st_size for p in path.parent.glob(key + "-*-of-*.gguf"))
                found[str(path)] = {"name": key, "path": str(path), "format": "GGUF (sharded)", "size_bytes": total, "sharded": True}
            elif "-000" not in name:
                found[str(path)] = {"name": path.stem, "path": str(path), "format": "GGUF", "size_bytes": path.stat().st_size, "sharded": False}
        except OSError:
            continue
    return sorted(found.values(), key=lambda item: item["name"].lower())


class RuntimeManager:
    def __init__(self):
        self.process: subprocess.Popen | None = None
        self.started_at: float | None = None
        self.model_path: str | None = None
        self.pid_file = DATA_DIR / "model-runtime.json"
        self.log_path = LOGS_DIR / "model-runtime.log"
        self._capabilities_cache: tuple[float, dict[str, Any]] | None = None

    def _read_pid_state(self) -> dict[str, Any]:
        try:
            return json.loads(self.pid_file.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            return {}

    def _managed_process(self) -> psutil.Process | None:
        cfg = load_config()
        state = self._read_pid_state()
        pid = state.get("pid")
        if not isinstance(pid, int) or pid <= 0:
            return None
        try:
            process = psutil.Process(pid)
            if not process.is_running() or process.status() == psutil.STATUS_ZOMBIE:
                raise psutil.NoSuchProcess(pid)
            expected = str(cfg["runtime"].get("server_path") or "").strip()
            if expected and Path(process.exe()).resolve() != Path(expected).resolve():
                raise psutil.AccessDenied(pid)
            command = process.cmdline()
            configured_model = str(state.get("model_path") or cfg["runtime"].get("model_path") or "")
            if configured_model and configured_model not in command:
                raise psutil.AccessDenied(pid)
            configured_port = str(state.get("port") or cfg["runtime"].get("port", 1235))
            if "--port" not in command or command[command.index("--port") + 1] != configured_port:
                raise psutil.AccessDenied(pid)
            return process
        except (psutil.NoSuchProcess, psutil.AccessDenied, psutil.ZombieProcess, OSError, ValueError):
            self.pid_file.unlink(missing_ok=True)
            return None

    def _write_pid_state(self, pid: int, model_path: str, port: int, args: list[str]) -> None:
        self.pid_file.parent.mkdir(parents=True, exist_ok=True)
        safe_args = ["[REDACTED]" if arg == str(KEY_FILE) else arg for arg in args]
        state = {"pid": pid, "model_path": model_path, "port": port, "started_at": self.started_at or time.time(), "launch_args": safe_args}
        temp = self.pid_file.with_suffix(".tmp")
        temp.write_text(json.dumps(state, indent=2), encoding="utf-8")
        temp.replace(self.pid_file)

    def _executable(self, configured: str | None) -> str:
        choices = [configured, os.environ.get("MNA_LLAMA_SERVER"), shutil.which("llama-server.exe" if os.name == "nt" else "llama-server"), shutil.which("llama-server")]
        for candidate in choices:
            if candidate and Path(candidate).is_file():
                return str(candidate)
        raise FileNotFoundError("llama-server executable not found. Set Runtime > llama-server path.")

    def capabilities(self, force: bool = False) -> dict[str, Any]:
        now = time.monotonic()
        if not force and self._capabilities_cache and now - self._capabilities_cache[0] < 30:
            return self._capabilities_cache[1]
        cfg = load_config()
        try:
            executable = self._executable(cfg["runtime"].get("server_path"))
        except FileNotFoundError as exc:
            result = {"available": False, "error": str(exc), "executable": None, "version": None, "devices": [], "supported_flags": []}
            self._capabilities_cache = (now, result)
            return result
        def run_cli(args: list[str]) -> str:
            try:
                proc = subprocess.run([executable, *args], capture_output=True, text=True, timeout=12, errors="replace", cwd=str(Path(executable).parent))
                return (proc.stdout or "") + "\n" + (proc.stderr or "")
            except (OSError, subprocess.TimeoutExpired) as exc:
                return f"ERROR: {exc}"
        version_text = run_cli(["--version"]).strip()
        device_text = run_cli(["--list-devices"])
        help_text = run_cli(["--help"])
        devices = []
        for line in device_text.splitlines():
            match = re.match(r"\s*([A-Za-z0-9_-]+):\s*(.*?)\s*\((\d+)\s*MiB,\s*(\d+)\s*MiB free\)", line)
            if match:
                devices.append({"id": match.group(1), "name": match.group(2), "memory_total_mib": int(match.group(3)), "memory_free_mib": int(match.group(4))})
        flags = sorted(set(re.findall(r"(?m)^\s*(?:-[^,]+,\s*)?(--[a-zA-Z0-9-]+)", help_text)))
        result = {"available": True, "executable": executable, "version": version_text.splitlines()[0] if version_text else "unknown", "devices": devices, "supported_flags": flags, "help_error": help_text[:200] if help_text.startswith("ERROR:") else None}
        self._capabilities_cache = (now, result)
        return result

    def resources(self) -> dict[str, Any]:
        memory = psutil.virtual_memory()
        swap = psutil.swap_memory()
        disks = []
        for part in psutil.disk_partitions(all=False):
            try:
                usage = psutil.disk_usage(part.mountpoint)
                disks.append({"mount": part.mountpoint, "device": part.device, "total_bytes": usage.total, "free_bytes": usage.free, "used_percent": usage.percent})
            except (PermissionError, OSError):
                continue
        process_data = None
        process = self._managed_process()
        if process:
            try:
                mi = process.memory_info()
                process_data = {"pid": process.pid, "rss_bytes": mi.rss, "vms_bytes": mi.vms, "cpu_percent": process.cpu_percent(interval=0.05)}
            except (psutil.NoSuchProcess, psutil.AccessDenied):
                pass
        return {
            "cpu_logical": psutil.cpu_count(logical=True),
            "cpu_physical": psutil.cpu_count(logical=False),
            "cpu_percent": psutil.cpu_percent(interval=0.05),
            "ram_total_bytes": memory.total,
            "ram_available_bytes": memory.available,
            "ram_used_percent": memory.percent,
            "swap_total_bytes": swap.total,
            "swap_used_bytes": swap.used,
            "disks": disks,
            "runtime_process": process_data,
            "gpu_devices": self.capabilities().get("devices", []),
            "note": "GPU memory is reported by the selected llama.cpp backend. Host RAM and memory-mapped file residency are OS-managed, not a hard per-model quota."
        }

    def estimate(self, model_path: str, parameters: dict[str, Any] | None = None) -> dict[str, Any]:
        model = Path(model_path).expanduser().resolve()
        if model.is_dir():
            rows = discover_models(str(model))
            if not rows:
                raise FileNotFoundError(f"No GGUF model found in {model}")
            model = Path(rows[0]["path"])
        if not model.is_file() or model.suffix.lower() != ".gguf":
            raise ValueError("Choose a GGUF model file.")
        size_bytes = sum(p.stat().st_size for p in model.parent.glob(model.name.split("-00001-of-")[0] + "-*-of-*.gguf")) if "-00001-of-" in model.name else model.stat().st_size
        meta = read_gguf_metadata(str(model))
        params = {**load_config()["runtime"], **(parameters or {})}
        layers = int(meta.get("block_count") or 0)
        gpu_raw = params.get("gpu_layers", 0)
        gpu_layers = layers if str(gpu_raw).lower() in ("all", "auto") and layers else int(gpu_raw) if str(gpu_raw).lstrip("-").isdigit() else 0
        gpu_layers = max(0, min(gpu_layers, layers)) if layers else max(0, gpu_layers)
        gpu_ratio = min(1.0, gpu_layers / layers) if layers else 0.0
        total_gib = size_bytes / (1024 ** 3)
        gpu_weights = total_gib * gpu_ratio
        host_weights = max(0.0, total_gib - gpu_weights)
        context = max(1, int(params.get("context_size", 32768)))
        parallel = max(1, int(params.get("parallel", 1)))
        kv_heads = int(meta.get("attention.head_count_kv") or meta.get("attention.head_count") or 0)
        emb = int(meta.get("embedding_length") or 0)
        heads = int(meta.get("attention.head_count") or 0)
        head_dim = int(meta.get("attention.key_length") or (emb // heads if emb and heads else 0))
        value_dim = int(meta.get("attention.value_length") or head_dim)
        kv_cache_gib = None
        kv_gpu_gib = 0.0
        if layers and kv_heads and head_dim and value_dim:
            kbytes = KV_TYPES.get(str(params.get("cache_type_k", "f16")), 2)
            vbytes = KV_TYPES.get(str(params.get("cache_type_v", "f16")), 2)
            kv_cache_gib = (context * parallel * layers * kv_heads * (head_dim * kbytes + value_dim * vbytes)) / (1024 ** 3)
            if params.get("offload_kv_cache", True):
                kv_gpu_gib = kv_cache_gib
        fit_margin = max(0, int(params.get("fit_target_mib", 1024))) / 1024
        gpu_est = gpu_weights + kv_gpu_gib
        ram_est = host_weights + ((kv_cache_gib or 0) - kv_gpu_gib)
        confidence = "heuristic" if layers else "file-size-only"
        return {
            "model_path": str(model), "model_size_bytes": size_bytes, "model_size_gib": round(total_gib, 2),
            "metadata": {"architecture": meta.get("architecture"), "layers": layers or None, "embedding_length": emb or None, "attention_heads": heads or None, "kv_heads": kv_heads or None, "head_dimension": head_dim or None, "expert_count": meta.get("expert_count")},
            "settings": {"context_size": context, "parallel": parallel, "gpu_layers": gpu_layers, "gpu_layer_ratio": round(gpu_ratio, 3), "load_mode": params.get("load_mode", "auto"), "lazy_mode": params.get("lazy_mode", True), "offload_kv_cache": params.get("offload_kv_cache", True)},
            "estimate": {"gpu_weights_gib": round(gpu_weights, 2), "gpu_kv_cache_gib": round(kv_gpu_gib, 2), "gpu_total_gib": round(gpu_est, 2), "host_weights_gib": round(host_weights, 2), "kv_cache_total_gib": round(kv_cache_gib, 2) if kv_cache_gib is not None else None, "host_total_gib": round(ram_est, 2), "gpu_fit_margin_gib": round(fit_margin, 2)},
            "confidence": confidence,
            "warnings": [
                "Estimate only: actual tensor placement, layer sizes, allocator overhead and Vulkan backend reservations vary by model and driver.",
                "mmap/lazy loading use the model file and operating-system page cache; SSD is not a separately addressable model-memory pool.",
                "Host RAM is managed by Windows. llama.cpp does not expose a strict RAM quota per model."
            ] + ([] if layers and kv_heads and head_dim else ["GGUF architecture metadata was incomplete, so KV-cache size could not be estimated."])
        }

    def _normalise(self, params: dict[str, Any]) -> dict[str, Any]:
        cpu_count = psutil.cpu_count(logical=True) or 8
        def integer(key: str, default: int, low: int, high: int) -> int:
            value = int(params.get(key, default))
            if not low <= value <= high:
                raise ValueError(f"{key} must be between {low} and {high}.")
            return value
        params["context_size"] = integer("context_size", 32768, 256, 2_000_000)
        params["parallel"] = integer("parallel", 1, 1, 64)
        params["threads"] = integer("threads", min(8, cpu_count), 1, cpu_count * 2)
        params["threads_batch"] = integer("threads_batch", params["threads"], 1, cpu_count * 2)
        params["batch_size"] = integer("batch_size", 512, 32, 65536)
        params["ubatch_size"] = integer("ubatch_size", 128, 32, 16384)
        if params["ubatch_size"] > params["batch_size"]:
            raise ValueError("ubatch_size cannot be larger than batch_size.")
        gpu_layers = params.get("gpu_layers", 0)
        if isinstance(gpu_layers, str) and gpu_layers.lower() in ("auto", "all"):
            params["gpu_layers"] = gpu_layers.lower()
        else:
            params["gpu_layers"] = integer("gpu_layers", 0, 0, 10000)
        if params.get("split_mode", "layer") not in ("none", "layer", "row", "tensor"):
            raise ValueError("split_mode must be none, layer, row, or tensor.")
        if params.get("load_mode", "auto") not in ("auto", "none", "mmap", "mlock", "mmap+mlock", "dio"):
            raise ValueError("Unsupported load_mode.")
        if params.get("flash_attention", "auto") not in ("auto", "on", "off"):
            raise ValueError("flash_attention must be auto, on, or off.")
        for key in ("cache_type_k", "cache_type_v"):
            if params.get(key, "f16") not in VALID_KV_TYPES:
                raise ValueError(f"Unsupported {key}.")
        lazy = params.get("lazy_mode", "on")
        if isinstance(lazy, bool):
            lazy = "on" if lazy else "off"
        if lazy not in ("auto", "on", "off"):
            raise ValueError("lazy_mode must be auto, on, or off.")
        params["lazy_mode"] = lazy
        params["fit_target_mib"] = integer("fit_target_mib", 1024, 0, 1048576)
        params["moe_cache_mib"] = integer("moe_cache_mib", 512, 0, 1048576)
        params["n_cpu_moe"] = integer("n_cpu_moe", 0, 0, 10000)
        params["n_cpu_ffn"] = integer("n_cpu_ffn", 0, 0, 10000)
        params["keep"] = integer("keep", 0, -1, 1000000)
        for key in ("moe_cache_cpu_share", "rope_scale", "rope_freq_base", "rope_freq_scale"):
            if params.get(key) not in (None, ""):
                value = float(params[key])
                if key == "moe_cache_cpu_share" and not 0 <= value <= 1:
                    raise ValueError("moe_cache_cpu_share must be between 0 and 1.")
                if key != "moe_cache_cpu_share" and value <= 0:
                    raise ValueError(f"{key} must be greater than zero.")
                params[key] = value
        if params.get("rope_scaling", "none") not in ("none", "linear", "yarn"):
            raise ValueError("rope_scaling must be none, linear, or yarn.")
        tensor_split = str(params.get("tensor_split", "")).strip()
        if tensor_split and not re.fullmatch(r"\d+(?:\.\d+)?(?:,\d+(?:\.\d+)?)*", tensor_split):
            raise ValueError("tensor_split must be comma-separated positive numbers.")
        params["tensor_split"] = tensor_split
        return params

    def build_args(self, model: Path, params: dict[str, Any], executable: str, port: int) -> list[str]:
        args = [executable, "--model", str(model), "--ctx-size", str(params["context_size"]), "--parallel", str(params["parallel"]),
                "--gpu-layers", str(params["gpu_layers"]), "--threads", str(params["threads"]), "--threads-batch", str(params["threads_batch"]),
                "--batch-size", str(params["batch_size"]), "--ubatch-size", str(params["ubatch_size"]),
                "--host", "127.0.0.1", "--port", str(port), "--api-key-file", str(KEY_FILE)]
        if params.get("device"):
            args += ["--device", str(params["device"])]
        args += ["--split-mode", params.get("split_mode", "layer")]
        if params.get("tensor_split"):
            args += ["--tensor-split", params["tensor_split"]]
        if int(params.get("main_gpu", 0)) > 0:
            args += ["--main-gpu", str(int(params["main_gpu"]))]
        args += ["--fit", "on" if params.get("fit", False) else "off"]
        if params.get("fit_target_mib", 1024):
            args += ["--fit-target", str(params["fit_target_mib"])]
        if params.get("cpu_moe"):
            args.append("--cpu-moe")
        elif params.get("n_cpu_moe", 0):
            args += ["--n-cpu-moe", str(params["n_cpu_moe"])]
        if params.get("n_cpu_ffn", 0):
            args += ["--n-cpu-ffn", str(params["n_cpu_ffn"])]
        if params.get("moe_cache_fit"):
            args.append("--moe-cache-fit")
        elif params.get("moe_cache_mib", 0):
            args += ["--moe-cache-mib", str(params["moe_cache_mib"])]
        if params.get("moe_cache_cpu_share") not in (None, "", 0, 0.0):
            args += ["--moe-cache-cpu-share", str(params["moe_cache_cpu_share"])]
        args += ["--load-mode", str(params.get("load_mode", "auto")), "--lazy-mode", params.get("lazy_mode", "on"), "--flash-attn", str(params.get("flash_attention", "auto"))]
        args += ["--cache-type-k", str(params.get("cache_type_k", "f16")), "--cache-type-v", str(params.get("cache_type_v", "f16"))]
        if not params.get("offload_kv_cache", True):
            args.append("--no-kv-offload")
        if params.get("rope_scaling", "none") != "none":
            args += ["--rope-scaling", params["rope_scaling"]]
        for key, flag in (("rope_scale", "--rope-scale"), ("rope_freq_base", "--rope-freq-base"), ("rope_freq_scale", "--rope-freq-scale")):
            if params.get(key) not in (None, ""):
                args += [flag, str(params[key])]
        args += ["--keep", str(params.get("keep", 0))]
        if params.get("context_shift", False):
            args.append("--context-shift")
        else:
            args.append("--no-context-shift")
        if params.get("warmup", False):
            args.append("--warmup")
        else:
            args.append("--no-warmup")
        if params.get("continuous_batching", True):
            args.append("--cont-batching")
        else:
            args.append("--no-cont-batching")
        if not params.get("op_offload", True):
            args.append("--no-op-offload")
        if params.get("metrics", False):
            args.append("--metrics")
        if params.get("slots_endpoint", True):
            args.append("--slots")
        loras = params.get("lora_adapters") or []
        if isinstance(loras, str):
            loras = [item.strip() for item in loras.splitlines() if item.strip()]
        for lora in loras:
            if str(lora).strip():
                args += ["--lora", str(Path(str(lora)).expanduser())]
        return args

    async def load(self, model_path: str, parameters: dict[str, Any] | None = None) -> dict[str, Any]:
        cfg = load_config()
        params = self._normalise({**cfg["runtime"], **(parameters or {})})
        model = Path(model_path).expanduser().resolve()
        if model.is_dir():
            rows = discover_models(str(model))
            if not rows:
                raise FileNotFoundError(f"No GGUF model found in {model}")
            model = Path(rows[0]["path"])
        if not model.is_file() or model.suffix.lower() != ".gguf":
            raise ValueError("The current llama.cpp runtime supports GGUF models.")
        if "-000" in model.name and "-00001-of-" not in model.name:
            raise ValueError("Choose the first shard (*-00001-of-*.gguf), not a later shard.")
        if params["gpu_layers"] not in ("auto", "all"):
            meta = read_gguf_metadata(str(model))
            layer_count = int(meta.get("block_count") or 0)
            if layer_count and params["gpu_layers"] > layer_count:
                raise ValueError(f"GPU layers exceed this model's {layer_count} transformer layers.")
        if (self.process and self.process.poll() is None) or self._managed_process():
            await self.unload()
        executable = self._executable(params.get("server_path"))
        port = int(params.get("port", 1235))
        args = self.build_args(model, params, executable, port)
        temp = (LOGS_DIR.parent / "tmp").resolve()
        temp.mkdir(parents=True, exist_ok=True)
        env = os.environ.copy()
        env["TEMP"] = str(temp)
        env["TMP"] = str(temp)
        self.log_path.parent.mkdir(parents=True, exist_ok=True)
        with self.log_path.open("a", encoding="utf-8", errors="replace") as log:
            log.write(f"\n[{time.strftime('%Y-%m-%d %H:%M:%S')}] Starting model: {model}\n")
            log.write("Runtime parameters: " + json.dumps({k: v for k, v in params.items() if k not in ("api_key", "extra_args")}, ensure_ascii=False) + "\n")
            log.flush()
            flags = subprocess.CREATE_NEW_PROCESS_GROUP if os.name == "nt" else 0
            self.process = subprocess.Popen(args, cwd=str(model.parent), env=env, stdout=log, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, creationflags=flags)
        self.started_at = time.time()
        self.model_path = str(model)
        self._write_pid_state(self.process.pid, str(model), port, args)
        base_url = f"http://127.0.0.1:{port}/v1"
        deadline = time.monotonic() + 180
        last_error = "model server is starting"
        async with httpx.AsyncClient(timeout=3.0) as client:
            while time.monotonic() < deadline:
                if self.process.poll() is not None:
                    self.pid_file.unlink(missing_ok=True)
                    raise RuntimeError(f"llama-server exited with code {self.process.returncode}; inspect {self.log_path}")
                try:
                    response = await client.get(f"http://127.0.0.1:{port}/health", headers={"Authorization": f"Bearer {runtime_key()}"})
                    if response.status_code < 500:
                        cfg["runtime"].update({**params, "engine": "llama.cpp", "base_url": base_url, "model_path": str(model), "server_path": executable, "port": port})
                        save_config(cfg)
                        cap = self.capabilities(force=True)
                        return {"status": "ready", "model_path": str(model), "base_url": base_url, "pid": self.process.pid, "parameters": params, "launch_args": [a if a != str(KEY_FILE) else "[API key file]" for a in args], "capabilities": cap}
                except Exception as exc:
                    last_error = str(exc)
                await asyncio.sleep(1.5)
        raise TimeoutError(f"Model server did not become ready: {last_error}. Inspect {self.log_path}")

    async def unload(self) -> dict[str, Any]:
        managed = self._managed_process()
        pid = self.process.pid if self.process else (managed.pid if managed else None)
        if self.process and self.process.poll() is None:
            self.process.terminate()
            try:
                await asyncio.to_thread(self.process.wait, 12)
            except subprocess.TimeoutExpired:
                self.process.kill()
                await asyncio.to_thread(self.process.wait, 5)
        elif managed:
            managed.terminate()
            try:
                await asyncio.to_thread(managed.wait, 12)
            except psutil.TimeoutExpired:
                managed.kill()
                await asyncio.to_thread(managed.wait, 5)
        self.process = None
        self.started_at = None
        self.model_path = None
        self.pid_file.unlink(missing_ok=True)
        return {"status": "stopped", "pid": pid}

    async def status(self) -> dict[str, Any]:
        cfg = load_config()
        rt = cfg["runtime"]
        managed = self._managed_process()
        running = managed is not None
        state = self._read_pid_state()
        health = "unknown"
        url = str(rt.get("base_url", "")).rstrip("/")
        if url:
            try:
                async with httpx.AsyncClient(timeout=1.5) as client:
                    response = await client.get(url.rsplit("/v1", 1)[0] + "/health", headers={"Authorization": f"Bearer {runtime_key()}"})
                    health = "ready" if response.status_code < 500 else "unavailable"
            except Exception:
                health = "unavailable" if running else "offline"
        started_at = self.started_at or state.get("started_at")
        process_data = None
        if managed:
            try:
                mi = managed.memory_info()
                process_data = {"rss_bytes": mi.rss, "vms_bytes": mi.vms, "cpu_percent": managed.cpu_percent(interval=0.05)}
            except (psutil.NoSuchProcess, psutil.AccessDenied):
                pass
        return {"running": running, "pid": managed.pid if managed else None, "model_path": self.model_path or state.get("model_path") or rt.get("model_path"), "base_url": rt.get("base_url"), "health": health, "uptime_seconds": int(time.time() - started_at) if started_at else 0, "process": process_data, "launch_args": state.get("launch_args", [])}

    def profiles_path(self) -> Path:
        return DATA_DIR / "runtime-profiles.json"

    def list_profiles(self) -> list[dict[str, Any]]:
        try:
            data = json.loads(self.profiles_path().read_text(encoding="utf-8"))
            return data if isinstance(data, list) else []
        except (OSError, json.JSONDecodeError):
            return []

    def save_profile(self, name: str, parameters: dict[str, Any]) -> dict[str, Any]:
        clean_name = name.strip()
        if not clean_name or len(clean_name) > 64:
            raise ValueError("Profile name must be 1–64 characters.")
        params = self._normalise({**load_config()["runtime"], **parameters})
        profiles = [item for item in self.list_profiles() if item.get("name", "").casefold() != clean_name.casefold()]
        profiles.append({"name": clean_name, "parameters": params, "updated_at": time.strftime("%Y-%m-%dT%H:%M:%S")})
        self.profiles_path().parent.mkdir(parents=True, exist_ok=True)
        temp = self.profiles_path().with_suffix(".tmp")
        temp.write_text(json.dumps(profiles, ensure_ascii=False, indent=2), encoding="utf-8")
        temp.replace(self.profiles_path())
        return {"status": "saved", "profiles": self.list_profiles()}

    def delete_profile(self, name: str) -> dict[str, Any]:
        profiles = [item for item in self.list_profiles() if item.get("name") != name]
        temp = self.profiles_path().with_suffix(".tmp")
        temp.write_text(json.dumps(profiles, ensure_ascii=False, indent=2), encoding="utf-8")
        temp.replace(self.profiles_path())
        return {"status": "deleted", "profiles": profiles}


runtime_manager = RuntimeManager()
