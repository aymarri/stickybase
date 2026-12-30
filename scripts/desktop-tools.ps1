# Used by desktop-check.ps1, label-check.ps1, see-through-check.ps1 and update-check.ps1. $Out must be the folder for pictures.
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
  // Shrunk notes are too low to be in the list above.
  public static IntPtr[] LabelsOf(int[] pids) {
    var found = new List<IntPtr>(); var set = new HashSet<uint>(); foreach (var p in pids) set.Add((uint)p);
    EnumWindows((h, l) => { uint p; GetWindowThreadProcessId(h, out p); RECT r; GetWindowRect(h, out r);
      if (set.Contains(p) && IsWindowVisible(h) && r.R - r.L > 150 && r.B - r.T > 30 && r.B - r.T <= 100) found.Add(h); return true; }, IntPtr.Zero);
    return found.ToArray(); }
  public static IntPtr At(int x, int y) { return GetAncestor(WindowFromPoint(new POINT { X = x, Y = y }), 2); }
  [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern IntPtr FindWindowW(string c, string t);
  // What Windows sends the app when someone right-clicks its icon next to the clock.
  public static bool RightClickIcon() { var h = FindWindowW("tray_icon_app", null); return h != IntPtr.Zero && PostMessage(h, 6002, IntPtr.Zero, (IntPtr)0x204) && PostMessage(h, 6002, IntPtr.Zero, (IntPtr)0x205); }
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern IntPtr FindWindowExW(IntPtr parent, IntPtr after, string c, string t);
  [DllImport("user32.dll")] static extern IntPtr SendMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] static extern int GetMenuItemCount(IntPtr menu);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetMenuStringW(IntPtr menu, uint item, StringBuilder s, int max, uint f);
  [DllImport("user32.dll")] static extern bool GetMenuItemRect(IntPtr h, IntPtr menu, uint item, out RECT r);
  // The items of the menu that is open: "name|x|y" for each, with the middle of the item.
  public static string[] MenuItems() {
    var found = new List<string>(); var h = IntPtr.Zero;
    while ((h = FindWindowExW(IntPtr.Zero, h, "#32768", null)) != IntPtr.Zero) {
      if (!IsWindowVisible(h)) continue;
      var menu = SendMessageW(h, 0x1E1, IntPtr.Zero, IntPtr.Zero);
      for (int i = 0; i < GetMenuItemCount(menu); i++) {
        var s = new StringBuilder(256); RECT r; GetMenuStringW(menu, (uint)i, s, 256, 0x400);
        if (!GetMenuItemRect(IntPtr.Zero, menu, (uint)i, out r)) GetMenuItemRect(h, menu, (uint)i, out r);
        if (s.Length > 0) found.Add(s + "|" + (r.L + r.R) / 2 + "|" + (r.T + r.B) / 2); } }
    return found.ToArray(); }
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)] struct USER {
    public int Pid; public System.Runtime.InteropServices.ComTypes.FILETIME Started;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst=256)] public string Name; [MarshalAs(UnmanagedType.ByValTStr, SizeConst=64)] public string Service;
    public int Type; public uint Status; public uint Session; [MarshalAs(UnmanagedType.Bool)] public bool Restartable; }
  [DllImport("rstrtmgr.dll", CharSet=CharSet.Unicode)] static extern int RmStartSession(out uint s, int f, StringBuilder key);
  [DllImport("rstrtmgr.dll", CharSet=CharSet.Unicode)] static extern int RmRegisterResources(uint s, uint files, string[] names, uint a, IntPtr b, uint c, IntPtr d);
  [DllImport("rstrtmgr.dll")] static extern int RmGetList(uint s, out uint needed, ref uint count, [In, Out] USER[] users, out uint reasons);
  [DllImport("rstrtmgr.dll")] static extern int RmEndSession(uint s);
  // The programs that have a file open. Asking Windows does not get in the way of an installer.
  public static string UsersOf(string file) {
    uint s; if (RmStartSession(out s, 0, new StringBuilder(64)) != 0) return "could not ask";
    try {
      uint needed, count = 20, why; var users = new USER[20];
      if (RmRegisterResources(s, 1, new[] { file }, 0, IntPtr.Zero, 0, IntPtr.Zero) != 0) return "could not ask";
      if (RmGetList(s, out needed, ref count, users, out why) != 0) return "could not ask";
      var found = new List<string>(); for (int i = 0; i < count; i++) found.Add(users[i].Name + " " + users[i].Pid);
      return string.Join(", ", found);
    } finally { RmEndSession(s); } }
  [DllImport("user32.dll")] static extern bool SendNotifyMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  // What programs are told when the clock or the time zone changes.
  public static void ClockChanged() { SendNotifyMessageW((IntPtr)0xFFFF, 0x1E, IntPtr.Zero, IntPtr.Zero); }
  // Also finds a window that is hidden.
  public static bool Exists(string title) { return FindWindowW(null, title) != IntPtr.Zero; }
  // Ends whatever Windows is doing with the mouse for this window, such as a drag.
  public static void Interrupt(IntPtr h) { SendMessageW(h, 0x1F, IntPtr.Zero, IntPtr.Zero); }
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
Add-Type -AssemblyName System.Windows.Forms, System.Drawing, UIAutomationClient, UIAutomationTypes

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
# Right after they start, the machines can need much longer than 10 seconds to open Notepad. Once it
# had not opened by then, and the check stopped. Says how long it took, and starts it again if it closed.
function Open-Notepad([string]$file = "") {
  $from = Get-Date
  if ($file) { Start-Process notepad $file } else { Start-Process notepad }
  $next = (Get-Date).AddSeconds(30)
  while (((Get-Date) - $from).TotalSeconds -lt 120) {
    if (Windows-Of notepad) {
      $took = [int]((Get-Date) - $from).TotalSeconds
      if ($took -ge 10) { Write-Host "  Notepad needed $took s to open" }
      return
    }
    if ((Get-Date) -ge $next -and -not (Get-Process notepad -ErrorAction SilentlyContinue)) {
      if ($file) { Start-Process notepad $file } else { Start-Process notepad }
      $next = (Get-Date).AddSeconds(30)
    }
    Start-Sleep -Milliseconds 200
  }
  Shot "no Notepad"
  throw "Notepad did not open in 2 minutes. That is this machine and not Stickybase."
}
function Note { @(Windows-Of stickybase)[0] }
function Rect($h) { $r = New-Object W+RECT; [void][W]::GetWindowRect($h, [ref]$r); $r }
function Click($x, $y) { [void][W]::SetCursorPos($x, $y); Start-Sleep -Milliseconds 150; [W]::mouse_event(2,0,0,0,[IntPtr]::Zero); Start-Sleep -Milliseconds 60; [W]::mouse_event(4,0,0,0,[IntPtr]::Zero); Start-Sleep -Milliseconds 400 }
# The file can be missing for an instant while the app swaps in a new one. Get-Content keeps the
# app from swapping it while it reads, and then going back to a copy fails. This way of opening doesn't.
function Read-Notes {
  $file = [IO.File]::Open("$env:APPDATA\io.github.aymarri.stickybase\notes.json", "Open", "Read", "ReadWrite, Delete")
  try { (New-Object IO.StreamReader $file).ReadToEnd() } finally { $file.Dispose() }
}
function Saved {
  foreach ($try in 1..10) {
    try { return Read-Notes | ConvertFrom-Json } catch { Start-Sleep -Milliseconds 50 }
  }
  [pscustomobject]@{ notes = @() }
}

$v = Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion"
"Windows build $($v.CurrentBuild).$($v.UBR), $env:PROCESSOR_ARCHITECTURE"

# GitHub's own tool on the Windows 11 machines starts wsl.exe every 30 seconds. That opens a terminal,
# which has the keyboard for up to half a second. Letters typed at that moment went there, in Notepad
# and Edge too. Windows now starts systray.exe in its place, which does nothing and has no window.
$instead = "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\wsl.exe"
[void](New-Item $instead -Force); Set-ItemProperty $instead Debugger "$env:SystemRoot\System32\systray.exe"
Stop-Process -Name wsl -Force -ErrorAction SilentlyContinue

# These open by themselves on the Windows 11 machines, at any time, and take a click that was
# meant for a note: the welcome screen, and a dialog left over from setting them up.
[void](Start-Job { while ($true) { Stop-Process -Name WWAHost, SystemPropertiesPerformance -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 200 } })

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
function Drag([int]$x, [int]$y, [int]$dx, [int]$dy, [IntPtr]$interrupt = 0) {
  [void][W]::SetCursorPos($x, $y); Start-Sleep -Milliseconds 200
  [W]::mouse_event(2,0,0,0,[IntPtr]::Zero); Start-Sleep -Milliseconds 300
  1..10 | ForEach-Object { [void][W]::SetCursorPos($x + $dx * $_ / 10, $y + $dy * $_ / 10); Start-Sleep -Milliseconds 30; if ($_ -eq 3 -and $interrupt -ne 0) { [W]::Interrupt($interrupt) } }
  [W]::mouse_event(4,0,0,0,[IntPtr]::Zero); Start-Sleep 1
}
function Edges($h) { $c = [W]::Client($h); "$($c.L) $($c.T) $($c.R) $($c.B)" }
# The buttons are at the right of the bar: new, style, lock, delete.
function Press-Button([IntPtr]$h, [int]$fromRight) { $c = [W]::Client($h); Click ($c.R - [int]($fromRight * $s)) ($c.T + [int](14 * $s)) }


# Finds things by the name that a screen reader would say.
function Parts($h, [string]$name, [string]$kind = "") {
  try {
    $from = if ($h) { [Windows.Automation.AutomationElement]::FromHandle($h) } else { [Windows.Automation.AutomationElement]::RootElement }
    $named = New-Object Windows.Automation.PropertyCondition ([Windows.Automation.AutomationElement]::NameProperty), $name
    @($from.FindAll([Windows.Automation.TreeScope]::Descendants, $named) | Where-Object { -not $kind -or $_.Current.ControlType.ProgrammaticName -eq "ControlType.$kind" })
    $script:trouble = ""
  } catch { $script:trouble = " Error: $_"; @() }
}
function Middle($part) { $b = $part.Current.BoundingRectangle; @([int]($b.X + $b.Width / 2), [int]($b.Y + $b.Height / 2)) }
# A real click on the thing with this name.
function Click-Part($h, [string]$name, [string]$kind = "") {
  $script:part = $null
  $found = Wait-For { $script:part = @(Parts $h $name $kind)[0]; $script:part } 10
  if (-not $found) { Write-Host "  did not find '$name'. There is: $(Page-Text $h)$script:trouble"; return $false }
  $c = [W]::Client($h)
  foreach ($turn in 0..10) {
    $b = $script:part.Current.BoundingRectangle; $y = $b.Y + $b.Height / 2
    if (-not $b.IsEmpty -and $y -gt $c.T -and $y -lt $c.B) { break }
    if ($turn -eq 10) { Write-Host "  '$name' is out of view"; return $false }
    # Further down the page, where a click would land on something else. Turns the mouse wheel.
    [void][W]::SetCursorPos(($c.L + $c.R) / 2, ($c.T + $c.B) / 2)
    [W]::mouse_event(0x800, 0, 0, [uint32]4294967056, [IntPtr]::Zero); Start-Sleep -Milliseconds 700
    $script:part = @(Parts $h $name $kind)[0]
    if (-not $script:part) { Write-Host "  '$name' went away"; return $false }
  }
  $at = Middle $script:part
  Click $at[0] $at[1]
  return $true
}
# The icon's menu, opened by telling the app about a click that no person made. Now and then
# Windows closes such a menu at once, so this tries again and says so.
function Pick-From-Menu([string]$name, [scriptblock]$worked, [string]$picture = "") {
  # Windows' own list of the items, because a screen reader's view of a menu is not always there.
  foreach ($try in 1..3) {
    [void][W]::SetCursorPos(400, 400)
    if (-not [W]::RightClickIcon()) { return $false }
    Start-Sleep 1
    if ($picture) { Shot $picture }
    $items = [W]::MenuItems()
    $item = @($items | Where-Object { $_ -like "$name|*" })[0]
    if ($item) {
      $at = $item -split "\|"
      Click ([int]$at[1]) ([int]$at[2])
      if (Wait-For $worked 10) { return $true }
    }
    Write-Host "  the menu did not work, try $try. It has: $($items -join ', ')"
  }
  $false
}
# Everything that can be read in a window.
function Page-Text($h) {
  try {
    $all = [Windows.Automation.AutomationElement]::FromHandle($h).FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition)
    (@($all | ForEach-Object { $_.Current.Name }) | Where-Object { $_ }) -join " | "
  } catch { "" }
}
