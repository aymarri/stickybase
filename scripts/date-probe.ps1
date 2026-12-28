# Temporary: does the browser's own date picker work in a note?
param([Parameter(Mandatory)][string]$Installer, [string]$Out = "desktop-check")
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path
. "$PSScriptRoot/desktop-tools.ps1"
Clear-Screen
Start-Process $Installer -ArgumentList "/S" -Wait
$exe = "$env:LOCALAPPDATA\Stickybase\stickybase.exe"
Start-Process $exe
[void](Wait-For { Note } 30); Start-Sleep 3; Clear-Screen
$note = Note; $c = [W]::Client($note)
function Keys([string]$keys) { [System.Windows.Forms.SendKeys]::SendWait($keys); Start-Sleep -Milliseconds 500 }
function Due { "$((Saved).notes[0].items[0].due)" }
function All { @(Get-Process msedgewebview2, stickybase -ErrorAction SilentlyContinue | ForEach-Object { [W]::Of([int[]]@($_.Id)) } | ForEach-Object { $r = Rect $_; "$([W]::Cls($_)) $($r.L),$($r.T),$($r.R),$($r.B) top=$((([W]::GetWindowLong($_,-20)) -band 8) -ne 0)" }) -join "; " }
function State([string]$name) { "== $name"; "   due '$(Due)' front $([W]::Cls([W]::GetForegroundWindow())) is note $([W]::GetForegroundWindow() -eq $note), visible $([W]::IsWindowVisible($note)), at note middle: $([W]::At(($c.L+$c.R)/2, ($c.T+$c.B)/2) -eq $note)"; "   windows: $(All)"; $t = Page-Text $note; if ($t -match "LOG[^|]*") { "   $($Matches[0])" }; Shot $name }

[void](Click-Part $note "Item" "Edit"); Keys "Milk"; Keys "^d"; State "choice by keyboard"
[void](Click-Part $note "Pick a date" "Button"); Start-Sleep 1; State "picker open"
Keys "{RIGHT}"; State "arrow right in picker"
Keys "{DOWN}"; State "arrow down in picker"
Keys "{ENTER}"; State "enter in picker"
Keys "{ESC}"; State "escape after"

# Keyboard only, typing the date in the field.
[void](Click-Part $note "Item" "Edit"); Keys "^d"; Keys "{TAB 4}"; State "in the field"
Keys "01092027"; State "typed"; Keys "{ENTER}"; State "entered"

# Over an app.
Start-Process notepad; [void](Wait-For { Windows-Of notepad }); Start-Sleep 1
$app = @(Windows-Of notepad)[0]; [void][W]::ShowWindow($app, 9)
$mid = @([int](($c.L + $c.R) / 2), [int](($c.T + $c.B) / 2))
[void][W]::MoveWindow($app, $mid[0], $c.T, 600, 500, $true); Start-Sleep 1
Click ($c.L + 60) ($c.T + 106); Keys "^d"; Keys "{TAB 3}"; Keys " "; Start-Sleep 1; State "picker with an app over half the note"
"   app still covers: $([W]::At($c.R - 20, $mid[1]) -eq $app)"
Keys "{ESC}"; Keys "{ESC}"; "   app still covers after: $([W]::At($c.R - 20, $mid[1]) -eq $app)"
# With the desktop shown.
[W]::WinD(); Start-Sleep 2; State "desktop shown"
Click ($c.L + 60) ($c.T + 106); Keys "^d"; Keys "{TAB 3}"; Keys " "; Start-Sleep 1; State "picker while the desktop is shown"
Start-Sleep 3; State "three seconds later"
Click ($c.L - 100) ($c.B + 100); Start-Sleep 2; State "after a click on the desktop"
"   app minimised: $([W]::IsIconic($app))"
Keys "{ESC}"; [W]::WinD(); Start-Sleep 2
Stop-Process -Name notepad -Force; Clear-Screen
# Small, in the bottom right corner.
$b = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
[void][W]::MoveWindow($note, $b.Right - 204, $b.Bottom - 154, 204, 154, $true); Start-Sleep 2
$c = [W]::Client($note)
[void](Click-Part $note "Item" "Edit"); Keys "^d"; State "small choice"
Keys "{TAB 3}"; Keys " "; Start-Sleep 1; State "small picker in the corner"
Keys "{ESC}"; Keys "{ESC}"
exit 0
