[CmdletBinding()]
param (
    [ValidateSet('All', 'Orchard', 'Farm', 'Fill')]
    [string] $Demo = 'All',

    [string] $Scenario,
    [switch] $Fill,
    [ValidateRange(1, 100000)]
    [int] $FillBudget = 3000,
    [switch] $NoBuild,
    [switch] $BuildOnly,
    [switch] $PauseBetween
)

$ErrorActionPreference = 'Stop'
$repository = Split-Path -Parent $PSScriptRoot
$configurations = Join-Path $repository 'assn7\configs\spatial'
$scorer = Join-Path $repository 'assn7\target\release\spatial-score.exe'
$runner = Join-Path $PSScriptRoot 'bin\Release\net9.0\SpatialBenchmark.dll'

if ($BuildOnly -and $NoBuild) {
    throw 'Use -BuildOnly or -NoBuild.'
}

if ($Scenario) {
    if ($PSBoundParameters.ContainsKey('Demo')) {
        throw 'Use -Scenario or -Demo.'
    }
    $demos = @(@{ Name = 'Custom scenario'; Path = (Resolve-Path -LiteralPath $Scenario).Path; Fill = [bool] $Fill })
} else {
    if ($Fill) {
        throw 'Use -Fill with -Scenario, or select the preset with -Demo Fill.'
    }
    $demos = @(
        @{ Key = 'Orchard'; Name = 'Orchard - why greedy can lose'; Path = (Join-Path $configurations 'orchard.json'); Fill = $false }
        @{ Key = 'Farm'; Name = '3 x 4 farm - compare all five searches'; Path = (Join-Path $configurations 'farm-small.json'); Fill = $false }
        @{ Key = 'Fill'; Name = '10 x 10 farm - fill every cell'; Path = (Join-Path $configurations 'farm-presentation.json'); Fill = $true }
    )
    if ($Demo -ne 'All') {
        $demos = @($demos | Where-Object { $_.Key -eq $Demo })
    }
}

$previousTelemetrySetting = $env:DOTNET_CLI_TELEMETRY_OPTOUT
$env:DOTNET_CLI_TELEMETRY_OPTOUT = '1'
try {
    if (-not $NoBuild) {
        Write-Host 'Building Release binaries once...' -ForegroundColor Cyan
        & cargo build --release --manifest-path (Join-Path $repository 'assn7\Cargo.toml') --target-dir (Join-Path $repository 'assn7\target') --bin spatial-score
        if ($LASTEXITCODE -ne 0) {
            throw "Rust build failed with exit code $LASTEXITCODE."
        }

        & dotnet build (Join-Path $PSScriptRoot 'SpatialBenchmark.csproj') --configuration Release --disable-build-servers --nologo
        if ($LASTEXITCODE -ne 0) {
            throw "C# build failed with exit code $LASTEXITCODE."
        }
    }

    foreach ($binary in @($scorer, $runner)) {
        if (-not (Test-Path -LiteralPath $binary -PathType Leaf)) {
            throw "Missing Release binary: $binary. Run again without -NoBuild."
        }
    }

    if ($BuildOnly) {
        Write-Host 'Both Release binaries are ready.' -ForegroundColor Green
        return
    }

    for ($index = 0; $index -lt $demos.Count; $index++) {
        $currentDemo = $demos[$index]
        if ($PauseBetween -and $index -gt 0) {
            [void] (Read-Host 'Press Enter for the next demo')
        }

        Write-Host ""
        Write-Host ("=== {0} ===" -f $currentDemo.Name) -ForegroundColor Cyan
        $runnerArguments = @($runner, $scorer, $currentDemo.Path)
        if ($currentDemo.Fill) {
            $runnerArguments += @('--fill', $FillBudget.ToString())
        }
        $timer = [System.Diagnostics.Stopwatch]::StartNew()
        & dotnet @runnerArguments
        if ($LASTEXITCODE -ne 0) {
            throw "Demo failed with exit code $LASTEXITCODE."
        }
        $timer.Stop()
        Write-Host ("Whole demo: {0:F2} s (includes process startup and output)" -f $timer.Elapsed.TotalSeconds)
    }
} finally {
    $env:DOTNET_CLI_TELEMETRY_OPTOUT = $previousTelemetrySetting
}
