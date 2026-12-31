# Puts Horizon where tiling\toggle.ps1 looks for it: the program, the settings and a shortcut in the Start menu.
# Settings that are already there stay. Nothing is started, and nothing of Windows is changed.
param([string]$To = (Join-Path (Split-Path $PSScriptRoot) 'home'), [string]$Menu = [Environment]::GetFolderPath('Programs'))
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot
$built = Join-Path $repo 'shell\target\fast\vitral-shell.exe'
if (-not (Test-Path $built)) { throw 'Build it first: cd shell; cargo build --locked --profile fast' }
$app = Join-Path $To 'app'
$exe = Join-Path $app 'vitral-shell.exe'
if (Get-Process vitral-shell -ErrorAction SilentlyContinue | Where-Object Path -eq $exe) { throw 'Horizon is running. Turn it off first: tiling\toggle.ps1 -Off' }

New-Item -ItemType Directory -Force $app | Out-Null
if (Test-Path $exe) { Move-Item $exe (Join-Path $app 'vitral-shell.last-good.exe') -Force }
Copy-Item $built $exe
$settings = Join-Path $To 'config.toml'
if (-not (Test-Path $settings)) { Copy-Item (Join-Path $PSScriptRoot 'config.toml') $settings }

$link = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $Menu 'Horizon on-off.lnk'))
$link.TargetPath = "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe"
$link.Arguments = "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$repo\tiling\toggle.ps1`""
$link.IconLocation = $exe
$link.Save()
"Horizon is in $To. Turn it on and off with 'Horizon on-off' in the Start menu."
