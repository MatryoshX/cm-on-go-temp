# CP2 - Cek vault terenkripsi: tes otomatis dan uji perintah init/check.
#
# Cara menjalankan (dari folder proyek, di PowerShell):
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp2.ps1
#
# PENTING: skrip ini membuat vault UJI di folder TEMP (bukan vault aslimu) dan akan
# beberapa kali meminta password. Pakai password UJI COBA yang kamu karang sekarang,
# misalnya "uji-coba-12345" (minimal 12 karakter). JANGAN pakai password aslimu.
# Password diketik di prompt tersembunyi (tidak tampil di layar) dan tidak pernah dibaca skrip.

# Pindah ke folder proyek (satu tingkat di atas folder scripts).
Set-Location (Join-Path $PSScriptRoot '..')

$script:gagal = 0

function Lapor {
    param([bool]$Lulus, [string]$Pesan)
    if ($Lulus) {
        Write-Host ("[OK]    {0}" -f $Pesan) -ForegroundColor Green
    } else {
        Write-Host ("[GAGAL] {0}" -f $Pesan) -ForegroundColor Red
        $script:gagal++
    }
}

function Langkah {
    param([string]$Teks)
    Write-Host ''
    Write-Host ('>> ' + $Teks) -ForegroundColor Cyan
}

Write-Host 'CP2 - pemeriksaan vault'
Write-Host '-----------------------'

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = '.\target\debug\cm.exe'

& cargo test --quiet
Lapor ($LASTEXITCODE -eq 0) 'cargo test lulus'

$dir = Join-Path $env:TEMP 'cm-verify-cp2'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null
$vault = Join-Path $dir 'vault.cmv'

Langkah 'LANGKAH 1: buat vault uji. Ketik password UJI COBA, lalu ketik lagi yang sama untuk konfirmasi.'
Write-Host '   (Skrip akan mengukur komputer ini sekitar 2 detik untuk menentukan parameter Argon2id.)'
& $exe --vault $vault init
Lapor (($LASTEXITCODE -eq 0) -and (Test-Path $vault)) 'init membuat file vault'

Langkah 'LANGKAH 2: init kedua kali harus ditolak (vault tidak boleh tertimpa). Tanpa prompt.'
& $exe --vault $vault init 2>$null | Out-Null
Lapor ($LASTEXITCODE -ne 0) 'init pada vault yang sudah ada ditolak'

Langkah 'LANGKAH 3: ketik password uji yang BENAR.'
& $exe --vault $vault check
Lapor ($LASTEXITCODE -eq 0) 'check dengan password benar berhasil (lihat "Waktu membuka" di atas)'

Langkah 'LANGKAH 4: ketik password yang SALAH (misalnya "salah-sengaja-123").'
& $exe --vault $vault check
Lapor ($LASTEXITCODE -ne 0) 'check dengan password salah ditolak'

# Salinan vault dengan SATU byte diubah, lalu dibuka dengan password yang benar.
$asli = [System.IO.File]::ReadAllBytes($vault)

$rusakData = Join-Path $dir 'rusak-data.cmv'
$salinan = $asli.Clone()
$salinan[70] = $salinan[70] -bxor 1
[System.IO.File]::WriteAllBytes($rusakData, $salinan)
Langkah 'LANGKAH 5: vault dengan satu byte DATA diubah. Ketik password uji yang BENAR; harus tetap ditolak.'
& $exe --vault $rusakData check
Lapor ($LASTEXITCODE -ne 0) 'perubahan satu byte pada data terdeteksi dan ditolak'

$rusakHeader = Join-Path $dir 'rusak-header.cmv'
$salinan = $asli.Clone()
$salinan[30] = $salinan[30] -bxor 1
[System.IO.File]::WriteAllBytes($rusakHeader, $salinan)
Langkah 'LANGKAH 6: vault dengan satu byte HEADER diubah. Ketik password uji yang BENAR; harus tetap ditolak.'
& $exe --vault $rusakHeader check
Lapor ($LASTEXITCODE -ne 0) 'perubahan satu byte pada header terdeteksi dan ditolak'

Remove-Item -Recurse -Force $dir

Write-Host ''
Write-Host '-----------------------'
Write-Host 'Catatan: "Waktu membuka" di langkah 3 sebaiknya sekitar 0.7 sampai 1.5 detik.'
Write-Host 'Jika jauh di luar itu, lihat bagian "Mengukur Argon2id" di APPLY.md.'
if ($script:gagal -eq 0) {
    Write-Host 'HASIL: semua pemeriksaan LULUS. CP2 selesai.' -ForegroundColor Green
    exit 0
} else {
    Write-Host ("HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum lanjut ke CP3." -f $script:gagal) -ForegroundColor Red
    exit 1
}
