use axum::{Json, Router, extract::Query, routing::get};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    path::Path,
    sync::OnceLock,
    time::{Duration, Instant},
};
use sysinfo::{CpuRefreshKind, DiskKind, Disks, MemoryRefreshKind, System};
use tokio::{process::Command, sync::Mutex, time::timeout};

const DEFAULT_PORT: u16 = 1237;

#[derive(Debug, Deserialize)]
struct HardwareQuery {
    model_path: Option<String>,
    runtime_port: Option<u16>,
}

fn parse_mib(value: &str) -> Option<u64> {
    value.split_whitespace().next()?.parse::<u64>().ok()
}

fn parse_backend_devices(text: &str) -> Vec<Value> {
    let mut devices = Vec::new();
    for line in text.lines() {
        let Some((id_part, rest)) = line.trim().split_once(':') else {
            continue;
        };
        let id = id_part.trim();
        let Some(open) = rest.rfind('(') else {
            continue;
        };
        let name = rest[..open].trim();
        let fields = rest[open + 1..]
            .trim_end_matches(')')
            .split(',')
            .collect::<Vec<_>>();
        if fields.len() < 2 {
            continue;
        }
        let total = fields[0].trim().strip_suffix("MiB").and_then(parse_mib);
        let free = fields[1]
            .trim()
            .strip_suffix("free")
            .and_then(|s| s.trim().strip_suffix("MiB"))
            .and_then(parse_mib);
        let (Some(total_mib), Some(free_mib)) = (total, free) else {
            continue;
        };
        if total_mib == 0 || free_mib > total_mib {
            continue;
        }
        let backend = id.trim_end_matches(|c: char| c.is_ascii_digit());
        let used_mib = total_mib - free_mib;
        devices.push(json!({
            "id": id, "backend": backend, "name": name,
            "memory_total_mib": total_mib, "memory_free_mib": free_mib,
            "memory_used_mib": used_mib,
            "memory_used_percent": ((used_mib as f64 / total_mib as f64) * 100.0).round(),
            "memory_total_bytes": total_mib * 1024 * 1024,
            "memory_free_bytes": free_mib * 1024 * 1024,
            "source": "llama.cpp --list-devices"
        }));
    }
    devices
}

fn disk_kind(kind: DiskKind) -> &'static str {
    match kind {
        DiskKind::SSD => "SSD",
        DiskKind::HDD => "HDD",
        DiskKind::Unknown(_) => "Unknown",
    }
}

fn configured_llama_server() -> Option<String> {
    let data_dir = std::env::var("MNA_DATA_DIR").ok()?;
    let config_path = Path::new(&data_dir).join("config.json");
    let contents = std::fs::read_to_string(config_path).ok()?;
    let config: Value = serde_json::from_str(&contents).ok()?;
    config
        .pointer("/runtime/server_path")?
        .as_str()
        .map(str::to_string)
}

type GpuCacheEntry = Option<(Instant, String, Vec<Value>, Option<String>)>;
static GPU_CACHE: OnceLock<Mutex<GpuCacheEntry>> = OnceLock::new();

async fn backend_devices() -> (Vec<Value>, Option<String>) {
    let Some(executable) = configured_llama_server() else {
        return (
            Vec::new(),
            Some("Configured llama-server path is unavailable".into()),
        );
    };
    let cache = GPU_CACHE.get_or_init(|| Mutex::new(None));
    let mut cached = cache.lock().await;
    if let Some((created, path, devices, error)) = cached.as_ref()
        && path == &executable
        && created.elapsed() < Duration::from_secs(60)
    {
        return (devices.clone(), error.clone());
    }
    let result = async {
        let path = Path::new(&executable);
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if !name.starts_with("llama-server") || !path.is_file() {
            return (
                Vec::new(),
                Some("Configured executable is not an existing llama-server binary".into()),
            );
        }
        let child = Command::new(path)
            .arg("--list-devices")
            .kill_on_drop(true)
            .output();
        match timeout(Duration::from_secs(8), child).await {
            Ok(Ok(output)) => {
                let text = format!(
                    "{}\n{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
                let devices = parse_backend_devices(&text);
                (
                    devices,
                    if output.status.success() {
                        None
                    } else {
                        Some("llama.cpp device query returned a non-zero exit code".into())
                    },
                )
            }
            Ok(Err(_)) => (
                Vec::new(),
                Some("Failed to execute llama-server device discovery".into()),
            ),
            Err(_) => (
                Vec::new(),
                Some("llama.cpp device discovery timed out after 8 seconds".into()),
            ),
        }
    }
    .await;
    *cached = Some((
        Instant::now(),
        executable,
        result.0.clone(),
        result.1.clone(),
    ));
    result
}

async fn windows_gpu_telemetry(runtime_port: u16) -> Option<Value> {
    let script = format!(
        r#"
$ErrorActionPreference = 'Stop'
$port = {port}
$listener = Get-NetTCPConnection -State Listen -LocalPort $port -ErrorAction SilentlyContinue | Select-Object -First 1
$modelPid = if ($listener) {{ [int]$listener.OwningProcess }} else {{ 0 }}
$adapters = @((Get-Counter '\GPU Adapter Memory(*)\Dedicated Usage' -ErrorAction Stop).CounterSamples | ForEach-Object {{
    [pscustomobject]@{{ instance = $_.InstanceName; used_bytes = [int64]$_.CookedValue }}
}})
$modelProcess = @()
if ($modelPid -gt 0) {{
    $modelProcess = @((Get-Counter '\GPU Process Memory(*)\Dedicated Usage' -ErrorAction Stop).CounterSamples |
        Where-Object {{ $_.InstanceName -match ('pid_' + $modelPid + '_') }} |
        ForEach-Object {{ [pscustomobject]@{{ instance = $_.InstanceName; used_bytes = [int64]$_.CookedValue }} }})
}}
[pscustomobject]@{{ model_pid = $modelPid; adapters = $adapters; model_process = $modelProcess }} |
    ConvertTo-Json -Depth 4 -Compress
"#,
        port = runtime_port
    );

    let child = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .kill_on_drop(true)
        .output();
    match timeout(Duration::from_secs(5), child).await {
        Ok(Ok(output)) if output.status.success() => serde_json::from_slice(&output.stdout).ok(),
        _ => None,
    }
}

fn apply_windows_gpu_telemetry(devices: &mut [Value], telemetry: &Value) {
    let adapters = telemetry
        .get("adapters")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let active_adapters = adapters
        .iter()
        .filter(|row| row.get("used_bytes").and_then(Value::as_u64).unwrap_or(0) > 1024 * 1024)
        .collect::<Vec<_>>();
    if devices.len() == 1 && active_adapters.len() == 1 {
        let used_bytes = active_adapters[0]
            .get("used_bytes")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let total_bytes = devices[0]
            .get("memory_total_bytes")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        if total_bytes > 0 {
            let used_mib =
                ((used_bytes + 524_288) / (1024 * 1024)).min(total_bytes / (1024 * 1024));
            let total_mib = total_bytes / (1024 * 1024);
            let free_mib = total_mib.saturating_sub(used_mib);
            let backend_free = devices[0]
                .get("memory_free_mib")
                .cloned()
                .unwrap_or(Value::Null);
            devices[0]["backend_reported_free_mib"] = backend_free;
            devices[0]["memory_used_mib"] = json!(used_mib);
            devices[0]["memory_free_mib"] = json!(free_mib);
            devices[0]["system_dedicated_used_mib"] = json!(used_mib);
            devices[0]["memory_used_percent"] =
                json!(((used_mib as f64 / total_mib as f64) * 100.0).round());
            devices[0]["memory_free_source"] =
                json!("Windows GPU Adapter Memory performance counter");
        }
    }

    let model_rows = telemetry
        .get("model_process")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let process_used_bytes: u64 = model_rows
        .iter()
        .map(|row| row.get("used_bytes").and_then(Value::as_u64).unwrap_or(0))
        .sum();
    if process_used_bytes > 0 {
        let qwen_mib = (process_used_bytes + 524_288) / (1024 * 1024);
        for device in devices.iter_mut() {
            device["qwen_dedicated_used_mib"] = json!(qwen_mib);
            device["qwen_pid"] = telemetry.get("model_pid").cloned().unwrap_or(Value::Null);
        }
    }
}

fn host_inventory(model_path: Option<&str>) -> Value {
    let mut system = System::new().expect("initialize sysinfo system inventory");
    system.refresh_cpu_specifics(CpuRefreshKind::everything());
    system.refresh_memory_specifics(MemoryRefreshKind::everything());
    let cpu_name = system
        .cpus()
        .first()
        .map(|cpu| cpu.brand().trim().to_string())
        .filter(|s| !s.is_empty());
    let logical = system.cpus().len();
    let physical = System::physical_core_count().unwrap_or(logical);
    let total_ram = system.total_memory();
    let available_ram = system.available_memory();
    let mut disk_rows = Vec::new();
    let mut matching_model_disk: Option<Value> = None;
    let model = model_path.map(|p| p.to_ascii_lowercase());
    let mut best_mount_len = 0usize;

    if let Ok(disks) = Disks::new_with_refreshed_list() {
        for disk in &disks {
            let mount = disk.mount_point().to_string_lossy().to_string();
            let row = json!({
                "mount": mount,
                "device": disk.name().to_string_lossy().to_string(),
                "kind": disk_kind(disk.kind()),
                "total_bytes": disk.total_space(),
                "free_bytes": disk.available_space(),
                "used_percent": if disk.total_space() > 0 {
                    (((disk.total_space() - disk.available_space()) as f64 / disk.total_space() as f64) * 100.0).round()
                } else { 0.0 }
            });
            if let Some(model) = model.as_ref() {
                let mount_normalized = mount.replace('/', "\\").to_ascii_lowercase();
                if model.starts_with(&mount_normalized) && mount_normalized.len() >= best_mount_len
                {
                    best_mount_len = mount_normalized.len();
                    matching_model_disk = Some(row.clone());
                }
            }
            disk_rows.push(row);
        }
    }

    json!({
        "cpu": {"name": cpu_name, "physical_cores": physical, "logical_threads": logical, "usage_percent": system.global_cpu_usage()},
        "ram": {
            "total_bytes": total_ram,
            "available_bytes": available_ram,
            "used_percent": if total_ram > 0 { (((total_ram - available_ram) as f64 / total_ram as f64) * 100.0).round() } else { 0.0 }
        },
        "swap": {"total_bytes": system.total_swap(), "used_bytes": system.used_swap()},
        "disks": disk_rows,
        "model_disk": matching_model_disk
    })
}

async fn health() -> Json<Value> {
    Json(json!({"status":"ok","service":"mna-runtime-service","version":"0.1.0"}))
}

async fn hardware(Query(query): Query<HardwareQuery>) -> Json<Value> {
    let host = host_inventory(query.model_path.as_deref());
    let (mut devices, backend_error) = backend_devices().await;
    let runtime_port = query.runtime_port.unwrap_or(1235);
    let windows_gpu = windows_gpu_telemetry(runtime_port).await;
    if let Some(telemetry) = windows_gpu.as_ref() {
        apply_windows_gpu_telemetry(&mut devices, telemetry);
    }
    Json(json!({
        "status": "ok",
        "source": if windows_gpu.is_some() { "rust-sysinfo+llama.cpp+Windows-GPU-counters" } else { "rust-sysinfo+llama.cpp" },
        "host": host,
        "gpu_devices": devices,
        "gpu_memory_telemetry": windows_gpu,
        "gpu_discovery_error": backend_error,
        "limitations": [
            "GPU VRAM comes from the selected llama.cpp backend; WMI AdapterRAM is not used.",
            "CPU MoE and mmap residency are settings/observations, not exact tensor-placement percentages.",
            "SSD is file-backed storage and OS page cache, not a dedicated model-memory pool."
        ]
    }))
}

#[tokio::main]
async fn main() {
    let port = std::env::var("MNA_RUNTIME_SERVICE_PORT")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(DEFAULT_PORT);
    let app = Router::new()
        .route("/health", get(health))
        .route("/hardware", get(hardware));
    let address = format!("127.0.0.1:{port}");
    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .expect("bind loopback runtime service");
    println!("MNA runtime hardware service listening on http://{address}");
    axum::serve(listener, app)
        .await
        .expect("serve runtime hardware API");
}

#[cfg(test)]
mod tests {
    use super::parse_backend_devices;

    #[test]
    fn parses_vulkan_vram_from_llama_backend() {
        let rows = parse_backend_devices(
            "Available devices:\n  Vulkan0: Radeon RX 580 Series (8192 MiB, 6007 MiB free)\n",
        );
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["id"], "Vulkan0");
        assert_eq!(rows[0]["backend"], "Vulkan");
        assert_eq!(rows[0]["memory_total_mib"], 8192);
        assert_eq!(rows[0]["memory_free_mib"], 6007);
        assert_eq!(rows[0]["memory_used_mib"], 2185);
    }

    #[test]
    fn ignores_invalid_device_rows() {
        let rows = parse_backend_devices(
            "CPU: Generic CPU\nVulkan0: GPU (0 MiB, 0 MiB free)\nBad: GPU (1 MiB, 3 MiB free)\n",
        );
        assert!(rows.is_empty());
    }
}
