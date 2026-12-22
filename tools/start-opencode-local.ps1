param(
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$OpenCodeArgs
)

$ErrorActionPreference = 'Stop'
$ProjectRoot = Split-Path -Parent $PSScriptRoot
$KeyFile = Join-Path $ProjectRoot 'data\runtime.key'

if (-not (Test-Path -LiteralPath $KeyFile -PathType Leaf)) {
    throw "Local API key file is missing: $KeyFile"
}

$Key = [System.IO.File]::ReadAllText($KeyFile).Trim()
if ([string]::IsNullOrWhiteSpace($Key)) {
    throw 'Local API key file is empty.'
}
if (-not (Get-Command opencode -ErrorAction SilentlyContinue)) {
    throw 'OpenCode CLI was not found on PATH.'
}

$PreviousKey = $env:MNA_LOCAL_API_KEY
try {
    $env:MNA_LOCAL_API_KEY = $Key
    Push-Location $ProjectRoot
    try {
        & opencode @OpenCodeArgs
        exit $LASTEXITCODE
    }
    finally {
        Pop-Location
    }
}
finally {
    if ($null -eq $PreviousKey) {
        Remove-Item Env:\MNA_LOCAL_API_KEY -ErrorAction SilentlyContinue
    }
    else {
        $env:MNA_LOCAL_API_KEY = $PreviousKey
    }
    $Key = $null
}
