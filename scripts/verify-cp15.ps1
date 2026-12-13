# CP15 - Checks the new layout: check.ps1, the workflows, the pages and CSP served by the real
# server, and the real window (full pages, collapsible sidebar, shortcuts, themes).
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp15.ps1
#
# The script only uses TEST vaults in the TEMP folder (never the real vault). Passwords are typed
# on the page and are never read by the script.
#
# Part 1: scripts\check.ps1 and the files this CP changes (no typing).
# Part 2: server checks without typing (the page, the script, the style sheet, the CSP header).
# Part 3: the real window, steps T1-T10 (type the test master password on the page).
#
# What happens on GitHub (the CI result without the Node.js 20 warning) cannot be checked from
# here; APPLY.md lists those steps (G1-G2).

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

Write-Host 'CP15 - pemeriksaan tata letak dan navigasi'
Write-Host '-------------------------------------------'
Write-Host 'Siapkan SEKARANG: satu password uji karanganmu (JANGAN pakai password aslimu):'
Write-Host '  MASTER UJI : misalnya "uji-coba-12345" (minimal 12 karakter), diketik di halaman pada bagian 3.'
Write-Host 'Bagian 1 dan 2 tidak meminta password.'
Write-Host ''
Write-Host '===== BAGIAN 1 - OTOMATIS (tanpa mengetik) =====' -ForegroundColor Cyan

& .\scripts\check.ps1
Report ($LASTEXITCODE -eq 0) 'scripts\check.ps1 lulus (format, lint, tes, versi, pohon bersih)'

$cargoVersion = Get-CargoVersion
Report ([version]$cargoVersion -ge [version]'2.1.0') ('Cargo.toml berversi 2.1.0 atau lebih baru ({0})' -f $cargoVersion)

foreach ($name in @('ci.yml', 'audit.yml')) {
    $workflow = Get-Content ('.github\workflows\' + $name) -Raw
    Report (($workflow -match 'actions/checkout@v6') -and ($workflow -notmatch 'actions/checkout@v4')) ('{0} memakai actions/checkout@v6 (Node 24)' -f $name)
}

& cargo build --locked --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\debug\cm.exe').Path

$dir = Join-Path $env:TEMP 'cm-verify-cp15'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null

# --- Part 2: server checks without typing ---
Write-Host ''
Write-Host '===== BAGIAN 2 - SERVER (tanpa mengetik) =====' -ForegroundColor Cyan
$apiVault = Join-Path $dir 'api\vault.cmv'
New-Item -ItemType Directory -Force (Split-Path $apiVault) | Out-Null

$server = Start-UiServer -Exe $exe -Vault $apiVault -Dir $dir
try {
    Report (($server.Port -gt 0) -and ($server.Token.Length -eq 64)) 'server berjalan'
    if ($server.Port -gt 0) {
        $port = $server.Port
        $host127 = @("Host: 127.0.0.1:$port")

        $reply = Send-Request $port 'GET' '/' $host127
        Report (($reply.Status -eq 200) -and ($reply.Text -match 'id="entries"') -and ($reply.Text -match 'id="btn-rail"')) 'halaman memuat halaman Entries dan tombol ciut sidebar'
        Report ($reply.Text -notmatch 'd-big') 'halaman tidak lagi memuat tampilan "Large text"'
        Report ($reply.Text -match "img-src 'self'") 'CSP tetap memuat img-src ''self'''
        Report ($reply.Text -notmatch '(?i)unsafe|data:|blob:') 'CSP tidak dilonggarkan'

        $reply = Send-Request $port 'GET' '/app.js' $host127
        Report (($reply.Status -eq 200) -and ($reply.Text -match 'UI_ICONS') -and ($reply.Text -notmatch 'renderBig')) 'app.js dilayani dengan ikon antarmuka dan tanpa renderBig'

        $reply = Send-Request $port 'GET' '/style.css' $host127
        Report (($reply.Status -eq 200) -and ($reply.Text -match '--space-1') -and ($reply.Text -notmatch '--digit')) 'style.css dilayani dengan skala desain dan tanpa token Large text'

        $reply = Send-Request $port 'GET' '/' @('Host: evil.example')
        Report ($reply.Status -eq 403) 'permintaan dengan header Host asing ditolak (403)'

        $quitHeaders = @("Host: 127.0.0.1:$port", "X-CM-Token: $($server.Token)", "Origin: http://127.0.0.1:$port", 'Content-Type: application/json')
        $reply = Send-Request $port 'POST' '/api/quit' $quitHeaders '{}'
        Report ($reply.Status -eq 200) 'quit dijawab (200)'
        Report ($server.Process.WaitForExit(10000) -and ($server.Process.ExitCode -eq 0)) 'server berhenti dengan kode keluar 0'
    }
} finally {
    if (-not $server.Process.HasExited) { Stop-Process -Id $server.Process.Id -Force }
}

# --- Part 3: the real window ---
Write-Host ''
Write-Host '===== BAGIAN 3 - JENDELA ASLI (ketik MASTER UJI di halaman) =====' -ForegroundColor Cyan
$windowVault = Join-Path $dir 'window\vault.cmv'
New-Item -ItemType Directory -Force (Split-Path $windowVault) | Out-Null
Write-Host 'Vault uji belum ada, jadi jendela menawarkan membuatnya. Laporkan hasil per label.'
Write-Host ' T1. Buat vault uji (MASTER UJI dua kali, Create vault). Halaman Entries masih kosong: tertulis'
Write-Host '     "No entries yet. Use the + button (or press n) to add the first one."; tabel tidak tampil; kolom cari'
Write-Host '     melebar dengan tombol + hijau di ujung kanannya.'
Write-Host ' T2. Klik +: form Add tampil sebagai HALAMAN PENUH dengan panah kembali di kiri judul; daftar, kolom cari, dan'
Write-Host '     tombol + TIDAK tampil. Isi Name "uji-satu", Service "GitHub", klik Generate, Save. Rincian entri muncul di'
Write-Host '     samping daftar; tombol Show, Copy, QR ada dan "Large text" tidak ada. Klik Show: password terlihat.'
Write-Host ' T3. Tekan n (di luar kolom ketik) dan tambah dua entri lagi (satu ber-Service "GitHub", satu tanpa Service).'
Write-Host '     Daftar mengelompokkan per layanan. Ketik "zzzz" di kolom cari: tertulis "No entry matches this search.".'
Write-Host '     Hapus teksnya: daftar kembali.'
Write-Host ' T4. Buka satu per satu menu di sidebar: Generator, Change master password, Backup and restore, Install to a drive.'
Write-Host '     Tiap halaman tampil SENDIRIAN (tanpa daftar, kolom cari, atau tombol +); menu yang dibuka tersorot di sidebar.'
Write-Host '     Tekan Esc di tiap halaman: kembali ke Entries. Dari halaman Backup tekan / : pindah ke Entries dan kolom cari aktif.'
Write-Host ' T5. Buka satu entri, klik Edit: halaman form penuh, "Entries" tetap tersorot. Klik panah kembali: rincian entri'
Write-Host '     muncul lagi. Klik Delete lalu Cancel pada dialog: entri tetap ada.'
Write-Host ' T6. Klik tombol panah di atas sidebar: sidebar menciut jadi deretan ikon; arahkan mouse ke tiap ikon: muncul nama.'
Write-Host '     Klik lagi: sidebar kembali. Ciutkan lalu tekan Ctrl+R: setelah membuka vault lagi sidebar tetap menciut.'
Write-Host ' T7. Tekan Tab berulang: setiap tombol ikon (panah ciut, +, panah kembali) mendapat cincin fokus yang terlihat.'
Write-Host ' T8. Ganti tema Light, Dark, System (di sidebar yang tidak menciut): semua halaman di T4 terbaca, tombol dan'
Write-Host '     kotak isian punya garis tepi yang jelas.'
Write-Host ' T9. Persempit jendela sampai sidebar menjadi baris di atas: tidak ada gulir ke samping, kolom daftar dan'
Write-Host '     rincian entri menjadi satu kolom.'
Write-Host ' T10. Kepadatan: dengan jendela sebesar layar 1366x768 (atau layar aslimu) dan daftar yang cukup panjang,'
Write-Host '      laporkan berapa baris entri terlihat utuh tanpa menggulir. Di sandbox (Firefox, 25 entri): v2.0.2 15 baris,'
Write-Host '      v2.1.0 19 baris. Di akhir, klik "Lock and quit" (jendela tanpa profil bersih, jadi aman).'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server dan membuka jendela' | Out-Null
& $exe --vault $windowVault ui --idle-minutes 15
Report ($LASTEXITCODE -eq 0) 'server berhenti dengan normal (kode keluar 0; hasil T1 sampai T10: lapor manual)'

Remove-Item -Recurse -Force $dir

Write-Record
Write-Host 'Beri tahu juga: hasil T1 sampai T10 (OK atau apa yang berbeda), terutama T6 (rel sidebar), T8 (Light dan System), dan T10 (jumlah baris).'
Write-Host 'Setelah commit dan push: langkah G1-G2 di APPLY.md (CI hijau, peringatan Node.js 20 hilang).'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP15 selesai bila T1-T10 dan G1-G2 juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum melanjutkan.' -f $script:failed) -ForegroundColor Red
exit 1
