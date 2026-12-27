# Temporary. Only for build machines, like desktop-check.ps1.
param([Parameter(Mandatory)][string]$Installer, [string]$Variant = "base", [string]$Out = "probe")
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "This script is for build machines only." }
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path
. "$PSScriptRoot/desktop-tools.ps1"
Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices; using System.Threading; using System.Collections.Generic;
public static class G {
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] static extern void keybd_event(byte k, byte s, uint f, IntPtr e);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h, System.Text.StringBuilder s, int n);
  static string Cls(IntPtr h) { var s = new System.Text.StringBuilder(256); GetClassName(h, s, 256); return s.ToString(); }
  [DllImport("user32.dll")] static extern void mouse_event(uint f, uint x, uint y, uint d, IntPtr e);
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
  // Drags, and gives every window that was in front meanwhile.
  public static string Drag(int x, int y, int dx, int dy) {
    var seen = new List<string>(); SetCursorPos(x, y); Look(seen, 60);
    mouse_event(2, 0, 0, 0, IntPtr.Zero); Look(seen, 150);
    for (int i = 1; i <= 10; i++) { SetCursorPos(x + dx * i / 10, y + dy * i / 10); Look(seen, 20); }
    mouse_event(4, 0, 0, 0, IntPtr.Zero); Look(seen, 150); return string.Join(" > ", seen); }
  static void Look(List<string> seen, int ms) { for (int i = 0; i < ms / 2; i++) { var c = Cls(GetForegroundWindow()); if (seen.Count == 0 || seen[seen.Count - 1] != c) seen.Add(c); Thread.Sleep(2); } }
  [StructLayout(LayoutKind.Sequential)] struct INFO { public int size, flags; public IntPtr active, focus, capture, menu, move, caret; public int l, t, r, b; }
  [DllImport("user32.dll")] static extern bool GetGUIThreadInfo(uint t, ref INFO i);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  static List<string> trace = new List<string>();
  static string Name(uint p) { try { return System.Diagnostics.Process.GetProcessById((int)p).ProcessName; } catch { return "gone"; } }
  public static void Trace() { var t = new Thread(() => { string last = ""; while (true) {
      var h = GetForegroundWindow(); uint p = 0; if (h != IntPtr.Zero) GetWindowThreadProcessId(h, out p);
      var i = new INFO(); i.size = Marshal.SizeOf(i); GetGUIThreadInfo(0, ref i);
      var now = h.ToString("x") + " " + Cls(h) + " focus " + Cls(i.focus);
      if (now != last) { last = now; lock (trace) trace.Add(DateTime.UtcNow.ToString("HH:mm:ss.fff") + " " + now + " [" + (p == 0 ? "none" : Name(p)) + "]"); }
      Thread.Sleep(3); } }); t.IsBackground = true; t.Start();
    var q = new Thread(() => { var known = new HashSet<int>(); while (true) { foreach (var x in System.Diagnostics.Process.GetProcessesByName("stickybase")) { if (known.Add(x.Id)) { Starts.Add(DateTime.UtcNow.ToString("HH:mm:ss.fff") + " stickybase starts, id " + x.Id); } } Thread.Sleep(10); } }); q.IsBackground = true; q.Start(); }
  public static List<string> Starts = new List<string>();
  public static string[] Took() { lock (trace) { var a = trace.ToArray(); trace.Clear(); return a; } }
  static void Key(byte k, bool up) { keybd_event(k, 0, up ? 2u : 0u, IntPtr.Zero); }
  public static void Hotkey(int hold) { Key(0x11, false); Thread.Sleep(20); Key(0x12, false); Thread.Sleep(20); Key(0x4E, false); Thread.Sleep(hold); Key(0x4E, true); Key(0x12, true); Key(0x11, true); }
}
"@
Clear-Screen
Start-Process $Installer -ArgumentList "/S" -Wait
Start-Process "$env:LOCALAPPDATA\Stickybase\stickybase.exe"
[void](Wait-For { Note } 30); Start-Sleep 3; Clear-Screen
$note = Note; $r = [W]::Client($note)
$mid = @([int](($r.L + $r.R) / 2), [int](($r.T + $r.B) / 2))
function Find-Window { @(Windows-Of stickybase | Where-Object { $_ -ne $note })[0] }
function Front-Class { [W]::Cls([W]::GetForegroundWindow()) }
function Keys($k) { [System.Windows.Forms.SendKeys]::SendWait($k) }
function Items { @((Saved).notes[0].items | ForEach-Object text) }
Start-Process notepad; [void](Wait-For { Windows-Of notepad }); Start-Sleep 2
$app = @(Windows-Of notepad)[0]
$end = (Get-Date).AddMinutes(2); $round = 0; $bad = 0
function Usage {
  $all = @(Get-CimInstance Win32_Process -Filter "Name='stickybase.exe' OR Name='msedgewebview2.exe'" |
    Where-Object { $_.Name -eq "stickybase.exe" -or $_.CommandLine -like "*io.github.aymarri.stickybase*" } | ForEach-Object ProcessId)
  $memory = (Get-CimInstance Win32_PerfRawData_PerfProc_Process | Where-Object { $_.IDProcess -in $all } | Measure-Object WorkingSetPrivate -Sum).Sum / 1MB
  $cpu = (Get-Process -Id $all -ErrorAction SilentlyContinue | ForEach-Object { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum
  [pscustomobject]@{ Processes = $all.Count; Memory = [int]$memory; Cpu = $cpu }
}
[G]::Trace()
if ($Variant -eq "keys") {
  "RESULT memory before: $((Usage).Memory) MB"
  $typed = 0
  function In-App { $e = [Windows.Automation.AutomationElement]::FocusedElement; try { $e.GetCurrentPattern([Windows.Automation.TextPattern]::Pattern).DocumentRange.GetText(-1).Trim() } catch { "? $($e.Current.ClassName)" } }
  while ((Get-Date) -lt $end) {
    $round++; $hold = @(20, 120, 400)[$round % 3]; $gap = @(0, 0, 200, 600)[$round % 4]
    if ([W]::GetForegroundWindow() -ne $app) { Click 500 300 }
    [void][W]::ShowWindow($app, 3); [void](Wait-For { [W]::GetForegroundWindow() -eq $app } 3); $before = Front-Class
    $t = [Diagnostics.Stopwatch]::StartNew(); [G]::Hotkey($hold)
    $front = -1; while ($t.ElapsedMilliseconds -lt 4000) { $f = Find-Window; if ($f -and [W]::GetForegroundWindow() -eq $f) { $front = $t.ElapsedMilliseconds; break }; Start-Sleep -Milliseconds 5 }
    Start-Sleep -Milliseconds $gap
    Keys "item$round{ENTER}"; $who = @(); $added = Wait-For { $w = Front-Class; if ($who[-1] -ne $w) { $script:who += $w }; (Items) -contains "item$round" } 4
    $part = (Items | Where-Object { "item$round".EndsWith($_) -and $_ }) -join ","
    Keys "{ESC}"; $closed = Wait-For { -not (Find-Window) } 3
    if (-not $closed) { [W]::Close((Find-Window)); Start-Sleep 1 }
    $back = Wait-For { [W]::GetForegroundWindow() -eq $app } 3; $after = Front-Class
    Keys "z"; Start-Sleep -Milliseconds 300; $text = In-App; $typed++
    $ok = $front -ge 0 -and $added -and $closed -and $back -and $text -match "^z{$typed}$"
    if (-not $ok) { $bad++ }; if ($text -match "^z*$") { $typed = $text.Length }
    $took = [G]::Took(); if (-not $ok) { $took | ForEach-Object { "      $_" } }
    "$((Get-Date).ToUniversalTime().ToString("HH:mm:ss.fff")) round ${round}: ok $ok, hold $hold, gap $gap, front $front ms, added $added $part, closed $closed, back $back ($before, $after), app has '$($text -replace '^z+$', "$($text.Length) z")', in front: $($who -join ' > ')"
    if (-not $ok -and $bad -lt 4) { Shot "keys" }
  }
}
if ($Variant -eq "go") {
  Start-Sleep 1; Click ($r.L + 80) $mid[1]; [void][W]::ShowWindow($app, 3); Start-Sleep 1; [G]::Hotkey(60); [void](Wait-For { Find-Window } 5); Start-Sleep 2; Keys "target{ENTER}"; Start-Sleep 1; Keys "{ESC}"; Start-Sleep 1
  "items: $((Items) -join ',')"
  while ((Get-Date) -lt $end) {
    $round++; $shown = $round % 3 -eq 0
    if (-not $shown) { [void][W]::ShowWindow($app, 3); Start-Sleep 1 }
    $pre = "app minimised $([W]::IsIconic($app))"
    [G]::Hotkey(60); if (-not (Wait-For { $f = Find-Window; $f -and [W]::GetForegroundWindow() -eq $f } 4)) { "round ${round}: no window, front $(Front-Class)"; $bad++; continue }
    Start-Sleep -Milliseconds 700; Keys "^f"; Keys "target"; Start-Sleep -Milliseconds 400
    $part = @(Parts (Find-Window) "target" "Button")[0]
    if (-not $part) { "round ${round}: not found: $(Page-Text (Find-Window))"; $bad++; Shot "go"; Keys "{ESC}"; continue }
    $at = Middle $part; [void][W]::SetCursorPos($at[0], $at[1]); Start-Sleep -Milliseconds 80
    $t = [Diagnostics.Stopwatch]::StartNew(); [W]::mouse_event(2,0,0,0,[IntPtr]::Zero); [W]::mouse_event(4,0,0,0,[IntPtr]::Zero)
    $see = -1; $has = -1
    while ($t.ElapsedMilliseconds -lt 6000 -and ($see -lt 0 -or $has -lt 0)) {
      if ($see -lt 0 -and [W]::At($mid[0], $mid[1]) -eq $note) { $see = $t.ElapsedMilliseconds }
      if ($has -lt 0 -and [W]::GetForegroundWindow() -eq $note) { $has = $t.ElapsedMilliseconds }
      Start-Sleep -Milliseconds 5 }
    $closed = Wait-For { -not (Find-Window) } 3
    Start-Sleep -Milliseconds 500; $still = [W]::At($mid[0], $mid[1]) -eq $note -and [W]::GetForegroundWindow() -eq $note
    Keys "x"; $typed = Wait-For { (Items) -contains "targetx" } 3; Keys "{BACKSPACE}"; [void](Wait-For { (Items) -contains "target" } 3)
    $ok = $see -ge 0 -and $has -ge 0 -and $closed -and $still -and $typed; if (-not $ok) { $bad++ }
    "round ${round}: ok $ok, before $pre, seen $see ms, keyboard $has ms, closed $closed, still $still, typed $typed, app minimised $([W]::IsIconic($app)), front $(Front-Class)"
    if (-not $ok -and $bad -lt 4) { Shot "go" }
    if ($round % 3 -eq 1) { [W]::WinD(); Start-Sleep 1; "  Win+D brings the app back: $(-not [W]::IsIconic($app))" }
  }
}
if ($Variant -eq "drag") {
  [W]::WinD(); Start-Sleep 2; $miss = 0
  while ((Get-Date) -lt $end) {
    $round++; [void][W]::MoveWindow($note, 500, 60, 296, 309, $true); Start-Sleep -Milliseconds 100
    $m = [W]::Client($note); $a = [G]::Drag($m.L + 30, $m.T + 14, -100, 60); $n = [W]::Client($note); $one = $n.L -ne $m.L
    $b = [G]::Drag($n.R - 5, $n.B - 5, 50, 40); $o = [W]::Client($note); $two = $o.B -ne $n.B
    if (-not ($one -and $two)) { $bad++; "round ${round}: drag $one ($a), resize $two ($b)" }
    elseif ("$a$b" -match "CASC|Console|Core") { "round ${round}: fine, though ($a), ($b)" }
  }
}
if ($Variant -eq "keys") { Start-Sleep 5; "RESULT memory after, window closed: $((Usage).Memory) MB" }
[G]::Starts.ToArray() | ForEach-Object { "      START $_" }
Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Run | Format-List | Out-String
"RESULT $Variant failed $bad of $round"
