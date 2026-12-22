# Only run on a disposable Windows runner with a clean user account.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
  throw 'This installer test is restricted to disposable GitHub-hosted runners.'
}
$setup = (Resolve-Path "$PSScriptRoot\..\dist\Vale-Setup-x64.exe").Path
$dir = Join-Path $env:LOCALAPPDATA 'Programs\Vale'
$lnk = Join-Path ([Environment]::GetFolderPath('Programs')) 'Vale.lnk'
$desktop = Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'Vale.lnk'
$reg = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Vale'
if ((Test-Path $dir) -or (Test-Path $reg) -or (Test-Path $lnk) -or (Test-Path $desktop)) {throw 'Account already contains Vale'}
function Invoke-ValeSetup([string]$file) {
  $proc = Start-Process -FilePath $file -PassThru -Wait -ArgumentList '/S'
  if ($proc.ExitCode -ne 0) { throw "$file failed with exit code $($proc.ExitCode)" }
}
# Exercise the real native window, including the exit path before any files are written.
$driver = Join-Path $env:RUNNER_TEMP 'setup-window.exe'
$object = Join-Path $env:RUNNER_TEMP 'setup-window.obj'
cl.exe /nologo /std:c17 /MT "$PSScriptRoot\..\tests\setup-window.c" "/Fo$object" "/Fe$driver" user32.lib
if ($LASTEXITCODE) {throw 'Could not build the installer UI test'}
& $driver $setup cancel
if ($LASTEXITCODE -or (Test-Path $dir) -or (Test-Path $reg) -or (Test-Path $lnk) -or (Test-Path $desktop)) {
  throw 'Setup failed to open or cancellation changed the profile'
}
# Install through the window and upgrade silently.

foreach ($pass in 1,2) {
  if ($pass -eq 1) {
    & $driver $setup install
    if ($LASTEXITCODE) {throw 'Interactive installation failed'}
  } else {
    Invoke-ValeSetup $setup
  }
  if (!(Test-Path "$dir\Vale.exe") -or !(Test-Path $lnk)) { throw 'Missing files after setup' }
  if (Test-Path $desktop) {throw 'Setup created an unwanted desktop shortcut'}
  $expected = (Get-FileHash "$PSScriptRoot\..\dist\Vale\Vale.exe").Hash
  if ((Get-FileHash "$dir\Vale.exe").Hash -ne $expected) { throw 'Installed executable mismatch' }
  if ($pass -eq 1) {
    # Ensure setup and removal fail before changing files or registration.
    $lock = [IO.File]::Open("$dir\Vale.exe",'Open','Read','Read')
    try {
      foreach ($cmd in @($setup, "$dir\Uninstall.exe")) {
        $proc = Start-Process -FilePath $cmd -PassThru -Wait -ArgumentList '/S'
        if ($proc.ExitCode -ne 2) {throw "$cmd failed to report a locked executable"}
        if (!(Test-Path $reg) -or !(Test-Path $lnk)) {throw 'Registration damaged during locked-file test'}
      }
    } finally {
      $lock.Dispose()
    }
    if ((Get-FileHash "$dir\Vale.exe").Hash -ne $expected) {throw 'Locked upgrade modified the installed binary'}
  }
  if ((Get-ItemProperty $reg).DisplayVersion -ne '0.2.3') { throw 'Missing uninstall record' }
  if ((Get-ItemProperty 'HKCU:\Software\RegisteredApplications').Vale -ne 'Software\Clients\StartMenuInternet\Vale\Capabilities') {throw 'Missing browser registration'}
}
python "$PSScriptRoot\windows-smoke.py" "$dir\Vale.exe"
if ($LASTEXITCODE) {throw 'Installed browser smoke test failed'}
$keep = Join-Path $dir 'keep-test.txt'
Set-Content -Path $keep -Value 'unowned'
Invoke-ValeSetup "$dir\Uninstall.exe"
if (!(Test-Path $keep)) {throw 'Removed an unrelated file during uninstall'}
if (Test-Path 'HKCU:\Software\Classes\ValeHTML') {throw 'HTTP handler remained after uninstall'}
if ((Test-Path "$dir\Vale.exe") -or (Test-Path "$dir\Uninstall.exe") -or (Test-Path $reg) -or (Test-Path $lnk)) { throw 'Uninstall incomplete' }

# Repeat a first install with the desktop shortcut selected and launch left on.
# Check that the setup process itself hands off to this account's installed Vale.
& $driver $setup launch
if ($LASTEXITCODE -or !(Test-Path $desktop)) {throw 'Launch or shortcut setup failed'}
$deadline = [DateTime]::UtcNow.AddSeconds(45)
do {
  $browser = Get-Process -Name Vale -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -eq "$dir\Vale.exe" -and $_.MainWindowTitle -eq 'Welcome to Vale' } |
    Select-Object -First 1
  if ($browser) {break}
  Start-Sleep -Milliseconds 100
} while ([DateTime]::UtcNow -lt $deadline)
if (!$browser) {throw 'Setup did not open the installed welcome window'}
Write-Host 'Setup launched the installed Welcome to Vale window'
# Get-Process discovers an existing child of setup. Keep the Windows process
# handle open before sending WM_CLOSE so .NET can read the exit status afterward.
try {
  $null = $browser.Handle
  if (!$browser.CloseMainWindow()) {throw 'Welcome rejected the window close request'}
  if (!$browser.WaitForExit(15000)) {throw 'Timed out waiting for the welcome window to close'}
  $code = $browser.ExitCode
  if ($null -eq $code) {throw 'Could not read the welcome process exit status'}
  if ($code -ne 0) {throw "Welcome exited with code $code"}
  Write-Host "Installed welcome window closed with code $code"
} finally {
  $browser.Dispose()
}
Invoke-ValeSetup "$dir\Uninstall.exe"
if ((Test-Path $desktop) -or (Test-Path $lnk) -or (Test-Path $reg) -or !(Test-Path $keep)) {
  throw 'Second uninstall left shortcuts or registration, or removed an unrelated file'
}
