$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$env:MNA_DATA_DIR = Join-Path $root "data"
$env:MNA_RUNTIME_BASE_URL = "http://127.0.0.1:1235/v1"
$env:MNA_RUNTIME_KEY_FILE = Join-Path $root "data\runtime.key"
$env:MNA_CORE_LISTEN = "127.0.0.1:1240"
$env:RUST_LOG = "mna_core=info,tower_http=info"
$env:TEMP = Join-Path $root "data\tmp"
$env:TMP = $env:TEMP
New-Item -ItemType Directory -Force -Path $env:MNA_DATA_DIR,$env:TEMP | Out-Null
$manifest = Join-Path $root "native\mna-core\Cargo.toml"
Write-Host "Starting MNA Rust Core on $env:MNA_CORE_LISTEN"
Write-Host "SQLite: $(Join-Path $env:MNA_DATA_DIR 'studio-rust.sqlite3')"
cargo run --manifest-path $manifest
