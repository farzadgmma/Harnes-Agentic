[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$Python = Join-Path $Root '.venv\Scripts\python.exe'
if (-not (Test-Path -LiteralPath $Python -PathType Leaf)) {
    $Python = (Get-Command python.exe -ErrorAction Stop).Source
}

$TempBase = 'C:\Users\PC HOSSEINI\AppData\Local\Temp\opencode'
$TempRoot = Join-Path $TempBase ('mna-doc-render-check-' + [guid]::NewGuid().ToString('N'))
$Inputs = @('render.py','data_reqs.py','data_tasks.py','data_evidence.py')
$Generated = @(
    'docs/requirements/REQUIREMENTS.md',
    'docs/delivery/BACKLOG.md',
    'docs/delivery/backlog.csv',
    'docs/delivery/MILESTONES.md',
    'docs/delivery/EVIDENCE-MATRIX.md',
    'docs/delivery/evidence-matrix.csv'
)

try {
    $TempDocs = Join-Path $TempRoot 'tools\docs'
    New-Item -ItemType Directory -Force -Path $TempDocs | Out-Null
    foreach ($Name in $Inputs) {
        Copy-Item -LiteralPath (Join-Path $Root "tools\docs\$Name") -Destination $TempDocs
    }

    Push-Location -LiteralPath $TempDocs
    try {
        $PreviousPreference = $ErrorActionPreference
        try {
            $ErrorActionPreference = 'Continue'
            & $Python 'render.py' '--skip-ref-check' 2>&1 | ForEach-Object { [Console]::Out.WriteLine([string]$_) }
            $ExitCode = $LASTEXITCODE
        }
        finally {
            $ErrorActionPreference = $PreviousPreference
        }
        if ($ExitCode -ne 0) { throw "Isolated documentation renderer exited with code $ExitCode." }
    }
    finally {
        Pop-Location
    }

    foreach ($Relative in $Generated) {
        $CheckedIn = Join-Path $Root $Relative
        $Rendered = Join-Path $TempRoot $Relative
        if (-not (Test-Path -LiteralPath $CheckedIn -PathType Leaf)) {
            throw "Generated documentation is missing: $Relative"
        }
        if (-not (Test-Path -LiteralPath $Rendered -PathType Leaf)) {
            throw "Isolated renderer did not produce: $Relative"
        }
        $CurrentHash = (Get-FileHash -LiteralPath $CheckedIn -Algorithm SHA256).Hash
        $RenderedHash = (Get-FileHash -LiteralPath $Rendered -Algorithm SHA256).Hash
        if ($CurrentHash -ne $RenderedHash) {
            throw "Generated output differs from its source; left the worktree untouched: $Relative"
        }
    }
    Write-Output 'DOC_RENDER_REPRODUCIBLE; repository outputs were not overwritten.'
}
finally {
    if (Test-Path -LiteralPath $TempRoot) {
        Remove-Item -LiteralPath $TempRoot -Recurse -Force -ErrorAction SilentlyContinue
    }
}
