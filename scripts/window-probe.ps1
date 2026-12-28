# Temporary. What opens a terminal every 30 seconds, and which setting stops it from taking the keyboard.
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "This script is for build machines only." }
$Out = (New-Item -ItemType Directory -Force "window-probe").FullName
. "$PSScriptRoot/desktop-tools.ps1"
Clear-Screen
Start-Process notepad; [void](Wait-For { Windows-Of notepad }); Start-Sleep 2
$app = @(Windows-Of notepad)[0]; $b = [W]::Client($app)
$unused = "conhost.exe", "OpenConsole.exe", "WindowsTerminal.exe", "wt.exe", "cmd.exe", "powershell.exe", "pwsh.exe"
function Measure-It([string]$what) {
  "== $what"
  Click ([int](($b.L + $b.R) / 2)) ([int](($b.T + $b.B) / 2))
  $known = @{}; Get-CimInstance Win32_Process | ForEach-Object { $known[$_.ProcessId] = $_.Name }
  Register-CimIndicationEvent -ClassName Win32_ProcessStartTrace -SourceIdentifier starts
  $end = (Get-Date).AddSeconds(125); $was = $app; $taken = 0
  while ((Get-Date) -lt $end) {
    $now = [W]::GetForegroundWindow()
    if ($now -ne $was) {
      $p = Get-Process | Where-Object MainWindowHandle -eq $now | Select-Object -First 1
      "  $((Get-Date).ToString('HH:mm:ss.fff')) in front: $([W]::Cls($now)) of $($p.ProcessName)"
      if ($was -eq $app) { $taken++ }
      $was = $now
    }
    Start-Sleep -Milliseconds 10
  }
  foreach ($e in Get-Event -SourceIdentifier starts -ErrorAction SilentlyContinue) {
    $s = $e.SourceEventArgs.NewEvent; $known[$s.ProcessID] = $s.ProcessName
    "  $($e.TimeGenerated.ToString('HH:mm:ss.fff')) started $($s.ProcessName) by $($known[$s.ParentProcessID])"
  }
  Unregister-Event starts; Get-Event | Remove-Event
  "RESULT $what | keyboard taken $taken times in 125 s"
}
Measure-It "without wsl, part 1"
Measure-It "without wsl, part 2"
Shot "end"
