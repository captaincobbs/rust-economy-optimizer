$ErrorActionPreference = 'Stop'
$phase = Split-Path -Parent $PSScriptRoot
$repository = Split-Path -Parent $phase
$scorer = Join-Path $repository 'assn7\target\release\spatial-score.exe'
$scenario = Join-Path $repository 'assn7\configs\spatial\orchard.json'
if (-not (Test-Path -LiteralPath $scorer -PathType Leaf)) {
    throw 'Run 00-Prepare.ps1 first.'
}

Write-Host 'Requests sent to the same Rust scorer:' -ForegroundColor Cyan
$requests = @('[1,0]', '[0,2]')
$responses = $requests | & $scorer $scenario
if ($LASTEXITCODE -ne 0) {
    throw "Rust scorer exited with code $LASTEXITCODE."
}
for ($index = 0; $index -lt $requests.Count; $index++) {
    $response = $responses[$index] | ConvertFrom-Json
    if ($null -eq $response.deficit) {
        throw "Could not score $($requests[$index]): $($responses[$index])"
    }
    Write-Host ("  {0} -> {1}" -f $requests[$index], $responses[$index])
}

& (Join-Path $phase 'Show-SpatialDemos.ps1') -Demo Orchard -NoBuild
