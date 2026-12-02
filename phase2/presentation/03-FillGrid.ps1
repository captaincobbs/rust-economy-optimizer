$ErrorActionPreference = 'Stop'
$phase = Split-Path -Parent $PSScriptRoot
$launcher = Join-Path $phase 'Show-SpatialDemos.ps1'
foreach ($budget in @(100, 3000)) {
    Write-Host "Score-call budget: $budget" -ForegroundColor Cyan
    & $launcher -Demo Fill -FillBudget $budget -NoBuild
}
