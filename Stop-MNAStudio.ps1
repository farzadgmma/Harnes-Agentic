[CmdletBinding()]
param([int]$Port = 1234)

$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
$Data = Join-Path $Root 'data'
$ExpectedPython = Join-Path $Root '.venv\Scripts\python.exe'
$PidFile = Join-Path $Data 'web.pid'
$ControlKeyFile = Join-Path $Data 'control.key'
$ExpectedArgs = 'uvicorn app.main:app'

$listener = Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $listener) {
    if (Test-Path $PidFile) { Remove-Item $PidFile -Force -ErrorAction SilentlyContinue }
    Write-Host "MNA Studio is not listening on port $Port."
    exit 0
}

$owner = Get-CimInstance Win32_Process -Filter "ProcessId=$($listener.OwningProcess)" -ErrorAction SilentlyContinue
if (-not $owner -or $owner.CommandLine -notlike "*$ExpectedArgs*" -or $owner.CommandLine -notmatch "--port\s+$Port") {
    throw "Port $Port is owned by a process that does not match MNA Studio. Refusing to stop it."
}

$belongsToProject = ($owner.ExecutablePath -eq $ExpectedPython)
$cursor = $owner
for ($depth = 0; $depth -lt 5 -and -not $belongsToProject; $depth++) {
    $parentId = [int]$cursor.ParentProcessId
    if (-not $parentId) { break }
    $cursor = Get-CimInstance Win32_Process -Filter "ProcessId=$parentId" -ErrorAction SilentlyContinue
    if (-not $cursor) { break }
    $belongsToProject = ($cursor.ExecutablePath -eq $ExpectedPython) -and
        ($cursor.CommandLine -like "*$ExpectedArgs*") -and
        ($cursor.CommandLine -match "--port\s+$Port")
}
if (-not $belongsToProject) {
    throw "The listener is not attached to this repository's Python environment. Refusing to stop PID $($owner.ProcessId)."
}

if (-not (Test-Path -LiteralPath $ControlKeyFile)) {
    throw "The running build has no authenticated shutdown control. No process was stopped; do not use recursive taskkill."
}
$ControlKey = [System.IO.File]::ReadAllText($ControlKeyFile).Trim()
if ([string]::IsNullOrWhiteSpace($ControlKey)) { throw 'The local shutdown credential is empty. Refusing to stop the process.' }

$runtimePort = 0
$configPath = Join-Path $Data 'config.json'
if (Test-Path $configPath) {
    try { $runtimePort = [int]((Get-Content -Raw $configPath | ConvertFrom-Json).runtime.port) } catch { $runtimePort = 0 }
}
$modelBefore = if ($runtimePort -gt 0) { Get-NetTCPConnection -LocalPort $runtimePort -State Listen -ErrorAction SilentlyContinue | Select-Object -First 1 } else { $null }
$modelPidBefore = if ($modelBefore) { [int]$modelBefore.OwningProcess } else { 0 }

$headers = @{ 'X-MNA-Control-Key' = $ControlKey }
try {
    $reply = Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:$Port/api/v1/system/shutdown" -Headers $headers -TimeoutSec 12
    if ($reply.status -ne 'shutting_down' -or $reply.model_runtime -ne 'left_running') {
        throw 'The application did not confirm a model-preserving shutdown.'
    }
} catch {
    $requestError = $_.Exception.Message
}

for ($i = 0; $i -lt 40; $i++) {
    Start-Sleep -Milliseconds 250
    $stillListening = Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue
    if (-not $stillListening) { break }
}
if ($stillListening) {
    throw "Graceful shutdown was not confirmed on port $Port. No force-kill fallback was used. $requestError"
}

if ($modelPidBefore -gt 0) {
    $modelAfter = Get-NetTCPConnection -LocalPort $runtimePort -State Listen -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $modelAfter -or [int]$modelAfter.OwningProcess -ne $modelPidBefore) {
        throw "Control plane stopped, but the inference listener on port $runtimePort changed unexpectedly. Check the model runtime immediately."
    }
}

if (Test-Path $PidFile) { Remove-Item $PidFile -Force -ErrorAction SilentlyContinue }
Write-Host "MNA Studio control plane stopped safely on port $Port. No recursive process-tree termination was used."
if ($modelPidBefore -gt 0) { Write-Host "Inference runtime on port $runtimePort remains active (PID $modelPidBefore)." }
