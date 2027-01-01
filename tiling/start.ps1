# Starts GlazeWM with corners, border and gaps that go with the look chosen in Horizon.
# find.ps1 says which GlazeWM. In our own build windows glide. Another one that is running ends first.
# Run it again after choosing another look: the running GlazeWM then only reads the new values.
param([string]$HorizonHome = (Join-Path (Split-Path $PSScriptRoot) 'home'), [switch]$WriteOnly)
$ErrorActionPreference = 'Stop'
$wm = & "$PSScriptRoot\find.ps1"
if (-not $wm) { throw 'GlazeWM was not found.' }
$Animated = $wm.Animated
$settings = Get-Content (Join-Path $HorizonHome 'config.toml') -Raw
$skin = if ($settings -match '(?m)^skin = "(\w+)"') { $Matches[1] } else { 'orbit' }
$corner = @{ orbit = 'rounded'; cockpit = 'square'; eclipse = 'small_rounded'; seasons = 'rounded' }[$skin]
$border = if ($settings -match '(?m)^accent = "(#[0-9a-fA-F]{6})"') { $Matches[1] } else { '#f2a65a' }

$text = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'glazewm.yaml'))
$text = $text -replace "style: 'rounded'", "style: '$corner'" -replace "color: '#f2a65a'", "color: '$border'"
# The frames of Horizon do it alone then: some programs put their border back with every change of the focus, and it flashes.
if ($settings -match '(?m)^frames = true') { $text = $text -replace '(border:\r?\n +enabled:) true', '$1 false' }
# Maximised is one big tile. Only our build knows this one, like the animations.
if ($Animated) { $text = $text -replace '(?m)^( +)maximized: false', "`$1maximized: false`n`$1maximize_as_tile: true" }
if ($Animated) { $text += "`n" + [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'animations.yaml')) }
$to = Join-Path $HorizonHome 'glazewm.yaml'
[IO.File]::WriteAllText($to, $text)
"$skin, corners $corner, border $border -> $to"
if ($WriteOnly) { return }

$running = Get-Process glazewm -ErrorAction SilentlyContinue
$same = $running -and ($Animated -eq [bool](Test-Path (Join-Path $HorizonHome 'glazewm.animated')))
if ($same) { & $wm.Cli command wm-reload-config | Out-Null; return }
if ($running) {
    & $wm.Cli command wm-exit | Out-Null
    for ($i = 0; $i -lt 20 -and (Get-Process glazewm, glazewm-watcher -ErrorAction SilentlyContinue); $i++) { Start-Sleep -Milliseconds 300 }
    if (Get-Process glazewm -ErrorAction SilentlyContinue) { throw 'The running GlazeWM did not end. Press Alt + Shift + E and try again.' }
}
$mark = Join-Path $HorizonHome 'glazewm.animated'
if ($Animated) { Set-Content $mark '' } elseif (Test-Path $mark) { Remove-Item $mark }
Start-Process $wm.Exe -ArgumentList 'start', '--config', "`"$to`""
