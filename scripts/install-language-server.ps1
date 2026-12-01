$ErrorActionPreference = 'Stop'

$Version = '2.0.0'
$Base = "https://github.com/antaalt/shader-sense/releases/download/v$Version"
$BinDir = Join-Path $env:USERPROFILE '.cargo\bin'

if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') {
    $Asset = 'shader-language-server-aarch64-pc-windows-msvc.zip'
} elseif ([Environment]::Is64BitOperatingSystem) {
    $Asset = 'shader-language-server-x86_64-pc-windows-msvc.zip'
} else {
    throw 'Only 64-bit Windows builds are available.'
}

New-Item -ItemType Directory -Force -Path $BinDir | Out-Null
$Zip = Join-Path $env:TEMP $Asset
$Extract = Join-Path $env:TEMP 'shader-language-server-extract'
Remove-Item -Recurse -Force $Extract -ErrorAction SilentlyContinue

Write-Host "Downloading $Asset ..."
Invoke-WebRequest -Uri "$Base/$Asset" -OutFile $Zip
Expand-Archive -Path $Zip -DestinationPath $Extract -Force

$Exe = Get-ChildItem -Path $Extract -Recurse -Filter 'shader-language-server.exe' | Select-Object -First 1
if (-not $Exe) {
    throw 'shader-language-server.exe not found in the downloaded archive.'
}

$Target = Join-Path $BinDir 'shader-language-server.exe'
Copy-Item -Path $Exe.FullName -Destination $Target -Force
Write-Host "Installed: $Target"
& $Target --version
Write-Host 'Grant process:shader-language-server in OpenIDEA to start it.'
