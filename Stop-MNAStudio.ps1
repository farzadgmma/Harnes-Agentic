[CmdletBinding()]
param([int]$Port = 1234)
$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
$ExpectedPython = Join-Path $Root '.venv\Scripts\python.exe'
$PidFile = Join-Path $Root 'data\web.pid'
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

$parent = Get-CimInstance Win32_Process -Filter "ProcessId=$($owner.ParentProcessId)" -ErrorAction SilentlyContinue
$parentIsProjectLauncher = $parent -and
    ($parent.ExecutablePath -eq $ExpectedPython) -and
    ($parent.CommandLine -like "*$ExpectedArgs*") -and
    ($parent.CommandLine -match "--port\s+$Port")

if ($parentIsProjectLauncher) {
    $targetPid = [int]$parent.ProcessId
    Write-Host "Stopping verified MNA Studio process tree rooted at PID $targetPid (listener PID $($owner.ProcessId))."
    & "$env:SystemRoot\System32\taskkill.exe" /PID $targetPid /T /F | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "Unable to stop verified MNA Studio process tree (PID $targetPid)." }
} else {
    $ownerUsesProjectPython = $owner.ExecutablePath -eq $ExpectedPython
    if (-not $ownerUsesProjectPython) {
        throw "The listener is not attached to the expected project Python launcher. Refusing to stop PID $($owner.ProcessId)."
    }
    Write-Host "Stopping verified MNA Studio listener PID $($owner.ProcessId)."
    Stop-Process -Id $owner.ProcessId -Force
}

Start-Sleep -Milliseconds 700
$stillListening = Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue
if ($stillListening) { throw "MNA Studio port $Port is still occupied." }
if (Test-Path $PidFile) { Remove-Item $PidFile -Force -ErrorAction SilentlyContinue }
Write-Host "MNA Studio stopped. Model runtime ports were not touched."
