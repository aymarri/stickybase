# Runs the installed app on a real Windows desktop and checks where its note is.
# This does not replace a person looking at their own screen.
# It opens and closes apps, restarts Explorer and deletes saved notes, so do not
# run it on a computer you use.
param([Parameter(Mandatory)][string]$Installer, [string]$Out = "desktop-check")
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "This script is for build machines only." }
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path

. "$PSScriptRoot/desktop-tools.ps1"

Clear-Screen

Start-Process $Installer -ArgumentList "/S" -Wait
$exe = "$env:LOCALAPPDATA\Stickybase\stickybase.exe"
Check "installs for this user" (Test-Path $exe)
Start-Process $exe
Check "a note appears by itself" (Wait-For { Note } 30)
Start-Sleep 2
Clear-Screen
$note = Note; $r = [W]::Client($note); $s = [W]::GetDpiForWindow($note) / 96
$mid = @([int](($r.L + $r.R) / 2), [int](($r.T + $r.B) / 2))
"  note at $($r.L),$($r.T) size $($r.R - $r.L)x$($r.B - $r.T) scale $s class $([W]::Cls($note))"
$ex = [W]::GetWindowLong($note, -20)
Check "no taskbar or Alt+Tab entry" ((($ex -band 0x80) -ne 0) -and (($ex -band 0x40000) -eq 0)) ("style {0:x}" -f $ex)
Check "not always on top" (($ex -band 8) -eq 0)
Shot "first run"
Check "nothing covers it to begin with" ([W]::At($mid[0], $mid[1]) -eq $note) ([W]::Cls([W]::At($mid[0], $mid[1])))

# An app over the right half of the note leaves the left half to click on.
Open-Notepad
Start-Sleep 1
$app = @(Windows-Of notepad)[0]
[void][W]::ShowWindow($app, 9)
[void][W]::MoveWindow($app, $mid[0], $r.T, 600, 500, $true)
Start-Sleep 1
$right = $r.R - [int](20 * $s)
Check "stays behind a normal app" ([W]::At($right, $mid[1]) -eq $app) ([W]::Cls([W]::At($right, $mid[1])))
Click ($r.L + [int](40 * $s)) ($r.T + [int](50 * $s))
Check "a click gives it the keyboard" ([W]::GetForegroundWindow() -eq $note) ([W]::Cls([W]::GetForegroundWindow()))
Check "a click does not bring it forward" ([W]::At($right, $mid[1]) -eq $app)
[System.Windows.Forms.SendKeys]::SendWait("Desktop check")
Check "typing is saved" (Wait-For { (Saved).notes[0].title -eq "Desktop check" } 5) "$((Saved).notes[0].title)"
$tick = @(($r.L + [int](31 * $s)), ($r.T + [int](106 * $s)))
Click $tick[0] $tick[1]
Check "a tick is saved" (Wait-For { (Saved).notes[0].items[0].done } 5)
Check "still behind after typing and ticking" ([W]::At($right, $mid[1]) -eq $app)
Shot "behind an app"

[void][W]::ShowWindow($app, 3); Start-Sleep 1
Check "stays behind a maximised app" ([W]::At($mid[0], $mid[1]) -eq $app)

[W]::WinD(); $from = Get-Date
$back = Wait-For { [W]::At($mid[0], $mid[1]) -eq $note } 6
Check "visible after Win+D" $back ([W]::Cls([W]::At($mid[0], $mid[1])))
"  took $([int]((Get-Date) - $from).TotalMilliseconds) ms"
Start-Sleep 3
Check "still visible 3 seconds later" ([W]::At($mid[0], $mid[1]) -eq $note)
Shot "after Win+D"
Click $tick[0] $tick[1]
Check "can be ticked while the desktop is shown" (Wait-For { -not (Saved).notes[0].items[0].done } 5)
$over = [W]::At($mid[0], $mid[1])
if ($over -ne $note) {
  "  covered by $([W]::Cls($over)) of $((Get-Process | Where-Object MainWindowHandle -eq $over).ProcessName), note visible: $([W]::IsWindowVisible($note))"
  Shot "covered after a click"
  $from = Get-Date
  "  came back: $(Wait-For { [W]::At($mid[0], $mid[1]) -eq $note } 5) after $([int]((Get-Date) - $from).TotalMilliseconds) ms"
}
Check "still visible after that click" ($over -eq $note) ([W]::Cls($over))

Start-Process charmap
[void](Wait-For { Windows-Of charmap }); Start-Sleep 1
$new = @(Windows-Of charmap)[0]; $c = Rect $new
[void][W]::MoveWindow($new, $r.L - 50, $r.T, $c.R - $c.L, $c.B - $c.T, $true); Start-Sleep 1
Check "an app opened from the desktop covers it" ([W]::At($mid[0], $mid[1]) -eq $new) ([W]::Cls([W]::At($mid[0], $mid[1])))
Stop-Process -Name charmap -Force; Start-Sleep 1
[void][W]::ShowWindow($app, 3); Start-Sleep 2
# The machine's own terminal can come forward here too. The note must be behind that as well.
$over = [W]::At($mid[0], $mid[1])
Check "goes back behind apps" ($over -ne $note -and [W]::Cls($over) -notin "Progman", "WorkerW" -and -not [W]::IsIconic($app)) (Front $mid[0] $mid[1])
# If Windows opens something of its own in between, the second press hides the desktop's
# apps again instead of returning them, and there is no app to be behind.
foreach ($try in 1..3) {
  [W]::WinD(); Start-Sleep 2; [W]::WinD(); Start-Sleep 2
  if (-not [W]::IsIconic($app)) { break }
  "  apps did not come back, trying again"
  Clear-Screen -KeepApps
  [void][W]::ShowWindow($app, 3); Start-Sleep 2
}
Check "behind apps after Win+D twice" ([W]::At($mid[0], $mid[1]) -eq $app) (Front $mid[0] $mid[1])

Stop-Process -Name explorer -Force
if (-not (Wait-For { Get-Process explorer -ErrorAction SilentlyContinue } 5)) { Start-Process explorer }
Start-Sleep 6
Clear-Screen -KeepApps
[void][W]::ShowWindow($app, 3); Start-Sleep 2
Check "behind apps after Explorer restarts" ([W]::At($mid[0], $mid[1]) -eq $app) (Front $mid[0] $mid[1])
[W]::WinD()
Check "visible after Explorer restarts and Win+D" (Wait-For { [W]::At($mid[0], $mid[1]) -eq $note } 6) ([W]::Cls([W]::At($mid[0], $mid[1])))
Shot "after Explorer restart"

Drag ($r.L + [int](30 * $s)) ($r.T + [int](14 * $s)) -200 100
$m = [W]::Client($note)
Check "can be dragged" ([math]::Abs($m.L - $r.L + 200) -le 5 -and [math]::Abs($m.T - $r.T - 100) -le 5) "now $($m.L),$($m.T)"
Drag ($m.R - 5) ($m.B - 5) 60 40
$big = [W]::Client($note)
Check "can be resized by its corner" ([math]::Abs($big.R - $m.R - 60) -le 8 -and [math]::Abs($big.B - $m.B - 40) -le 8) (Edges $note)

Clear-Screen
Press-Button $note 42
Check "the padlock is saved" (Wait-For { (Saved).notes[0].locked } 5)
Start-Sleep 1
$at = @([int](($big.L + $big.R) / 2), [int](($big.T + $big.B) / 2))
Check "the note is still there after locking" ([W]::IsWindowVisible($note) -and [W]::At($at[0], $at[1]) -eq $note)
$before = Edges $note
Drag ($big.L + 30) ($big.T + 14) -100 50
Drag ($big.R - 5) ($big.B - 5) 40 40
Drag ($big.R + 2) ($big.T + 100) 40 0
Check "a locked note does not move or resize" ((Edges $note) -eq $before) "$before to $(Edges $note)"
Shot "locked"
Press-Button $note 42
Check "it unlocks again" (Wait-For { -not (Saved).notes[0].locked } 5)
Check "and is still there" ([W]::IsWindowVisible($note))
Drag ($big.L + 30) ($big.T + 14) -40 20
Check "and moves again" ((Edges $note) -ne $before)

Clear-Screen
Press-Button $note 94
Check "a new note opens" (Wait-For { @(Windows-Of stickybase).Count -eq 2 } 10)
Start-Sleep 2
$second = @(Windows-Of stickybase | Where-Object { $_ -ne $note })[0]
Check "a new note has the keyboard" ($second -and [W]::GetForegroundWindow() -eq $second) ([W]::Cls([W]::GetForegroundWindow()))
[System.Windows.Forms.SendKeys]::SendWait("x")
Check "typing goes into the new note" (Wait-For { (Saved).notes[1].title -eq "x" } 5)
[System.Windows.Forms.SendKeys]::SendWait("{BACKSPACE}")
[void](Wait-For { (Saved).notes[1].title -eq "" } 5)
# These machines open windows of their own at times, and a click can get lost to one. A note
# that stays would lie over the first one and spoil everything after it. So this tries once
# more, and says and shows what was in the way.
function Delete-Note($h, [scriptblock]$worked) {
  foreach ($try in 1..2) {
    if ($h) { Press-Button $h 16 }
    if (Wait-For $worked 5) { return $true }
    Write-Host "  the click did not delete the note, try $try. In front: $([W]::Cls([W]::GetForegroundWindow()))"
    Shot "delete click lost"
  }
  $false
}
Check "a blank note is deleted at once" (Delete-Note $second { @(Windows-Of stickybase).Count -eq 1 })
Check "a deleted note leaves the file" (Delete-Note $note { @((Saved).notes).Count -eq 0 })
# Undo is there for only 5 seconds, so nothing slow may come before this.
[System.Windows.Forms.SendKeys]::SendWait("{ENTER}")
Check "undo brings it back" (Wait-For { (Saved).notes[0].title -eq "Desktop check" } 5)

# The cross, and the message going away by itself. The icon's menu brings the note back each time.
Start-Sleep 1
$place = Edges $note; $all = @((Saved).notes)[0] | ConvertTo-Json -Depth 9 -Compress
# The first look at a window's parts is slow, and there is no time for that afterwards.
[void](Page-Text $note)
[void](Delete-Note $note { @((Saved).notes).Count -eq 0 })
$from = Get-Date
$clicked = Click-Part $note "Close now" "Button"
$gone = Wait-For { -not (Note) } 3; $took = ((Get-Date) - $from).TotalSeconds
Check "the cross closes a deleted note at once" ($clicked -and $gone -and $took -lt 4.5) "clicked $clicked, gone $gone, took $took s"
Check "and it stays out of the file" (@((Saved).notes).Count -eq 0)
Check "the icon's menu brings it back" (Pick-From-Menu "Bring back deleted note" { Note })
Start-Sleep 3; $note = Note
Check "with everything on it" ((@((Saved).notes)[0] | ConvertTo-Json -Depth 9 -Compress) -eq $all -and (Edges $note) -eq $place) "$(Edges $note), was $place"
# A double click on the bin deletes the note, but must not close the message as well.
$c = [W]::Client($note); [void][W]::SetCursorPos($c.R - [int](16 * $s), $c.T + [int](14 * $s)); Start-Sleep -Milliseconds 300
foreach ($press in 1..2) { [W]::mouse_event(2,0,0,0,[IntPtr]::Zero); Start-Sleep -Milliseconds 40; [W]::mouse_event(4,0,0,0,[IntPtr]::Zero); Start-Sleep -Milliseconds 120 }
$from = Get-Date
Check "a double click on the bin deletes it" (Wait-For { @((Saved).notes).Count -eq 0 } 3)
Shot "deleted"
Check "and leaves the message with Undo" ([bool](Note))
$gone = Wait-For { -not (Note) } 8; $took = ((Get-Date) - $from).TotalSeconds
Check "the message goes by itself after 5 seconds" ($gone -and $took -gt 4 -and $took -lt 8) "gone $gone after $took s"
[void](Pick-From-Menu "Bring back deleted note" { Note })
Start-Sleep 3; $note = Note
Check "and the menu brings that one back too" ((@((Saved).notes)[0] | ConvertTo-Json -Depth 9 -Compress) -eq $all) "$((Saved).notes | ConvertTo-Json -Depth 9 -Compress)"

# Hiding the headings, and dragging an item to where the title was.
Clear-Screen
$c = [W]::Client($note)
function Order { (@((Saved).notes[0].items) | ForEach-Object text) -join "," }
# Typing can get lost in the same way as a click. Only try again if none of it arrived.
foreach ($try in 1..2) {
  Click ($c.L + [int](120 * $s)) ($c.T + [int](106 * $s))
  [System.Windows.Forms.SendKeys]::SendWait("one{ENTER}two{ENTER}three")
  $typed = Wait-For { (Order) -eq "one,two,three" } 5
  if ($typed -or (Order)) { break }
  "  the typing did not arrive, try $try. In front: $([W]::Cls([W]::GetForegroundWindow()))"
  Clear-Screen
}
Check "items are typed" $typed (Order)
$text = (Saved).notes[0].title
# What is in each copy of the notes, for when one is not what it should be.
$folder = "$env:APPDATA\io.github.aymarri.stickybase\backups"
function Show-Copies([string]$when) {
  "  copies $when, at $([DateTime]::UtcNow.ToString('HH:mm:ss')) in $((tzutil /g)):"
  foreach ($file in @(Get-ChildItem $folder -ErrorAction SilentlyContinue)) {
    $items = try { @((Get-Content $file.FullName -Raw | ConvertFrom-Json).notes[0].items) | ForEach-Object { "$($_.text) $($_.due)".Trim() } } catch { "unreadable" }
    "    $($file.Name), written $($file.LastWriteTimeUtc.ToString('HH:mm:ss')): $($items -join ',')"
  }
}
[void](Click-Part $note "Hide title" "Button")
Check "the button on the title hides it and keeps its text" (Wait-For { $n = (Saved).notes[0]; $n.hideTitle -and $n.title -and $n.title -eq $text } 5)
[void](Click-Part $note "Hide subheading" "Button")
Check "the subheading can be hidden too" (Wait-For { (Saved).notes[0].hideSubheading } 5)
Shot "headings hidden"
function Drag-Last-To([int]$y) {
  $grip = @(Parts $note "Reorder")[-1]
  if (-not $grip) { return "no handle found" }
  $at = Middle $grip
  Drag $at[0] $at[1] 0 ($y - $at[1])
}
$c = [W]::Client($note)
Drag-Last-To ($c.T + [int](42 * $s))
Check "an item can be dragged to the very top" (Wait-For { (Order) -eq "three,one,two" } 5) (Order)
Drag-Last-To ($c.T + [int](10 * $s))
Check "also when it is dropped on the bar" (Wait-For { (Order) -eq "two,three,one" } 5) (Order)
Check "the note itself did not move" ((Edges $note) -eq "$($c.L) $($c.T) $($c.R) $($c.B)") (Edges $note)
$top = @(Parts $note "Item")[0]
Check "it is where the title was" ($top -and (Middle $top)[1] -lt ($c.T + [int](60 * $s))) "$(if ($top) { (Middle $top)[1] - $c.T })"
Shot "dragged to the top"
Stop-Process -Name stickybase -Force; Start-Sleep 1; Start-Process $exe
[void](Wait-For { Note } 20); Start-Sleep 3
$note = Note
Check "still first after a restart" ((Order) -eq "two,three,one" -and (Saved).notes[0].hideTitle) (Order)
Check "and the title is still hidden" (@(Parts $note "Show title" "Button").Count -eq 1 -and @(Parts $note "Hide title" "Button").Count -eq 0)
[void](Click-Part $note "Show title" "Button")
[void](Click-Part $note "Look and layout" "Button")
[void](Click-Part $note "Subheading" "CheckBox")
Check "both can be shown again" (Wait-For { $n = (Saved).notes[0]; -not $n.hideTitle -and -not $n.hideSubheading } 5)
Check "with the same text and order" ((Saved).notes[0].title -eq $text -and (Order) -eq "two,three,one") (Order)
Shot "headings shown again"
Show-Copies "after the first restart"
[void](Click-Part $note "Look and layout" "Button")

# Undo, the arrow keys, finished items and links.
Clear-Screen
function States { (@((Saved).notes[0].items) | ForEach-Object { "$(if ($_.done) { '*' })$($_.text)" }) -join "," }
function Has([string]$items) { Wait-For { (States) -eq $items } 5 }
function Keys([string]$keys) { [System.Windows.Forms.SendKeys]::SendWait($keys); Start-Sleep -Milliseconds 300 }
function Click-Last([string]$name, [string]$kind) {
  $found = @(Parts $note $name $kind)[-1]
  if ($found) { $at = Middle $found; Click $at[0] $at[1] } else { Write-Host "  did not find '$name'" }
}
[void](Click-Part $note "Delete item" "Button")
Check "the cross deletes an item" (Has "three,one") (States)
Shot "item deleted"
Click-Last "Undo" "Button"
Check "Undo in the message puts it back in its place" (Has "two,three,one") (States)
Keys "^y"; Check "Ctrl+Y deletes it again" (Has "three,one") (States)
Keys "^z"; Check "Ctrl+Z puts it back" (Has "two,three,one") (States)
Keys "{HOME}{DOWN}x"; Check "the down arrow goes to the next item" (Has "two,xthree,one") (States)
Keys "{BACKSPACE}{BACKSPACE}"; Check "Backspace at the start joins two items" (Has "twothree,one") (States)
[void](Click-Part $note "Undo" "Button")
Check "the arrow at the top takes that back" (Has "two,three,one") (States)
[void](Click-Part $note "Look and layout" "Button")
[void](Click-Part $note "Move finished items to the bottom" "CheckBox")
Shot "finished to the bottom"
[void](Click-Part $note "Look and layout" "Button")
[void](Click-Part $note "Done" "CheckBox")
Check "a ticked item moves to the bottom" (Has "three,one,*two") (States)
[void](Click-Part $note "Done" "CheckBox")
Check "so does the next one" (Has "one,*two,*three") (States)
[void](Click-Part $note "Clear finished" "Button")
Check "finished items can be cleared" (Has "one") (States)
Click-Last "Undo" "Button"
Check "and brought back" (Has "one,*two,*three") (States)
Shot "finished items"
[void](Click-Part $note "Untick all" "Button")
Check "all can be unticked" (Has "one,two,three") (States)
[void](Click-Part $note "Look and layout" "Button")
[void](Click-Part $note "Move finished items to the bottom" "CheckBox")
[void](Click-Part $note "Look and layout" "Button")
[void](Click-Part $note "Item" "Edit")
Keys "{END} www.example.com"
Check "an address gets a button" (Wait-For { @(Parts $note "Open https://www.example.com/" "Button").Count -eq 1 } 5)
Shot "link"
[void](Click-Part $note "Open https://www.example.com/" "Button")
Check "that opens the browser" (Wait-For { (Windows-Of msedge) -or (Windows-Of chrome) -or (Windows-Of firefox) } 30)
Start-Sleep 2; Stop-Process -Name msedge, chrome, firefox -Force -ErrorAction SilentlyContinue; Clear-Screen
[void](Click-Part $note "Item" "Edit")
# One time too many also undoes the switch above, so a slow machine gets time to save first.
foreach ($try in 1..4) { if (Wait-For { (States) -eq "one,two,three" } 3) { break }; Keys "^z" }
Check "the address can be undone too" (Has "one,two,three") (States)

# No letter may get lost while the note has the keyboard. Something else on these machines
# sometimes takes it, and then the letters go there.
$lost = 0; $taken = 0
foreach ($try in 1..30) {
  [void](Click-Part $note "Item" "Edit"); Keys "{END} www.example.com"
  if (-not (Wait-For { (States) -like "* www.example.com,*" } 3)) {
    $front = [W]::GetForegroundWindow(); $owner = (Get-Process -Id ([W]::Pid($front)) -ErrorAction SilentlyContinue).Name
    if ($front -eq $note) { $lost++ } else { $taken++ }
    "  try $try arrived as '$(States)', in front: $([W]::Cls($front)) of $owner"
    Clear-Screen; [void](Click-Part $note "Item" "Edit")
  }
  foreach ($back in 1..4) { Keys "^z"; if (Wait-For { (States) -eq "one,two,three" } 3) { break } }
}
Check "no letter is lost in 30 tries" ($lost -eq 0) "$($lost + $taken) lost. Afterwards the note was in front $lost times, and something else $taken times"
Check "and all of it can be undone" (Has "one,two,three") (States)
Check "finished items stay where they are again" (-not (Saved).notes[0].finishedLast)

# Dates. The day is read from the clock of this machine, as the note does.
function Dates { (@((Saved).notes[0].items) | ForEach-Object { "$($_.text) $($_.due)".Trim() }) -join "," }
function Has-Dates([string]$items) { Wait-For { (Dates) -eq $items } 5 }
function Day($date) { $date.ToString("yyyy-MM-dd") }
function Full($date) { $date.ToString("dddd d MMMM yyyy", [Globalization.CultureInfo]::InvariantCulture) }
$date = Get-Date
[void](Click-Part $note "Item" "Edit"); Keys "{DOWN}"; Keys "^d"
Shot "choosing a date"
[void](Click-Part $note "Tomorrow" "Button")
Check "Ctrl+D and a click give an item a date" (Has-Dates "one,two $(Day $date.AddDays(1)),three") (Dates)
Check "it has a label" (Wait-For { @(Parts $note "Due $(Full $date.AddDays(1))" "Button").Count -eq 1 } 5) (Page-Text $note)
Keys "^z"; Check "the date can be undone" (Has-Dates "one,two,three") (Dates)
Keys "^d"; [void](Click-Part $note "Pick a date" "Button")
Shot "calendar"
Keys "{DOWN}{RIGHT}"; Keys "{ENTER}"
Check "a day can be picked in the calendar with the arrow keys" (Has-Dates "one,two $(Day $date.AddDays(8)),three") (Dates)
Keys "^d"; [void](Click-Part $note "Pick a date" "Button"); [void](Click-Part $note (Full $date.AddDays(9)) "Button")
Check "and with a click" (Has-Dates "one,two $(Day $date.AddDays(9)),three") (Dates)
Keys "^d"; [void](Click-Part $note "Remove date" "Button")
Check "and removed" (Has-Dates "one,two,three") (Dates)
Keys "^d"; Keys "{ENTER}"
Check "and set with only the keyboard, with the cursor back in the item" (Has-Dates "one,two $(Day $date),three") (Dates)
Keys "^d"; Keys "{ESC}"; Keys "!"
Check "Escape closes the choice and typing goes on" (Has-Dates "one,two! $(Day $date),three") (Dates)
Keys "{BACKSPACE}"; [void](Has-Dates "one,two $(Day $date),three")
Shot "a date"
Show-Copies "before the time zone changes"
# Another time zone, 26 hours further on, stands in for midnight. Nobody touches the note.
$zone = (Get-TimeZone).Id
tzutil /s "Dateline Standard Time"; [W]::ClockChanged()
[void](Click-Part $note "Item" "Edit"); Keys "{DOWN}"; Start-Sleep 65
Keys "^d"; Keys "{ENTER}"; $there = [DateTime]::UtcNow.AddHours(-12)
Check "today is the day in this time zone" (Has-Dates "one,two $(Day $there),three") (Dates)
Show-Copies "in the first time zone"
[void][W]::SetCursorPos(5, 400)
$written = (Get-Item "$env:APPDATA\io.github.aymarri.stickybase\notes.json").LastWriteTimeUtc
tzutil /s "Line Islands Standard Time"; [W]::ClockChanged(); $from = Get-Date
Check "a label turns late by itself when the day changes" (Wait-For { @(Parts $note "Late. Due $(Full $there)" "Button").Count -eq 1 } 75) (Page-Text $note)
"  took $([int]((Get-Date) - $from).TotalSeconds) s"
Check "and that saves nothing" ((Get-Item "$env:APPDATA\io.github.aymarri.stickybase\notes.json").LastWriteTimeUtc -eq $written)
Shot "late"
tzutil /s $zone; [W]::ClockChanged(); Start-Sleep 1
# PowerShell remembers the other zone, and would read the wrong day from the clock below.
[TimeZoneInfo]::ClearCachedData()
Stop-Process -Name stickybase -Force; Start-Sleep 1; Start-Process $exe
[void](Wait-For { Note } 20); Start-Sleep 3; $note = Note
Show-Copies "back in the own time zone"
Check "the date is there after a restart" (Has-Dates "one,two $(Day $there),three") (Dates)

# Copying a note as text, and pasting it in Notepad.
$letters = "Caf`u{e9} `u{65e5}`u{672c} `u{1f44d}"
[void](Click-Part $note "Item" "Edit"); Keys "{DOWN 2}{END}"; Set-Clipboard " $letters"; Keys "^v"
[void](Has "one,two,three $letters")
$before = @(Windows-Of stickybase).Count + @(Windows-Of msedgewebview2).Count
Keys "^+c"
Check "Ctrl+Shift+C says that it copied" (Wait-For { @(Parts $note "Copied").Count -ge 1 } 3) (Page-Text $note)
Check "and opens no developer tools" (@(Windows-Of stickybase).Count + @(Windows-Of msedgewebview2).Count -eq $before)
Shot "copied"
$file = "$env:TEMP\copied.txt"
function Pasted {
  Set-Content $file "" -NoNewline
  Open-Notepad $file; [void](Wait-For { Front-Is (@(Windows-Of notepad)[0]) } 10); Start-Sleep 2
  Keys "^a"; Keys "^v"; Keys "^s"; [void](Wait-For { (Get-Item $file).Length -gt 0 } 5)
  Stop-Process -Name notepad -Force; Start-Sleep 1
  (Get-Content $file -Encoding utf8) -join "/"
}
function Front-Is($h) { Wait-For { $h -and [W]::GetForegroundWindow() -eq $h } 5 }
$lines = "$text/$(if ((Saved).notes[0].subheading) { "$((Saved).notes[0].subheading)/" })/[ ] one/[ ] two (due $($there.ToString('ddd d MMM yyyy', [Globalization.CultureInfo]::InvariantCulture)))/[ ] three $letters"
$pasted = Pasted
Check "Notepad gets every line and letter" ($pasted -eq $lines) "$pasted, not $lines"
Set-Clipboard "x"
[void](Click-Part $note "Look and layout" "Button"); [void](Click-Part $note "Copy as text" "Button"); Start-Sleep 1
Check "the button in the panel copies the same" (((Get-Clipboard) -join "/") -eq $lines) "$((Get-Clipboard) -join '/')"
[void](Click-Part $note "Item" "Edit"); Keys "^z"
Check "copying is not a step to undo" (Has "one,two,three") (States)

# All settings, from the panel.
function Settings-Page { @(Windows-Of stickybase | Where-Object { $_ -ne $note })[0] }
function All-Settings { [void](Click-Part $note "Look and layout" "Button"); [void](Click-Part $note "All settings" "Button") }
function Is-Settings { (Wait-For { Settings-Page } 10) -and (Front-Is (Settings-Page)) -and -not [W]::IsIconic((Settings-Page)) -and (Wait-For { (Page-Text (Settings-Page)) -match "Copies of your notes" } 5) }
All-Settings
Check "All settings opens Settings with the keyboard in it" (Is-Settings) ([W]::Cls([W]::GetForegroundWindow()))
Shot "all settings"
# Beside the note, so that a click can reach it.
[void][W]::MoveWindow((Settings-Page), 0, 0, [int](400 * $s), [int](600 * $s), $true); Start-Sleep 1
[void](Click-Part $note "Look and layout" "Button")
$first = Front-Is $note
$clicked = Click-Part $note "All settings" "Button"
Check "also when it is open already" ($first -and $clicked -and (Is-Settings)) "note in front: $first, clicked: $clicked, $([W]::Cls([W]::GetForegroundWindow()))"
[void][W]::ShowWindow((Settings-Page), 6); Start-Sleep 1
[void](Click-Part $note "Look and layout" "Button"); Keys "{TAB 16}"; Keys "{ENTER}"
Check "and when it is minimised, with only the keyboard" (Is-Settings) ([W]::Cls([W]::GetForegroundWindow()))
[W]::Close((Settings-Page)); [void](Wait-For { -not (Settings-Page) } 5)
Clear-Screen

# A deleted note, after quitting.
$all = @((Saved).notes)[0] | ConvertTo-Json -Depth 9 -Compress
Press-Button $note 16
Check "the note is deleted" (Wait-For { @((Saved).notes).Count -eq 0 } 5)
Check "it quits from the icon's menu" (Pick-From-Menu "Quit Stickybase" { -not (Get-Process stickybase -ErrorAction SilentlyContinue) })
Start-Process $exe; Start-Sleep 5
Check "a deleted note stays away after a restart" (-not (Note))
Check "and can still be brought back" (Pick-From-Menu "Bring back deleted note" { Note } "menu")
Start-Sleep 3; $note = Note
Check "with everything on it, in the same place" ((@((Saved).notes)[0] | ConvertTo-Json -Depth 9 -Compress) -eq $all -and (Edges $note) -eq "$($c.L) $($c.T) $($c.R) $($c.B)") "$(Edges $note), $((Saved).notes | ConvertTo-Json -Depth 9 -Compress)"

# Going back to the copy that was made before today's first change after a restart.
function Page { @(Windows-Of stickybase | Where-Object { $_ -ne $note })[0] }
function Use-Copy([string]$like) {
  $names = Wait-For { $script:copy = @([regex]::Matches((Page-Text (Page)), "Use these notes: [^|]*") | ForEach-Object { $_.Value.Trim() } | Where-Object { $_ -like $like })[0]; $script:copy } 10
  if (-not $names) { Write-Host "  there is no copy like $like in: $(Page-Text (Page))"; return }
  "  $($script:copy)"
  [void](Click-Part (Page) $script:copy "Button")
  Shot "going back"
  [void](Click-Part (Page) "Replace my notes" "Button")
}
$now = States
Check "Settings opens from the icon's menu" (Pick-From-Menu "Settings" { Page })
Start-Sleep 2; Shot "settings"
Show-Copies "before going back"
# The other time zone may have had another day, with a copy of its own. This is the newest one.
$daily = @(Get-ChildItem $folder -Filter "notes-$(Day (Get-Date)).json")
Check "there is a daily copy" ($daily.Count -eq 1) "$((Get-ChildItem $folder).Name)"
$then = (@((Get-Content $daily[0].FullName -Raw | ConvertFrom-Json).notes[0].items) | ForEach-Object { "$(if ($_.done) { '*' })$($_.text)" }) -join ","
"  now $now, in the copy $then"
Use-Copy "Use these notes: *day *"
Check "the notes from the copy come back" ((Has $then) -and $then -ne $now) (States)
Check "in the same window" ([W]::IsWindowVisible($note) -and (Wait-For { @(Parts $note "Item" "Edit").Count -eq @($then -split ",").Count } 5))
$page = Page; [void][W]::ShowWindow($page, 6); Start-Sleep 1
[void](Click-Part $note "Item" "Edit"); Keys "{END}!"
Check "and typing in it is saved" (Wait-For { (States) -like "*!*" } 5) (States)
[void][W]::ShowWindow($page, 9); Start-Sleep 1
Use-Copy "*Before you went back*"
Check "going back can be undone" (Has $now) (States)
Check "with the date" ((Dates) -eq "one,two $(Day $there),three") (Dates)
[void](Click-Part (Page) "Remove deleted notes and old copies" "Button")
[void](Click-Part (Page) "Remove for good" "Button")
Check "old copies can be removed" (Wait-For { @(Get-ChildItem $folder).Count -eq 0 } 5) "$(Get-ChildItem $folder)"
Check "and the notes stay" ((States) -eq $now) (States)
Shot "copies removed"
[W]::Close((Page)); Start-Sleep 1

# Find or add, from inside another app.
function Front-Is($h) { Wait-For { $h -and [W]::GetForegroundWindow() -eq $h } 5 }
Clear-Screen
Open-Notepad; Start-Sleep 1
$app = @(Windows-Of notepad)[0]
[void][W]::ShowWindow($app, 3); Start-Sleep 1
$c = [W]::Client($note); $mid = @([int](($c.L + $c.R) / 2), [int](($c.T + $c.B) / 2))
$from = Get-Date; [System.Windows.Forms.SendKeys]::SendWait("^%n")
Check "Ctrl+Alt+N opens Find or add over another app" (Wait-For { Page } 10)
Check "and gives it the keyboard" (Front-Is (Page)) ([W]::Cls([W]::GetForegroundWindow()))
"  took $([int]((Get-Date) - $from).TotalMilliseconds) ms"
Start-Sleep 1; Shot "find or add"
Keys "from "
Start-Process charmap; [void](Wait-For { Front-Is (Windows-Of charmap) }); Start-Sleep 1
Stop-Process -Name charmap -Force; Start-Sleep 1
Keys "find{ENTER}"
Check "an item can be added there, also when another window came in between" (Has "$now,from find") (States)
Keys "{ESC}"
Check "Escape closes it, and the app is in front again" ((Wait-For { -not (Page) } 5) -and (Front-Is $app)) ([W]::Cls([W]::GetForegroundWindow()))
Keys "^%n"; [void](Wait-For { Page } 10); [void](Front-Is (Page)); Start-Sleep 1
Keys "^f"; Keys "FROM"
[void](Click-Part (Page) "from find" "CheckBox")
Check "an item can be found and ticked there" (Has "$now,*from find") (States)
Shot "found"
[void](Click-Part (Page) "Show Desktop check on your desktop" "Button")
Check "it shows the note on the desktop" (Wait-For { [W]::At($mid[0], $mid[1]) -eq $note } 6) (Front $mid[0] $mid[1])
Check "with the keyboard in it" (Front-Is $note) ([W]::Cls([W]::GetForegroundWindow()))
Shot "shown on the desktop"
Check "and closes" (Wait-For { -not (Page) } 5)
Keys "^z"
Check "the note can undo that tick" (Has "$now,from find") (States)
Keys "^f"
Check "Ctrl+F on a note opens it too" ((Wait-For { Page } 10) -and (Front-Is (Page)))
Start-Sleep 1; Keys "from"
[void](Click-Part (Page) "from find" "Button")
Check "with the desktop already shown, it stays shown" ((Front-Is $note) -and [W]::IsIconic($app) -and [W]::At($mid[0], $mid[1]) -eq $note) (Front $mid[0] $mid[1])
Keys "!"
Check "the keyboard is in the item" (Has "$now,from find!") (States)
Keys "^z"; Start-Sleep 1; Keys "^z"
Check "the note can undo what was added" (Has $now) (States)
Keys "^f"; [void](Wait-For { Page } 10); [void](Front-Is (Page)); Start-Sleep 1
Check "without a search it lists what is due" (Wait-For { (Page-Text (Page)) -match "(Late|Today) \| .*two" } 5) (Page-Text (Page))
Shot "due"
[void](Click-Part (Page) "two" "CheckBox")
Check "an item can be ticked in that list" (Has $now.Replace("two", "*two")) (States)
[void](Click-Part (Page) "two" "CheckBox")
Check "and unticked again" (Has $now) (States)
Keys "{ESC}"; [void](Wait-For { -not (Page) } 5); $away = Get-Date
Check "Find or add stays ready after it is closed" ([W]::Exists("Find or add"))
[W]::WinD(); Start-Sleep 2
"  Win+D brings the app back: $(-not [W]::IsIconic($app))"
[void](Pick-From-Menu "Settings" { Page }); Start-Sleep 2
[void](Click-Part (Page) "Turn off" "Button")
Check "the keys can be turned off" (Wait-For { $null -eq (Saved).findKeys } 5) "$((Saved).findKeys)"
$settings = Page; Keys "^%n"; Start-Sleep 2
Check "and then do nothing" (@(Windows-Of stickybase).Count -eq 2 -and [W]::GetForegroundWindow() -eq $settings)
# Where these keys type a letter, people need them for that.
$languages = Get-WinUserLanguageList; $more = Get-WinUserLanguageList; $more.Add("pl"); Set-WinUserLanguageList $more -Force; Start-Sleep 2
[void](Click-Part (Page) "Choose keys" "Button"); Keys "^%n"
Check "keys that type a letter on a Polish keyboard are refused" (Wait-For { (Page-Text (Page)) -match "On one of your keyboards these keys type .\u0144" } 5) (Page-Text (Page))
Shot "keys refused"
Set-WinUserLanguageList $languages -Force; Start-Sleep 2; Keys "^%n"
Check "and be chosen again" (Wait-For { (Saved).findKeys -eq "Control+Alt+KeyN" } 5) "$((Saved).findKeys)"
Shot "keys chosen"
[W]::Close((Page)); [void](Wait-For { -not (Page) } 5)

# Keyboard only.
Clear-Screen
$c = [W]::Client($note)
Click ($c.L + 40) ($c.T + 50)
[System.Windows.Forms.SendKeys]::SendWait("{F1}")
Check "F1 opens help" (Wait-For { @(Windows-Of stickybase).Count -eq 2 } 10)
Start-Sleep 2
$help = @(Windows-Of stickybase | Where-Object { $_ -ne $note })[0]
if ($help) {
  Check "help is an ordinary window in front" ((([W]::GetWindowLong($help, -20) -band 0x80) -eq 0) -and [W]::GetForegroundWindow() -eq $help)
  Shot "help"
  [W]::Close($help)
}
Check "help closes and the note stays" ((Wait-For { @(Windows-Of stickybase).Count -eq 1 } 5) -and [W]::IsWindowVisible($note))
Click ($c.L + 40) ($c.T + 50)
[System.Windows.Forms.SendKeys]::SendWait("+{TAB 6}"); Start-Sleep -Milliseconds 300
[System.Windows.Forms.SendKeys]::SendWait("{LEFT 3}"); Start-Sleep 1
$moved = [W]::Client($note)
Check "arrow keys move it" ($moved.L -eq $c.L - 30 -and $moved.T -eq $c.T) (Edges $note)
[System.Windows.Forms.SendKeys]::SendWait("+{RIGHT 2}")
Check "Shift and arrow keys resize it" (Wait-For { $grown = [W]::Client($note); ($grown.R - $grown.L) -eq ($moved.R - $moved.L + 20) } 5) "$(Edges $note), was $($moved.L) to $($moved.R)"
[System.Windows.Forms.SendKeys]::SendWait("^n")
Check "Ctrl+N makes a note" (Wait-For { @(Windows-Of stickybase).Count -eq 2 } 10)
$second = @(Windows-Of stickybase | Where-Object { $_ -ne $note })[0]
Check "the second note gets the keyboard" (Wait-For { [W]::GetForegroundWindow() -eq $second } 10); Start-Sleep 3
[System.Windows.Forms.SendKeys]::SendWait("^n")
[void](Wait-For { @(Windows-Of stickybase).Count -eq 3 } 10)
$third = @(Windows-Of stickybase | Where-Object { $_ -ne $note -and $_ -ne $second })[0]
Check "so does the third" (Wait-For { [W]::GetForegroundWindow() -eq $third } 10); Start-Sleep 3
function Has-Keyboard { $f = [W]::GetForegroundWindow(); switch ($f) { $note { "first" } $second { "second" } $third { "third" } default { [W]::Cls($f) } } }
foreach ($next in @(@("first", $note), @("second", $second), @("third", $third))) {
  [System.Windows.Forms.SendKeys]::SendWait("^{TAB}")
  Check "Ctrl+Tab goes to the $($next[0]) note" (Wait-For { [W]::GetForegroundWindow() -eq $next[1] } 5) "the keyboard is in: $(Has-Keyboard)"
  Start-Sleep 1
}

# Memory as Task Manager shows it, for the app and its web view.
function Usage {
  $all = @(Get-CimInstance Win32_Process -Filter "Name='stickybase.exe' OR Name='msedgewebview2.exe'" |
    Where-Object { $_.Name -eq "stickybase.exe" -or $_.CommandLine -like "*io.github.aymarri.stickybase*" } | ForEach-Object ProcessId)
  $memory = (Get-CimInstance Win32_PerfRawData_PerfProc_Process | Where-Object { $_.IDProcess -in $all } | Measure-Object WorkingSetPrivate -Sum).Sum / 1MB
  $cpu = (Get-Process -Id $all -ErrorAction SilentlyContinue | ForEach-Object { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum
  [pscustomobject]@{ Processes = $all.Count; Memory = [int]$memory; Cpu = $cpu }
}
Start-Sleep 5
"  USAGE 3 notes: $((Usage).Memory) MB in $((Usage).Processes) processes"
foreach ($extra in @(Windows-Of stickybase | Where-Object { $_ -ne $note })) { Press-Button $extra 16; Start-Sleep 1 }
Check "blank notes are gone again" (Wait-For { @(Windows-Of stickybase).Count -eq 1 } 5)
[void][W]::SetCursorPos(5, 400); Start-Sleep 5
$one = Usage; Start-Sleep 15; $later = Usage
"  USAGE 1 note: $($later.Memory) MB in $($later.Processes) processes, $([int]($later.Cpu - $one.Cpu)) ms of processor time in 15 seconds"

# Nobody has opened Find or add since, so after 5 minutes its page is let go.
$left = 300 - ((Get-Date) - $away).TotalSeconds
"  waiting $([int]$left) s for Find or add to close for good"
$early = $left -gt 5 -and -not [W]::Exists("Find or add")
Check "it closes for good after 5 minutes" ((Wait-For { -not [W]::Exists("Find or add") } ([math]::Max($left, 0) + 15)) -and -not $early) "too early: $early"
Start-Sleep 10; $after = Usage
"  USAGE 1 note, after that: $($after.Memory) MB in $($after.Processes) processes"
$from = Get-Date; Keys "^%n"
Check "and opens again after that" ((Wait-For { Page } 10) -and (Front-Is (Page)))
"  took $([int]((Get-Date) - $from).TotalMilliseconds) ms"
Start-Sleep 1; Keys "after the break{ENTER}"
Check "and works" (Wait-For { (Order) -like "*,after the break" } 5) (Order)
Keys "{ESC}"; [void](Wait-For { -not (Page) } 5)
$from = Get-Date; Keys "^%n"
Check "the next time it is there at once" ((Wait-For { Page } 2) -and (Front-Is (Page)))
"  took $([int]((Get-Date) - $from).TotalMilliseconds) ms"
Keys "{ESC}"; [void](Wait-For { -not (Page) } 5)

Clear-Screen
Press-Button $note 42
Check "locked before restarting" (Wait-For { (Saved).notes[0].locked } 5)
$m = [W]::Client($note)

Start-Process $exe; Start-Sleep 2
Check "a second copy does not start" (@(Get-Process stickybase).Count -eq 1)

# Stands in for logging in again: stop the app, then run what Windows would run.
$run = (Get-ItemProperty "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -ErrorAction SilentlyContinue).Stickybase
Check "set to start at login" ("$run" -like "*stickybase.exe* --at-login") "$run"
Stop-Process -Name stickybase -Force; Start-Sleep 1
if ("$run" -match '^"(.+)" (.+)$') { Start-Process $Matches[1] $Matches[2] }
Check "comes back when started again" (Wait-For { Note } 20)
Start-Sleep 3
$note = Note; $again = [W]::Client($note)
Check "in the same place and size" ("$($again.L) $($again.T) $($again.R) $($again.B)" -eq "$($m.L) $($m.T) $($m.R) $($m.B)") "was $($m.L),$($m.T),$($m.R),$($m.B) now $($again.L),$($again.T),$($again.R),$($again.B)"
Check "with the same text" ((Saved).notes[0].title -eq "Desktop check")
Check "still locked" ((Saved).notes[0].locked -and [W]::IsWindowVisible($note))
Shot "started again"


# Starting it again is how to reach a note from the keyboard.
Start-Process charmap; [void](Wait-For { Windows-Of charmap }); Start-Sleep 1
$other = [W]::GetForegroundWindow()
Start-Process $exe "--at-login"; Start-Sleep 3
Check "Windows starting it late at login leaves the keyboard alone" ([W]::GetForegroundWindow() -eq $other -and $other -ne $note -and @(Get-Process stickybase).Count -eq 1) ([W]::Cls([W]::GetForegroundWindow()))
Start-Process $exe
Check "starting it again gives a note the keyboard" (Wait-For { [W]::GetForegroundWindow() -eq $note } 5) ([W]::Cls([W]::GetForegroundWindow()))
Stop-Process -Name charmap -Force

# A larger screen, then higher scaling, then a screen too small to hold the note.
Press-Button $note 42
[void](Wait-For { -not (Saved).notes[0].locked } 5)
if ([W]::Resolution(1920, 1080)) {
  Start-Sleep 3; Clear-Screen
  $c = [W]::Client($note)
  Drag ($c.L + 30) ($c.T + 14) (1500 - $c.L) (300 - $c.T)
  $far = [W]::Client($note)
  Check "moves on a larger screen" ($far.L -gt 1400) (Edges $note)
  $wide = (Saved).notes[0].frame.width; $tall = (Saved).notes[0].frame.height
  "  scale steps: $([W]::ScaleSteps())"
  $gap = 1920 - ([W]::Client($note)).R
  if ([W]::Scale(2)) {
    Start-Sleep 5; Clear-Screen
    "  scale steps: $([W]::ScaleSteps()), screen $([W]::ScreenDpi($note)), note $([W]::GetDpiForWindow($note)), note awareness $([W]::Awareness($note))"
    Check "the note follows the scale of its screen" ([W]::ScreenDpi($note) -eq [W]::GetDpiForWindow($note) -and [W]::Awareness($note) -eq 2)
    $scale = [W]::GetDpiForWindow($note) / 96; $c = [W]::Client($note)
    if ($scale -gt 1) {
      "  scale is now $scale"
      Check "grows with the display scale" ([math]::Abs(($c.R - $c.L) / $scale - $wide) -le 2 -and [math]::Abs(($c.B - $c.T) / $scale - $tall) -le 2) "$(Edges $note), was $wide x $tall"
      Check "keeps its distance from the right edge" ([math]::Abs(1920 - $c.R - $gap) -le 12) "$gap before, $(1920 - $c.R) now"
      Check "keeps its saved size" ([math]::Abs((Saved).notes[0].frame.width - $wide) -le 1)
      Check "still visible and behind apps" ([W]::IsWindowVisible($note) -and ([W]::GetWindowLong($note, -20) -band 8) -eq 0)
      $s = $scale
      Click ($c.L + [int](31 * $s)) ($c.T + [int](106 * $s))
      Check "can be ticked when scaled" (Wait-For { (Saved).notes[0].items[0].done } 5)
      Shot "scaled"
      Stop-Process -Name stickybase -Force; Start-Sleep 1; Start-Process $exe
      if (-not (Wait-For { Note } 20)) {
        # Seen once, without anything to tell why.
        "  no note after 20 s. Running: $((Get-Process stickybase, msedgewebview2 -ErrorAction SilentlyContinue | ForEach-Object { "$($_.Name) $($_.Id) since $($_.StartTime.ToString('HH:mm:ss'))" }) -join ', ')"
        "  it is $(Get-Date -Format 'HH:mm:ss'), and a note came after all: $(Wait-For { Note } 60) at $(Get-Date -Format 'HH:mm:ss')"
        Check "comes back after a restart when scaled" $false
        Shot "no note"
      }
      Start-Sleep 3
      $before = Edges $note; $note = Note; $c2 = [W]::Client($note)
      Check "same place and size after a restart when scaled" ("$($c2.L) $($c2.T) $($c2.R) $($c2.B)" -eq "$($c.L) $($c.T) $($c.R) $($c.B)") "$($c.L) $($c.T) $($c.R) $($c.B) to $(Edges $note)"
    }
    [void][W]::Scale(0); Start-Sleep 5
    $c = [W]::Client($note); $s = 1
    Check "shrinks again at normal scale" ([W]::GetDpiForWindow($note) -eq 96 -and [math]::Abs($c.R - $c.L - $wide) -le 2) (Edges $note)
  } else { "SKIP  this machine cannot change its display scale" }
  $place = Edges $note
  if ([W]::Resolution(1024, 768)) {
    Start-Sleep 3
    $c = [W]::Client($note)
    Check "comes back when its part of the screen is gone" ($c.L -ge -5 -and $c.L -lt 965 -and $c.T -ge 0 -and $c.T -lt 740) (Edges $note)
    # The place it was given is on the part that is gone, and is not forgotten.
    [void][W]::Resolution(1920, 1080)
    Check "goes back to its place when the screen is back" (Wait-For { (Edges $note) -eq $place } 10) "$place now $(Edges $note)"
    [void][W]::Resolution(1024, 768); Start-Sleep 4
    Stop-Process -Name stickybase -Force; Start-Sleep 1; Start-Process $exe
    [void](Wait-For { Note } 20); Start-Sleep 3
    $note = Note; $c = [W]::Client($note)
    Check "can be seen after a restart on the small screen" ($c.L -ge -5 -and $c.L -lt 965 -and $c.T -ge 0 -and $c.T -lt 740) (Edges $note)
    [void][W]::Resolution(1920, 1080)
    Check "goes back to its place, also after a restart" (Wait-For { (Edges $note) -eq $place } 10) "$place now $(Edges $note)"
    Shot "back in its place"
  }
} else { "SKIP  this machine cannot change its screen size" }

Stop-Process -Name stickybase -Force; Start-Sleep 1
Start-Process "$env:LOCALAPPDATA\Stickybase\uninstall.exe" -ArgumentList "/S" -Wait; Start-Sleep 3
$run = (Get-ItemProperty "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -ErrorAction SilentlyContinue).Stickybase
Check "uninstalling removes the login entry" (-not $run) "$run"
Check "uninstalling keeps the notes" ([bool](Saved))

"$script:failed failed"
exit $script:failed
