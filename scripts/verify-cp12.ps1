# CP12 - Checks the Japanese characters of the generator: fmt, clippy, tests, version, the new
# command-line options and the embedded kanji font through the server (no typing), then a manual
# check of the real window and of the command line.
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp12.ps1
#
# The script only uses TEST vaults in the TEMP folder (never the real vault). Parts 1 and 2 type
# nothing. In Part 3 you type a test password of your own (never in the script).
#
# Part 1: automated checks without typing (fmt, clippy, tests, version, command-line options).
# Part 2: server checks without typing (the kanji font file, access rules).
# Part 3: the real window (generator, copy, saving a Japanese password).
# Part 4: the command line (gen with Japanese characters).

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

Write-Host 'CP12 - pemeriksaan generator hiragana, katakana, dan kanji'
Write-Host '---------------------------------------------------------'
Write-Host 'Karang SEKARANG satu password uji untuk BAGIAN 3 (JANGAN pakai password aslimu):'
Write-Host '  MASTER UJI : misalnya "uji-coba-12345" (minimal 12 karakter)'
Write-Host 'Bagian 1, 2, dan 4 tidak meminta password. Bagian 3 memintanya beberapa kali.'
Write-Host ''
Write-Host '===== BAGIAN 1 - OTOMATIS (tanpa mengetik) =====' -ForegroundColor Cyan

& cargo fmt --check
Report ($LASTEXITCODE -eq 0) 'cargo fmt --check bersih'

& cargo clippy --all-targets --quiet -- -D warnings
Report ($LASTEXITCODE -eq 0) 'cargo clippy --all-targets -D warnings bersih'

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus (tes unit dan tes integrasi, termasuk 2136 kanji dan tiga jenis karakter Jepang)'

$cargoVersion = Get-CargoVersion
Report ([version]$cargoVersion -ge [version]'1.5.0') ('Cargo.toml berversi 1.5.0 atau lebih baru ({0})' -f $cargoVersion)

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\debug\cm.exe').Path

$run = Capture $exe @('gen', '--help')
Report (($run.Code -eq 0) -and ($run.Text -match '--hiragana') -and ($run.Text -match '--katakana') -and ($run.Text -match '--kanji')) 'cm gen --help menyebut --hiragana, --katakana, dan --kanji'

# The output of gen is UTF-8; tell PowerShell to read it that way.
$previousEncoding = [Console]::OutputEncoding
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$japanese = & $exe gen --length 30 --no-lower --no-upper --no-digits --no-symbols --hiragana --katakana --kanji 2>$null
[Console]::OutputEncoding = $previousEncoding
$password = ($japanese | Select-Object -First 1)
Report (($LASTEXITCODE -eq 0) -and ($password.Length -eq 30) -and (-not ($password -match '[\x00-\x7F]'))) 'cm gen --hiragana --katakana --kanji menghasilkan 30 karakter Jepang saja'

$plain = & $exe gen --length 40 2>$null
Report (($LASTEXITCODE -eq 0) -and (-not (($plain | Select-Object -First 1) -match '[^\x00-\x7F]'))) 'cm gen tanpa opsi tetap hanya memakai karakter ASCII'

$dir = Join-Path $env:TEMP 'cm-verify-cp12'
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
        $hostHeader = "Host: 127.0.0.1:$port"

        $reply = Send-Request $port 'GET' '/fonts/jp-kanji.woff2' @($hostHeader)
        Report (($reply.Status -eq 200) -and ($reply.Text -match 'Content-Type: font/woff2') -and ($reply.Text -match 'wOF2')) 'jp-kanji.woff2 dilayani dari cm.exe sebagai font/woff2 (berkas besar dikirim bertahap, jadi tanpa Content-Length)'
        $reply = Send-Request $port 'GET' '/fonts/jp-kanji.woff2' @('Host: evil.example')
        Report ($reply.Status -eq 403) 'jp-kanji.woff2 dengan Host asing ditolak'
        $reply = Send-Request $port 'GET' '/style.css' @($hostHeader)
        Report (($reply.Status -eq 200) -and ($reply.Text -match '/fonts/jp-kanji\.woff2')) 'style.css menyebut font kanji'

        $reply = Send-Request $port 'POST' '/api/quit' @($hostHeader, "X-CM-Token: $($server.Token)", "Origin: http://127.0.0.1:$port") '{}'
        Report ($reply.Status -eq 200) 'quit dijawab (200)'
        Report ($server.Process.WaitForExit(10000) -and ($server.Process.ExitCode -eq 0)) 'server berhenti dengan kode keluar 0'
    }
} finally {
    if (-not $server.Process.HasExited) { Stop-Process -Id $server.Process.Id -Force }
}

# --- Part 3: the real window ---
Write-Host ''
Write-Host '===== BAGIAN 3 - JENDELA ASLI (ketik MASTER UJI di halaman) =====' -ForegroundColor Cyan
$vault = Join-Path $dir 'real\vault.cmv'
New-Item -ItemType Directory -Force (Split-Path $vault) | Out-Null
Write-Host 'Jendela menawarkan membuat vault: ketik MASTER UJI dua kali, Create vault.'
Write-Host ' G1. Klik Generator di sidebar. Ada tiga kotak baru: hiragana, katakana, kanji (joyo, 2136), semuanya'
Write-Host '     KOSONG (tidak dicentang) saat pertama dibuka.'
Write-Host ' G2. Tanpa mencentang yang baru, klik Generate: hasilnya hanya huruf, angka, dan simbol biasa.'
Write-Host ' G3. Hapus centang lowercase, uppercase, digits, dan symbols; centang HANYA kanji; Length 12; Generate.'
Write-Host '     Hasilnya 12 kanji, tampil jelas dan seragam (bentuk dan tebal sama), info kekuatan "about 133 bits'
Write-Host '     (very strong)". Generate beberapa kali: kanjinya berganti-ganti.'
Write-Host ' G4. Centang hiragana, katakana, dan kanji (tiga-tiganya), Length 20; Generate: campuran kana dan kanji'
Write-Host '     tampil seragam; kekuatannya sekitar 223 bits.'
Write-Host ' G5. Klik Copy lalu tempel (Ctrl+V) di Notepad: karakternya sama dengan yang tampil.'
Write-Host ' G6. Klik Add, isi nama "jp-test", tempel hasil tadi ke kolom Password, Save. Buka entri jp-test lalu'
Write-Host '     tampilkan password-nya: sama persis dengan yang disalin. Klik "Lock and quit" dan jalankan lagi'
Write-Host '     (langkah buka dilakukan skrip: tekan Enter di bawah saat diminta), buka vault, tampilkan lagi:'
Write-Host '     password kanji itu masih sama.'
Write-Host ' G7. Tekan F12, tab Network, hapus daftar (ikon tempat sampah), muat ulang (Ctrl+R), buka vault lagi bila'
Write-Host '     diminta, buka Generator, buat password kanji. Di daftar Network ada permintaan /fonts/jp-kanji.woff2'
Write-Host '     (status 200) dan tidak ada domain lain; semua hanya ke 127.0.0.1:PORT. (Hanya /favicon.ico boleh 404.)'
Write-Host '     Bila permintaan itu tidak muncul, buka tab Console setelah password kanji tampil, tempel baris ini'
Write-Host '     lalu Enter, dan laporkan hasilnya (harus memuat "U+4E00-9FFF"):'
Write-Host '       [...document.fonts].filter(f => f.status === "loaded").map(f => f.family + " " + f.unicodeRange)'
Write-Host ' G8. Ganti tema Dark lalu Light: kanji dan kana terbaca jelas di keduanya.'
Write-Host ' G9. Klik "Lock and quit".'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server dan membuka jendela' | Out-Null
& $exe --vault $vault ui --idle-minutes 15
Report ($LASTEXITCODE -eq 0) 'server berhenti dengan normal (kode keluar 0; hasil G1 sampai G9: lapor manual)'
Write-Host 'Untuk bagian kedua G6 (buka lagi setelah dikunci), jalankan sekali lagi:'
Read-Host 'Tekan Enter untuk membuka jendela lagi (buka vault, tampilkan password jp-test, lalu Lock and quit)' | Out-Null
& $exe --vault $vault ui --idle-minutes 15
Report ($LASTEXITCODE -eq 0) 'server kedua berhenti dengan normal (kode keluar 0; hasil bagian kedua G6: lapor manual)'

# --- Part 4: the command line ---
Write-Host ''
Write-Host '===== BAGIAN 4 - BARIS PERINTAH (tanpa password) =====' -ForegroundColor Cyan
Step 'C1: hanya kanji. Amati: 12 kanji (bila terminal menampilkan kotak kosong, itu soal font terminal, bukan program); baris Strength: about 133 bits ... from 2136 possibilities.'
& $exe gen --length 12 --no-lower --no-upper --no-digits --no-symbols --kanji
Report ($LASTEXITCODE -eq 0) 'cm gen --kanji berhasil (hasil C1: lapor manual)'

Step 'C2: campuran dengan kelompok. Amati: huruf Latin dan Jepang bercampur, dipisah spasi tiap 4 karakter.'
& $exe gen --length 16 --hiragana --katakana --kanji --group 4
Report ($LASTEXITCODE -eq 0) 'cm gen dengan tiga jenis Jepang dan --group berhasil (hasil C2: lapor manual)'

Step 'C3: panjang kurang dari jumlah jenis ditolak. Amati: pesan kesalahan "length must be at least 7".'
& $exe gen --length 6 --hiragana --katakana --kanji
Report ($LASTEXITCODE -ne 0) 'panjang 6 dengan 7 jenis karakter ditolak dengan kode keluar bukan nol'

Remove-Item -Recurse -Force $dir

Write-Record
Write-Host 'Laporkan juga: hasil G1 sampai G9 dan C1 sampai C3 (OK atau apa yang berbeda), terutama G3 dan G4 (kanji'
Write-Host 'tampil seragam), G6 (password kanji tersimpan dan terbaca ulang), dan G7 (tidak ada domain lain).'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP12 selesai bila G1-G9 dan C1-C3 juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum melanjutkan.' -f $script:failed) -ForegroundColor Red
exit 1
