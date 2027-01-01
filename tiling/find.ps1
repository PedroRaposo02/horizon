# Which GlazeWM there is. First the one that came with Horizon, then our build beside this folder, then the installed one.
# Gives its program, the one that takes orders, and whether it is ours, in which windows glide. Nothing if there is none.
param([string]$Here = $PSScriptRoot)
$places = @(
    @{ Exe = Join-Path $Here 'glazewm\glazewm.exe'; Cli = Join-Path $Here 'glazewm\glazewm-cli.exe'; Animated = $true },
    @{ Exe = Join-Path (Split-Path (Split-Path $Here)) 'glazewm-horizon\target\release\glazewm.exe'; Cli = Join-Path (Split-Path (Split-Path $Here)) 'glazewm-horizon\target\release\glazewm-cli.exe'; Animated = $true },
    @{ Exe = "$env:ProgramFiles\glzr.io\GlazeWM\glazewm.exe"; Cli = "$env:ProgramFiles\glzr.io\GlazeWM\cli\glazewm.exe"; Animated = $false }
)
foreach ($p in $places) { if ((Test-Path -LiteralPath $p.Exe) -and (Test-Path -LiteralPath $p.Cli)) { return [pscustomobject]$p } }
