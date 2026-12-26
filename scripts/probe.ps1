param([string]$Installer)
$ast = [System.Management.Automation.Language.Parser]::ParseFile("$PSScriptRoot/desktop-check.ps1", [ref]$null, [ref]$null)
$src = ($ast.FindAll({ param($n) $n -is [System.Management.Automation.Language.StringConstantExpressionAst] -and $n.Value -like '*class W*' }, $true))[0].Value
Add-Type $src
Add-Type -AssemblyName System.Windows.Forms
[void][W]::SetProcessDpiAwarenessContext([IntPtr](-4))
foreach ($f in $ast.FindAll({ param($n) $n -is [System.Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -in 'Windows-Of', 'Wait-For', 'Click' }, $true)) { Invoke-Expression $f.Extent.Text }
$exe = "$env:LOCALAPPDATA\Stickybase\stickybase.exe"
Start-Process $Installer -ArgumentList "/S" -Wait
Start-Process $exe
[void](Wait-For { Windows-Of stickybase } 30); Start-Sleep 4
$note = @(Windows-Of stickybase)[0]
Start-Process notepad; [void](Wait-For { Windows-Of notepad }); Start-Sleep 2
$pad = @(Windows-Of notepad)[0]
$c = [W]::Client($note); $x = [int](($c.L + $c.R) / 2); $y = [int](($c.T + $c.B) / 2)
$job = Start-Job { while ($true) { Stop-Process -Name WWAHost, StartMenuExperienceHost, wsl, WindowsTerminal -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 300 } }
Start-Sleep 5
$clicks = 0; $covered = 0
foreach ($round in 1..15) {
  [void][W]::ShowWindow($pad, 3); Start-Sleep -Milliseconds 700
  [W]::WinD()
  if (-not (Wait-For { [W]::At($x, $y) -eq $note } 5)) { "round $round | not visible after Win+D: $([W]::Cls([W]::At($x, $y))), notepad minimised $([W]::IsIconic($pad))"; [W]::WinD(); Start-Sleep 1; continue }
  Start-Sleep -Milliseconds 800
  foreach ($k in 1..6) {
    [void][W]::SetCursorPos($c.L + 21, $c.T + 106)
    [W]::mouse_event(2,0,0,0,[IntPtr]::Zero); Start-Sleep -Milliseconds 40; [W]::mouse_event(4,0,0,0,[IntPtr]::Zero)
    $clicks++
    $end = (Get-Date).AddMilliseconds(500); $bad = $null
    while ((Get-Date) -lt $end) {
      $over = [W]::At($x, $y)
      if ($over -ne $note) { if (-not $bad) { $bad = Get-Date; $covered++; $id = [W]::Cls($over) } }
      elseif ($bad) { break }
      Start-Sleep -Milliseconds 5
    }
    if ($bad) { "round $round click $k | covered by $id for $([int]((Get-Date) - $bad).TotalMilliseconds) ms or more, notepad minimised $([W]::IsIconic($pad))" }
  }
}
"total | $clicks clicks, covered $covered times"
Get-Process | Where-Object MainWindowTitle | ForEach-Object { "open | $($_.ProcessName)" }
