# Checks notes that are shrunk to a label, with the installed app on a real Windows desktop.
# For build machines only: it changes the screen and leaves notes behind.
param([Parameter(Mandatory)][string]$Installer, [string]$Out = "label-check", [int]$Rounds = 1)
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "This script is for build machines only." }
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path

. "$PSScriptRoot/desktop-tools.ps1"

function Keys([string]$keys) { [System.Windows.Forms.SendKeys]::SendWait($keys); Start-Sleep -Milliseconds 300 }
function Labels { $ids = @(Get-Process stickybase -ErrorAction SilentlyContinue | ForEach-Object Id); if ($ids) { @([W]::LabelsOf([int[]]$ids)) } else { @() } }
function Is-Label($h) { $c = [W]::Client($h); ($c.R - $c.L) -eq [int](200 * $s) -and ($c.B - $c.T) -eq [int](36 * $s) }
function Place($h) { $c = [W]::Client($h); "$($c.L) $($c.T)" }
function Click-Label($h) { $c = [W]::Client($h); Click ($c.L + [int](60 * $s)) ($c.T + [int](18 * $s)) }
# The button is left of new, style, lock and delete.
function Shrink($h) { Press-Button $h 120; Wait-For { Is-Label $h } 5 }
function Open($h) { Click-Label $h; Wait-For { -not (Is-Label $h) } 5 }
function In-View($h) { $c = [W]::Client($h); $a = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea; $c.L -ge $a.Left -and $c.T -ge $a.Top -and $c.R -le $a.Right -and $c.B -le $a.Bottom }
function Over($h) { $c = [W]::Client($h); [W]::At($c.L + [int](60 * $s), $c.T + [int](18 * $s)) }
function Restart { Start-Sleep 1; Stop-Process -Name stickybase -Force; Start-Sleep 1; Start-Process $exe; [void](Wait-For { (Labels) -or (Note) } 20); Start-Sleep 3 }
function Same-Many([int]$times) {
  $bad = 0
  foreach ($i in 1..$times) {
    # In turns with the button and a click, and with the keys.
    if ($i % 2) { $a = Shrink $note } else { Keys "^m"; $a = Wait-For { Is-Label $note } 5 }
    $at = Place $note
    # So that no click is taken for the second one of a double click.
    Start-Sleep -Milliseconds 500
    if ($i % 2) { $b = Open $note } else { Keys "^m"; $b = Wait-For { -not (Is-Label $note) } 5 }
    if (-not $a -or -not $b -or (Edges $note) -ne $full -or $at -ne $corner) { $bad++; "  $i : shrunk $a at $at, opened $b at $(Edges $note)" }
    Start-Sleep -Milliseconds 500
  }
  $script:bad = $bad
}

[void][W]::Resolution(1920, 1080); Start-Sleep 2
$screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
Clear-Screen
Start-Process $Installer -ArgumentList "/S" -Wait
$exe = "$env:LOCALAPPDATA\Stickybase\stickybase.exe"
Start-Process $exe
if (-not (Wait-For { Note } 30)) { throw "No note appeared" }
Start-Sleep 2; Clear-Screen
$note = Note; $s = [W]::GetDpiForWindow($note) / 96
$c = [W]::Client($note); Click ($c.L + [int](60 * $s)) ($c.T + [int](50 * $s))
Keys "Shopping{ENTER}{ENTER}Milk{ENTER}Eggs"
Check "a note to try this with" (Wait-For { (Saved).notes[0].items.Count -eq 2 -and (Saved).notes[0].title -eq "Shopping" } 5) (Page-Text $note)
$full = Edges $note; $corner = Place $note; $frame = (Saved).notes[0].frame | ConvertTo-Json -Compress
"  note at $full, scale $s"

"== Shrinking and opening"
Check "the button makes it a label" (Shrink $note) (Edges $note)
Check "it is still there to see" ([W]::IsWindowVisible($note) -and (Over $note) -eq $note) ([W]::Cls((Over $note)))
Check "where the note was" ((Place $note) -eq $corner) "$(Place $note), was $corner"
Check "that is saved, apart from the note's own size" (Wait-For { (Saved).notes[0].label.shrunk -and ((Saved).notes[0].frame | ConvertTo-Json -Compress) -eq $frame } 5) (Read-Notes)
Check "it says its name and what is left" ((Page-Text $note) -match "Shopping, 2 items left") (Page-Text $note)
Shot "a label"
Start-Sleep 1
Check "a click opens it" (Open $note) (Edges $note)
Check "exactly as it was" ((Edges $note) -eq $full) "$(Edges $note), was $full"
Same-Many 20
Check "the same after 20 times" ($script:bad -eq 0) "$($script:bad) wrong"

"== The edges of a label"
[void](Shrink $note); Start-Sleep 1; $c = [W]::Client($note); $was = Edges $note
foreach ($pull in @(($c.R + 3), ($c.T + 18), 60, 0), @(($c.L + 60), ($c.B + 3), 0, 60), @(($c.R - 2), ($c.B - 1), 60, 60)) { Drag $pull[0] $pull[1] $pull[2] $pull[3] }
Check "a label can't be resized" (Is-Label $note) "$(Edges $note), was $was"
Click ($c.L + 60) ($c.T + 1)
if (Is-Label $note) { $c = [W]::Client($note); Start-Sleep 1; Click ($c.L + 60) ($c.T + 1) }
Check "a click on its very top edge opens it" (Wait-For { -not (Is-Label $note) } 5) (Edges $note)
$full = Edges $note; $corner = Place $note; Start-Sleep 1

"== Behind apps"
[void](Shrink $note); Start-Sleep 1
Open-Notepad; Start-Sleep 1; $app = @(Windows-Of notepad)[0]
[void][W]::ShowWindow($app, 3); Start-Sleep 1
Check "a label stays behind a maximised app" ((Over $note) -eq $app) ([W]::Cls((Over $note)))
[W]::WinD(); Start-Sleep 2
Check "it can be seen after Win+D" ((Over $note) -eq $note) ([W]::Cls((Over $note)))
Shot "label after Win+D"
[W]::WinD(); Start-Sleep 2; [void][W]::ShowWindow($app, 9); $c = [W]::Client($note)
# Over the right half only.
[void][W]::MoveWindow($app, $c.L + [int](110 * $s), $c.T - 40, 500, 400, $true); Start-Sleep 1
Click-Label $note; [void](Wait-For { -not (Is-Label $note) } 5); Start-Sleep 1
Check "opening it does not bring it in front of an app" ([W]::At($c.L + [int](150 * $s), $c.T + [int](60 * $s)) -eq $app) ([W]::Cls([W]::At($c.L + [int](150 * $s), $c.T + [int](60 * $s))))
[void][W]::ShowWindow($app, 6); Clear-Screen

"== Dragging"
[void](Shrink $note); Start-Sleep 1
$wrong = 0
# There, back and there again.
$ways = @(-300, 120), @(100, 60), @(-6, 0), @(150, -40), @(-80, 200)
$back = @(80, -200), @(-150, 40), @(6, 0), @(-100, -60), @(300, -120)
$all = ($ways + $back) * $Rounds + $ways
foreach ($way in $all) {
  $from = [W]::Client($note); Drag ($from.L + [int](60 * $s)) ($from.T + [int](18 * $s)) $way[0] $way[1]
  $to = [W]::Client($note)
  if (-not (Is-Label $note) -or [math]::Abs($to.L - $from.L - $way[0]) -gt 1 -or [math]::Abs($to.T - $from.T - $way[1]) -gt 1) { $wrong++; "  by $way : $($from.L),$($from.T) to $(Edges $note)" }
}
Check "dragging moves a label and never opens it" ($wrong -eq 0) "$wrong of $($all.Count) wrong"
$wrong = 0
foreach ($way in $back) {
  $from = [W]::Client($note); Drag ($from.L + [int](60 * $s)) ($from.T + [int](18 * $s)) $way[0] $way[1] $note
  $to = [W]::Client($note)
  if (-not (Is-Label $note) -or [math]::Abs($to.L - $from.L - $way[0]) -gt 1 -or [math]::Abs($to.T - $from.T - $way[1]) -gt 1) { $wrong++; "  by $way : $($from.L),$($from.T) to $(Edges $note)" }
}
Check "also when Windows ends the drag halfway" ($wrong -eq 0) "$wrong of 5 wrong"
# The button is up again before anything had time to start. The next drag has to work.
$wrong = 0
foreach ($way in $ways) {
  # From the middle, because the pointer can't go past the edge of the screen.
  $c = [W]::Client($note); Drag ($c.L + [int](60 * $s)) ($c.T + [int](18 * $s)) (800 - $c.L) (400 - $c.T)
  $c = [W]::Client($note); $x = $c.L + [int](60 * $s); $y = $c.T + [int](18 * $s)
  [void][W]::SetCursorPos($x, $y); Start-Sleep -Milliseconds 200
  [W]::mouse_event(2,0,0,0,[IntPtr]::Zero); Start-Sleep -Milliseconds 20
  [void][W]::SetCursorPos($x + $way[0], $y + $way[1]); Start-Sleep -Milliseconds 5
  [W]::mouse_event(4,0,0,0,[IntPtr]::Zero); Start-Sleep 1
  $from = [W]::Client($note); Drag ($from.L + [int](60 * $s)) ($from.T + [int](18 * $s)) 40 -30
  $to = [W]::Client($note)
  if (-not (Is-Label $note) -or [math]::Abs($to.L - $from.L - 40) -gt 1 -or [math]::Abs($to.T - $from.T + 30) -gt 1) { $wrong++; "  after $way : $($from.L),$($from.T) to $(Edges $note)" }
}
Check "and after a very quick flick" ($wrong -eq 0) "$wrong of 5 wrong"
Check "its new place is saved" (Wait-For { $p = (Saved).notes[0].label.position; $r = Rect $note; $p[0] -eq $r.L -and $p[1] -eq $r.T } 5) ((Saved).notes[0].label | ConvertTo-Json -Compress)
$spot = Place $note
Check "it opens where the label is" ((Open $note) -and (Place $note) -eq $spot) "$(Place $note), label at $spot"
Start-Sleep 1
Check "and goes back to that spot" ((Shrink $note) -and (Place $note) -eq $spot) "$(Place $note), was $spot"

"== At the edge of the screen"
$c = [W]::Client($note); Drag ($c.L + 60) ($c.T + 18) ($screen.Width - 205 - $c.L) ($screen.Height - 100 - $c.T)
$spot = Place $note; Shot "label at the edge"
Check "the label is at the edge" (([W]::Client($note)).R -gt $screen.Width - 20) (Edges $note)
Check "a note that opens there can be seen completely" ((Open $note) -and (In-View $note)) (Edges $note)
Shot "opened at the edge"; $opened = Edges $note; Start-Sleep 1
Check "its label goes back to its old spot" ((Shrink $note) -and (Place $note) -eq $spot) "$(Place $note), was $spot"

"== After a restart"
Restart; $note = (Labels)[0]
Check "it is still a label, in its place" ($note -and (Is-Label $note) -and (Place $note) -eq $spot) $(if ($note) { Edges $note } else { "no label" })
Check "and opens as before" ((Open $note) -and (Edges $note) -eq $opened) "$(Edges $note), was $opened"
$full = Edges $note; $corner = Place $note
Start-Sleep 1; Restart; $note = Note
Check "an open note comes back open, in the same place" ($note -and (Edges $note) -eq $full) "$(if ($note) { Edges $note }), was $full"

"== Another display scale"
if ([W]::Scale(2)) {
  Start-Sleep 5; Clear-Screen; $s = [W]::GetDpiForWindow($note) / 96; $big = Edges $note
  "  scale $s, note at $big"
  Check "a note can be shrunk when scaled" (Shrink $note) (Edges $note)
  Shot "label when scaled"; Start-Sleep 1
  Check "and opens as it was" ((Open $note) -and (Edges $note) -eq $big) "$(Edges $note), was $big"
  Start-Sleep 1; [void](Shrink $note)
  # Back to normal while it is a label.
  [void][W]::Scale(0); Start-Sleep 5; $s = [W]::GetDpiForWindow($note) / 96
  Check "the label shrinks along with the scale" (Is-Label $note) "$(Edges $note) at $s"
  Check "back in its old spot" ((Place $note) -eq $spot) "$(Place $note), was $spot"
  "  saved: $((Saved).notes[0].label | ConvertTo-Json -Compress) $((Saved).notes[0].frame | ConvertTo-Json -Compress)"
  Check "and the note is as it was before all that" ((Open $note) -and (Edges $note) -eq $full) "$(Edges $note), was $full"
  Start-Sleep 1
} else { "SKIP  this machine cannot change its display scale" }

"== A smaller screen, as when one is unplugged"
[void](Shrink $note); Start-Sleep 1
if ([W]::Resolution(1024, 768)) {
  Start-Sleep 4
  Check "a label moves into view" ((Is-Label $note) -and (In-View $note)) (Edges $note)
  Check "and opens in view" ((Open $note) -and (In-View $note)) (Edges $note)
  Start-Sleep 1; [void](Shrink $note)
  [void][W]::Resolution(1920, 1080)
  Check "it goes back to its spot when the screen is back" (Wait-For { (Is-Label $note) -and (Place $note) -eq $spot } 10) "$(Edges $note), was $spot"
}

"== Lining up"
$c = [W]::Client($note); Drag ($c.L + 60) ($c.T + 18) (300 - $c.L) (500 - $c.T); Start-Sleep 1
$known = @($note)
foreach ($n in "Work", "Lisbon", "Locked") {
  Click-Label $note; [void](Wait-For { -not (Is-Label $note) } 5); Start-Sleep 1
  Keys "^n"
  if (-not (Wait-For { @(Windows-Of stickybase).Count -eq 2 } 10)) { "  no new note"; continue }
  Start-Sleep 1
  $new = @(Windows-Of stickybase | Where-Object { $_ -ne $note })[0]
  Keys $n
  if ($n -eq "Locked") { Press-Button $new 42; Start-Sleep 1 }
  if (-not (Shrink $new)) { "  $n did not shrink: $(Edges $new)" }
  Start-Sleep 1
  if ($n -ne "Locked") { $c = [W]::Client($new); Drag ($c.L + 60) ($c.T + 18) (500 + 90 * $known.Count - $c.L) (200 + 130 * $known.Count - $c.T) }
  else { $locked = $new; $stays = Place $new; $c = [W]::Client($new); Drag ($c.L + 60) ($c.T + 18) -200 100 }
  $known += $new
  [void](Shrink $note); Start-Sleep 1
}
Check "the label of a locked note can't be dragged, and stays a label" ((Is-Label $locked) -and (Place $locked) -eq $stays) "$(Edges $locked), was $stays"
Check "there are four labels" ((Labels).Count -eq 4) "$((Labels).Count)"
Shot "four labels"
$order = @($known | Where-Object { $_ -ne $locked } | Sort-Object { ([W]::Client($_)).T })
$done = { $x = @($order | ForEach-Object { ([W]::Client($_)).L } | Select-Object -Unique); $x.Count -eq 1 -and $x[0] -gt 1600 }
Check "Line up labels puts them in one column on the right" (Pick-From-Menu "Line up labels" $done) "$($order | ForEach-Object { Place $_ })"
Start-Sleep 1; Shot "lined up"
Check "in the same order" ((@($order | ForEach-Object { ([W]::Client($_)).T }) -join ",") -eq (@($order | ForEach-Object { ([W]::Client($_)).T } | Sort-Object) -join ",")) "$($order | ForEach-Object { Place $_ })"
Check "the locked one stays" ((Place $locked) -eq $stays) "$(Place $locked), was $stays"
$apart = $true; foreach ($a in $known) { foreach ($b in $known) { if ($a -ne $b) { $p = [W]::Client($a); $q = [W]::Client($b); if ($p.L -lt $q.R -and $q.L -lt $p.R -and $p.T -lt $q.B -and $q.T -lt $p.B) { $apart = $false } } } }
Check "none lies on another" $apart "$($known | ForEach-Object { Edges $_ })"
$places = "$($known | ForEach-Object { Place $_ })"
$all = @((Labels).Count, (Pick-From-Menu "Hide notes" { (Labels).Count -eq 0 }), (Pick-From-Menu "Show notes" { (Labels).Count -eq 4 }))
Check "labels can be hidden and shown" ($all[1] -and $all[2] -and "$($known | ForEach-Object { Place $_ })" -eq $places) "$all, $($known | ForEach-Object { Place $_ })"

"== Find or add"
[void](Pick-From-Menu "Find or add" { Windows-Of stickybase }); Start-Sleep 1
$find = @(Windows-Of stickybase)[0]
Keys "eggs"; Start-Sleep 1
[void](Click-Part $find "Eggs" "CheckBox")
Check "it can tick an item on a label" (Wait-For { (Page-Text $note) -match "Shopping, 1 item left" } 5) (Page-Text $note)
[void](Click-Part $find "Find" "Edit"); Keys "^a"; Keys "milk"; Start-Sleep 1; Shot "find or add"
[void](Click-Part $find "Milk" "Button")
Check "going to an item opens its note" (Wait-For { -not (Is-Label $note) -and [W]::GetForegroundWindow() -eq $note } 10) "$(Edges $note), front $([W]::Cls([W]::GetForegroundWindow()))"
Start-Sleep 1; Shot "opened from Find or add"
Keys "{END}!"
Check "with the keyboard in the item" (Wait-For { (Saved).notes[0].items[0].text -eq "Milk!" } 5) ((Saved).notes[0].items | ConvertTo-Json -Compress)

"== Deleting"
$spot = Place $note
Press-Button $note 16
Check "a note that was a label can be deleted" (Wait-For { @((Saved).notes).Count -eq 3 } 5)
Start-Sleep 6
Check "and comes back" ((Pick-From-Menu "Bring back deleted note" { Windows-Of stickybase }) -and (Wait-For { @((Saved).notes).Count -eq 4 } 5))
Start-Sleep 2; $note = @(Windows-Of stickybase)[0]
Check "in the same place" ((Place $note) -eq $spot) "$(Place $note), was $spot"

"$script:failed failed"
exit $script:failed
