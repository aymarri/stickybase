# Temporary. Types the same text into several programs in turn, and counts what gets lost.
param([int]$Copy = 1, [double]$Minutes = 6, [string]$Out = "typing-probe")
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "This script is for build machines only." }
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path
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
$A = [System.Windows.Automation.AutomationElement]
Clear-Screen

# The programs that are not Stickybase. They stay open the whole time, beside the note.
@'
Add-Type -AssemblyName System.Windows.Forms
$f = New-Object Windows.Forms.Form; $f.Text = "Bare text box"; $f.StartPosition = "Manual"; $f.Location = "0,0"; $f.Size = "380,300"
$t = New-Object Windows.Forms.TextBox; $t.Multiline = $true; $t.Dock = "Fill"; $f.Controls.Add($t); [void]$f.ShowDialog()
'@ | Set-Content "$env:TEMP\box.ps1"
$box = Start-Process pwsh -ArgumentList "-NoProfile", "-File", "$env:TEMP\box.ps1" -WindowStyle Hidden -PassThru
Set-Content "$env:TEMP\typing.txt" "" -NoNewline
Start-Process notepad "$env:TEMP\typing.txt"
'<!doctype html><title>Edge field</title><textarea aria-label="field" style="position:fixed;inset:0;width:100%;height:100%"></textarea>' | Set-Content "$env:TEMP\field.html"
$edge = @("${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe", "$env:ProgramFiles\Microsoft\Edge\Application\msedge.exe" | Where-Object { Test-Path $_ })[0]
Start-Process $edge -ArgumentList "--app=file:///$($env:TEMP -replace '\\','/')/field.html", "--user-data-dir=$env:TEMP\edge-probe", "--no-first-run", "--no-default-browser-check", "--force-renderer-accessibility"
Start-Sleep 8
function Window-Titled([string]$like) { foreach ($p in Get-Process | Where-Object { $_.MainWindowTitle -like $like }) { return $p.MainWindowHandle } }
$places = [ordered]@{ "text box" = @("Bare text box", 0, 0); "Notepad" = @("*typing*Notepad*", 0, 330); "Edge" = @("Edge field*", 400, 400) }
$targets = [ordered]@{}
function Field($h, [bool]$document) {
  $kinds = @([System.Windows.Automation.ControlType]::Edit) + $(if ($document) { [System.Windows.Automation.ControlType]::Document })
  foreach ($kind in $kinds) {
    $found = $A::FromHandle($h).FindFirst("Descendants", (New-Object System.Windows.Automation.PropertyCondition($A::ControlTypeProperty, $kind)))
    if ($found) { return $found }
  }
}
foreach ($name in $places.Keys) {
  $title, $x, $y = $places[$name]; $h = $null; foreach ($go in 1..20) { $h = Window-Titled $title; if ($h) { break }; Start-Sleep 1 }
  if (-not $h) { "  $name did not open"; continue }
  [void][W]::ShowWindow($h, 9); [void][W]::MoveWindow($h, $x, $y, 380, 300, $true); Start-Sleep 1
  $field = Field $h ($name -eq "Notepad")
  if (-not $field) { "  $name has no field"; continue }
  $targets[$name] = @{ window = $h; field = $field }
}
Shot "open"

function Read-Field($target) {
  if ($target.note) { return "$(@((Saved).notes[0].items)[0].text)" }
  $pattern = $null
  if ($target.field.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$pattern)) { return $pattern.Current.Value.TrimEnd("`r", "`n") }
  $target.field.GetCurrentPattern([System.Windows.Automation.TextPattern]::Pattern).DocumentRange.GetText(-1).TrimEnd("`r", "`n")
}
# Like a quick person: one key every 40 ms, straight from the keyboard's point of view.
function Type-Slowly([string]$text) {
  foreach ($c in $text.ToCharArray()) {
    $k = if ($c -eq ".") { 0xBE } else { [int][char]::ToUpper($c) }
    [W]::keybd_event($k, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 15; [W]::keybd_event($k, 0, 2, [IntPtr]::Zero); Start-Sleep -Milliseconds 25
  }
}
$count = [ordered]@{}
function Try-One([string]$name, $target, [string]$speed) {
  $b = if ($target.note) { $target.at } else { $r = [W]::Client($target.window); @([int](($r.L + $r.R) / 2), [int](($r.T + $r.B) / 2)) }
  Click $b[0] $b[1]
  foreach ($again in 1..4) {
    if ((Read-Field $target) -eq "") { break }
    [System.Windows.Forms.SendKeys]::SendWait("^a{DEL}"); [void](Wait-For { (Read-Field $target) -eq "" } 1.5)
  }
  $start = Read-Field $target
  $key = "$name, $speed"; if (-not $count[$key]) { $count[$key] = @{ tries = 0; lost = 0; elsewhere = 0; skipped = 0 } }
  if ($start -ne "" -or [W]::GetForegroundWindow() -ne $target.window) { $count[$key].skipped++; return }
  [void][Watch]::Take(); [Watch]::Mark("typing starts")
  if ($speed -eq "fast") { [System.Windows.Forms.SendKeys]::SendWait("www.example.com") } else { Type-Slowly "www.example.com" }
  [Watch]::Mark("typing ends")
  $count[$key].tries++
  if (-not (Wait-For { (Read-Field $target) -eq "www.example.com" } 3)) {
    $log = [Watch]::Take(); $away = @($log | Where-Object { $_ -match "front " }).Count
    if ($away) { $count[$key].elsewhere++ } else { $count[$key].lost++ }
    "  LOST $((Get-Date).ToString('HH:mm:ss')) $key arrived as '$(Read-Field $target)'"
    $log | ForEach-Object { "      $_" }
  }
}

$versions = if ($Copy % 2) { "1.0.0", "1.1.0" } else { "1.1.0", "1.0.0" }
foreach ($version in $versions) {
  Stop-Process -Name stickybase -Force -ErrorAction SilentlyContinue; Start-Sleep 1
  if (Test-Path "$env:LOCALAPPDATA\Stickybase\uninstall.exe") { Start-Process "$env:LOCALAPPDATA\Stickybase\uninstall.exe" -ArgumentList "/S" -Wait; Start-Sleep 4 }
  Remove-Item "$env:APPDATA\io.github.aymarri.stickybase\notes*.json" -ErrorAction SilentlyContinue
  Invoke-WebRequest "https://github.com/aymarri/stickybase/releases/download/v$version/Stickybase-Windows-Setup.exe" -OutFile "$env:TEMP\setup-$version.exe"
  Start-Process "$env:TEMP\setup-$version.exe" -ArgumentList "/S" -Wait
  $exe = "$env:LOCALAPPDATA\Stickybase\stickybase.exe"
  "installed: $((Get-Item $exe).VersionInfo.ProductVersion), wanted $version"
  Start-Process $exe; [void](Wait-For { Note } 30); Start-Sleep 4
  $note = Note; $item = @(Parts $note "Item" "Edit")[0]
  $targets["Stickybase"] = @{ window = $note; note = $true; at = (Middle $item) }
  "note is on top at its place: $([W]::At($targets.Stickybase.at[0], $targets.Stickybase.at[1]) -eq $note)"
  Shot "ready $version"
  $end = (Get-Date).AddMinutes($Minutes); $round = 0
  while ((Get-Date) -lt $end) {
    $round++
    foreach ($name in @($targets.Keys)) {
      Try-One $(if ($name -eq "Stickybase") { "Stickybase $version" } else { $name }) $targets[$name] $(if ($round % 2) { "fast" } else { "slow" })
    }
  }
  Shot "done $version"
}
foreach ($key in $count.Keys) { $c = $count[$key]; "RESULT $key | tries $($c.tries) | lost $($c.lost) | lost while the keyboard moved $($c.elsewhere) | skipped $($c.skipped)" }
