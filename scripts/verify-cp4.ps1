# CP4 - Checks the portable build: automated tests, the contents of dist\USB\, and running a
# copy of the USB folder from another folder (imitating a stick with a different drive letter).
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp4.ps1
#
# The script creates a TEST vault in the TEMP folder (never the real vault). Passwords are typed
# at cm's hidden prompt and are never read by the script. It takes a few minutes because it
# builds the release version.

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')
$project = (Get-Location).Path

# Runs cm, prints its output as it is, and returns the exit code and the text.
function Invoke-CmShow {
    param([string]$Exe, [string[]]$Arguments)
    $lines = & $Exe @Arguments 2>&1 | ForEach-Object { "$_" }
    $code = $LASTEXITCODE
    $text = $lines -join "`n"
    Write-Host $text
    return [pscustomobject]@{ Code = $code; Text = $text }
}

Write-Host 'CP4 - pemeriksaan build portable'
Write-Host '--------------------------------'
Write-Host 'Karang SEKARANG dua password uji, lalu pakai terus (JANGAN pakai password aslimu):'
Write-Host '  MASTER UJI : misalnya "uji-coba-12345" (minimal 12 karakter)'
Write-Host '  SALAH      : misalnya "salah-sengaja-1" (sengaja berbeda; untuk uji penolakan)'
Write-Host 'Skrip membuat vault UJI di folder TEMP dan 5 kali meminta password.'

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus'

Step 'Membangun lewat scripts\build.ps1 (beberapa menit)'
& (Join-Path $PSScriptRoot 'build.ps1')
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] build.ps1 gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}

# --- Contents of dist\USB\ ---
Step 'Memeriksa isi dist\USB\'
$usb = Join-Path $project 'dist\USB'
$builtExe = Join-Path $usb 'bin\cm.exe'
$readme = Join-Path $usb 'README.txt'
$checksumFile = Join-Path $usb 'SHA256.txt'
Report (Test-Path $builtExe) 'bin\cm.exe ada'
Report (Test-Path $readme) 'README.txt ada'
Report (Test-Path $checksumFile) 'SHA256.txt ada'
if ((Test-Path $readme) -and (Test-Path $checksumFile) -and (Test-Path $builtExe)) {
    $readmeText = Get-Content $readme -Raw
    Report (($readmeText -match 'SmartScreen') -and ($readmeText -match 'Get-FileHash')) 'README.txt memuat catatan SmartScreen dan cara mencocokkan checksum'
    $recorded = (Get-Content $checksumFile -TotalCount 1).Split(' ')[0]
    $actual = (Get-FileHash -Algorithm SHA256 -Path $builtExe).Hash
    Report ($recorded -eq $actual) 'checksum di SHA256.txt cocok dengan cm.exe'
    $releaseHash = (Get-FileHash -Algorithm SHA256 -Path (Join-Path $project 'target\release\cm.exe')).Hash
    Report ($releaseHash -eq $actual) 'cm.exe di dist sama dengan hasil build release'
}

# --- Copies of the USB folder in other places ---
$root = Join-Path $env:TEMP 'cm-verify-cp4'
if (Test-Path $root) { Remove-Item -Recurse -Force $root }
$workDir = Join-Path $root 'work folder'
$stickA = Join-Path $root 'Test Stick A'
$stickB = Join-Path $root 'Test Stick B'
New-Item -ItemType Directory -Force $workDir | Out-Null
Copy-Item -Recurse $usb $stickA
$exeA = Join-Path $stickA 'bin\cm.exe'
$exeB = Join-Path $stickB 'bin\cm.exe'

# Every command below runs from the work folder, not from a test stick.
Push-Location $workDir

Step 'LANGKAH 1: check sebelum ada vault. Tanpa prompt; pesan harus menyebut vault di sebelah bin\ pada flashdisk uji.'
$result = Invoke-CmShow $exeA @('check')
Report (($result.Code -ne 0) -and ($result.Text -like '*Test Stick A\vault\vault.cmv*')) 'lokasi vault bawaan ada di sebelah bin\, bukan di folder kerja'

Step 'LANGKAH 2: buat vault uji. Ketik MASTER UJI, lalu ketik lagi yang sama.'
$result = Invoke-CmShow $exeA @('init')
Report ($result.Code -eq 0) 'init berhasil (dikalibrasi oleh cm.exe release)'
Report (Test-Path (Join-Path $stickA 'vault\vault.cmv')) 'vault terbentuk di vault\ di sebelah bin\ (folder dibuat otomatis)'
Report (-not (Test-Path (Join-Path $workDir 'vault'))) 'tidak ada folder vault di folder kerja'

Step 'LANGKAH 3: buka vault. Ketik MASTER UJI.'
$result = Invoke-CmShow $exeA @('check')
Report ($result.Code -eq 0) 'check dengan password benar berhasil'
if ($result.Text -match 'Unlock time: ([0-9.]+) seconds') {
    $seconds = [double]::Parse($Matches[1], [System.Globalization.CultureInfo]::InvariantCulture)
    Report ($seconds -le 1.6) ('waktu membuka {0:N2} detik (batas 1.6; targetnya sekitar 1)' -f $seconds)
} else {
    Report $false 'waktu membuka tidak terbaca dari keluaran ("Unlock time")'
}

Step 'LANGKAH 4: ketik password SALAH.'
$result = Invoke-CmShow $exeA @('check')
Report ($result.Code -ne 0) 'password salah ditolak'

Step 'LANGKAH 5: salin seluruh flashdisk uji ke "Test Stick B" (meniru drive lain), lalu buka vault dari sana. Ketik MASTER UJI.'
Copy-Item -Recurse $stickA $stickB
$result = Invoke-CmShow $exeB @('check')
Report ($result.Code -eq 0) 'vault ikut pindah bersama salinan dan terbuka dari lokasi baru'

Step 'LANGKAH 6: --vault ke file yang tidak ada. Tanpa prompt.'
$result = Invoke-CmShow $exeB @('--vault', (Join-Path $root 'missing\v.cmv'), 'check')
Report (($result.Code -ne 0) -and ($result.Text -like '*missing\v.cmv*')) '--vault menggantikan lokasi bawaan'

Pop-Location
Remove-Item -Recurse -Force $root

Write-Host ''
Write-Host '--------------------------------'
Write-Host 'Catat dan laporkan: baris "Argon2id: memory ..., iterations ..." dan "Unlock time" dari LANGKAH 2-3.'
if ($script:failed -eq 0) {
    Write-Host 'HASIL: semua pemeriksaan LULUS. CP4 selesai.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum lanjut ke CP5.' -f $script:failed) -ForegroundColor Red
exit 1
