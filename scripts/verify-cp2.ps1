# CP2 - Checks the encrypted vault: automated tests plus the init and check commands.
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp2.ps1
#
# The script creates a TEST vault in the TEMP folder (never the real vault). Passwords are typed
# at cm's hidden prompt and are never read by the script.

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

# Writes a copy of $Bytes with one bit of the byte at $Offset flipped.
function Save-WithFlippedByte {
    param([byte[]]$Bytes, [int]$Offset, [string]$Path)
    $copy = $Bytes.Clone()
    $copy[$Offset] = $copy[$Offset] -bxor 1
    [System.IO.File]::WriteAllBytes($Path, $copy)
}

Write-Host 'CP2 - pemeriksaan vault'
Write-Host '-----------------------'
Write-Host 'Siapkan SEKARANG satu password uji (minimal 12 karakter), misalnya "uji-coba-12345".'
Write-Host 'JANGAN pakai password aslimu. Skrip membuat vault UJI di folder TEMP dan beberapa kali'
Write-Host 'meminta password; password diketik di prompt tersembunyi (tidak tampil di layar).'

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = '.\target\debug\cm.exe'

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus'

$dir = Join-Path $env:TEMP 'cm-verify-cp2'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null
$vault = Join-Path $dir 'vault.cmv'

Step 'LANGKAH 1: buat vault uji. Ketik password UJI COBA, lalu ketik lagi yang sama untuk konfirmasi.'
Write-Host '   (Skrip akan mengukur komputer ini sekitar 2 detik untuk menentukan parameter Argon2id.)'
& $exe --vault $vault init
Report (($LASTEXITCODE -eq 0) -and (Test-Path $vault)) 'init membuat file vault'

Step 'LANGKAH 2: init kedua kali harus ditolak (vault tidak boleh tertimpa). Tanpa prompt.'
& $exe --vault $vault init 2>$null | Out-Null
Report ($LASTEXITCODE -ne 0) 'init pada vault yang sudah ada ditolak'

Step 'LANGKAH 3: ketik password uji yang BENAR.'
& $exe --vault $vault check
Report ($LASTEXITCODE -eq 0) 'check dengan password benar berhasil (lihat "Unlock time" di atas)'

Step 'LANGKAH 4: ketik password yang SALAH (misalnya "salah-sengaja-123").'
& $exe --vault $vault check
Report ($LASTEXITCODE -ne 0) 'check dengan password salah ditolak'

# Copies of the vault with ONE byte changed, opened with the right password. Byte 70 lies in the
# encrypted data (the header ends at byte 62); byte 30 lies in the salt, which is part of the header.
$original = [System.IO.File]::ReadAllBytes($vault)

$brokenData = Join-Path $dir 'broken-data.cmv'
Save-WithFlippedByte $original 70 $brokenData
Step 'LANGKAH 5: vault dengan satu byte DATA diubah. Ketik password uji yang BENAR; harus tetap ditolak.'
& $exe --vault $brokenData check
Report ($LASTEXITCODE -ne 0) 'perubahan satu byte pada data terdeteksi dan ditolak'

$brokenHeader = Join-Path $dir 'broken-header.cmv'
Save-WithFlippedByte $original 30 $brokenHeader
Step 'LANGKAH 6: vault dengan satu byte HEADER diubah. Ketik password uji yang BENAR; harus tetap ditolak.'
& $exe --vault $brokenHeader check
Report ($LASTEXITCODE -ne 0) 'perubahan satu byte pada header terdeteksi dan ditolak'

Remove-Item -Recurse -Force $dir

Write-Host ''
Write-Host '-----------------------'
Write-Host 'Catatan: "Unlock time" di langkah 3 sebaiknya sekitar 0.7 sampai 1.5 detik.'
Write-Host 'Jika jauh di luar itu, lihat bagian "Mengukur Argon2id" di APPLY.md.'
if ($script:failed -eq 0) {
    Write-Host 'HASIL: semua pemeriksaan LULUS. CP2 selesai.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum lanjut ke CP3.' -f $script:failed) -ForegroundColor Red
exit 1
