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
$end = (Get-Date).AddMinutes(2.5); $was = 0; $two = 0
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

# A second copy, started as Windows does at login, at different moments after the first one.
Unregister-Event starts; Unregister-Event stops
$slow = 0; $stay = 0; $n = 0; $longest = 0
foreach ($round in 1..5) {
  foreach ($delay in 0, 50, 150, 300, 600, 1200, 3000) {
    Stop-Process -Name stickybase -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 700
    $n++; $clock = [Diagnostics.Stopwatch]::StartNew()
    $first = Start-Process $exe -PassThru
    if ($delay) { Start-Sleep -Milliseconds $delay }
    $second = Start-Process $exe -ArgumentList "--at-login" -PassThru; $from = $clock.ElapsedMilliseconds
    while ($clock.ElapsedMilliseconds -lt $from + 8000 -and -not ($first.HasExited -or $second.HasExited)) { Start-Sleep -Milliseconds 10 }
    $took = $clock.ElapsedMilliseconds - $from; $longest = [Math]::Max($longest, $took)
    Start-Sleep 1; $left = @(Get-Process stickybase -ErrorAction SilentlyContinue).Count
    if ($left -ne 1) { $stay++ }
    "  second copy $delay ms after the first: two copies for $took ms, then $left. Closed: $(if ($first.HasExited) { 'first ' })$(if ($second.HasExited) { 'second' })"
  }
}
"RESULT started twice $n times | not exactly one copy left: $stay | longest time with two: $longest ms"
