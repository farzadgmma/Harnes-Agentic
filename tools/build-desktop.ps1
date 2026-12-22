[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $Root

$CargoBin = Join-Path $env:CARGO_HOME 'bin'
if (Test-Path -LiteralPath $CargoBin) {
    $env:Path = "$CargoBin;$env:Path"
}
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'Cargo was not found. Install Rust and ensure cargo is on PATH.'
}

Write-Host 'Building Rust Core (release)...' -ForegroundColor Cyan
cargo build --manifest-path (Join-Path $Root 'native\Cargo.toml') --package mna-core --release
if ($LASTEXITCODE -ne 0) { throw "Rust Core build failed ($LASTEXITCODE)." }

Push-Location (Join-Path $Root 'desktop')
try {
    Write-Host 'Building Tauri desktop shell...' -ForegroundColor Cyan
    npm run tauri -- build --no-bundle
    if ($LASTEXITCODE -ne 0) { throw "Tauri build failed ($LASTEXITCODE)." }
}
finally {
    Pop-Location
}
Write-Host 'Desktop build passed. This no-bundle developer build is not an installer.' -ForegroundColor Green