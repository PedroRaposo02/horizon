# Copies the Horizon themes to Flow Launcher. Nothing else in its folder is touched, and Flow is not restarted.
# -Follow: also builds and copies the small plugin that changes Flow's theme when Horizon changes its look (needs the .NET 9 SDK, unless it came built).
param([switch]$Follow)
$ErrorActionPreference = 'Stop'
$data = Join-Path $env:APPDATA 'FlowLauncher'
if (-not (Test-Path $data)) { throw 'Flow Launcher is not installed.' }
$themes = Join-Path $data 'Themes'
New-Item -ItemType Directory -Force $themes | Out-Null
foreach ($name in 'Horizon Orbit', 'Horizon Cockpit', 'Horizon Eclipse', 'Horizon Seasons') {
    Copy-Item (Join-Path $PSScriptRoot "themes\$name.xaml") $themes -Force
    "$name -> $themes"
}
if (-not $Follow) { return }

$out = Join-Path $PSScriptRoot 'built'
if (-not (Test-Path $out)) {
$flow = Get-ChildItem (Join-Path $env:LOCALAPPDATA 'FlowLauncher') -Directory -Filter 'app-*' |
    Sort-Object { [version]($_.Name -replace '^app-|-.*$') } | Select-Object -Last 1
if (-not $flow) { throw 'The program folder of Flow Launcher was not found.' }
$out = Join-Path $env:TEMP 'horizon-flow'
dotnet build (Join-Path $PSScriptRoot 'plugin\Horizon.Flow.csproj') -c Release -nologo -v q -o $out "-p:FlowDir=$($flow.FullName)" "-p:BaseIntermediateOutputPath=$out/obj/"
if ($LASTEXITCODE) { throw 'The plugin was not built.' }
}
$to = Join-Path $data 'Plugins\Horizon-1.0.0'
New-Item -ItemType Directory -Force $to | Out-Null
foreach ($file in 'Horizon.Flow.dll', 'Horizon.Flow.deps.json', 'plugin.json', 'icon.png') {
    try { Copy-Item (Join-Path $out $file) $to -Force } catch { throw 'The plugin is in use. Exit Flow Launcher and run this again.' }
}
# The first time Horizon is on, Flow puts its look on.
$own = Join-Path $themes 'horizon.own'
if (-not (Test-Path $own)) { [IO.File]::WriteAllText((Join-Path $themes 'horizon.away'), '') }
"Plugin -> $to. Restart Flow Launcher once, when it suits you."
