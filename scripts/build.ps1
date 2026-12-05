# CP4 - Builds the release cm.exe and assembles dist\USB\ for the USB stick.
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\build.ps1
#
# Result:
#   dist\USB\bin\cm.exe
#   dist\USB\README.txt
#   dist\USB\SHA256.txt
# Copy the CONTENTS of dist\USB\ to the USB stick. The vault\ folder is created by "cm init".
# The script only replaces the three files above; dist\USB\vault\ (if present) is never touched.

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

$usb = 'dist\USB'
$exe = Join-Path $usb 'bin\cm.exe'

Write-Host 'Membangun cm.exe (release). Build pertama butuh beberapa menit...'
& cargo build --release
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build --release gagal.' -ForegroundColor Red
    exit 1
}

New-Item -ItemType Directory -Force (Join-Path $usb 'bin') | Out-Null
Copy-Item 'target\release\cm.exe' $exe -Force
Copy-Item 'scripts\usb-readme.txt' (Join-Path $usb 'README.txt') -Force

$hash = (Get-FileHash -Algorithm SHA256 -Path $exe).Hash
Set-Content -Path (Join-Path $usb 'SHA256.txt') -Value ('{0}  bin\cm.exe' -f $hash) -Encoding ASCII

$sizeKb = [math]::Round((Get-Item $exe).Length / 1KB)
Write-Host ''
Write-Host ('[OK]    {0}' -f (& $exe --version)) -ForegroundColor Green
Write-Host ('        ukuran cm.exe : {0} KB' -f $sizeKb)
Write-Host ('        SHA-256       : {0}' -f $hash)
Write-Host '        Catat SHA-256 ini di tempat terpisah (bukan di flashdisk) untuk pembanding kelak.'
Write-Host ('        Hasil di      : {0}' -f (Resolve-Path $usb))
exit 0
