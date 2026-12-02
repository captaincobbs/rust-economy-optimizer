$ErrorActionPreference = 'Stop'
$phase = Split-Path -Parent $PSScriptRoot
& (Join-Path $phase 'Show-SpatialDemos.ps1') -Demo Farm -NoBuild
