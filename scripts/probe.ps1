# Temporary. Only for build machines, like desktop-check.ps1.
param([Parameter(Mandatory)][string]$Installer, [string]$Variant = "base", [string]$Out = "probe")
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "This script is for build machines only." }
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path
. "$PSScriptRoot/desktop-tools.ps1"
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Threading;
public static class G {
  [StructLayout(LayoutKind.Sequential)] public struct INFO { public int size, flags; public IntPtr active, focus, capture, menu, move, caret; public int l, t, r, b; }
  [DllImport("user32.dll")] static extern bool GetGUIThreadInfo(uint t, ref INFO i);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32.dll")] static extern void mouse_event(uint f, uint x, uint y, uint d, IntPtr e);
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
  // Presses on the bar and gives the milliseconds until Windows moves the window, or -1.
  public static int Press(IntPtr h, int x, int y) {
    uint p; uint t = GetWindowThreadProcessId(h, out p); SetCursorPos(x, y); Thread.Sleep(30);
    var w = System.Diagnostics.Stopwatch.StartNew(); mouse_event(2, 0, 0, 0, IntPtr.Zero); int took = -1;
    while (w.ElapsedMilliseconds < 3000) { var i = new INFO(); i.size = Marshal.SizeOf(i); if (GetGUIThreadInfo(t, ref i) && (i.flags & 2) != 0) { took = (int)w.ElapsedMilliseconds; break; } Thread.Sleep(2); }
    mouse_event(4, 0, 0, 0, IntPtr.Zero); return took; }
}
'@
Clear-Screen
Start-Process $Installer -ArgumentList "/S" -Wait
$env:STICKYBASE_PROBE = $Variant
Start-Process "$env:LOCALAPPDATA\Stickybase\stickybase.exe"
[void](Wait-For { Note } 30); Start-Sleep 3; Clear-Screen
$note = Note; $r = [W]::Client($note)
$mid = @([int](($r.L + $r.R) / 2), [int](($r.T + $r.B) / 2))
Start-Process notepad; [void](Wait-For { Windows-Of notepad }); Start-Sleep 1
$app = @(Windows-Of notepad)[0]
$cold = @(); $warm = @(); $end = (Get-Date).AddMinutes(6); $round = 0
while ((Get-Date) -lt $end) {
  $round++
  if ($round % 3 -eq 0) {
    Stop-Process -Name explorer -Force
    if (-not (Wait-For { Get-Process explorer -ErrorAction SilentlyContinue } 5)) { Start-Process explorer }
    Start-Sleep 6; Clear-Screen -KeepApps
  }
  [void][W]::ShowWindow($app, 3); Start-Sleep 6
  [W]::WinD(); [void](Wait-For { [W]::At($mid[0], $mid[1]) -eq $note } 6)
  Start-Sleep -Milliseconds (100 * ($round % 4))
  $r = [W]::Client($note)
  $a = [G]::Press($note, $r.L + 30, $r.T + 14); Start-Sleep 1
  $b = [G]::Press($note, $r.L + 30, $r.T + 14); Start-Sleep -Milliseconds 500
  "round ${round}: just uncovered $a ms, again $b ms, front $([W]::Cls([W]::GetForegroundWindow()))"
  $cold += $a; $warm += $b
}
$usage = (Get-Process msedgewebview2 -ErrorAction SilentlyContinue | Measure-Object WorkingSet64 -Sum).Sum / 1MB
"RESULT $Variant uncovered: $(($cold | Sort-Object) -join ' ') | again: $(($warm | Sort-Object) -join ' ') | web views $([int]$usage) MB"
