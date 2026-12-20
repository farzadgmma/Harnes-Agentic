$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
$PidFile = Join-Path $Root 'data\web.pid'
if (-not (Test-Path $PidFile)) { Write-Host 'No MNA Studio PID file found.'; exit 0 }
$id = [int](Get-Content $PidFile -Raw)
$p = Get-Process -Id $id -ErrorAction SilentlyContinue
if ($p -and $p.ProcessName -match 'python') { Stop-Process -Id $id -Force; Write-Host "Stopped MNA Studio web process $id." }
else { Write-Host 'MNA Studio process is not running.' }
Remove-Item $PidFile -Force -ErrorAction SilentlyContinue
