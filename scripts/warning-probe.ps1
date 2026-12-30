# Temporary: takes real pictures of the blue Windows warning, with the published installer.
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "This script is for build machines only." }
New-Item -ItemType Directory -Force warning | Out-Null; $Out = (Resolve-Path warning).Path
. "$PSScriptRoot/desktop-tools.ps1"
[void][W]::Resolution(1920, 1080); Start-Sleep 2
# Sharper pictures.
[void][W]::Scale(2); Start-Sleep 3
$screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
function Send-Picture($h, [string]$name) {
  $r = Rect $h; $image = New-Object Drawing.Bitmap ($r.R - $r.L), ($r.B - $r.T)
  [Drawing.Graphics]::FromImage($image).CopyFromScreen($r.L, $r.T, 0, 0, $image.Size)
  $image.Save("$Out\$name.png"); $m = New-Object IO.MemoryStream; $image.Save($m, [Drawing.Imaging.ImageFormat]::Png)
  Write-Host "PIC $name $([Convert]::ToBase64String($m.ToArray()))"
}
$e = "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer"
$p = "HKLM:\SOFTWARE\Policies\Microsoft\Windows\System"
"before: $((Get-ItemProperty $e).SmartScreenEnabled) / $((Get-ItemProperty $p -ErrorAction SilentlyContinue).EnableSmartScreen)"
Set-ItemProperty $e SmartScreenEnabled "Warn"
[void](New-Item $p -Force); Set-ItemProperty $p EnableSmartScreen 1 -Type DWord; Set-ItemProperty $p ShellSmartScreenLevel "Warn"
$url = "https://github.com/aymarri/stickybase/releases/latest/download/Stickybase-Windows-Setup.exe"
$file = "$env:USERPROFILE\Downloads\Stickybase-Windows-Setup.exe"
New-Item -ItemType Directory -Force (Split-Path $file) | Out-Null
Invoke-WebRequest $url -OutFile $file
# What a browser adds to a file that comes from the internet.
Set-Content -Path $file -Stream Zone.Identifier -Value "[ZoneTransfer]`r`nZoneId=3`r`nHostUrl=$url"
Clear-Screen; Shot "before"
Start-Process explorer.exe "`"$file`""
# It belongs to a program with another name, so this looks at the middle of the screen.
function Box { $h = [W]::At($screen.Width / 2, $screen.Height * 0.6); $r = Rect $h; if (($r.R - $r.L) -lt 1200 -and ($r.R - $r.L) -gt 300 -and (Page-Text $h) -match "protected your PC") { $h } }
$found = Wait-For { Box } 40; Start-Sleep 2; Shot "after opening"
"box: $found. windows: $((Get-Process | Where-Object MainWindowTitle | ForEach-Object { "$($_.Name): $($_.MainWindowTitle)" }) -join ' | ')"
if (-not $found) { Get-Process | Where-Object { $_.Name -match "smart|stick|consent|openwith" } | Format-Table Name, Id, MainWindowTitle | Out-String; exit 1 }
$box = Box; Page-Text $box; Send-Picture $box "first"
"class $([W]::Cls($box)) of $((Get-Process -Id ([W]::Pid($box))).Name)"
if (-not (Click-Part $box "More info")) { $r = Rect $box; Click ($r.L + 78) ($r.T + 192) }
Start-Sleep 2
Page-Text $box; Send-Picture $box "second"; Shot "after more info"
