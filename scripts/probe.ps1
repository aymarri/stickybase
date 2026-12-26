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
[void](Wait-For { Windows-Of stickybase } 30); Start-Sleep 5
$note = @(Windows-Of stickybase)[0]
"resolution $([W]::Resolution(1920, 1080))"; Start-Sleep 3
Start-Process notepad; [void](Wait-For { Windows-Of notepad }); Start-Sleep 2
$pad = @(Windows-Of notepad)[0]
foreach ($try in 1..4) {
  [W]::WinD(); Start-Sleep 2
  $c = [W]::Client($note); Click ($c.L + 40) ($c.T + 50); [System.Windows.Forms.SendKeys]::SendWait("{F1}")
  if (Wait-For { @(Windows-Of stickybase).Count -eq 2 } 5) { break }
}
Start-Sleep 2
$help = @(Windows-Of stickybase | Where-Object { $_ -ne $note })[0]
if (-not $help) { 'no help window | using the note twice'; $help = $note }
function State($what) {
  $c = [W]::Client($note); $h = [W]::Client($help)
  "$what | screen $([W]::ScreenDpi($note)) note $([W]::GetDpiForWindow($note)) $($c.R-$c.L)x$($c.B-$c.T) at $($c.L),$($c.T) | help $([W]::GetDpiForWindow($help)) $($h.R-$h.L)x$($h.B-$h.T) | notepad $([W]::GetDpiForWindow($pad))"
}
[void][W]::ShowWindow($pad, 9); Start-Sleep 1
State "before"
"scale $([W]::Scale(1)) $([W]::ScaleSteps())"
foreach ($i in 0..8) { State "after $i s"; Start-Sleep 1 }
$c = [W]::Client($note)
[void][W]::MoveWindow($note, $c.L - 20, $c.T + 20, $c.R - $c.L, $c.B - $c.T, $true); Start-Sleep 1
State "note moved by 20"
$h = [W]::Client($help)
[void][W]::MoveWindow($help, $h.L - 20, $h.T + 20, 500, 500, $true); Start-Sleep 1
State "help moved"
[void][W]::ShowWindow($note, 0); Start-Sleep 1; [void][W]::ShowWindow($note, 4); Start-Sleep 1
State "note hidden and shown"
Stop-Process -Name stickybase -Force; Start-Sleep 1; Start-Process $exe
[void](Wait-For { Windows-Of stickybase } 30); Start-Sleep 4
$note = @(Windows-Of stickybase)[0]; $help = $note
State "app restarted at the new scale"
"scale back $([W]::Scale(0))"; Start-Sleep 4
State "scale back to 100%"
