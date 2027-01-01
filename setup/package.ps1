# Puts a release together: Horizon-<version>.exe and Horizon-<version>.zip with all that belongs to it. The workflow
# release.yml runs it on GitHub; on this computer: setup\package.ps1 -Tiling D:\Apps\glazewm-horizon
param([string]$Exe, [Parameter(Mandatory)][string]$Tiling, [string]$Flow, [string]$Out)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot
if (-not $Exe) { $Exe = Join-Path $repo 'shell\target\fast\vitral-shell.exe' }
if (-not $Out) { $Out = Join-Path $repo 'shell\target\release-files' }
$version = (Get-Content (Join-Path $repo 'shell\horizon.version') -Raw).Trim().Trim('"')
$says = (& $Exe --version | Out-String).Trim()
if ($says -ne "Horizon $version") { throw "The program is '$says', not Horizon $version. Build it again." }

$Out = (New-Item -ItemType Directory -Force $Out).FullName
$stage = Join-Path $Out 'stage'
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
$to = Join-Path $stage 'Horizon'
foreach ($d in 'setup', 'tiling\glazewm', 'wallpapers\src', 'wallpapers\ready', 'flow\built') { New-Item -ItemType Directory -Force (Join-Path $to $d) | Out-Null }
Copy-Item (Join-Path $PSScriptRoot '*.cmd') $to
Copy-Item (Join-Path $repo 'LICENSE'), (Join-Path $repo 'THIRD-PARTY.md') $to
Copy-Item $Exe (Join-Path $to 'setup\vitral-shell.exe')
foreach ($f in 'wizard.ps1', 'install.ps1', 'config.toml') { Copy-Item (Join-Path $PSScriptRoot $f) (Join-Path $to 'setup') }
foreach ($f in 'find.ps1', 'start.ps1', 'toggle.ps1', 'glazewm.yaml', 'animations.yaml', 'README.md', 'glazewm-horizon.patch') { Copy-Item (Join-Path $repo "tiling\$f") (Join-Path $to 'tiling') }
foreach ($f in 'glazewm.exe', 'glazewm-cli.exe', 'glazewm-watcher.exe') { Copy-Item (Join-Path $Tiling "target\release\$f") (Join-Path $to 'tiling\glazewm') }
Copy-Item (Join-Path $Tiling 'LICENSE.md') (Join-Path $to 'tiling\glazewm')
foreach ($f in 'install.ps1', 'README.md') { Copy-Item (Join-Path $repo "wallpapers\$f") (Join-Path $to 'wallpapers') }
Copy-Item (Join-Path $repo 'wallpapers\src\list.json') (Join-Path $to 'wallpapers\src')
foreach ($n in (Get-Content (Join-Path $repo 'wallpapers\src\list.json') -Raw | ConvertFrom-Json).PSObject.Properties.Name) { Copy-Item (Join-Path $repo "wallpapers\ready\horizon-$n") (Join-Path $to 'wallpapers\ready') -Recurse }
foreach ($f in 'install.ps1', 'README.md', 'themes') { Copy-Item (Join-Path $repo "flow\$f") (Join-Path $to 'flow') -Recurse }
if ($Flow) { foreach ($f in 'Horizon.Flow.dll', 'Horizon.Flow.deps.json', 'plugin.json', 'icon.png') { Copy-Item (Join-Path $Flow $f) (Join-Path $to 'flow\built') } } else { Remove-Item (Join-Path $to 'flow\built') }

$zip = Join-Path $Out "Horizon-$version.zip"; $program = Join-Path $Out "Horizon-$version.exe"
if (Test-Path $zip) { Remove-Item $zip }
Copy-Item $Exe $program -Force
Add-Type -AssemblyName System.IO.Compression.FileSystem
# Not Compress-Archive: in Windows PowerShell it writes the names with backslashes.
$z = [IO.Compression.ZipFile]::Open($zip, 'Create')
foreach ($f in Get-ChildItem $to -Recurse -File) { [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($z, $f.FullName, $f.FullName.Substring($stage.Length + 1).Replace('\', '/'), 'Optimal') }
$z.Dispose()
Remove-Item $stage -Recurse -Force
Get-Item $program, $zip | ForEach-Object { "$($_.Name)  $([math]::Round($_.Length / 1MB, 1)) MB  $((Get-FileHash $_).Hash.ToLower())" }
