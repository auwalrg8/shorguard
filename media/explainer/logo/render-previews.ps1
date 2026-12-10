# Renders option-*/preview.html to option-*/preview.png with headless Edge (or Chrome).
$ErrorActionPreference = 'Stop'
$browser = @(
  "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe",
  "$env:ProgramFiles\Google\Chrome\Application\chrome.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $browser) { throw 'Edge or Chrome is required for previews.' }

Get-ChildItem $PSScriptRoot -Directory -Filter 'option-*' | ForEach-Object {
  $html = Join-Path $_.FullName 'preview.html'
  $png = Join-Path $_.FullName 'preview.png'
  $uri = ([System.Uri]$html).AbsoluteUri
  # The browser logs harmless warnings to stderr; don't let them stop the script.
  $ErrorActionPreference = 'Continue'
  & $browser --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 `
    --window-size=1600,1000 "--screenshot=$png" $uri 2>$null | Out-Null
  $ErrorActionPreference = 'Stop'
  "{0}: {1}" -f $_.Name, (Test-Path $png)
}
