# CP4 - Cek build portable: tes otomatis, isi dist\USB\, dan uji menjalankan salinan USB
# dari folder lain (meniru flashdisk dengan huruf drive berbeda).
#
# Cara menjalankan (dari folder proyek, di PowerShell):
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp4.ps1
#
# PENTING: skrip ini membuat vault UJI di folder TEMP (bukan vault aslimu) dan akan 5 kali
# meminta password. Karang SEKARANG dua password uji, lalu pakai terus:
#   MASTER UJI : misalnya "uji-coba-12345"  (minimal 12 karakter)
#   SALAH      : misalnya "salah-sengaja-1" (sengaja berbeda; dipakai untuk uji penolakan)
# JANGAN pakai password aslimu. Password diketik di prompt tersembunyi dan tidak pernah dibaca
# skrip. Skrip membutuhkan waktu beberapa menit karena membangun versi release.

# Pindah ke folder proyek (satu tingkat di atas folder scripts).
Set-Location (Join-Path $PSScriptRoot '..')
$proyek = (Get-Location).Path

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

# Menjalankan cm lalu menampilkan keluarannya. Mengembalikan kode keluar dan teksnya.
function Jalankan {
    param([string]$Exe, [string[]]$Argumen)
    $teks = & $Exe @Argumen 2>&1 | ForEach-Object { "$_" }
    $kode = $LASTEXITCODE
    $semua = $teks -join "`n"
    Write-Host $semua
    return [pscustomobject]@{ Kode = $kode; Teks = $semua }
}

Write-Host 'CP4 - pemeriksaan build portable'
Write-Host '--------------------------------'

& cargo test --quiet
Lapor ($LASTEXITCODE -eq 0) 'cargo test lulus'

Langkah 'Membangun lewat scripts\build.ps1 (beberapa menit)'
& (Join-Path $PSScriptRoot 'build.ps1')
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] build.ps1 gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}

# --- Isi dist\USB\ ---
Langkah 'Memeriksa isi dist\USB\'
$usb = Join-Path $proyek 'dist\USB'
$exeBuild = Join-Path $usb 'bin\cm.exe'
Lapor (Test-Path $exeBuild) 'bin\cm.exe ada'
$readme = Join-Path $usb 'README.txt'
Lapor (Test-Path $readme) 'README.txt ada'
$sumFile = Join-Path $usb 'SHA256.txt'
Lapor (Test-Path $sumFile) 'SHA256.txt ada'
if ((Test-Path $readme) -and (Test-Path $sumFile) -and (Test-Path $exeBuild)) {
    $teksReadme = Get-Content $readme -Raw
    Lapor (($teksReadme -match 'SmartScreen') -and ($teksReadme -match 'Get-FileHash')) 'README.txt memuat catatan SmartScreen dan cara mencocokkan checksum'
    $tercatat = (Get-Content $sumFile -TotalCount 1).Split(' ')[0]
    $sebenarnya = (Get-FileHash -Algorithm SHA256 -Path $exeBuild).Hash
    Lapor ($tercatat -eq $sebenarnya) 'checksum di SHA256.txt cocok dengan cm.exe'
    $hashRelease = (Get-FileHash -Algorithm SHA256 -Path (Join-Path $proyek 'target\release\cm.exe')).Hash
    Lapor ($hashRelease -eq $sebenarnya) 'cm.exe di dist sama dengan hasil build release'
}

# --- Salinan USB di folder lain ---
$akar = Join-Path $env:TEMP 'cm-verify-cp4'
if (Test-Path $akar) { Remove-Item -Recurse -Force $akar }
$kerja = Join-Path $akar 'folder kerja'
$flashA = Join-Path $akar 'Flash Uji A'
$flashB = Join-Path $akar 'Flash Uji B'
New-Item -ItemType Directory -Force $kerja | Out-Null
Copy-Item -Recurse $usb $flashA
$exeA = Join-Path $flashA 'bin\cm.exe'
$exeB = Join-Path $flashB 'bin\cm.exe'

# Semua perintah di bawah dijalankan dari "folder kerja", bukan dari folder USB uji.
Push-Location $kerja

Langkah 'LANGKAH 1: check sebelum ada vault. Tanpa prompt; pesan harus menyebut vault di sebelah bin\ pada flashdisk uji.'
$h = Jalankan $exeA @('check')
Lapor (($h.Kode -ne 0) -and ($h.Teks -like '*Flash Uji A\vault\vault.cmv*')) 'lokasi vault bawaan ada di sebelah bin\, bukan di folder kerja'

Langkah 'LANGKAH 2: buat vault uji. Ketik MASTER UJI, lalu ketik lagi yang sama.'
$h = Jalankan $exeA @('init')
Lapor ($h.Kode -eq 0) 'init berhasil (dikalibrasi oleh cm.exe release)'
Lapor (Test-Path (Join-Path $flashA 'vault\vault.cmv')) 'vault terbentuk di vault\ di sebelah bin\ (folder dibuat otomatis)'
Lapor (-not (Test-Path (Join-Path $kerja 'vault'))) 'tidak ada folder vault di folder kerja'

Langkah 'LANGKAH 3: buka vault. Ketik MASTER UJI.'
$h = Jalankan $exeA @('check')
Lapor ($h.Kode -eq 0) 'check dengan password benar berhasil'
if ($h.Teks -match 'Waktu membuka: ([0-9.]+) detik') {
    $detik = [double]::Parse($Matches[1], [System.Globalization.CultureInfo]::InvariantCulture)
    Lapor ($detik -le 1.6) ('waktu membuka {0:N2} detik (batas 1.6; targetnya sekitar 1)' -f $detik)
} else {
    Lapor $false 'waktu membuka tidak terbaca dari keluaran'
}

Langkah 'LANGKAH 4: ketik password SALAH.'
$h = Jalankan $exeA @('check')
Lapor ($h.Kode -ne 0) 'password salah ditolak'

Langkah 'LANGKAH 5: salin seluruh flashdisk uji ke "Flash Uji B" (meniru drive lain), lalu buka vault dari sana. Ketik MASTER UJI.'
Copy-Item -Recurse $flashA $flashB
$h = Jalankan $exeB @('check')
Lapor ($h.Kode -eq 0) 'vault ikut pindah bersama salinan dan terbuka dari lokasi baru'

Langkah 'LANGKAH 6: --vault ke file yang tidak ada. Tanpa prompt.'
$h = Jalankan $exeB @('--vault', (Join-Path $akar 'tidak-ada\v.cmv'), 'check')
Lapor (($h.Kode -ne 0) -and ($h.Teks -like '*tidak-ada*')) '--vault menggantikan lokasi bawaan'

Pop-Location
Remove-Item -Recurse -Force $akar

Write-Host ''
Write-Host '--------------------------------'
Write-Host 'Catat dan laporkan: baris "Argon2id: memori ..., iterasi ..." dan "Waktu membuka" dari LANGKAH 2-3.'
if ($script:gagal -eq 0) {
    Write-Host 'HASIL: semua pemeriksaan LULUS. CP4 selesai.' -ForegroundColor Green
    exit 0
} else {
    Write-Host ("HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum lanjut ke CP5." -f $script:gagal) -ForegroundColor Red
    exit 1
}
