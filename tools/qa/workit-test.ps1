[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$CargoBin = 'D:\DevTools\cargo\bin'
$Cargo = Join-Path $CargoBin 'cargo.exe'
$Python = Join-Path $Root '.venv\Scripts\python.exe'

if (-not (Test-Path -LiteralPath $Cargo -PathType Leaf)) { throw "Rust toolchain not found: $Cargo" }
if (-not (Test-Path -LiteralPath $Python -PathType Leaf)) {
    $PythonCommand = Get-Command python.exe -ErrorAction Stop
    $Python = $PythonCommand.Source
}
$NpmCommand = Get-Command npm.cmd -ErrorAction Stop
$env:Path = "$CargoBin;$env:Path"

function Invoke-CheckedNative {
    param(
        [Parameter(Mandatory=$true)][string]$Executable,
        [Parameter(Mandatory=$true)][string[]]$Arguments,
        [Parameter(Mandatory=$true)][string]$WorkingDirectory
    )

    Write-Output ("`n> " + $Executable + ' ' + ($Arguments -join ' '))
    Push-Location -LiteralPath $WorkingDirectory
    try {
        $PreviousPreference = $ErrorActionPreference
        try {
            $ErrorActionPreference = 'Continue'
            & $Executable @Arguments 2>&1 | ForEach-Object { [Console]::Out.WriteLine([string]$_) }
            $ExitCode = $LASTEXITCODE
        }
        finally {
            $ErrorActionPreference = $PreviousPreference
        }
        if ($ExitCode -ne 0) { throw "Command exited with code ${ExitCode}: $Executable $($Arguments -join ' ')" }
    }
    finally {
        Pop-Location
    }
}

$Native = Join-Path $Root 'native'
$Desktop = Join-Path $Root 'desktop'
Invoke-CheckedNative -Executable $Cargo -Arguments @('fmt','--all','--','--check') -WorkingDirectory $Native
Invoke-CheckedNative -Executable $Cargo -Arguments @('clippy','--workspace','--all-targets','--','-D','warnings') -WorkingDirectory $Native
Invoke-CheckedNative -Executable $Cargo -Arguments @('test','--workspace') -WorkingDirectory $Native
Invoke-CheckedNative -Executable $NpmCommand.Source -Arguments @('run','build') -WorkingDirectory $Desktop
Invoke-CheckedNative -Executable $Python -Arguments @('-m','compileall','-q','app') -WorkingDirectory $Root
Invoke-CheckedNative -Executable $Python -Arguments @('-m','pytest','-q') -WorkingDirectory $Root
Invoke-CheckedNative -Executable $Python -Arguments @('tools/docs/validate_docs.py') -WorkingDirectory $Root
Invoke-CheckedNative -Executable 'powershell.exe' -Arguments @('-NoProfile','-ExecutionPolicy','Bypass','-File',(Join-Path $Root 'tools/qa/workit-docs-check.ps1')) -WorkingDirectory $Root

Write-Output 'WORKIT_TEST_PASSED'
