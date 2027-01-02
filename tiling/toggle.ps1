# Horizon on or off, whichever it is not: the bar and dock, the tiling, and the taskbar of Windows.
# Wallpaper Engine is left alone. -On and -Off choose one. The shortcut in the Start menu runs this.
param([switch]$On, [switch]$Off)
$data = Join-Path (Split-Path $PSScriptRoot) 'home'
$exe = "$data\app\vitral-shell.exe"
# Nothing if there is no GlazeWM, or if the setup was told to leave it out.
$wm = if (-not (Test-Path "$data\no-tiling.txt")) { & "$PSScriptRoot\find.ps1" }
Add-Type 'using System;using System.Runtime.InteropServices;public class Bar{[DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern IntPtr FindWindow(string c,string t);[DllImport("user32.dll")]static extern bool IsWindowVisible(IntPtr h);public static bool Shown(){return IsWindowVisible(FindWindow("Shell_TrayWnd",null));}}'
# Its Task Manager is the same program, and stays open when Horizon goes. Of one run as administrator no command line is told.
function Get-Horizon {
    if (Get-Process vitral-shell -ErrorAction SilentlyContinue) {
        Get-CimInstance Win32_Process -Filter "Name='vitral-shell.exe'" | Where-Object { $_.CommandLine -and $_.CommandLine -notmatch ' --(tasks|view)\b' }
    }
}
function Wait-Until([scriptblock]$that, [int]$seconds) {
    for ($i = 0; $i -lt $seconds * 5; $i++) { if (& $that) { return $true }; Start-Sleep -Milliseconds 200 }
    return $false
}
function Say([string]$text) { (New-Object -ComObject WScript.Shell).Popup($text, 15, 'Horizon', 48) | Out-Null }

if (-not $On -and -not $Off) { if (Get-Horizon) { $Off = $true } else { $On = $true } }

if ($Off) {
    if ($wm -and (Get-Process glazewm -ErrorAction SilentlyContinue)) {
        & $wm.Cli command wm-exit | Out-Null
        if (-not (Wait-Until { -not (Get-Process glazewm -ErrorAction SilentlyContinue) } 6)) { Say 'The tiling did not end. Press Alt + Shift + E.' }
    }
    if (Get-Horizon) {
        Start-Process $exe -ArgumentList '--home', "`"$data`"", '--quit' -Wait
        if (-not (Wait-Until { -not (Get-Horizon) } 12)) { Say 'Horizon did not end. Try again in a moment.'; exit 1 }
    }
    # Flow Launcher goes back to its own theme; Horizon names its look there again when it starts.
    $look = "$env:APPDATA\FlowLauncher\Themes\horizon.look"
    if (Test-Path $look) { try { [IO.File]::WriteAllText($look, 'off') } catch { } }
    if (-not (Wait-Until { [Bar]::Shown() } 4)) { Start-Process $exe -ArgumentList '--home', "`"$data`"", '--restore' -Wait }
    if (-not (Wait-Until { [Bar]::Shown() } 4)) { Say 'The taskbar of Windows is still hidden. Restart Windows Explorer in the Task Manager.'; exit 1 }
    exit 0
}

if (-not (Get-Horizon)) {
    Start-Process $exe -ArgumentList '--home', "`"$data`""
    if (-not (Wait-Until { -not [Bar]::Shown() } 15)) { Say 'Horizon did not start.'; exit 1 }
}
if ($wm -and -not (Get-Process glazewm -ErrorAction SilentlyContinue)) { & "$PSScriptRoot\start.ps1" -HorizonHome $data | Out-Null }
