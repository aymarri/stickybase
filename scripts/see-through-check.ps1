# Checks notes that are not solid, with the installed app on a real Windows desktop.
# For build machines only: it changes the wallpaper and leaves notes behind.
param([Parameter(Mandatory)][string]$Installer, [string]$Out = "see-through-check")
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "This script is for build machines only." }
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path

. "$PSScriptRoot/desktop-tools.ps1"
Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices;
public static class Wall {
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool SystemParametersInfoW(uint a, uint b, string c, uint d);
  public static bool Set(string file) { return SystemParametersInfoW(20, 0, file, 3); } }
"@

function Keys([string]$keys) { [System.Windows.Forms.SendKeys]::SendWait($keys); Start-Sleep -Milliseconds 300 }
# An empty part of the note, above its bottom left corner, away from text and buttons.
function Colour($h) {
  $c = [W]::Client($h); $image = New-Object Drawing.Bitmap 1, 1
  [Drawing.Graphics]::FromImage($image).CopyFromScreen($c.L + [int](6 * $s), $c.B - [int](30 * $s), 0, 0, $image.Size)
  $p = $image.GetPixel(0, 0); $image.Dispose(); @($p.R, $p.G, $p.B)
}
function Near($a, $b, [int]$by = 3) { ([math]::Abs($a[0] - $b[0]) -le $by) -and ([math]::Abs($a[1] - $b[1]) -le $by) -and ([math]::Abs($a[2] - $b[2]) -le $by) }
# A slow machine can take more than a second to shrink or open a note, most of all after a restart.
function Low { $c = [W]::Client($note); ($c.B - $c.T) -lt 60 * $s }
function Slide([string]$keys) {
  Press-Button $note 68; Start-Sleep -Milliseconds 700
  [void](Click-Part $note "Opacity of the background" "Slider"); Start-Sleep -Milliseconds 300
  Keys $keys; Start-Sleep -Milliseconds 500; Shot "the slider after $keys"
  Press-Button $note 68; Start-Sleep 1
}
# The app and its web pages, in MB of memory that nothing else shares.
function Memory {
  $ids = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -eq "stickybase.exe" -or ($_.Name -eq "msedgewebview2.exe" -and $_.CommandLine -match "stickybase") } | ForEach-Object ProcessId)
  [int]((Get-Process -Id $ids | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB)
}
# Starts the app again and keeps looking at the place of the note. Gives every colour seen there.
function Colours-At-Start {
  $c = [W]::Client($note); $x = $c.L + [int](6 * $s); $y = $c.B - [int](30 * $s)
  Stop-Process -Name stickybase -Force; Start-Sleep 2
  $image = New-Object Drawing.Bitmap 1, 1; $g = [Drawing.Graphics]::FromImage($image); $seen = [ordered]@{}
  Start-Process $exe; $watch = [Diagnostics.Stopwatch]::StartNew()
  while ($watch.ElapsedMilliseconds -lt 8000) {
    $g.CopyFromScreen($x, $y, 0, 0, $image.Size); $p = $image.GetPixel(0, 0); $k = "$($p.R),$($p.G),$($p.B)"
    if (-not $seen.Contains($k)) { $seen[$k] = $watch.ElapsedMilliseconds }
  }
  $script:note = Note; $seen
}
function Is-White([string]$k) { $v = $k -split ","; [int]$v[0] -gt 240 -and [int]$v[1] -gt 240 -and [int]$v[2] -gt 240 }

[void][W]::Resolution(1920, 1080)
$red = New-Object Drawing.Bitmap 64, 64; [Drawing.Graphics]::FromImage($red).Clear([Drawing.Color]::Red); $red.Save("$Out\red.bmp", [Drawing.Imaging.ImageFormat]::Bmp)
[void][Wall]::Set("$Out\red.bmp"); Start-Sleep 3
Clear-Screen
Start-Process $Installer -ArgumentList "/S" -Wait
$exe = "$env:LOCALAPPDATA\Stickybase\stickybase.exe"
Start-Process $exe
if (-not (Wait-For { Note } 30)) { throw "No note appeared" }
Start-Sleep 2; Clear-Screen
$note = Note; $s = [W]::GetDpiForWindow($note) / 96
$tip = Page-Text $note
Check "the first note names the keys" ($tip -match "Press Ctrl \+ Alt \+ N in any app to find something or add an item") $tip
Shot "the very first note"
[void](Click-Part $note "Dismiss" "Button"); Start-Sleep 1
Check "until that is closed" ((Page-Text $note) -notmatch "Press Ctrl") (Page-Text $note)
$c = [W]::Client($note); Click ($c.L + [int](60 * $s)) ($c.T + [int](50 * $s)); Keys "Shopping{ENTER}{ENTER}Milk"
[void](Wait-For { (Saved).notes[0].title -eq "Shopping" } 5)

"== Solid"
$paper = @(255, 226, 122); $full = Edges $note
Check "a new note is solid" ((Near (Colour $note) $paper 0) -and (Saved).notes[0].style.solid -eq 100) "$(Colour $note)"
$seen = Colours-At-Start; "  colours at the start: $(($seen.GetEnumerator() | ForEach-Object { "$($_.Key) at $($_.Value)" }) -join ' | ')"
Check "it never flashes white as it opens" (-not ($seen.Keys | Where-Object { Is-White $_ })) "$($seen.Keys)"
Check "the tip is gone after a restart" ((Page-Text $note) -notmatch "Press Ctrl") (Page-Text $note)
Start-Sleep 5; $before = Memory

"== See-through"
# 75% of the note's yellow and 25% of the red behind it.
$want = @(255, 170, 92)
Slide "{END}{LEFT 25}"
Check "the slider is saved" (Wait-For { (Saved).notes[0].style.solid -eq 75 } 5) (Read-Notes)
Check "the wallpaper shows through" (Near (Colour $note) $want) "$(Colour $note), should be $want"
Check "the note is still there, in its place" ([W]::IsWindowVisible($note) -and (Edges $note) -eq $full) "$(Edges $note), was $full"
$c = [W]::Client($note)
Check "a click still reaches it" ([W]::At($c.L + [int](6 * $s), $c.B - [int](30 * $s)) -eq $note) ([W]::Cls([W]::At($c.L + 6, $c.B - 30)))
Drag ($c.R - 3) ($c.B - 3) 120 90; Start-Sleep 1
Check "also after resizing" (Near (Colour $note) $want) "$(Colour $note)"
Shot "see-through and bigger"
$c = [W]::Client($note); Drag ($c.L + [int](40 * $s)) ($c.T + [int](12 * $s)) -300 60; Start-Sleep 1
Check "and after moving" (Near (Colour $note) $want) "$(Colour $note)"
Start-Sleep 5; $after = Memory
"  memory: $before MB when solid, $after MB when see-through"
Check "it takes about as much memory" ($after - $before -lt 40) "$before MB, then $after MB"
[W]::WinD(); Start-Sleep 2
Check "it can be seen after Win+D" (Near (Colour $note) $want) "$(Colour $note)"
[W]::WinD(); Start-Sleep 2; Clear-Screen
$seen = Colours-At-Start; "  colours at the start: $(($seen.GetEnumerator() | ForEach-Object { "$($_.Key) at $($_.Value)" }) -join ' | ')"
Check "it is still see-through after a restart" (Near (Colour $note) $want) "$(Colour $note)"
Check "and never flashes white as it opens" (-not ($seen.Keys | Where-Object { Is-White $_ })) "$($seen.Keys)"
Shot "see-through after a restart"
Press-Button $note 120; $watch = [Diagnostics.Stopwatch]::StartNew()
Check "it can be shrunk" (Wait-For { Low } 15) (Edges $note)
"  took $($watch.ElapsedMilliseconds) ms"
# A label is a little darker under the pointer.
[void][W]::SetCursorPos(5, 500); Start-Sleep 1; Shot "see-through label"
$c = [W]::Client($note); $image = New-Object Drawing.Bitmap 1, 1
[Drawing.Graphics]::FromImage($image).CopyFromScreen($c.L + 5, $c.B - 6, 0, 0, $image.Size); $p = $image.GetPixel(0, 0)
Check "its label is see-through as well" (Near @($p.R, $p.G, $p.B) $want) "$($p.R) $($p.G) $($p.B)"
Click ($c.L + [int](60 * $s)) ($c.T + [int](18 * $s))
Check "and opened" (Wait-For { -not (Low) } 15) (Edges $note)
Start-Sleep 1

"== Nothing left of the background"
$red = @(255, 0, 0); Slide "{HOME}"
Check "the slider goes down to 0" (Wait-For { (Saved).notes[0].style.solid -eq 0 } 5) (Read-Notes)
Check "only the wallpaper is left" (Near (Colour $note) $red) "$(Colour $note)"
$c = [W]::Client($note); $was = $c.L
Check "a click still reaches the note" ([W]::At($c.L + [int](6 * $s), $c.B - [int](30 * $s)) -eq $note)
Drag ($c.L + [int](40 * $s)) ($c.T + [int](12 * $s)) 100 20; Start-Sleep 1
Check "and it can be moved" ([W]::Client($note).L -eq $was + 100) (Edges $note)
$seen = Colours-At-Start
Check "it is the same after a restart" (Near (Colour $note) $red) "$(Colour $note)"
Check "without a white flash" (-not ($seen.Keys | Where-Object { Is-White $_ })) "$($seen.Keys)"
Shot "nothing left of the background"

"== Solid again"
Slide "{END}"
Check "a note can become solid again" (Near (Colour $note) $paper 0) "$(Colour $note)"
$c = [W]::Client($note); Drag ($c.R - 3) ($c.B - 3) -100 -80; Start-Sleep 1
Check "and stays so when resized" (Near (Colour $note) $paper 0) "$(Colour $note)"
Shot "solid again"

"$script:failed failed"
exit $script:failed
