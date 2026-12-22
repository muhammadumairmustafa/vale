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
# Install, upgrade in place, check registration and run the packaged browser.
foreach ($pass in 1,2) {
  Invoke-ValeSetup $setup
  if (!(Test-Path "$dir\Vale.exe") -or !(Test-Path $lnk)) { throw 'Missing files after setup' }
  if (Test-Path $desktop) {throw 'Silent install created an unwanted desktop shortcut'}
  $expected = (Get-FileHash "$PSScriptRoot\..\dist\Vale\Vale.exe").Hash
  if ((Get-FileHash "$dir\Vale.exe").Hash -ne $expected) { throw 'Installed executable mismatch' }
  if ($pass -eq 1) {
    # Ensure setup and removal fail before changing files or registration.
    $lock = [IO.File]::Open("$dir\Vale.exe",'Open','Read','Read')
    try {
      foreach ($cmd in @($setup, "$dir\Uninstall.exe")) {
        $proc = Start-Process -FilePath $cmd -PassThru -Wait -ArgumentList '/S'
        # NSIS may return the exit code of the uninstaller's outer launcher.
        if ($cmd -eq $setup -and $proc.ExitCode -eq 0) { throw 'Setup ignored locked executable' }
        if (!(Test-Path $reg) -or !(Test-Path $lnk)) {throw 'Registration damaged during locked-file test'}
      }
    } finally {
      $lock.Dispose()
    }
    if ((Get-FileHash "$dir\Vale.exe").Hash -ne $expected) {throw 'Locked upgrade modified the installed binary'}
  }
  if ((Get-ItemProperty $reg).DisplayVersion -ne '0.2.1') { throw 'Missing uninstall record' }
  if ((Get-ItemProperty 'HKCU:\Software\RegisteredApplications').Vale -ne 'Software\Clients\StartMenuInternet\Vale\Capabilities') {throw 'Missing browser registration'}
}
python "$PSScriptRoot\windows-smoke.py" "$dir\Vale.exe"
if ($LASTEXITCODE) {throw 'Installed browser smoke test failed'}
$keep = Join-Path $dir 'keep-test.txt'
Set-Content -Path $keep -Value 'unowned'
Invoke-ValeSetup "$dir\Uninstall.exe"
if (!(Test-Path $keep)) {throw 'Removed an unrelated file during uninstall'}
if (Test-Path 'HKCU:\Software\Classes\ValeHTML') {throw 'HTTP handler remained after uninstall'}
if ((Test-Path "$dir\Vale.exe") -or (Test-Path $reg) -or (Test-Path $lnk)) { throw 'Uninstall incomplete' }
