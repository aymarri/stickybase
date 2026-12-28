# Temporary. Goes back to a copy of the notes again and again, and says what happened when that fails.
param([double]$Minutes = 6, [string]$Read = "new")
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "This script is for build machines only." }
$Out = (New-Item -ItemType Directory -Force "copies-probe").FullName
. "$PSScriptRoot/desktop-tools.ps1"
Add-Type -TypeDefinition @'
using System; using System.Collections.Generic; using System.Diagnostics; using System.Runtime.InteropServices; using System.Text; using System.Threading;
public static class Watch {
  [StructLayout(LayoutKind.Sequential)] struct R { public int L, T, Rr, B; }
  [StructLayout(LayoutKind.Sequential)] struct GUI { public int cb, flags; public IntPtr active, focus, capture, menu, move, caret; public R rc; }
  [DllImport("user32.dll")] static extern bool GetGUIThreadInfo(uint t, ref GUI g);
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  delegate bool Each(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr h, Each e, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(Each e, IntPtr l);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern IntPtr SendMessageTimeoutW(IntPtr h, uint m, IntPtr w, StringBuilder s, uint f, uint ms, out IntPtr r);
  public static string Title(IntPtr h) { var s = new StringBuilder(500); GetWindowText(h, s, 500); return s.ToString(); }
  public static IntPtr Titled(string part) { var found = IntPtr.Zero; EnumWindows((h, l) => { if (Title(h).Contains(part)) { found = h; return false; } return true; }, IntPtr.Zero); return found; }
  public static IntPtr Edit(IntPtr top) { var found = IntPtr.Zero; EnumChildWindows(top, (h, l) => { var s = new StringBuilder(99); GetClassName(h, s, 99); if (s.ToString().ToUpper().Contains("EDIT")) { found = h; return false; } return true; }, IntPtr.Zero); return found; }
  public static string Text(IntPtr h) { var s = new StringBuilder(500); IntPtr r; return SendMessageTimeoutW(h, 0xD, (IntPtr)500, s, 2, 1000, out r) == IntPtr.Zero ? "?" : s.ToString(); }
  static readonly List<string> log = new List<string>(); static readonly Stopwatch clock = Stopwatch.StartNew();
  static string Name(IntPtr h) { if (h == IntPtr.Zero) return "none"; var s = new StringBuilder(99); GetClassName(h, s, 99); uint p; GetWindowThreadProcessId(h, out p); string n; try { n = Process.GetProcessById((int)p).ProcessName; } catch { n = "?"; } return s + " of " + n; }
  public static void Start() { new Thread(() => { IntPtr a = (IntPtr)(-1), b = a; while (true) {
      var g = new GUI(); g.cb = Marshal.SizeOf(typeof(GUI)); GetGUIThreadInfo(0, ref g); var f = GetForegroundWindow();
      if (f != a || g.focus != b) { a = f; b = g.focus; var at = clock.ElapsedMilliseconds; var line = at + " ms: front " + Name(f) + ", keyboard " + Name(g.focus); lock (log) log.Add(line); }
      Thread.Sleep(1); } }) { IsBackground = true }.Start(); }
  public static void Mark(string what) { lock (log) log.Add(clock.ElapsedMilliseconds + " ms: " + what); }
  public static string[] Take() { lock (log) { var all = log.ToArray(); log.Clear(); return all; } }
}
'@
[Watch]::Start()
Clear-Screen
$data = "$env:APPDATA\io.github.aymarri.stickybase"
Invoke-WebRequest "https://github.com/aymarri/stickybase/releases/download/v1.1.0/Stickybase-Windows-Setup.exe" -OutFile "$env:TEMP\setup.exe"
Start-Process "$env:TEMP\setup.exe" -ArgumentList "/S" -Wait
$exe = "$env:LOCALAPPDATA\Stickybase\stickybase.exe"
Start-Process $exe; [void](Wait-For { Note } 30); Start-Sleep 3
[void](Click-Part (Note) "Item" "Edit"); [System.Windows.Forms.SendKeys]::SendWait("start")
[void](Wait-For { (Saved).notes[0].items[0].text -eq "start" } 5); Start-Sleep 1
Stop-Process -Name stickybase -Force; Start-Sleep 2
# Two copies from earlier days, with a different text in each.
[void](New-Item -ItemType Directory -Force "$data\backups")
$english = [Globalization.CultureInfo]::InvariantCulture; $copies = @()
foreach ($back in 1, 2) {
  $day = (Get-Date).AddDays(-$back)
  (Get-Content "$data\notes.json" -Raw).Replace('"start"', "`"copy $back`"") | Set-Content "$data\backups\notes-$($day.ToString('yyyy-MM-dd')).json" -NoNewline
  $copies += "Use these notes: $($day.ToString('dddd d MMMM', $english))"
}
Start-Process $exe; [void](Wait-For { Note } 30); Start-Sleep 3
$note = Note
function Page { @(Windows-Of stickybase | Where-Object { $_ -ne $note })[0] }
"settings open: $(Pick-From-Menu "Settings" { Page })"; Start-Sleep 2
$page = Page
"it lists: $(([regex]::Matches((Page-Text $page), 'Use these notes: [^|]*') | ForEach-Object Value) -join ', ')"
function Text-Now { "$(@((Saved).notes[0].items)[0].text)" }
$tries = 0; $failed = 0; $closed = 0; $end = (Get-Date).AddMinutes($Minutes)
while ((Get-Date) -lt $end) {
  $which = $tries % 2; $want = "copy $($which + 1)"; $tries++
  # As in the desktop check: typing in the note, with Settings out of the way.
  [void][W]::ShowWindow($page, 6); Start-Sleep 1
  [void](Click-Part $note "Item" "Edit"); [System.Windows.Forms.SendKeys]::SendWait("{END}!"); [void](Wait-For { (Text-Now) -like "*!*" } 5)
  [void][W]::ShowWindow($page, 9); if ($tries % 3) { Start-Sleep 1 }
  [void][Watch]::Take(); [Watch]::Mark("start")
  $one = Click-Part $page $copies[$which] "Button"; [Watch]::Mark("asked")
  $two = Click-Part $page "Replace my notes" "Button"
  $under = [W]::GetForegroundWindow(); [Watch]::Mark("agreed")
  if (-not $two) { $closed++ }
  # Reads without a pause for the time that going back takes.
  $until = (Get-Date).AddSeconds(1.5)
  while ((Get-Date) -lt $until) { try { [void]$(if ($Read -eq "old") { Get-Content "$data\notes.json" -Raw -ErrorAction Stop } else { Read-Notes }) } catch { } }
  if (-not (Wait-For { (Text-Now) -eq $want } 5)) {
    $failed++
    "  FAILED $((Get-Date).ToString('HH:mm:ss')) try $tries, wanted '$want', has '$(Text-Now)', clicked $one $two, front was settings: $($under -eq $page)"
    [Watch]::Take() | ForEach-Object { "      $_" }
    $all = Page-Text $page; $i = $all.IndexOf("Copies of your notes"); "      page: $($all.Substring([Math]::Max($i, 0)))"
    Shot "failed"
    if ($all -match "Replace my notes") { [void](Click-Part $page "Cancel" "Button") }
  }
}
Shot "end"
"RESULT reading the $Read way: tries $tries | failed $failed | the question was gone $closed"
