param([string]$New, [string]$Out = "update-check")
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force $Out | Out-Null; $Out = (Resolve-Path $Out).Path
. "$PSScriptRoot/desktop-tools.ps1"
[void](Start-Job { while ($true) { Stop-Process -Name wsl, WWAHost -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 200 } })
$exe = "$env:LOCALAPPDATA\Stickybase\stickybase.exe"
Start-Process $New -ArgumentList "/S" -Wait
foreach ($round in 1..2) { foreach ($way in "nothing reads", "read as the test did", "read without a pause") {
  $bad = 0; $box = ""
  foreach ($i in 1..12) {
    $p = Start-Process $New -ArgumentList "/P", "/UPDATE" -PassThru
    $end = (Get-Date).AddSeconds(30)
    while (-not $p.HasExited -and (Get-Date) -lt $end) {
      if ($way -eq "nothing reads") { Start-Sleep -Milliseconds 100 }
      else {
        if (Test-Path $exe) { [void](Get-Item $exe).VersionInfo.ProductVersion }
        if ($way -eq "read as the test did") { Start-Sleep -Milliseconds 100 }
        elseif (@(Windows-Of "Stickybase-*" | Where-Object { [W]::Cls($_) -eq "#32770" -and (Page-Text $_) -like "*Error opening*" })) { break }
      }
    }
    if (-not $p.HasExited) { $bad++; $box = @(Windows-Of "Stickybase-*" | ForEach-Object { Page-Text $_ })[0]; $p.Kill(); $p.WaitForExit(); Start-Sleep 1 }
  }
  "RESULT $way`: $bad of 12 stopped. $box"
} }
