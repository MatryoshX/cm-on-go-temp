# CP16 - Checks the generator in the entry form: check.ps1, the page, script, and style sheet served by
# the real server, password creation through the API, and the real window (dice, settings panel, chips).
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp16.ps1
#
# The script only uses TEST vaults in the TEMP folder (never the real vault). Passwords are typed
# on the page and are never read by the script.
#
# Part 1: scripts\check.ps1 and the version (no typing).
# Part 2: server checks without typing (assets, the generate call, the CSP header).
# Part 3: the real window, steps T1-T9 (type the test master password on the page).
#
# What happens on GitHub (the CI result) cannot be checked from here; APPLY.md lists that step (G1).

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

Write-Host 'CP16 - pemeriksaan generator di form entri'
Write-Host '------------------------------------------'
Write-Host 'Siapkan SEKARANG: satu password uji karanganmu (JANGAN pakai password aslimu):'
Write-Host '  MASTER UJI : misalnya "uji-coba-12345" (minimal 12 karakter), diketik di halaman pada bagian 3.'
Write-Host 'Bagian 1 dan 2 tidak meminta password.'
Write-Host ''
Write-Host '===== BAGIAN 1 - OTOMATIS (tanpa mengetik) =====' -ForegroundColor Cyan

& .\scripts\check.ps1
Report ($LASTEXITCODE -eq 0) 'scripts\check.ps1 lulus (format, lint, tes, versi, pohon bersih)'

$cargoVersion = Get-CargoVersion
Report ([version]$cargoVersion -ge [version]'2.2.0') ('Cargo.toml berversi 2.2.0 atau lebih baru ({0})' -f $cargoVersion)

& cargo build --locked --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\debug\cm.exe').Path

$dir = Join-Path $env:TEMP 'cm-verify-cp16'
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
        Report (($reply.Status -eq 200) -and ($reply.Text -match 'id="gen-panel"') -and ($reply.Text -match 'id="f-random"') -and ($reply.Text -match 'id="f-options"')) 'halaman memuat panel generator, tombol dadu, dan tombol penyetel di form'
        Report ((([regex]::Matches($reply.Text, 'data-chip="')).Count) -eq 8) 'halaman memuat 8 chip (7 jenis karakter dan Easy to type)'
        Report (($reply.Text -notmatch 'id="generator"') -and ($reply.Text -notmatch 'data-page="generator"')) 'menu dan halaman Generator sudah tidak ada'
        Report ($reply.Text -notmatch 'Kind') 'tidak ada lagi tulisan "Kind" (sekarang "Type")'
        Report ($reply.Text -match "img-src 'self'") 'CSP tetap memuat img-src ''self'''
        Report ($reply.Text -notmatch '(?i)unsafe|data:|blob:') 'CSP tidak dilonggarkan'

        $reply = Send-Request $port 'GET' '/app.js' $host127
        Report (($reply.Status -eq 200) -and ($reply.Text -match 'fillGeneratedPassword') -and ($reply.Text -notmatch 'innerHTML')) 'app.js dilayani dengan logika generator di form dan tanpa innerHTML'

        $reply = Send-Request $port 'GET' '/style.css' $host127
        Report (($reply.Status -eq 200) -and ($reply.Text -match '\.chip\[aria-pressed="true"\]')) 'style.css dilayani dengan gaya chip'

        $postHeaders = @("Host: 127.0.0.1:$port", "X-CM-Token: $($server.Token)", "Origin: http://127.0.0.1:$port", 'Content-Type: application/json')
        $body = '{"length":12,"lower":true,"upper":false,"digits":false,"symbols":false,"no_ambiguous":false}'
        $reply = Send-Request $port 'POST' '/api/generate' $postHeaders $body
        Report (($reply.Status -eq 200) -and ($reply.Text -match '"password":"[a-z]{12}"') -and ($reply.Text -match '"bits":\d+') -and ($reply.Text -match '"label":"')) 'POST /api/generate: 12 huruf kecil, dengan bits dan label kekuatan'

        $body = '{"pin":true,"length":6,"lower":false,"upper":false,"digits":true,"symbols":false,"no_ambiguous":false}'
        $reply = Send-Request $port 'POST' '/api/generate' $postHeaders $body
        Report (($reply.Status -eq 200) -and ($reply.Text -match '"password":"\d{6}"')) 'POST /api/generate: PIN 6 digit'

        $body = '{"length":16,"lower":false,"upper":false,"digits":false,"symbols":false,"no_ambiguous":false}'
        $reply = Send-Request $port 'POST' '/api/generate' $postHeaders $body
        Report ($reply.Status -eq 400) 'tanpa satu pun jenis karakter ditolak server (400)'

        $reply = Send-Request $port 'GET' '/' @('Host: evil.example')
        Report ($reply.Status -eq 403) 'permintaan dengan header Host asing ditolak (403)'

        $reply = Send-Request $port 'POST' '/api/quit' $postHeaders '{}'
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
Write-Host ' T1. Buat vault uji (MASTER UJI dua kali, Create vault). Sidebar hanya berisi Entries, Change master password,'
Write-Host '     Backup and restore, Install to a drive (tidak ada Generator). Klik +: di baris Password ada kolom isian,'
Write-Host '     tombol dadu, tombol penyetel (garis dengan penggeser), dan Show. Panel generator belum tampil.'
Write-Host ' T2. Klik dadu: kolom Password terisi 20 karakter dan terlihat; di bawahnya tertulis "Strength: about N bits (...)".'
Write-Host '     Ketik satu karakter di kolom Password: tulisan kekuatan hilang.'
Write-Host ' T3. Klik tombol penyetel: panel terbuka dengan Type (Password), Length (20), dan chip. Chip a-z, A-Z, 0-9, !@#'
Write-Host '     menyala (warna aksen dengan tanda centang); hiragana, katakana, kanji, Easy to type mati. Arahkan mouse ke'
Write-Host '     tiap chip: muncul penjelasan. Klik tombol penyetel lagi: panel menutup.'
Write-Host ' T4. Buka panel, matikan chip satu per satu sampai tersisa a-z, lalu klik a-z: chip tetap menyala dan muncul'
Write-Host '     pemberitahuan "At least one character type must stay on."'
Write-Host ' T5. Length 12, klik dadu: 12 huruf kecil. Nyalakan kanji lalu matikan a-z, Length 10, dadu: 10 kanji tampil'
Write-Host '     dengan huruf yang benar (bukan kotak kosong).'
Write-Host ' T6. Nyalakan a-z, A-Z, 0-9 dan Easy to type, Length 16, dadu: di bawah kolom tampil hasil dalam 4 kelompok'
Write-Host '     (dengan spasi) dan keterangan bahwa spasi hanya untuk dibaca; isi kolom Password tanpa spasi dan tanpa'
Write-Host '     0 O 1 l I.'
Write-Host ' T7. Pilih Type: PIN: chip menghilang dan Length menjadi 6; dadu: 6 digit. Kembali ke Password: chip muncul,'
Write-Host '     Length 20.'
Write-Host ' T8. Ketik 2 di Length lalu tekan Enter: muncul pesan galat dari server dan form TIDAK tersimpan. Isi Name'
Write-Host '     "uji-satu" lalu klik Save dengan Length masih 2: entri tersimpan dan rinciannya tampil.'
Write-Host ' T9. Dari daftar tekan g (di luar kolom ketik): form Add terbuka dengan panel generator sudah terbuka. Tekan Esc,'
Write-Host '     lalu n: form Add dengan panel tertutup. Buka satu entri, klik Edit: panel tertutup, kolom Password kosong'
Write-Host '     ("empty = unchanged"). Ganti tema Light, Dark, System dan persempit jendela: panel terbaca, tanpa gulir ke'
Write-Host '     samping. Di akhir, klik "Lock and quit".'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server dan membuka jendela' | Out-Null
& $exe --vault $windowVault ui --idle-minutes 15
Report ($LASTEXITCODE -eq 0) 'server berhenti dengan normal (kode keluar 0; hasil T1 sampai T9: lapor manual)'

Remove-Item -Recurse -Force $dir

Write-Record
Write-Host 'Beri tahu juga: hasil T1 sampai T9 (OK atau apa yang berbeda), terutama T3 (warna chip di Light dan Dark), T5 (kanji), dan T8 (Save dengan Length tidak valid).'
Write-Host 'Setelah commit dan push: langkah G1 di APPLY.md (CI hijau).'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP16 selesai bila T1-T9 dan G1 juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum melanjutkan.' -f $script:failed) -ForegroundColor Red
exit 1
