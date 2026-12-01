# CP7 - Cek rilis 1.0.0: fmt, clippy, tes (termasuk tes integrasi), build release, latihan
# pemulihan pada vault UJI, dan uji server web (tab ditutup tanpa "Kunci dan keluar").
#
# Cara menjalankan (dari folder proyek, di PowerShell):
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp7.ps1
#
# PENTING: skrip ini membuat vault UJI di folder TEMP (bukan vault aslimu). Karang SEKARANG
# satu password uji, lalu pakai terus:
#   MASTER UJI : misalnya "uji-coba-12345"  (minimal 12 karakter)
# JANGAN pakai password aslimu. Password diketik di prompt tersembunyi (terminal) atau di halaman
# web dan tidak pernah dibaca skrip. Di terminal kamu mengetiknya 9 kali (setiap langkah
# menyebutnya); di browser 2 kali. Skrip membangun versi release, jadi butuh beberapa menit.
#
# Langkah yang butuh ketikanmu memanggil cm.exe langsung (bukan lewat fungsi yang menangkap
# keluaran), jadi prompt dan pesan error tampil apa adanya. Hasil [OK]/[GAGAL] dinilai dari
# kode keluar ($LASTEXITCODE) dan isi file. Semua hasil dicetak ulang di RINGKASAN pada akhir.
#
# Bagian 1 : otomatis tanpa mengetik (fmt, clippy, tes, versi, panduan, build release).
# Bagian 2 : latihan pemulihan (vault uji dipotong lalu dipulihkan dari .bak dan dari salinan).
# Bagian 3 : server web: uji manual Unicode dan password 256 karakter, lalu uji auto-lock
#            setelah tab ditutup tanpa "Kunci dan keluar" (variasi W8).

# Pindah ke folder proyek (satu tingkat di atas folder scripts).
Set-Location (Join-Path $PSScriptRoot '..')
$proyek = (Get-Location).Path

$script:gagal = 0
$script:rekam = New-Object System.Collections.ArrayList

function Lapor {
    param([bool]$Lulus, [string]$Pesan)
    if ($Lulus) {
        Write-Host ("[OK]    {0}" -f $Pesan) -ForegroundColor Green
        [void]$script:rekam.Add(("[OK]    {0}" -f $Pesan))
    } else {
        Write-Host ("[GAGAL] {0}" -f $Pesan) -ForegroundColor Red
        [void]$script:rekam.Add(("[GAGAL] {0}" -f $Pesan))
        $script:gagal++
    }
}

function Langkah {
    param([string]$Teks)
    Write-Host ''
    Write-Host ('>> ' + $Teks) -ForegroundColor Cyan
}

Write-Host 'CP7 - pemeriksaan rilis 1.0.0'
Write-Host '-----------------------------'
Write-Host ''
Write-Host '===== BAGIAN 1 - OTOMATIS (tanpa mengetik) =====' -ForegroundColor Cyan

& cargo fmt --check
Lapor ($LASTEXITCODE -eq 0) 'cargo fmt --check bersih'

& cargo clippy --all-targets --quiet -- -D warnings
Lapor ($LASTEXITCODE -eq 0) 'cargo clippy --all-targets -D warnings bersih'

& cargo test --quiet
Lapor ($LASTEXITCODE -eq 0) 'cargo test lulus (tes unit dan tes integrasi di tests\)'

Lapor (Select-String -Path 'Cargo.toml' -Pattern '^version = "1\.0\.0"' -Quiet) 'Cargo.toml berversi 1.0.0'

foreach ($berkas in 'PANDUAN-HARIAN.md', 'BACKUP-PEMULIHAN.md', 'FLASHDISK-HILANG.md', 'RELEASE-CHECKLIST.md') {
    Lapor (Test-Path (Join-Path 'docs' $berkas)) ('docs\{0} ada' -f $berkas)
}

Langkah 'Membangun lewat scripts\build.ps1 (beberapa menit)'
& (Join-Path $PSScriptRoot 'build.ps1')
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] build.ps1 gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$usb = Join-Path $proyek 'dist\USB'
$exe = Join-Path $usb 'bin\cm.exe'
$versi = ("{0}" -f (& $exe --version)).Trim()
Lapor ($versi -eq 'cm 1.0.0') ('cm.exe release melaporkan "{0}"' -f $versi)
$tercatat = (Get-Content (Join-Path $usb 'SHA256.txt') -TotalCount 1).Split(' ')[0]
$sebenarnya = (Get-FileHash -Algorithm SHA256 -Path $exe).Hash
Lapor ($tercatat -eq $sebenarnya) 'checksum di SHA256.txt cocok dengan cm.exe'

# --- Bagian 2: latihan pemulihan ---
Write-Host ''
Write-Host '===== BAGIAN 2 - LATIHAN PEMULIHAN (vault uji; ketik MASTER UJI) =====' -ForegroundColor Cyan

$dir = Join-Path $env:TEMP 'cm-verify-cp7'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null
$vault = Join-Path $dir 'vault.cmv'
$bak = $vault + '.bak'
$tmp = $vault + '.tmp'
$salinan = Join-Path $dir 'salinan-backup.cmv'

Langkah 'LANGKAH 1: buat vault uji. Ketik MASTER UJI, lalu ketik lagi yang sama.'
& $exe --vault $vault init --target-ms 300
$k = $LASTEXITCODE
Lapor (($k -eq 0) -and (Test-Path $vault)) 'init membuat vault uji'

Langkah 'LANGKAH 2: tambah "contoh-satu" dengan password acak. Ketik MASTER UJI.'
& $exe --vault $vault add contoh-satu --username budi --generate
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'add contoh-satu berhasil'

Langkah 'LANGKAH 3: tambah "contoh-dua". Ketik MASTER UJI.'
& $exe --vault $vault add contoh-dua --username sari --generate
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'add contoh-dua berhasil'
Lapor (Test-Path $bak) 'file cadangan .bak ada'

Copy-Item $vault $salinan
Write-Host '   (Skrip menyalin vault.cmv sebagai "salinan backup": isinya contoh-satu dan contoh-dua.)'

Langkah 'LANGKAH 4: vault dipotong setengah oleh skrip. Ketik MASTER UJI (BENAR); harus ditolak.'
$isi = [System.IO.File]::ReadAllBytes($vault)
$potong = New-Object byte[] ([int]($isi.Length / 2))
[Array]::Copy($isi, $potong, $potong.Length)
[System.IO.File]::WriteAllBytes($vault, $potong)
& $exe --vault $vault check
$k = $LASTEXITCODE
Lapor ($k -ne 0) 'vault terpotong ditolak walau password benar'

Langkah 'LANGKAH 5: pulihkan dari .bak. Ketik MASTER UJI untuk "show contoh-satu" (harus berhasil).'
Copy-Item $bak $vault -Force
& $exe --vault $vault show contoh-satu
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'setelah dipulihkan dari .bak, contoh-satu ada'

Langkah 'LANGKAH 6: ketik MASTER UJI untuk "show contoh-dua" (harus GAGAL: .bak satu penyimpanan lebih lama).'
& $exe --vault $vault show contoh-dua
$k = $LASTEXITCODE
Lapor ($k -ne 0) 'contoh-dua (perubahan terakhir) tidak ada di .bak, sesuai panduan'

Langkah 'LANGKAH 7: pulihkan dari salinan backup. Ketik MASTER UJI untuk "show contoh-dua" (harus berhasil).'
Copy-Item $salinan $vault -Force
& $exe --vault $vault show contoh-dua
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'setelah dipulihkan dari salinan backup, contoh-dua ada'

Langkah 'LANGKAH 8: sisa penulisan terputus (vault.cmv.tmp) tidak boleh mengganggu. Ketik MASTER UJI.'
Set-Content -Path $tmp -Value 'sisa tulis terputus' -Encoding ASCII
& $exe --vault $vault add contoh-tiga --generate
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'add berhasil walau ada sisa .tmp'
Lapor (-not (Test-Path $tmp)) 'sisa .tmp hilang setelah penyimpanan berikutnya'

# --- Bagian 3: server web ---
Write-Host ''
Write-Host '===== BAGIAN 3 - SERVER WEB (browser; ketik MASTER UJI di halaman) =====' -ForegroundColor Cyan
Write-Host 'Putaran 1 (auto-lock 10 menit). Di browser, ketik MASTER UJI, lalu:'
Write-Host ' U1. Tambah entri dengan nama yang memuat huruf non-Latin dan huruf beraksen (misalnya salin'
Write-Host '     beberapa huruf kanji dan huruf e beraksen dari halaman web mana pun), password bebas. Simpan,'
Write-Host '     cari nama itu di kolom cari, buka detailnya: nama harus tampil utuh. Ubah Username menjadi'
Write-Host '     teks beraksen, simpan, buka lagi: tetap utuh.'
Write-Host ' U2. Buka Generator, jenis Password, Panjang 256, Buat, klik Salin (clipboard dibersihkan 60 detik). Klik Tambah, nama "panjang",'
Write-Host '     tempel (Ctrl+V) di kolom Password, Simpan. Buka detailnya, klik Tampilkan: password sepanjang'
Write-Host '     256 karakter tampil dan tidak error. Lalu klik Kunci dan keluar.'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server (putaran 1) dan membuka browser' | Out-Null
& $exe --vault $vault ui --idle-minutes 10 --clear-seconds 60
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'server putaran 1 berhenti dengan normal (kode keluar 0; hasil U1 dan U2: lapor manual)'
cmd /c "echo off | clip"

Write-Host ''
Write-Host 'Putaran 2 (auto-lock 1 menit) - variasi W8:'
Write-Host ' W8. Ketik MASTER UJI di halaman, buka satu entri, lalu TUTUP TAB (jangan klik Kunci dan keluar).'
Write-Host '     Lalu tunggu; jangan menyentuh halaman lain milik cm. Dalam sekitar 1 menit terminal ini harus'
Write-Host '     menampilkan "Tidak ada aktivitas: vault dikunci dan server dihentikan." dan kembali ke skrip.'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server (putaran 2) dan membuka browser' | Out-Null
$jam = [System.Diagnostics.Stopwatch]::StartNew()
& $exe --vault $vault ui --idle-minutes 1
$k = $LASTEXITCODE
$jam.Stop()
Lapor ($k -eq 0) ('server putaran 2 berhenti sendiri (kode keluar 0) setelah {0:N0} detik sejak dijalankan' -f $jam.Elapsed.TotalSeconds)

Remove-Item -Recurse -Force $dir

Write-Host ''
Write-Host '=============== RINGKASAN ===============' -ForegroundColor Cyan
foreach ($baris in $script:rekam) {
    if ($baris.StartsWith('[GAGAL]')) {
        Write-Host $baris -ForegroundColor Red
    } else {
        Write-Host $baris -ForegroundColor Green
    }
}
Write-Host '-----------------------------------------'
Write-Host 'Catat SHA-256 cm.exe (dicetak build.ps1 di atas) di tempat TERPISAH dari flashdisk.'
Write-Host 'Laporkan juga: hasil U1 dan U2, waktu server putaran 2 berhenti, dan butir manual B di'
Write-Host 'docs\RELEASE-CHECKLIST.md (flashdisk drive lain, latihan pemulihan, komputer lain).'
if ($script:gagal -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP7 selesai bila U1, U2, dan butir manual juga OK.' -ForegroundColor Green
    exit 0
} else {
    Write-Host ("HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum merilis." -f $script:gagal) -ForegroundColor Red
    exit 1
}
