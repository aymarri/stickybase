# Updates the installed app for real on a Windows desktop: first by hand from version 0.1.0,
# as everyone on that version must, and then from inside the app.
# $Old is this version of the app with a lower number. It asks a server on this machine for
# updates and trusts a key that is made for one run and thrown away. $New is the real installer.
# Like desktop-check.ps1, this is only for build machines. It deletes saved notes.
param([Parameter(Mandatory)][string]$Old, [Parameter(Mandatory)][string]$New,
  [Parameter(Mandatory)][string]$Signature, [Parameter(Mandatory)][string]$Version, [int]$Repeat = 1, [string]$Out = "update-check")
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "This script is for build machines only." }
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path
. "$PSScriptRoot/desktop-tools.ps1"
[void](Start-Job { while ($true) { Stop-Process -Name wsl, WWAHost -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 200 } })
Clear-Screen

$exe = "$env:LOCALAPPDATA\Stickybase\stickybase.exe"
$run = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
function At-Login { "$((Get-ItemProperty $run -ErrorAction SilentlyContinue).Stickybase)" }
function Installed { if (Test-Path $exe) { (Get-Item $exe).VersionInfo.ProductVersion } }
function Notes { (Saved).notes | ConvertTo-Json -Depth 9 -Compress }
function Stop-App { Stop-Process -Name stickybase -Force -ErrorAction SilentlyContinue; Start-Sleep 1 }
function Start-App { Start-Process $exe; [void](Wait-For { Note } 30); Start-Sleep 3 }
function About { @(Windows-Of stickybase | Where-Object { $_ -ne $script:note })[0] }
function Says([string]$words, [int]$seconds = 20) {
  $ok = Wait-For { $h = About; $h -and (Page-Text $h) -like "*$words*" } $seconds
  if (-not $ok) { Write-Host "  the page says: $(if (About) { Page-Text (About) })" }
  $ok
}

# The icon's menu, opened by telling the app about a click that no person made. Now and then
# Windows closes such a menu at once, so this tries again and says so.
function Open-Updates([string]$picture = "") {
  foreach ($try in 1..3) {
    [void][W]::SetCursorPos(400, 400)
    if (-not [W]::RightClickIcon()) { return $false }
    Start-Sleep 1
    if ($picture) { Shot $picture }
    if ((Click-Part $null "Check for updates" "MenuItem") -and (Wait-For { About } 10)) { return $true }
    Write-Host "  the menu did not work, try $try"
  }
  $false
}

# What a person on 0.1.0 has, then the new one installed over it.
Invoke-WebRequest "https://github.com/aymarri/stickybase/releases/download/v0.1.0/Stickybase-Windows-Setup.exe" -OutFile "$env:TEMP\first.exe"
Start-Process "$env:TEMP\first.exe" -ArgumentList "/S" -Wait
Start-App; Clear-Screen
$note = Note; $r = [W]::Client($note); $s = [W]::GetDpiForWindow($note) / 96
Click ($r.L + [int](40 * $s)) ($r.T + [int](50 * $s))
[System.Windows.Forms.SendKeys]::SendWait("Keep me{ENTER}{ENTER}first{ENTER}second")
Check "version 0.1.0 has a note" (Wait-For { (Notes) -like '*Keep me*first*second*' } 5) (Notes)
Start-Sleep 1; $kept = Notes; $login = At-Login
Check "and starts at login" ($login -like "*stickybase.exe*") $login
Stop-App
Start-Process $Old -ArgumentList "/S" -Wait
Start-App; $note = Note
"  installed: $(Installed)"
Check "installing over 0.1.0 keeps the notes" ((Notes) -eq $kept) (Notes)
Check "and start at login" ((At-Login) -eq $login) (At-Login)

# The icon's menu, with nothing answering yet.
Clear-Screen
Check "Check for updates in the icon's menu opens the page" (Open-Updates "menu")
Check "without a connection it says so" (Says "could not reach GitHub" 40)
Shot "no connection"

# The server. A file called "slow" is sent in pieces, so that the progress can be seen.
$site = New-Item -ItemType Directory -Force "$env:TEMP\update-site"
[void](Start-Job -ArgumentList $site.FullName {
  param($site)
  $server = New-Object Net.HttpListener
  $server.Prefixes.Add("http://127.0.0.1:8765/"); $server.Start()
  while ($true) {
    $request = $server.GetContext(); $answer = $request.Response
    try {
      $name = [IO.Path]::GetFileName($request.Request.Url.LocalPath)
      $bytes = [IO.File]::ReadAllBytes((Join-Path $site $name))
      $answer.ContentLength64 = $bytes.Length
      $pieces = if ($name -like "slow*") { 40 } else { 1 }
      $size = [math]::Ceiling($bytes.Length / $pieces)
      for ($at = 0; $at -lt $bytes.Length; $at += $size) {
        $answer.OutputStream.Write($bytes, $at, [math]::Min($size, $bytes.Length - $at)); $answer.OutputStream.Flush()
        if ($pieces -gt 1) { Start-Sleep -Milliseconds 200 }
      }
    } catch { $answer.StatusCode = 404 }
    try { $answer.Close() } catch {}
  }
})
Copy-Item $New "$site\slow.exe"
# One byte more than what was signed.
[IO.File]::WriteAllBytes("$site\changed.exe", [IO.File]::ReadAllBytes($New) + [byte]0)
function Offer([string]$number, [string]$file = "slow.exe") {
  @{ version = $number; notes = "- The notes of version $number"
     platforms = @{ "windows-x86_64" = @{ url = "http://127.0.0.1:8765/$file"; signature = (Get-Content $Signature -Raw).Trim() } }
  } | ConvertTo-Json -Depth 5 | Set-Content "$site\latest.json"
}
function Ask([string]$button) { [void](Click-Part (About) $button "Button") }

Offer "0.1.9"
Check "the test server answers" (Wait-For { try { (Invoke-WebRequest "http://127.0.0.1:8765/latest.json" -TimeoutSec 2).StatusCode -eq 200 } catch { $false } } 60)
Ask "Try again"
Check "the same version is the newest" (Says "You have the newest version")
Shot "newest"
Offer "0.1.0"
Ask "Check again"; Start-Sleep 1
Check "an older version is not offered" ((Says "You have the newest version") -and -not (Says "is available" 2))

Offer $Version "changed.exe"
Ask "Check again"
Check "a new version is offered with its notes" ((Says "Version $Version is available") -and (Says "The notes of version $Version" 2))
Shot "available"
Ask "Update and restart"
Check "a changed file is refused" (Says "did not pass its safety check")
Shot "refused"
Check "and the app is still open and the same" ((Installed) -like "0.1.9*" -and [W]::IsWindowVisible($note) -and (Notes) -eq $kept) (Installed)

# For real. The first time it starts at login, and the second time a person has turned that off.
function Update-Now([string]$label) {
  $before = Notes; $login = At-Login
  Ask "Update and restart"
  $shown = Says "Downloading the update" 5
  if (-not $shown -and (Says "Update and restart" 1)) {
    Write-Host "  the click was lost, clicking again"
    Ask "Update and restart"; $shown = Says "Downloading the update" 5
  }
  Check "$label, it shows the download" $shown
  Shot "downloading"
  $process = @(Get-Process stickybase)[0].Id
  Check "$label, the app closes" (Wait-For { -not (Get-Process -Id $process -ErrorAction SilentlyContinue) } 60)
  Shot "installing"
  # Only look at the program file once the installer is done. Reading its version keeps it
  # open for a moment, and an installer that comes across that stops with an error.
  $opened = (Wait-For { (Note) -and -not (Get-Process "Stickybase-*" -ErrorAction SilentlyContinue) } 60) -and (Installed) -like "$Version*"
  Check "$label, the new version opens by itself" $opened (Installed)
  if (-not $opened) {
    # What the installer is waiting for, if it is still there.
    Shot "not updated"
    foreach ($h in @(Windows-Of "Stickybase-*")) { "  $([W]::Cls($h)): $(Page-Text $h)" }
    Get-Process "Stickybase*" -ErrorAction SilentlyContinue | ForEach-Object { "  running: $($_.Name) $($_.Id)" }
    return
  }
  Start-Sleep 4
  $script:note = Note
  Check "$label, there is one copy" (@(Get-Process stickybase -ErrorAction SilentlyContinue).Count -eq 1)
  Check "$label, the notes are the same" ((Notes) -eq $before) "$before now $(Notes)"
  Check "$label, the note is on the desktop" ([W]::IsWindowVisible($script:note))
  Check "$label, start at login is the same" ((At-Login) -eq $login) "'$login' now '$(At-Login)'"
  Shot "updated"
}
Offer $Version
Ask "Try again"
[void](Says "Version $Version is available")
Update-Now "starting at login"

# The app closes and the installer starts at nearly the same moment. $Repeat above 1 looks
# for problems that depend on which is quicker.
foreach ($round in 1..$Repeat) {
  Stop-Process -Name "Stickybase-*" -Force -ErrorAction SilentlyContinue
  Stop-App
  Start-Process $Old -ArgumentList "/S" -Wait
  Start-App; $note = Note
  Remove-ItemProperty $run -Name Stickybase -ErrorAction SilentlyContinue
  if ($round -eq 1) { Clear-Screen }
  [void](Open-Updates)
  Check "the menu looks for updates straight away" (Says "Version $Version is available" 30)
  Update-Now "not starting at login"
}

Stop-App
"$script:failed failed"
exit $script:failed
