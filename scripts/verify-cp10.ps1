# CP10 - Checks the polished interface: fmt, clippy, tests, version, the default idle limit of
# 5 minutes, the embedded fonts and the theme setting through the server (no typing), then a manual
# check of the real window (themes, fonts, dialog, notices, shortcuts, narrow window).
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp10.ps1
#
# The script only uses TEST vaults in the TEMP folder (never the real vault). Parts 1 and 2 type
# nothing. In Part 3 you type a test password of your own in the page of the application (never
# in the script). Part 3 includes one wait of about 5 minutes (the default idle limit).
#
# Part 1: automated checks without typing (fmt, clippy, tests, version, default idle limit).
# Part 2: server checks without typing (fonts, licence text, theme setting).
# Part 3: the real window (typing on the page).

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

# The three headers every authorized API call carries.
function Get-ApiHeaders {
    param($Server)
    $port = $Server.Port
    return @("Host: 127.0.0.1:$port", "X-CM-Token: $($Server.Token)", "Origin: http://127.0.0.1:$port")
}

Write-Host 'CP10 - pemeriksaan tampilan'
Write-Host '---------------------------'
Write-Host 'Karang SEKARANG satu password uji untuk BAGIAN 3, lalu pakai terus (JANGAN pakai password aslimu):'
Write-Host '  MASTER UJI : misalnya "uji-coba-12345" (minimal 12 karakter)'
Write-Host 'Bagian 1 dan 2 tidak meminta password. Di BAGIAN 3 kamu mengetiknya di halaman (3 kali).'
Write-Host ''
Write-Host '===== BAGIAN 1 - OTOMATIS (tanpa mengetik) =====' -ForegroundColor Cyan

& cargo fmt --check
Report ($LASTEXITCODE -eq 0) 'cargo fmt --check bersih'

& cargo clippy --all-targets --quiet -- -D warnings
Report ($LASTEXITCODE -eq 0) 'cargo clippy --all-targets -D warnings bersih'

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus (tes unit dan tes integrasi, termasuk kontras warna)'

$cargoVersion = Get-CargoVersion
Report ([version]$cargoVersion -ge [version]'1.3.0') ('Cargo.toml berversi 1.3.0 atau lebih baru ({0})' -f $cargoVersion)

foreach ($source in 'src\lib.rs', 'src\main.rs') {
    $found = Select-String -Path $source -Pattern '^#!\[forbid\(unsafe_code\)\]' -Quiet
    Report $found ('{0} masih memuat #![forbid(unsafe_code)]' -f $source)
}

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\debug\cm.exe').Path

$run = Capture $exe @('ui', '--help')
Report (($run.Code -eq 0) -and ($run.Text -match '(?s)--idle-minutes.*?\[default: 5\]')) 'batas tidak aktif bawaan cm ui adalah 5 menit'

$dir = Join-Path $env:TEMP 'cm-verify-cp10'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null

# --- Part 2: server checks without typing ---
Write-Host ''
Write-Host '===== BAGIAN 2 - SERVER (tanpa mengetik) =====' -ForegroundColor Cyan
$apiVault = Join-Path $dir 'api\vault.cmv'
$settingsFile = $apiVault + '.settings'
New-Item -ItemType Directory -Force (Split-Path $apiVault) | Out-Null

$server = Start-UiServer -Exe $exe -Vault $apiVault -Dir $dir
try {
    Report (($server.Port -gt 0) -and ($server.Token.Length -eq 64)) 'server berjalan'
    if ($server.Port -gt 0) {
        $port = $server.Port
        $hostHeader = "Host: 127.0.0.1:$port"
        $headers = Get-ApiHeaders $server

        $reply = Send-Request $port 'GET' '/' @($hostHeader)
        Report (($reply.Status -eq 200) -and ($reply.Text -match "font-src 'self'")) 'halaman utama dilayani dengan CSP yang memuat font-src'
        $reply = Send-Request $port 'GET' '/style.css' @($hostHeader)
        Report (($reply.Status -eq 200) -and ($reply.Text -notmatch 'https?://')) 'style.css dilayani dan tidak menyebut alamat luar'

        foreach ($font in 'jp-latin', 'jp-kana-a', 'jp-kana-mu', 'mono-latin') {
            $reply = Send-Request $port 'GET' "/fonts/$font.woff2" @($hostHeader)
            Report (($reply.Status -eq 200) -and ($reply.Text -match 'Content-Type: font/woff2')) ('font {0} dilayani dari cm.exe' -f $font)
        }
        $reply = Send-Request $port 'GET' '/fonts/OFL.txt' @($hostHeader)
        Report (($reply.Status -eq 200) -and ($reply.Text -match 'SIL OPEN FONT LICENSE')) 'teks lisensi OFL dilayani'
        $reply = Send-Request $port 'GET' '/fonts/no-such.woff2' @($hostHeader)
        Report ($reply.Status -eq 404) 'font yang tidak ada menghasilkan 404'
        $reply = Send-Request $port 'GET' '/fonts/jp-latin.woff2' @('Host: evil.example')
        Report ($reply.Status -eq 403) 'font dengan Host asing ditolak'

        $reply = Send-Request $port 'POST' '/api/settings' @($hostHeader) '{}'
        Report ($reply.Status -eq 401) '/api/settings tanpa token ditolak (401)'
        $reply = Send-Request $port 'POST' '/api/settings' $headers '{}'
        Report (($reply.Status -eq 200) -and ($reply.Text -match '"theme":"system"')) 'tema awal adalah system (vault belum ada, tanpa membuka vault)'
        $reply = Send-Request $port 'POST' '/api/theme' $headers '{"theme":"purple"}'
        Report ($reply.Status -eq 400) 'tema yang tidak dikenal ditolak (400)'
        $reply = Send-Request $port 'POST' '/api/theme' $headers '{"theme":"dark"}'
        Report ($reply.Status -eq 200) 'tema dark diterima'
        Report ((Test-Path $settingsFile) -and ((Get-Content $settingsFile -Raw) -match 'dark')) 'pilihan tersimpan di berkas .settings di sebelah vault'

        $reply = Send-Request $port 'POST' '/api/quit' $headers '{}'
        Report ($reply.Status -eq 200) 'quit dijawab (200)'
        Report ($server.Process.WaitForExit(10000) -and ($server.Process.ExitCode -eq 0)) 'server berhenti dengan kode keluar 0'
    }
} finally {
    if (-not $server.Process.HasExited) { Stop-Process -Id $server.Process.Id -Force }
}

# A new server on the same vault must read the saved choice.
$server = Start-UiServer -Exe $exe -Vault $apiVault -Dir $dir
try {
    Report ($server.Port -gt 0) 'server kedua berjalan'
    if ($server.Port -gt 0) {
        $reply = Send-Request $server.Port 'POST' '/api/settings' (Get-ApiHeaders $server) '{}'
        Report (($reply.Status -eq 200) -and ($reply.Text -match '"theme":"dark"')) 'server baru membaca tema dark yang tersimpan'
    }
} finally {
    if (-not $server.Process.HasExited) { Stop-Process -Id $server.Process.Id -Force }
}

# --- Part 3: the real window ---
Write-Host ''
Write-Host '===== BAGIAN 3 - JENDELA ASLI (ketik MASTER UJI di halaman) =====' -ForegroundColor Cyan
$vault = Join-Path $dir 'real\vault.cmv'
New-Item -ItemType Directory -Force (Split-Path $vault) | Out-Null
Write-Host 'Putaran 1 (batas tidak aktif 15 menit). Jendela menawarkan membuat vault: ketik MASTER UJI dua kali, Create vault.'
Write-Host ' T1. Tampilan: sidebar di kiri (Entries, Generator, Change master password, Theme, Lock and quit),'
Write-Host '     tombol Add berwarna teal, tabel dan panel rapi. Teks terbaca jelas.'
Write-Host ' T2. Menu Theme: pilih Dark lalu Light lalu System. Halaman berubah seketika tanpa memuat ulang.'
Write-Host '     Dengan System, ganti mode gelap/terang Windows (Settings > Personalization > Colors): halaman ikut.'
Write-Host '     Pilih Dark sebelum lanjut (dipakai di T3). Lalu cek keterbacaan teks dan tombol di kedua tema.'
Write-Host ' T3. Klik Add: Name memuat huruf hiragana, katakana, kanji, dan huruf e beraksen (salin beberapa huruf itu dari'
Write-Host '     halaman web mana pun), Generate, Save. Notifikasi "Saved." muncul di pojok kanan bawah dan hilang sendiri'
Write-Host '     sekitar 5 detik. Kana dan Latin tampil dengan font yang seragam; kanji boleh terlihat sedikit berbeda.'
Write-Host '     Tekan F12, tab Network, muat ulang (Ctrl+R): semua permintaan hanya ke 127.0.0.1:PORT, termasuk'
Write-Host '     /fonts/*.woff2 (status 200); tidak ada domain lain. (Hanya /favicon.ico boleh 404.)'
Write-Host ' T4. Buka entri itu, klik Large text: angka biru bergaris bawah, simbol merah berbingkai, huruf polos;'
Write-Host '     jarak tiap 4 karakter. Ulangi di tema Light. Klik Show: password tampil dengan font monospace.'
Write-Host ' T5. Klik Delete pada entri: muncul kotak dialog (bukan jendela peramban). Tekan Esc: batal, entri tetap ada.'
Write-Host '     Delete lagi, klik Delete di dialog: entri hilang dan muncul notifikasi "Entry deleted.".'
Write-Host ' T6. Add entri "dup", Save; Add lagi dengan nama "DUP": notifikasi merah muncul dan bertahan sekitar 10 detik'
Write-Host '     (klik untuk menutupnya lebih cepat). Beberapa notifikasi sekaligus: paling banyak 3 tampil.'
Write-Host ' T7. Pintasan (fokus tidak di kolom ketik): / ke kolom cari, n buka form Add, g buka Generator,'
Write-Host '     c (dengan entri terbuka) menyalin password, Esc menutup panel. Mengetik "n" atau "g" di kolom'
Write-Host '     cari atau di form TIDAK boleh memicu pintasan.'
Write-Host ' T8. Persempit jendela sampai kurang dari sekitar 770 piksel: sidebar pindah ke atas, kolom jadi satu.'
Write-Host ' T9. Terakhir pilih tema Dark dan klik "Lock and quit".'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server (putaran 1) dan membuka jendela' | Out-Null
& $exe --vault $vault ui --idle-minutes 15
Report ($LASTEXITCODE -eq 0) 'server putaran 1 berhenti dengan normal (kode keluar 0; hasil T1 sampai T9: lapor manual)'
Report ((Test-Path ($vault + '.settings')) -and ((Get-Content ($vault + '.settings') -Raw) -match 'dark')) 'tema dark tersimpan di berkas .settings'

Write-Host ''
Write-Host 'Putaran 2 (batas tidak aktif BAWAAN, tanpa --idle-minutes):'
Write-Host ' T10. Layar buka vault langsung berwarna gelap (tema tersimpan dipakai sebelum membuka vault).'
Write-Host '      Ketik MASTER UJI, buka satu entri, lalu JANGAN klik apa pun. Setelah sekitar 5 menit halaman menjadi'
Write-Host '      kosong dengan pesan "Locked because of inactivity" dan terminal ini kembali ke skrip.'
Write-Host '      (Setelah 2 menit vault TIDAK boleh terkunci.)'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server (putaran 2) dan membuka jendela' | Out-Null
$stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
& $exe --vault $vault ui
$exitCode = $LASTEXITCODE
$stopwatch.Stop()
Report ($exitCode -eq 0) ('server putaran 2 berhenti sendiri (kode keluar 0) setelah {0:N0} detik sejak dijalankan' -f $stopwatch.Elapsed.TotalSeconds)
Report (-not (Test-Path ($vault + '.lock'))) 'file kunci dihapus setelah server berhenti'

Remove-Item -Recurse -Force $dir

Write-Record
Write-Host 'Laporkan juga: hasil T1 sampai T10 (OK atau apa yang berbeda), terutama T2 (tema System mengikuti Windows),'
Write-Host 'T3 (font di tab Network dan tampilan kana/kanji), T4 (bentuk angka dan simbol), T7 (pintasan), dan waktu T10.'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP10 selesai bila T1-T10 juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum melanjutkan.' -f $script:failed) -ForegroundColor Red
exit 1
