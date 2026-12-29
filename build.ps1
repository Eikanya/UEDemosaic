[CmdletBinding()]
param(
    [string]$DeployTo
)

$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
$Cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
if (-not (Test-Path -LiteralPath $Cargo)) { $Cargo = 'cargo' }

Push-Location $Root
try {
    $env:RUSTFLAGS = '-C target-feature=+crt-static'
    & $Cargo build --release
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    $Dll = Join-Path $Root 'target\release\dwmapi.dll'
    $Ini = Join-Path $Root 'UEDemosaic.ini'
    $fi = Get-Item -LiteralPath $Dll
    Write-Host "[OK] Built $($fi.FullName) ($($fi.Length) bytes)" -ForegroundColor Green

    if ($DeployTo) {
        if (-not (Test-Path -LiteralPath $DeployTo)) {
            throw "Deploy target directory not found: $DeployTo"
        }
        Copy-Item -LiteralPath $Dll -Destination (Join-Path $DeployTo 'dwmapi.dll') -Force
        $targetIni = Join-Path $DeployTo 'UEDemosaic.ini'
        if (-not (Test-Path -LiteralPath $targetIni)) {
            Copy-Item -LiteralPath $Ini -Destination $targetIni -Force
        }
        Write-Host "[DEPLOYED] $DeployTo" -ForegroundColor Cyan
    }
} finally {
    Pop-Location
}
