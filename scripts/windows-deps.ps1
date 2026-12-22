# Installation is restricted to the disposable CI machine.
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'Use a GitHub-hosted runner' }
function Find-WebViewRuntime {
  $paths = @(
    "${env:ProgramFiles(x86)}\Microsoft\EdgeWebView\Application\*\msedgewebview2.exe",
    "$env:LOCALAPPDATA\Microsoft\EdgeWebView\Application\*\msedgewebview2.exe",
    "$env:ProgramFiles\Microsoft\EdgeWebView\Application\*\msedgewebview2.exe"
  )
  Get-Item -Path $paths -ErrorAction SilentlyContinue | Select-Object -First 1
}
if (!(Find-WebViewRuntime)) {
  $bootstrap = Join-Path $env:RUNNER_TEMP 'MicrosoftEdgeWebview2Setup.exe'
  Invoke-WebRequest 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $bootstrap
  $sig = Get-AuthenticodeSignature $bootstrap
  if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch 'CN=Microsoft Corporation,') {
    throw 'Unexpected WebView2 bootstrapper signature'
  }
  $p = Start-Process -Wait -PassThru -FilePath $bootstrap -ArgumentList '/silent','/install'
  if (!(Find-WebViewRuntime)) {throw "Missing WebView2 after setup. Exit $($p.ExitCode)"}
}
Write-Host "Runtime $((Find-WebViewRuntime).VersionInfo.FileVersion)"
Get-Command cl.exe, rc.exe -ErrorAction Stop | Out-Null
