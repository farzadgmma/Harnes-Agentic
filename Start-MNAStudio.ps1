[CmdletBinding()]
param([switch]$NoBrowser, [int]$Port = 1234)
$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $Root
$Data = Join-Path $Root 'data'
$VenvPython = Join-Path $Root '.venv\Scripts\python.exe'
$env:MNA_DATA_DIR = $Data
$env:MNA_PORT = "$Port"
$env:TEMP = Join-Path $Data 'tmp'
$env:TMP = $env:TEMP
$env:PIP_CACHE_DIR = Join-Path $Data 'cache\pip'
$env:npm_config_cache = Join-Path $Data 'cache\npm'
$env:npm_config_loglevel = 'silent'
$env:PLAYWRIGHT_BROWSERS_PATH = Join-Path $Data 'cache\playwright'
$env:PYTHONDONTWRITEBYTECODE = '1'
New-Item -ItemType Directory -Force -Path $env:TEMP, $env:PIP_CACHE_DIR, (Join-Path $Data 'logs'), $env:npm_config_cache, $env:PLAYWRIGHT_BROWSERS_PATH | Out-Null
$NativeRuntime = Join-Path $Root 'native\runtime-service\target\release\mna-runtime-service.exe'
if (Test-Path -LiteralPath $NativeRuntime) {
  $env:MNA_DATA_DIR = $Data
  $NativeListener = Get-NetTCPConnection -LocalPort 1237 -State Listen -ErrorAction SilentlyContinue | Select-Object -First 1
  if (-not $NativeListener) {
    $NativeOut = Join-Path $Data 'logs\native-runtime-service.log'
    $NativeErr = Join-Path $Data 'logs\native-runtime-service-error.log'
    $NativeProc = Start-Process -FilePath $NativeRuntime -WorkingDirectory (Split-Path -Parent $NativeRuntime) -WindowStyle Hidden -PassThru -RedirectStandardOutput $NativeOut -RedirectStandardError $NativeErr
    Set-Content -Path (Join-Path $Data 'native-runtime-service.pid') -Value $NativeProc.Id -Encoding ascii
  }
}
$listener = Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue | Select-Object -First 1
if ($listener) {
  $owner = Get-CimInstance Win32_Process -Filter "ProcessId=$($listener.OwningProcess)" -ErrorAction SilentlyContinue
  throw "Port $Port is already in use by PID $($listener.OwningProcess) ($($owner.Name)). MNA Studio will not kill an unknown process."
}
if (-not (Test-Path $VenvPython)) {
  if (Get-Command py -ErrorAction SilentlyContinue) { & py -3 -m venv (Join-Path $Root '.venv') }
  elseif (Get-Command python -ErrorAction SilentlyContinue) { & python -m venv (Join-Path $Root '.venv') }
  else { throw 'Python 3.11+ is required. Install Python and rerun this script.' }
  if ($LASTEXITCODE -ne 0) { throw 'Failed to create project virtual environment.' }
}
& $VenvPython -m pip install --disable-pip-version-check --cache-dir $env:PIP_CACHE_DIR -r (Join-Path $Root 'requirements.txt')
if ($LASTEXITCODE -ne 0) { throw 'Dependency installation failed.' }
$Log = Join-Path $Data 'logs\web-app.log'
$ErrorLog = Join-Path $Data 'logs\web-app-error.log'
$Args = @('-m','uvicorn','app.main:app','--host','127.0.0.1','--port',"$Port",'--log-level','info')
$proc = Start-Process -FilePath $VenvPython -ArgumentList $Args -WorkingDirectory $Root -WindowStyle Hidden -PassThru -RedirectStandardOutput $Log -RedirectStandardError $ErrorLog
Set-Content -Path (Join-Path $Data 'web.pid') -Value $proc.Id -Encoding ascii
$Url = "http://127.0.0.1:$Port/"
$ready = $false
for ($i=0; $i -lt 35; $i++) {
  Start-Sleep -Milliseconds 500
  try { Invoke-WebRequest -Uri $Url -TimeoutSec 2 | Out-Null; $ready = $true; break } catch {}
  if ($proc.HasExited) { break }
}
if (-not $ready) { throw "MNA Studio failed to start. Inspect $Log and $ErrorLog" }
Write-Host "MNA Studio is running: $Url" -ForegroundColor Green
Write-Host "Company: شرکت مبتکران نیک افزار | PID: $($proc.Id) | Logs: $Log"
if (-not $NoBrowser) { Start-Process $Url }
