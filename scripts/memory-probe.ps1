# Temporary. Measures memory for each kind of process, with one build and different switches in turns.
param([Parameter(Mandatory)][string]$Installer, [int]$Rounds = 2, [int]$Rest = 60, [string]$Out = "memory-probe")
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "This script is for build machines only." }
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path
. "$PSScriptRoot/desktop-tools.ps1"
Clear-Screen
Start-Process $Installer -ArgumentList "/S" -Wait
$exe = "$env:LOCALAPPDATA\Stickybase\stickybase.exe"
$folder = "$env:APPDATA\io.github.aymarri.stickybase"
$log = "$env:TEMP\probe.txt"

function Measure-It([string]$variant, [int]$round, [string]$when) {
  $all = @(Get-CimInstance Win32_Process -Filter "Name='stickybase.exe' OR Name='msedgewebview2.exe'" |
    Where-Object { $_.Name -eq "stickybase.exe" -or $_.CommandLine -like "*io.github.aymarri.stickybase*" })
  $perf = @{}; Get-CimInstance Win32_PerfRawData_PerfProc_Process | ForEach-Object { $perf[[int]$_.IDProcess] = $_ }
  $kinds = $all | ForEach-Object {
    $kind = if ($_.Name -eq "stickybase.exe") { "app" } elseif ($_.CommandLine -match "--type=([\w-]+)") { $Matches[1] } else { "browser" }
    $p = $perf[[int]$_.ProcessId]
    [pscustomobject]@{ Kind = $kind; Work = $p.WorkingSetPrivate / 1MB; Bytes = $p.PrivateBytes / 1MB }
  }
  $work = ($kinds | Measure-Object Work -Sum).Sum; $bytes = ($kinds | Measure-Object Bytes -Sum).Sum
  $parts = ($kinds | Group-Object Kind | Sort-Object Name | ForEach-Object { "{0}*{1}={2:0.0}/{3:0.0}" -f $_.Name, $_.Count, ($_.Group | Measure-Object Work -Sum).Sum, ($_.Group | Measure-Object Bytes -Sum).Sum }) -join " "
  "MEM $variant|$round|$when|{0:0.0}|{1:0.0}|$(@($all).Count)|$parts" -f $work, $bytes
}
function Seed([int]$count) {
  $notes = 1..$count | ForEach-Object {
    $n = $_
    @{ id = $n; frame = @{ position = @((60 + 330 * ($n - 1)), 80); width = 290; height = 340 }
       title = "Note $n"; subheading = "Saturday errands"; items = @(1..8 | ForEach-Object { @{ kind = "tick"; text = "Something to do, number $_ of note $n"; done = ($_ -gt 6) } }) }
  }
  New-Item -ItemType Directory -Force $folder | Out-Null
  Get-ChildItem $folder -Filter "notes*.json" | Remove-Item -Force
  @{ version = 1; notes = @($notes); startupConfigured = $true } | ConvertTo-Json -Depth 9 | Set-Content "$folder\notes.json" -Encoding utf8NoBOM
}
function Stop-It { Stop-Process -Name stickybase -Force -ErrorAction SilentlyContinue; [void](Wait-For { -not (Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object CommandLine -like "*io.github.aymarri.stickybase*") } 15); Start-Sleep 1 }
function Start-It([int]$count) {
  Stop-It; Seed $count; Start-Process $exe
  if (-not (Wait-For { @(Windows-Of stickybase).Count -eq $count } 30)) { Write-Host "  notes open: $(@(Windows-Of stickybase).Count), not $count" }
  [void][W]::SetCursorPos(5, 700); Start-Sleep $Rest
}
$variants = [ordered]@{ base = ""; find = "find"; low = "low"; limit = ""; suspend = "suspend" }
$machine = "$env:PROCESSOR_ARCHITECTURE $((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB -as [int]) GB"
"  $machine"
# The first start makes the browser's own files, so it doesn't count.
Start-It 1; Shot "warm up"
"  data: $((Saved).notes.Count) notes, items on the first: $(@((Saved).notes[0].items).Count)"
foreach ($round in 1..$Rounds) {
  $names = @($variants.Keys); if ($round % 2 -eq 0) { [array]::Reverse($names) }
  foreach ($v in $names) {
    $env:STICKYBASE_PROBE = $variants[$v]
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = if ($v -eq "limit") { "--renderer-process-limit=1" } else { "" }
    if (-not $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS) { Remove-Item Env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS -ErrorAction SilentlyContinue }
    Remove-Item $log -ErrorAction SilentlyContinue
    Start-It 1
    Measure-It $v $round "1 note"
    [System.Windows.Forms.SendKeys]::SendWait("^%n")
    $opened = Wait-For { @(Windows-Of stickybase).Count -eq 2 } 10; Start-Sleep 3
    [System.Windows.Forms.SendKeys]::SendWait("{ESC}")
    $closed = Wait-For { @(Windows-Of stickybase).Count -eq 1 } 5; Start-Sleep $Rest
    if (-not ($opened -and $closed)) { "  find opened $opened, closed $closed" }
    Measure-It $v $round "after find"
    $ok = Pick-From-Menu "Settings" { @(Windows-Of stickybase).Count -eq 2 }; Start-Sleep 3
    $note = @(Windows-Of stickybase | Where-Object { ([W]::GetWindowLong($_, -20) -band 0x80) -ne 0 })[0]
    @(Windows-Of stickybase | Where-Object { $_ -ne $note }) | ForEach-Object { [W]::Close($_) }
    $closed = Wait-For { @(Windows-Of stickybase).Count -eq 1 } 5; Start-Sleep $Rest
    if (-not ($ok -and $closed)) { "  settings opened $ok, closed $closed" }
    Measure-It $v $round "after settings"
    Start-It 3
    Measure-It $v $round "3 notes"
    $ok = Pick-From-Menu "Hide notes" { @(Windows-Of stickybase).Count -eq 0 }; Start-Sleep $Rest
    if (-not $ok) { "  hiding failed" }
    Measure-It $v $round "3 hidden"
    if (Test-Path $log) { "  log: $((Get-Content $log) -join '; ')" }
  }
}
Stop-It
