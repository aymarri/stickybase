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
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class H {
  [DllImport("user32.dll")] static extern IntPtr SendMessageTimeoutW(IntPtr h, uint m, IntPtr w, IntPtr l, uint f, uint ms, out IntPtr r);
  public static bool Answers(IntPtr h) { IntPtr r; return SendMessageTimeoutW(h, 0, IntPtr.Zero, IntPtr.Zero, 0, 100, out r) != IntPtr.Zero; } }'
$seen = @()
function Look([string]$what) {
  $ms = [int]((Get-Date) - $script:from).TotalMilliseconds
  $script:seen += "$ms $what $([W]::Cls([W]::At($script:spot[0], $script:spot[1])))/$(if ([H]::Answers($note)) { 'answers' } else { 'HUNG' })/front $([W]::Cls([W]::GetForegroundWindow()))"
}
function Drag-Looking([int]$x, [int]$y, [int]$dx, [int]$dy) {
  $script:spot = @($x, $y)
  [void][W]::SetCursorPos($x, $y); Start-Sleep -Milliseconds 200
  Look "before press"
  [W]::mouse_event(2,0,0,0,[IntPtr]::Zero); Start-Sleep -Milliseconds 300
  Look "pressed"
  1..10 | ForEach-Object { [void][W]::SetCursorPos($x + $dx * $_ / 10, $y + $dy * $_ / 10); Start-Sleep -Milliseconds 30 }
  [W]::mouse_event(4,0,0,0,[IntPtr]::Zero); Start-Sleep 1
  $script:spot = @([int]((Rect $note).L + 60), [int]((Rect $note).T + 150)); Look "after"
}
$bad = 0; $late = 0; $end = (Get-Date).AddMinutes(8); $round = 0
while ((Get-Date) -lt $end) {
  $round++
  [void][W]::MoveWindow($note, 720, 24, 296, 309, $true)
  [void][W]::ShowWindow($app, 3); Start-Sleep 1
  [W]::WinD(); Start-Sleep 3
  $c = [W]::Client($note); Click ($c.L + 31) ($c.T + 106)
  Start-Process charmap; [void](Wait-For { Windows-Of charmap }); Start-Sleep 1
  Stop-Process -Name charmap -Force; Start-Sleep 1
  [void][W]::ShowWindow($app, 3); Start-Sleep 2
  foreach ($try in 1..3) {
    [W]::WinD(); Start-Sleep 2; [W]::WinD(); Start-Sleep 2
    if (-not [W]::IsIconic($app)) { break }
    Clear-Screen -KeepApps; [void][W]::ShowWindow($app, 3); Start-Sleep 2
  }
  Stop-Process -Name explorer -Force
  if (-not (Wait-For { Get-Process explorer -ErrorAction SilentlyContinue } 5)) { Start-Process explorer }
  Start-Sleep 6; Clear-Screen -KeepApps
  [void][W]::ShowWindow($app, 3); Start-Sleep 2
  $seen = @(); $from = Get-Date; $spot = $mid; Look "start"
  [W]::WinD(); [void](Wait-For { [W]::At($mid[0], $mid[1]) -eq $note } 6); Look "check"
  Start-Sleep -Milliseconds 150; Look "picture"
  if ($seen[-1] -notlike "*Tauri*") { $late++ }
  $m = [W]::Client($note)
  Drag-Looking ($m.L + 30) ($m.T + 14) -200 100
  $moved = [W]::Client($note); $one = $moved.L -ne $m.L
  Drag-Looking ($moved.R - 5) ($moved.B - 5) 60 40
  $two = ([W]::Client($note)).B -ne $moved.B
  "round ${round}: drag $one, resize $two | $($seen -join ' | ')"
  if (-not ($one -and $two)) { $bad++; [Z]::Order(); Shot "failed" }
}
"RESULT failed $bad, late $late, of $round"
