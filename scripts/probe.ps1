# Temporary. Only for build machines, like desktop-check.ps1.
param([Parameter(Mandatory)][string]$Installer, [string]$Out = "probe")
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "This script is for build machines only." }
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path
. "$PSScriptRoot/desktop-tools.ps1"
Add-Type -TypeDefinition @'
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class Z {
  [DllImport("user32.dll")] static extern IntPtr GetTopWindow(IntPtr h);
  [DllImport("user32.dll")] static extern IntPtr GetWindow(IntPtr h, uint c);
  [DllImport("user32.dll")] static extern IntPtr GetShellWindow();
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern IntPtr FindWindowExW(IntPtr p, IntPtr a, string c, string t);
  public struct RECT { public int L, T, R, B; }
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern int GetWindowLong(IntPtr h, int i);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr h, int a, out int v, int s);
  public static string Order() {
    var s = new StringBuilder(); int n = 0;
    for (var h = GetTopWindow(IntPtr.Zero); h != IntPtr.Zero && n < 2000; h = GetWindow(h, 2), n++) {
      if (!IsWindowVisible(h)) continue;
      int c; DwmGetWindowAttribute(h, 14, out c, 4); RECT r; GetWindowRect(h, out r);
      string name = "?"; uint pid; GetWindowThreadProcessId(h, out pid); var cls = new StringBuilder(256); GetClassName(h, cls, 256); try { name = System.Diagnostics.Process.GetProcessById((int)pid).ProcessName; } catch { }
      s.Append("      " + h.ToString("x") + " " + cls + " [" + name + "] " + r.L + "," + r.T + "," + r.R + "," + r.B
        + (c != 0 ? " cloaked" : "") + (IsIconic(h) ? " minimised" : "") + (h == GetShellWindow() ? " SHELL" : "")
        + ((GetWindowLong(h, -20) & 8) != 0 ? " TOPMOST" : "")
        + (FindWindowExW(h, IntPtr.Zero, "SHELLDLL_DefView", null) != IntPtr.Zero ? " ICONS" : "") + "\n"); }
    return s.ToString(); }
}
'@
Clear-Screen
Start-Process $Installer -ArgumentList "/S" -Wait
$exe = "$env:LOCALAPPDATA\Stickybase\stickybase.exe"
Start-Process $exe
[void](Wait-For { Note } 30); Start-Sleep 2; Clear-Screen
$note = Note; $r = [W]::Client($note); $s = 1
$mid = @([int](($r.L + $r.R) / 2), [int](($r.T + $r.B) / 2))
Start-Process notepad; [void](Wait-For { Windows-Of notepad }); Start-Sleep 1
$app = @(Windows-Of notepad)[0]
$bad = 0; $end = (Get-Date).AddMinutes(8); $round = 0
while ((Get-Date) -lt $end) {
  $round++
  Stop-Process -Name explorer -Force
  if (-not (Wait-For { Get-Process explorer -ErrorAction SilentlyContinue } 5)) { Start-Process explorer }
  Start-Sleep 6
  Clear-Screen -KeepApps
  [void][W]::ShowWindow($app, 3); Start-Sleep 2
  $before = [Z]::Order()
  $from = Get-Date; [W]::WinD(); $last = ""; $covered = 0; $line = @(); $dumped = $false
  while (((Get-Date) - $from).TotalSeconds -lt 6) {
    $ms = [int]((Get-Date) - $from).TotalMilliseconds
    $now = [W]::Cls([W]::At($mid[0], $mid[1]))
    if ($now -ne $last) { $line += "$ms $now"; $last = $now; $since = $ms }
    if (-not $dumped -and $now -ne "Tauri Window" -and $ms -gt 200 -and $ms - $since -gt 200) {
      $dumped = $true; $bad++; $order = [Z]::Order(); Shot "covered"
    }
    Start-Sleep -Milliseconds 15
  }
  "round ${round}: $($line -join ' | ')"
  if ($dumped) { "    before:"; $before; "    covered:"; $order; "    at the end:"; [Z]::Order() }
}
"RESULT $bad of $round"
