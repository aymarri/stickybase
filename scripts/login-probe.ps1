# Temporary. Who starts Stickybase in the first minutes after login, and how long each copy lives.
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "This script is for build machines only." }
$Out = (New-Item -ItemType Directory -Force "login-probe").FullName
"explorer started $((Get-Process explorer | Sort-Object StartTime | Select-Object -First 1).StartTime.ToString('HH:mm:ss')), now $((Get-Date).ToString('HH:mm:ss'))"
Register-CimIndicationEvent -ClassName Win32_ProcessStartTrace -SourceIdentifier starts
Register-CimIndicationEvent -ClassName Win32_ProcessStopTrace -SourceIdentifier stops
$names = @{}; Get-CimInstance Win32_Process | ForEach-Object { $names[[int]$_.ProcessId] = $_.Name }
Invoke-WebRequest "https://github.com/aymarri/stickybase/releases/download/v1.1.0/Stickybase-Windows-Setup.exe" -OutFile "$env:TEMP\setup.exe"
Start-Process "$env:TEMP\setup.exe" -ArgumentList "/S" -Wait
$exe = "$env:LOCALAPPDATA\Stickybase\stickybase.exe"
Start-Process $exe
$end = (Get-Date).AddMinutes(5); $was = 0; $two = 0
while ((Get-Date) -lt $end) {
  $all = @(Get-Process stickybase -ErrorAction SilentlyContinue)
  if ($all.Count -ne $was) {
    "  $((Get-Date).ToString('HH:mm:ss.fff')) copies: $($all.Count) ($($all.Id -join ', '))"
    if ($all.Count -gt 1) { $two++ }
    foreach ($p in $all) { $c = Get-CimInstance Win32_Process -Filter "ProcessId=$($p.Id)"; if ($c) { "      $($p.Id): $($c.CommandLine), started by $($names[[int]$c.ParentProcessId]) $((Get-Process -Id $c.ParentProcessId -ErrorAction SilentlyContinue).Name)" } }
    $was = $all.Count
  }
  Start-Sleep -Milliseconds 20
}
$events = @(Get-Event -SourceIdentifier starts -ErrorAction SilentlyContinue) + @(Get-Event -SourceIdentifier stops -ErrorAction SilentlyContinue)
foreach ($e in $events) { $n = $e.SourceEventArgs.NewEvent; if ($e.SourceIdentifier -eq "starts") { $names[[int]$n.ProcessID] = $n.ProcessName } }
foreach ($e in $events | Sort-Object { $_.SourceEventArgs.NewEvent.TIME_CREATED }) {
  $n = $e.SourceEventArgs.NewEvent; $at = [DateTime]::FromFileTime([long]$n.TIME_CREATED).ToString("HH:mm:ss.fff"); $by = $names[[int]$n.ParentProcessID]
  if ($n.ProcessName -like "stickybase*" -or ($e.SourceIdentifier -eq "starts" -and $by -eq "explorer.exe")) { "  $at $($e.SourceIdentifier) $($n.ProcessName) $($n.ProcessID), parent $by" }
}
"RESULT more than one copy: $two times. At the end: $(@(Get-Process stickybase -ErrorAction SilentlyContinue).Count)"
