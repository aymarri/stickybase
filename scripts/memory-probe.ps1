# Temporary. Measures memory for each kind of process, with one build and different switches in turns.
param([Parameter(Mandatory)][string]$Installer, [string]$What = "versions", [int]$Rounds = 2, [int]$Rest = 60, [string]$Out = "memory-probe")
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "This script is for build machines only." }
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path
. "$PSScriptRoot/desktop-tools.ps1"
Clear-Screen
# The program is one file, so both versions can run from folders of their own.
$installed = "$env:LOCALAPPDATA\Stickybase\stickybase.exe"
New-Item -ItemType Directory -Force C:\old, C:\new | Out-Null
Invoke-WebRequest "https://github.com/aymarri/stickybase/releases/download/v1.1.0/Stickybase-Windows-Setup.exe" -OutFile old-setup.exe
Start-Process ./old-setup.exe -ArgumentList "/S" -Wait; Copy-Item $installed C:\old
Start-Process $Installer -ArgumentList "/S" -Wait; Copy-Item $installed C:\new
"  versions: $((Get-Item C:\old\stickybase.exe).VersionInfo.FileVersion) and $((Get-Item C:\new\stickybase.exe).VersionInfo.FileVersion)"
$exe = "C:\new\stickybase.exe"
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
"  $env:PROCESSOR_ARCHITECTURE $((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB -as [int]) GB"
# The first start makes the browser's own files, so it doesn't count.
Start-It 1
if ($What -eq "limit") {
  foreach ($round in 1..$Rounds) {
    foreach ($v in "base", "limit") {
      $env:STICKYBASE_PROBE = $v
      Start-It 3
      $lines = @(Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object { $_.CommandLine -like "*io.github.aymarri.stickybase*" } | ForEach-Object CommandLine)
      $has = @($lines | Where-Object { $_ -match "renderer-process-limit" })
      "  $v has the option: main $(@($has | Where-Object { $_ -notmatch '--type=' }).Count), others $(@($has | Where-Object { $_ -match '--type=' }).Count), pages $(@($lines | Where-Object { $_ -match '--type=renderer' }).Count)"
      Measure-It $v $round "3 notes"
    }
  }
} else {
  foreach ($round in 1..$Rounds) {
    foreach ($v in $(if ($round % 2) { "old", "new" } else { "new", "old" })) {
      $exe = "C:\$v\stickybase.exe"
      Start-It 1; Measure-It $v $round "1 note"
      [System.Windows.Forms.SendKeys]::SendWait("^%n")
      $opened = Wait-For { @(Windows-Of stickybase).Count -eq 2 } 10; Start-Sleep 3
      [System.Windows.Forms.SendKeys]::SendWait("{ESC}")
      if (-not ($opened -and (Wait-For { @(Windows-Of stickybase).Count -eq 1 } 5))) { "  find did not open or close" }
      Start-Sleep 360; Measure-It $v $round "after find"
      Start-It 3; Measure-It $v $round "3 notes"
    }
  }
}
Stop-It
