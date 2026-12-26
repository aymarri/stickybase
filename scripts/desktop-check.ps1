# Runs the installed app on a real Windows desktop and checks where its note is.
# This does not replace a person looking at their own screen.
# It opens and closes apps, restarts Explorer and deletes saved notes, so do not
# run it on a computer you use.
param([Parameter(Mandatory)][string]$Installer, [string]$Out = "desktop-check")
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "This script is for build machines only." }
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class W {
  public struct RECT { public int L, T, R, B; }
  public struct POINT { public int X, Y; }
  delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc p, IntPtr l);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
  [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h, out RECT r);
  public static RECT Client(IntPtr h) { RECT r; GetClientRect(h, out r); var p = new POINT(); ClientToScreen(h, ref p); r.L = p.X; r.T = p.Y; r.R += p.X; r.B += p.Y; return r; }
  public static int Pid(IntPtr h) { uint p; GetWindowThreadProcessId(h, out p); return (int)p; }
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(POINT p);
  [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr h, uint f);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern int GetWindowLong(IntPtr h, int i);
  [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int hh, bool r);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr c);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, IntPtr e);
  [DllImport("user32.dll")] public static extern void keybd_event(byte k, byte s, uint f, IntPtr e);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  public static string Cls(IntPtr h) { var s = new StringBuilder(256); GetClassName(h, s, 256); return s.ToString(); }
  public static IntPtr[] Of(int[] pids) {
    var found = new List<IntPtr>(); var set = new HashSet<uint>(); foreach (var p in pids) set.Add((uint)p);
    EnumWindows((h, l) => { uint p; GetWindowThreadProcessId(h, out p); RECT r; GetWindowRect(h, out r);
      if (set.Contains(p) && IsWindowVisible(h) && r.R - r.L > 100 && r.B - r.T > 100) found.Add(h); return true; }, IntPtr.Zero);
    return found.ToArray(); }
  public static IntPtr At(int x, int y) { return GetAncestor(WindowFromPoint(new POINT { X = x, Y = y }), 2); }
  [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  public static void Close(IntPtr h) { PostMessage(h, 0x10, IntPtr.Zero, IntPtr.Zero); }
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern bool EnumDisplaySettingsW(string d, int mode, byte[] m);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int ChangeDisplaySettingsW(byte[] m, uint f);
  [DllImport("user32.dll")] static extern int GetSystemMetrics(int i);
  // DEVMODE as bytes: size at 68, fields at 72, width at 172, height at 176.
  public static bool Resolution(int w, int h) {
    var m = new byte[220]; BitConverter.GetBytes((short)220).CopyTo(m, 68);
    if (!EnumDisplaySettingsW(null, -1, m)) return false;
    BitConverter.GetBytes(0x180000).CopyTo(m, 72); BitConverter.GetBytes(w).CopyTo(m, 172); BitConverter.GetBytes(h).CopyTo(m, 176);
    return ChangeDisplaySettingsW(m, 0) == 0 && GetSystemMetrics(0) == w; }
  [DllImport("user32.dll")] static extern int GetDisplayConfigBufferSizes(uint f, out uint paths, out uint modes);
  [DllImport("user32.dll")] static extern int QueryDisplayConfig(uint f, ref uint paths, byte[] p, ref uint modes, byte[] m, IntPtr t);
  [DllImport("user32.dll")] static extern int DisplayConfigGetDeviceInfo(byte[] p);
  [DllImport("user32.dll")] static extern int DisplayConfigSetDeviceInfo(byte[] p);
  static byte[] Packet(int type, int size) {
    uint paths, modes; GetDisplayConfigBufferSizes(2, out paths, out modes);
    var p = new byte[72 * paths]; var m = new byte[64 * modes];
    QueryDisplayConfig(2, ref paths, p, ref modes, m, IntPtr.Zero);
    var packet = new byte[size]; BitConverter.GetBytes(type).CopyTo(packet, 0); BitConverter.GetBytes(size).CopyTo(packet, 4);
    Array.Copy(p, 0, packet, 8, 12); return packet; }
  // The scale of the first screen, in steps from the recommended one. Not documented by
  // Microsoft, but it is what the Settings app uses.
  public static string ScaleSteps() {
    var g = Packet(-3, 32); int e = DisplayConfigGetDeviceInfo(g);
    return "error " + e + ", lowest " + BitConverter.ToInt32(g, 20) + ", now " + BitConverter.ToInt32(g, 24) + ", highest " + BitConverter.ToInt32(g, 28); }
  [DllImport("user32.dll")] static extern IntPtr GetWindowDpiAwarenessContext(IntPtr h);
  [DllImport("user32.dll")] static extern int GetAwarenessFromDpiAwarenessContext(IntPtr c);
  [DllImport("user32.dll")] static extern IntPtr MonitorFromWindow(IntPtr h, uint f);
  [DllImport("shcore.dll")] static extern int GetDpiForMonitor(IntPtr m, int type, out uint x, out uint y);
  public static uint ScreenDpi(IntPtr h) { uint x, y; GetDpiForMonitor(MonitorFromWindow(h, 2), 0, out x, out y); return x; }
  // 2 means that Windows tells the window about each screen's scale.
  public static int Awareness(IntPtr h) { return GetAwarenessFromDpiAwarenessContext(GetWindowDpiAwarenessContext(h)); }
  public static bool Scale(int steps) {
    var s = Packet(-4, 24); BitConverter.GetBytes(steps).CopyTo(s, 20); return DisplayConfigSetDeviceInfo(s) == 0; }
  public static void WinD() { keybd_event(0x5B,0,0,IntPtr.Zero); keybd_event(0x44,0,0,IntPtr.Zero); keybd_event(0x44,0,2,IntPtr.Zero); keybd_event(0x5B,0,2,IntPtr.Zero); }
}
'@
[void][W]::SetProcessDpiAwarenessContext([IntPtr](-4))
Add-Type -AssemblyName System.Windows.Forms, System.Drawing

$script:failed = 0; $script:shot = 0
function Check([string]$name, [bool]$ok, [string]$detail = "") {
  if ($ok) { "PASS  $name" } else { $script:failed++; "FAIL  $name  $detail" }
}
function Wait-For([scriptblock]$test, [double]$seconds = 10) {
  $end = (Get-Date).AddSeconds($seconds)
  do { if (& $test) { return $true }; Start-Sleep -Milliseconds 100 } while ((Get-Date) -lt $end)
  return $false
}
function Shot([string]$name) {
  $script:shot++
  try {
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $image = New-Object Drawing.Bitmap $b.Width, $b.Height
    [Drawing.Graphics]::FromImage($image).CopyFromScreen(0, 0, 0, 0, $image.Size)
    $image.Save((Join-Path $Out ("{0:00} {1}.png" -f $script:shot, $name)))
    # A small copy goes in the log, for when the full one cannot be downloaded.
    $small = New-Object Drawing.Bitmap $image, 640, ([int](640 * $b.Height / $b.Width))
    $memory = New-Object IO.MemoryStream
    $small.Save($memory, [Drawing.Imaging.ImageFormat]::Jpeg)
    Write-Host "SHOT $($script:shot) $([Convert]::ToBase64String($memory.ToArray()))"
  } catch { Write-Host "  no screenshot: $_" }
}
function Windows-Of([string]$name) { $ids = @(Get-Process $name -ErrorAction SilentlyContinue | ForEach-Object Id); if ($ids) { [W]::Of([int[]]$ids) } }
# What is in front at a point, and whether the app meant to be there was minimised.
function Front($x, $y) { "$([W]::Cls([W]::At($x, $y))), app minimised: $([W]::IsIconic($app))" }
function Note { @(Windows-Of stickybase)[0] }
function Rect($h) { $r = New-Object W+RECT; [void][W]::GetWindowRect($h, [ref]$r); $r }
function Click($x, $y) { [void][W]::SetCursorPos($x, $y); Start-Sleep -Milliseconds 150; [W]::mouse_event(2,0,0,0,[IntPtr]::Zero); Start-Sleep -Milliseconds 60; [W]::mouse_event(4,0,0,0,[IntPtr]::Zero); Start-Sleep -Milliseconds 400 }
# The file can be missing for an instant while the app swaps in a new one.
function Saved {
  foreach ($try in 1..10) {
    try { return Get-Content "$env:APPDATA\io.github.aymarri.stickybase\notes.json" -Raw -ErrorAction Stop | ConvertFrom-Json } catch { Start-Sleep -Milliseconds 50 }
  }
  [pscustomobject]@{ notes = @() }
}

$v = Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion"
"Windows build $($v.CurrentBuild).$($v.UBR), $env:PROCESSOR_ARCHITECTURE"

# Build machines start with terminals open, and Windows 11 ones show the welcome screen
# and then the Start menu on top of everything. Looks at the middle of the screen and
# at the top right, where the note goes.
$screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
function Clear-Screen([switch]$KeepApps) {
  $quiet = 0
  for ($try = 0; $try -lt 20 -and $quiet -lt 3; $try++) {
    $quiet++
    foreach ($at in @(($screen.Width / 2), ($screen.Height / 2)), @(($screen.Width - 160), 170)) {
      $over = [W]::At($at[0], $at[1]); $class = [W]::Cls($over)
      $owner = Get-Process -Id ([W]::Pid($over)) -ErrorAction SilentlyContinue
      if (-not $owner -or $owner.Name -in "explorer", "stickybase") { continue }
      if ($class -eq "Windows.UI.Core.CoreWindow") { Stop-Process $owner -Force -ErrorAction SilentlyContinue }
      elseif ($KeepApps) { continue }
      else { [void][W]::ShowWindow($over, 6) }
      Write-Host "  clearing $class of $($owner.Name)"
      $quiet = 0
    }
    Start-Sleep -Milliseconds 700
  }
}
# An offer to install Linux opens at any time on the Windows 11 machines, over the note.
[void](Start-Job { while ($true) { Stop-Process -Name wsl, WWAHost -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 200 } })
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
Start-Process notepad
[void](Wait-For { Windows-Of notepad })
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
$tick = @(($r.L + [int](21 * $s)), ($r.T + [int](106 * $s)))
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
Check "goes back behind apps" ([W]::At($mid[0], $mid[1]) -eq $app) (Front $mid[0] $mid[1])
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

function Drag([int]$x, [int]$y, [int]$dx, [int]$dy) {
  [void][W]::SetCursorPos($x, $y); Start-Sleep -Milliseconds 200
  [W]::mouse_event(2,0,0,0,[IntPtr]::Zero); Start-Sleep -Milliseconds 300
  1..10 | ForEach-Object { [void][W]::SetCursorPos($x + $dx * $_ / 10, $y + $dy * $_ / 10); Start-Sleep -Milliseconds 30 }
  [W]::mouse_event(4,0,0,0,[IntPtr]::Zero); Start-Sleep 1
}
function Edges($h) { $c = [W]::Client($h); "$($c.L) $($c.T) $($c.R) $($c.B)" }
# The buttons are at the right of the bar: new, style, lock, delete.
function Press-Button([IntPtr]$h, [int]$fromRight) { $c = [W]::Client($h); Click ($c.R - [int]($fromRight * $s)) ($c.T + [int](14 * $s)) }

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
if ($second) { Press-Button $second 16 }
Check "a blank note is deleted at once" (Wait-For { @(Windows-Of stickybase).Count -eq 1 } 5)
Press-Button $note 16
Check "a deleted note leaves the file" (Wait-For { @((Saved).notes).Count -eq 0 } 5)
Shot "deleted"
[System.Windows.Forms.SendKeys]::SendWait("{ENTER}")
Check "undo brings it back" (Wait-For { (Saved).notes[0].title -eq "Desktop check" } 5)
# The Title switch is at the bottom left of the style panel.
Clear-Screen
Press-Button $note 68; Start-Sleep 1
$c = [W]::Client($note)
$text = (Saved).notes[0].title
Click ($c.L + [int](63 * $s)) ($c.B - [int](21 * $s))
Check "the title can be hidden and keeps its text" (Wait-For { $n = (Saved).notes[0]; $n.hideTitle -and $n.title -and $n.title -eq $text } 5)
Shot "title hidden"
Click ($c.L + [int](63 * $s)) ($c.B - [int](21 * $s))
Check "the title can be shown again" (Wait-For { -not (Saved).notes[0].hideTitle } 5)
Press-Button $note 68; Start-Sleep 1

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
[System.Windows.Forms.SendKeys]::SendWait("+{TAB 5}"); Start-Sleep -Milliseconds 300
[System.Windows.Forms.SendKeys]::SendWait("{LEFT 3}"); Start-Sleep 1
$moved = [W]::Client($note)
Check "arrow keys move it" ($moved.L -eq $c.L - 30 -and $moved.T -eq $c.T) (Edges $note)
[System.Windows.Forms.SendKeys]::SendWait("+{RIGHT 2}"); Start-Sleep 1
$grown = [W]::Client($note)
Check "Shift and arrow keys resize it" (($grown.R - $grown.L) -eq ($moved.R - $moved.L + 20)) (Edges $note)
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

Clear-Screen
Press-Button $note 42
Check "locked before restarting" (Wait-For { (Saved).notes[0].locked } 5)
$m = [W]::Client($note)

Start-Process $exe; Start-Sleep 2
Check "a second copy does not start" (@(Get-Process stickybase).Count -eq 1)

# Stands in for logging in again: stop the app, then run what Windows would run.
$run = (Get-ItemProperty "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -ErrorAction SilentlyContinue).Stickybase
Check "set to start at login" ("$run" -like "*stickybase.exe*") "$run"
Stop-Process -Name stickybase -Force; Start-Sleep 1
Start-Process ("$run".Trim().Trim('"'))
Check "comes back when started again" (Wait-For { Note } 20)
Start-Sleep 3
$note = Note; $again = [W]::Client($note)
Check "in the same place and size" ("$($again.L) $($again.T) $($again.R) $($again.B)" -eq "$($m.L) $($m.T) $($m.R) $($m.B)") "was $($m.L),$($m.T),$($m.R),$($m.B) now $($again.L),$($again.T),$($again.R),$($again.B)"
Check "with the same text" ((Saved).notes[0].title -eq "Desktop check")
Check "still locked" ((Saved).notes[0].locked -and [W]::IsWindowVisible($note))
Shot "started again"


# Starting it again is how to reach a note from the keyboard.
Start-Process charmap; [void](Wait-For { Windows-Of charmap }); Start-Sleep 1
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
      Click ($c.L + [int](21 * $s)) ($c.T + [int](106 * $s))
      Check "can be ticked when scaled" (Wait-For { (Saved).notes[0].items[0].done } 5)
      Shot "scaled"
      Stop-Process -Name stickybase -Force; Start-Sleep 1; Start-Process $exe
      [void](Wait-For { Note } 20); Start-Sleep 3
      $before = Edges $note; $note = Note; $c2 = [W]::Client($note)
      Check "same place and size after a restart when scaled" ("$($c2.L) $($c2.T) $($c2.R) $($c2.B)" -eq "$($c.L) $($c.T) $($c.R) $($c.B)") "$($c.L) $($c.T) $($c.R) $($c.B) to $(Edges $note)"
    }
    [void][W]::Scale(0); Start-Sleep 5
    $c = [W]::Client($note); $s = 1
    Check "shrinks again at normal scale" ([W]::GetDpiForWindow($note) -eq 96 -and [math]::Abs($c.R - $c.L - $wide) -le 2) (Edges $note)
  } else { "SKIP  this machine cannot change its display scale" }
  if ([W]::Resolution(1024, 768)) {
    Start-Sleep 3
    $c = [W]::Client($note)
    Check "comes back when its part of the screen is gone" ($c.L -ge -5 -and $c.L -lt 965 -and $c.T -ge 0 -and $c.T -lt 740) (Edges $note)
  }
} else { "SKIP  this machine cannot change its screen size" }

Stop-Process -Name stickybase -Force; Start-Sleep 1
Start-Process "$env:LOCALAPPDATA\Stickybase\uninstall.exe" -ArgumentList "/S" -Wait; Start-Sleep 3
$run = (Get-ItemProperty "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -ErrorAction SilentlyContinue).Stickybase
Check "uninstalling removes the login entry" (-not $run) "$run"
Check "uninstalling keeps the notes" ([bool](Saved))

"$script:failed failed"
exit $script:failed
