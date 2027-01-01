# The setup of a downloaded Horizon: asks where it should live and what to take, then puts it there.
# "Install Horizon.cmd" opens it. Without its window: -Quiet -To <folder> [-NoTiling] [-NoWallpapers] [-NoFlow] [-AtLogon] [-Start]
param([string]$To, [switch]$Quiet, [switch]$NoTiling, [switch]$NoWallpapers, [switch]$NoFlow, [switch]$AtLogon, [switch]$Start,
    [string]$Menu = [Environment]::GetFolderPath('Programs'), [string]$Picture)
$ErrorActionPreference = 'Stop'
$from = Split-Path $PSScriptRoot
$programs = Join-Path $Menu 'Horizon on-off.lnk'

# Where it is already, or right here, or for a folder that is only passing through: one in the user's own folder.
function Get-Place {
    if (Test-Path $programs) {
        $now = (New-Object -ComObject WScript.Shell).CreateShortcut($programs).Arguments
        if ($now -match '-File "(.+)\\tiling\\toggle\.ps1"' -and (Test-Path $Matches[1])) { return $Matches[1] }
    }
    $passing = @($env:TEMP, (Join-Path $env:USERPROFILE 'Downloads'), [Environment]::GetFolderPath('Desktop')) | Where-Object { $_ }
    if ($passing | Where-Object { "$from\".StartsWith("$_\", 'OrdinalIgnoreCase') }) { return Join-Path $env:USERPROFILE 'Horizon' }
    $from
}
function Test-Place([string]$to) {
    if (-not [IO.Path]::IsPathRooted($to) -or $to -match '^\\\\') { return 'Choose a folder on this computer, for example C:\Horizon.' }
    $full = [IO.Path]::GetFullPath($to).TrimEnd('\')
    if ($full.Length -lt 4) { return 'Choose a folder, not a whole drive.' }
    if ($full -ne $from -and "$full\".StartsWith("$from\", 'OrdinalIgnoreCase')) { return 'This folder is inside the download. Choose another one.' }
    if (Test-Path (Join-Path $full '.git')) { return 'The source code of Horizon is in this folder. Choose another one.' }
    $there = (Test-Path $full) -and (Get-ChildItem $full -Force | Select-Object -First 1)
    if ($there -and -not (Test-Path (Join-Path $full 'tiling\toggle.ps1'))) { return 'There is something else in this folder. Choose an empty or a new one.' }
}
function Install-Horizon([string]$to, [bool]$tiling, [bool]$wallpapers, [bool]$flow, [bool]$logon, [bool]$start, [scriptblock]$say) {
    $to = [IO.Path]::GetFullPath($to).TrimEnd('\')
    $running = Get-Process vitral-shell -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($running) {
        if ($running.Path -ne (Join-Path $to 'home\app\vitral-shell.exe')) { throw "Horizon is running from $($running.Path). Quit it first, then try again." }
        & $say 'Turning the running Horizon off...'
        & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $to 'tiling\toggle.ps1') -Off
    }
    if ($to -ne $from) {
        & $say 'Copying...'
        robocopy $from $to /E /XD (Join-Path $from 'home') /NFL /NDL /NJH /NJS /NP | Out-Null
        if ($LASTEXITCODE -ge 8) { throw "Copying to $to did not work." }
    }
    Get-ChildItem $to -Recurse -File | Unblock-File
    & $say 'Setting it up...'
    & (Join-Path $to 'setup\install.ps1') -Menu $Menu | Out-Null
    $none = Join-Path $to 'home\no-tiling.txt'
    if (-not $tiling) { Set-Content $none 'Delete this file to have the tiling.' } elseif (Test-Path $none) { Remove-Item $none }
    $left = @()
    if ($wallpapers) { & $say 'Wallpapers...'; try { & (Join-Path $to 'wallpapers\install.ps1') 6>$null | Out-Null } catch { $left += "Wallpapers: $_" } }
    if ($flow) { & $say 'Flow Launcher...'; try { & (Join-Path $to 'flow\install.ps1') -Follow | Out-Null } catch { $left += "Flow Launcher: $_" } }
    $startup = Join-Path ([Environment]::GetFolderPath('Startup')) 'Horizon.lnk'
    if ($logon) {
        $shell = New-Object -ComObject WScript.Shell
        $of = $shell.CreateShortcut($programs); $link = $shell.CreateShortcut($startup)
        $link.TargetPath = $of.TargetPath; $link.Arguments = "$($of.Arguments) -On"; $link.IconLocation = $of.IconLocation; $link.Save()
    }
    if ($start) { & $say 'Starting...'; Start-Process powershell -WindowStyle Hidden -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$to\tiling\toggle.ps1`"", '-On' }
    $left
}
if (-not $To) { $To = Get-Place }
if ($Quiet) {
    $wrong = Test-Place $To; if ($wrong) { throw $wrong }
    Install-Horizon $To (-not $NoTiling) (-not $NoWallpapers) (-not $NoFlow) $AtLogon $Start { param($t) $t }
    "Horizon is in $To."
    return
}

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type 'using System.Runtime.InteropServices;public class Dpi{[DllImport("user32.dll")]public static extern bool SetProcessDPIAware();}'
[void][Dpi]::SetProcessDPIAware()
[Windows.Forms.Application]::EnableVisualStyles()
$engine = [bool](Get-ItemProperty 'HKCU:\Software\WallpaperEngine' -ErrorAction SilentlyContinue).installPath
$launcher = Test-Path (Join-Path $env:APPDATA 'FlowLauncher')
$dark = [Drawing.Color]::FromArgb(20, 16, 14); $light = [Drawing.Color]::FromArgb(240, 232, 224); $dim = [Drawing.Color]::FromArgb(165, 152, 140); $warm = [Drawing.Color]::FromArgb(242, 166, 90)
$k = [Drawing.Graphics]::FromHwnd([IntPtr]::Zero).DpiX / 96
$form = New-Object Windows.Forms.Form -Property @{ Text = 'Horizon'; BackColor = $dark; ForeColor = $light; FormBorderStyle = 'FixedDialog'; MaximizeBox = $false; StartPosition = 'CenterScreen'; AutoScaleMode = 'None'; Font = New-Object Drawing.Font('Segoe UI', 10) }
$form.ClientSize = New-Object Drawing.Size([int](560 * $k), [int](430 * $k))
function Add-Part($what, [int]$x, [int]$y, [int]$w, [int]$h, $with = @{}) {
    $c = New-Object "Windows.Forms.$what" -Property $with
    $c.SetBounds([int]($x * $k), [int]($y * $k), [int]($w * $k), [int]($h * $k)); $form.Controls.Add($c); $c
}
[void](Add-Part Label 28 20 500 38 @{ Text = 'Set up Horizon'; Font = New-Object Drawing.Font('Segoe UI Semibold', 17) })
[void](Add-Part Label 30 66 500 22 @{ Text = 'Where should it live? Everything stays in this one folder.'; ForeColor = $dim })
$path = Add-Part TextBox 30 94 400 28 @{ Text = $To; BackColor = [Drawing.Color]::FromArgb(38, 31, 27); ForeColor = $light; BorderStyle = 'FixedSingle' }
$browse = Add-Part Button 440 92 90 30 @{ Text = 'Browse...'; FlatStyle = 'Flat' }
function Add-Choice([int]$y, [string]$text, [string]$why, [bool]$on, [bool]$can = $true) {
    # Windows paints a switched off text in a colour that cannot be read here, so it is a label of its own.
    $b = Add-Part CheckBox 30 $y 20 24 @{ Checked = $on -and $can; Enabled = $can }
    $l = Add-Part Label 54 ($y + 1) 476 22 @{ Text = $text; ForeColor = $(if ($can) { $light } else { $dim }) }
    [void](Add-Part Label 54 ($y + 22) 476 20 @{ Text = $why; ForeColor = $dim; Font = New-Object Drawing.Font('Segoe UI', 8.5) })
    if ($can) { $l.Add_Click({ $b.Checked = -not $b.Checked }.GetNewClosure()) }
    $b
}
$tile = Add-Choice 138 'Tiling' 'Windows share the screen side by side and glide to their places. GlazeWM comes with it.' $true
$walls = Add-Choice 188 'Moving wallpapers' $(if ($engine) { 'Fourteen scenes for Wallpaper Engine, over one or two displays.' } else { 'Needs Wallpaper Engine, which was not found.' }) $true $engine
$flow = Add-Choice 238 'Flow Launcher in the look of Horizon' $(if ($launcher) { 'Three themes, and a plugin that follows the look you choose.' } else { 'Needs Flow Launcher, which was not found.' }) $true $launcher
$logon = Add-Choice 288 'Start with Windows' 'You can always turn it on and off with "Horizon on-off" in the Start menu.' $false
$state = Add-Part Label 30 342 500 36 @{ ForeColor = $warm }
$go = Add-Part Button 410 386 120 32 @{ Text = 'Install'; FlatStyle = 'Flat'; BackColor = $warm; ForeColor = $dark }
$browse.Add_Click({
    $d = New-Object Windows.Forms.FolderBrowserDialog -Property @{ Description = 'Where should Horizon live?' }
    if ($d.ShowDialog() -eq 'OK') {
        $there = (Get-ChildItem $d.SelectedPath -Force -ErrorAction SilentlyContinue | Select-Object -First 1) -and -not (Test-Path (Join-Path $d.SelectedPath 'tiling\toggle.ps1'))
        $path.Text = if ($there) { Join-Path $d.SelectedPath 'Horizon' } else { $d.SelectedPath }
    }
})
$script:done = $false
$go.Add_Click({
    if ($script:done) { $form.Close(); return }
    $wrong = Test-Place $path.Text
    if ($wrong) { $state.Text = $wrong; return }
    $go.Enabled = $false
    try {
        $left = Install-Horizon $path.Text $tile.Checked $walls.Checked $flow.Checked $logon.Checked $true { param($t) $state.Text = $t; $form.Refresh() }
        $state.Text = if ($left) { "Horizon is starting. Left out: $($left -join ' ')" } else { 'Horizon is starting. "Horizon on-off" in the Start menu turns it off again.' }
        $script:done = $true; $go.Text = 'Close'
    } catch { $state.Text = "$_" }
    $go.Enabled = $true
})
$form.AcceptButton = $go
if ($Picture) {
    $form.Show(); [Windows.Forms.Application]::DoEvents()
    $b = New-Object Drawing.Bitmap($form.Width, $form.Height); $form.DrawToBitmap($b, (New-Object Drawing.Rectangle(0, 0, $form.Width, $form.Height))); $b.Save($Picture); $form.Close(); return
}
[void]$form.ShowDialog()
