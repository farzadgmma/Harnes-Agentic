[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$Exe = Join-Path $Root 'native\target\release\mna-core.exe'
$Port = 1241
$Base = "http://127.0.0.1:$Port"
$RunId = [guid]::NewGuid().ToString('N')
$DataDir = Join-Path $Root "data\qa-rust-core-$RunId"
$Stdout = Join-Path $DataDir 'stdout.log'
$Stderr = Join-Path $DataDir 'stderr.log'
$Names = @(
    'MNA_DATA_DIR','MNA_RUNTIME_BASE_URL','MNA_RUNTIME_KEY_FILE','MNA_CORE_LISTEN','RUST_LOG',
    'MNA_CORE_TOKEN','MNA_WORKER_ENABLED','MNA_ALLOWED_ORIGINS','MNA_MODEL_ID','MNA_PROJECT_ROOT'
)
$Prior = @{}
foreach ($name in $Names) { $Prior[$name] = [Environment]::GetEnvironmentVariable($name,'Process') }
$Process = $null
$Headers = @{}

function Assert([bool]$Condition,[string]$Message) {
    if (-not $Condition) { throw "ASSERTION FAILED: $Message" }
}
function PostJson([string]$Url,[object]$Body) {
    Invoke-RestMethod -Method Post -Uri $Url -Headers $Headers -ContentType 'application/json' -Body ($Body | ConvertTo-Json -Depth 12 -Compress) -TimeoutSec 300
}
function GetJson([string]$Url) {
    Invoke-RestMethod -Method Get -Uri $Url -Headers $Headers -TimeoutSec 15
}
function Get-StatusCode($ErrorRecord) {
    if ($ErrorRecord.Exception.Response) { return [int]$ErrorRecord.Exception.Response.StatusCode }
    return 0
}

try {
    if (-not (Test-Path -LiteralPath $Exe -PathType Leaf)) { throw "Release Core binary not found: $Exe" }
    if (Get-NetTCPConnection -State Listen -LocalPort $Port -ErrorAction SilentlyContinue) { throw "QA port $Port is already occupied." }
    New-Item -ItemType Directory -Force -Path $DataDir | Out-Null

    $env:MNA_DATA_DIR = $DataDir
    $env:MNA_RUNTIME_BASE_URL = 'http://127.0.0.1:1235/v1'
    $env:MNA_RUNTIME_KEY_FILE = Join-Path $Root 'data\runtime.key'
    $env:MNA_CORE_LISTEN = "127.0.0.1:$Port"
    $env:MNA_WORKER_ENABLED = '0'
    $env:RUST_LOG = 'mna_core=info,tower_http=warn'

    $Process = Start-Process -FilePath $Exe -WorkingDirectory $Root -PassThru -WindowStyle Hidden -RedirectStandardOutput $Stdout -RedirectStandardError $Stderr
    $Ready = $false
    for ($i=0; $i -lt 50; $i++) {
        try {
            $health = Invoke-RestMethod -Uri "$Base/health" -TimeoutSec 2
            if ($health.service -eq 'mna-core') { $Ready = $true; break }
        } catch { Start-Sleep -Milliseconds 300 }
    }
    Assert $Ready 'Rust Core did not become healthy on QA port.'

    $TokenPath = Join-Path $DataDir 'control.token'
    Assert (Test-Path -LiteralPath $TokenPath -PathType Leaf) 'Control token file was not created in the data directory.'
    $Token = (Get-Content -Raw -LiteralPath $TokenPath).Trim()
    Assert ($Token.Length -ge 16) 'Control token is unexpectedly short.'
    $Headers = @{ Authorization = "Bearer $Token" }

    $Unauthorized = $false
    try {
        Invoke-RestMethod -Uri "$Base/api/v1/sessions" -TimeoutSec 5 | Out-Null
    } catch {
        if ((Get-StatusCode $_) -eq 401) { $Unauthorized = $true } else { throw }
    }
    Assert $Unauthorized 'Protected API accepted a request without a control token.'

    $session = PostJson "$Base/api/v1/sessions" @{ title='Rust Core E2E audit' }
    Assert (-not [string]::IsNullOrWhiteSpace($session.id)) 'Session creation did not return an id.'

    $job = PostJson "$Base/api/v1/jobs" @{ session_id=$session.id; name='E2E durable job'; input=@{ check='persist' } }
    $jobRun = PostJson "$Base/api/v1/jobs/$($job.id)/transition" @{ to='running'; expected_version=1 }
    Assert ($jobRun.status -eq 'running' -and $jobRun.version -eq 2) 'Job transition/version check failed.'

    $approval = PostJson "$Base/api/v1/approvals" @{
        session_id=$session.id; job_id=$job.id; server_name='e2e-server'; tool_name='read_file'
        arguments=@{ path='src/main.rs' }; schema_hash='e2e-schema-v1'; workspace_scope=$Root; ttl_seconds=300
    }
    $decision = PostJson "$Base/api/v1/approvals/$($approval.id)/decision" @{
        decision='approved'; arguments_hash=$approval.arguments_hash; actor='e2e-test'
    }
    Assert ($decision.status -eq 'approved') 'Approval decision did not persist as approved.'

    $ReplayDenied = $false
    try {
        PostJson "$Base/api/v1/approvals/$($approval.id)/decision" @{
            decision='approved'; arguments_hash=$approval.arguments_hash; actor='e2e-replay'
        } | Out-Null
    } catch {
        if ((Get-StatusCode $_) -eq 409) { $ReplayDenied = $true } else { throw }
    }
    Assert $ReplayDenied 'Approval replay was not rejected with HTTP 409.'

    $chat = PostJson "$Base/api/v1/sessions/$($session.id)/chat" @{
        message='Return exactly this marker and nothing else: MNA-RUST-AUDIT-OK'; effort='off'
    }
    Assert (-not [string]::IsNullOrWhiteSpace($chat.message)) 'Chat response was empty.'
    $events = @(GetJson "$Base/api/v1/sessions/$($session.id)/events?after_seq=0&limit=100")
    Assert ($events.Count -ge 8) "Expected durable event sequence, received $($events.Count)."

    $Process.Kill()
    [void]$Process.WaitForExit(10000)
    $Process = $null
    $Process = Start-Process -FilePath $Exe -WorkingDirectory $Root -PassThru -WindowStyle Hidden -RedirectStandardOutput $Stdout -RedirectStandardError $Stderr
    $Ready = $false
    for ($i=0; $i -lt 50; $i++) {
        try {
            $health = Invoke-RestMethod -Uri "$Base/health" -TimeoutSec 2
            if ($health.service -eq 'mna-core') { $Ready = $true; break }
        } catch { Start-Sleep -Milliseconds 300 }
    }
    Assert $Ready 'Rust Core did not recover after restart.'
    $db = GetJson "$Base/api/v1/system/database"
    Assert ($db.counts.sessions -eq 1) 'Session was not durable across restart.'
    Assert ($db.counts.jobs -eq 1) 'Job was not durable across restart.'
    Assert ($db.counts.approvals -eq 1) 'Approval was not durable across restart.'
    Assert ($db.counts.events -ge 8) 'Event stream was not durable across restart.'

    Write-Output "E2E_PASSED session=$($session.id) job=$($job.id) approval=$($approval.id) events=$($db.counts.events) model=$($chat.model) finish=$($chat.finish_reason)"
}
finally {
    if ($Process) {
        try { $Process.Refresh(); if (-not $Process.HasExited) { $Process.Kill(); [void]$Process.WaitForExit(10000) } } catch {}
    }
    foreach ($name in $Names) {
        [Environment]::SetEnvironmentVariable($name,$Prior[$name],'Process')
    }
    if (Test-Path -LiteralPath $DataDir) { Remove-Item -LiteralPath $DataDir -Recurse -Force -ErrorAction SilentlyContinue }
}
