param([string]$Old, [string]$Out = "update-check")
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force $Out | Out-Null; $Out = (Resolve-Path $Out).Path
. "$PSScriptRoot/desktop-tools.ps1"
Add-Type @'
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class P {
  delegate bool E(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(E p, IntPtr l);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowTextW(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern IntPtr SendMessageTimeoutW(IntPtr h, uint m, IntPtr w, IntPtr l, uint f, uint t, out IntPtr r);
  public static string[] All(int pid) { var o = new List<string>(); EnumWindows((h, l) => { uint p; GetWindowThreadProcessId(h, out p);
    if (p == pid) { var c = new StringBuilder(99); var t = new StringBuilder(99); GetClassNameW(h, c, 99); GetWindowTextW(h, t, 99); IntPtr r;
      bool ok = SendMessageTimeoutW(h, 0, IntPtr.Zero, IntPtr.Zero, 2, 2000, out r) != IntPtr.Zero;
      o.Add(c + " '" + t + "' visible " + IsWindowVisible(h) + " answers " + ok); } return true; }, IntPtr.Zero); return o.ToArray(); }
}
'@
Add-Type @'
using System; using System.Text; using System.Collections.Generic; using System.Diagnostics; using System.Threading; using System.Runtime.InteropServices;
public static class F {
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, StringBuilder s, int n);
  static List<string> log = new List<string>();
  public static void Start() { var t = new Thread(() => { IntPtr last = (IntPtr)(-1);
    while (true) { var h = GetForegroundWindow(); if (h != last) { last = h; uint p; GetWindowThreadProcessId(h, out p); var c = new StringBuilder(99); GetClassNameW(h, c, 99);
      string n = "?"; try { n = Process.GetProcessById((int)p).ProcessName; } catch {}
      lock (log) log.Add(DateTime.Now.ToString("HH:mm:ss.fff") + " " + n + " " + c); } Thread.Sleep(3); } }); t.IsBackground = true; t.Start(); }
  public static string[] Take() { lock (log) { var a = log.ToArray(); log.Clear(); return a; } }
}
'@
[F]::Start()
[void](Start-Job { while ($true) { Stop-Process -Name wsl, WWAHost -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 200 } })
Clear-Screen
Start-Process $Old -ArgumentList "/S" -Wait
$exe = "$env:LOCALAPPDATA\Stickybase\stickybase.exe"
function About { @(Windows-Of stickybase | Where-Object { $_ -ne $script:note })[0] }
function RightClick($at) { [void][W]::SetCursorPos($at[0], $at[1]); Start-Sleep -Milliseconds 200; [W]::mouse_event(8,0,0,0,[IntPtr]::Zero); Start-Sleep -Milliseconds 60; [W]::mouse_event(16,0,0,0,[IntPtr]::Zero); Start-Sleep -Milliseconds 700 }
# As a person does it: the arrow by the clock, the icon, the menu.
function Menu([string]$name) {
  $icon = { @(Parts $null "Stickybase" "Button" | Where-Object { -not $_.Current.IsOffscreen })[0] }
  if (-not (& $icon)) {
    $arrow = @(Parts $null "Show Hidden Icons" "Button")[0]
    if (-not $arrow) { return "no arrow" }
    $at = Middle $arrow; Click $at[0] $at[1]
  }
  $script:i = $null
  if (-not (Wait-For { $script:i = & $icon; $script:i } 5)) { return "no icon" }
  RightClick (Middle $script:i)
  if ($script:n -eq 1) { Shot "real menu" }
  $script:part = $null
  if (-not (Wait-For { $script:part = @(Parts $null $name "MenuItem")[0]; $script:part } 5)) { return "no menu" }
  $at = Middle $script:part; Click $at[0] $at[1]
  "clicked"
}
$bad = 0; $end = (Get-Date).AddMinutes(11); $n = 0
while ((Get-Date) -lt $end) {
  $n++
  Start-Process $exe; [void](Wait-For { Note } 30); Start-Sleep 3; $note = Note
  [void][F]::Take(); $from = Get-Date -Format "HH:mm:ss.fff"
  $where = Menu "Check for updates"; $to = Get-Date -Format "HH:mm:ss.fff"; $front = [F]::Take()
  if ($n -le 2) { "GOOD? $n $from to $to"; $front | ForEach-Object { "  front $_" } }
  if (-not (Wait-For { About } 12)) {
    $bad++; "BAD $n  $where $from to $to"; $front | ForEach-Object { "  front $_" }; Shot "bad"
    [P]::All(@(Get-Process stickybase)[0].Id) | ForEach-Object { "  $_" }
    "  second try: $(Menu 'Check for updates')"
    "  opened now: $(Wait-For { About } 12)"
    [P]::All(@(Get-Process stickybase)[0].Id) | ForEach-Object { "  $_" }
  }
  Stop-Process -Name stickybase -Force; Start-Sleep 1
}
"TOTAL $n tries, $bad bad"
