[CmdletBinding()]
param([string]$Python)

$ErrorActionPreference = 'Stop'
$ScriptRoot = $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($ScriptRoot)) {
    $ScriptRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
}
$Root = Split-Path -Parent $ScriptRoot
if ([string]::IsNullOrWhiteSpace($Python)) {
    $Python = Join-Path $Root '.venv\Scripts\python.exe'
}
Set-Location -LiteralPath $Root
$env:PYTHONUTF8 = '1'

if (-not (Test-Path -LiteralPath $Python)) {
    $PythonCommand = Get-Command python -ErrorAction SilentlyContinue
    if (-not $PythonCommand) { throw 'Python 3.11+ was not found. Create .venv or pass -Python.' }
    $Python = $PythonCommand.Source
}

function Invoke-Check([string]$Name, [scriptblock]$Action) {
    Write-Host "`n=== $Name ===" -ForegroundColor Cyan
    & $Action
    if ($LASTEXITCODE -ne 0) { throw "$Name failed with exit code $LASTEXITCODE." }
}

Invoke-Check 'Compile application' { & $Python -m compileall -q app }
Invoke-Check 'Unit and integration tests' { & $Python -m pytest -q }
Invoke-Check 'Render requirements and backlog' { & $Python tools/docs/render.py }
Invoke-Check 'Validate documentation graph and links' { & $Python tools/docs/validate_docs.py }
Invoke-Check 'Git whitespace check' { git diff --check }

Write-Host "`nLOCAL CI PASSED" -ForegroundColor Green
