# Copies the wallpapers in ready\ to Wallpaper Engine's own projects, where it and Horizon both look for them.
#   powershell -ExecutionPolicy Bypass -File install.ps1            install or update
#   powershell -ExecutionPolicy Bypass -File install.ps1 -Remove    take them away again
# It only ever touches folders whose name starts with "horizon-".
param([switch]$Remove)
$ErrorActionPreference = 'Stop'

$exe = (Get-ItemProperty 'HKCU:\Software\WallpaperEngine' -ErrorAction SilentlyContinue).installPath
if (-not $exe) { throw 'Wallpaper Engine was not found. Start it once and try again.' }
$to = Join-Path (Split-Path $exe) 'projects\myprojects'
$ready = Join-Path $PSScriptRoot 'ready'
# Only those in src\list.json: the first six stay in ready\ but are not used any more.
$names = @((Get-Content (Join-Path $PSScriptRoot 'src\list.json') -Raw | ConvertFrom-Json).PSObject.Properties.Name | ForEach-Object { "horizon-$_" } | Where-Object { Test-Path (Join-Path $ready $_) })
$names += @(Get-ChildItem $ready -Directory -Filter 'horizon-*-wide' | ForEach-Object Name)
if (-not $names) { throw "Nothing in $ready. Run: node build.mjs" }

New-Item -ItemType Directory -Force $to | Out-Null
foreach ($n in $names) {
    $target = Join-Path $to $n
    if (Test-Path $target) { Remove-Item $target -Recurse -Force }
    if ($Remove) { Write-Host "removed $n"; continue }
    Copy-Item (Join-Path $ready $n) $target -Recurse
    Write-Host "installed $n"
}
if (-not $Remove) { Write-Host "`nDone: $to`nIn Horizon: Win + Shift + F, switch to Wallpaper Engine, type 'horizon'." }
