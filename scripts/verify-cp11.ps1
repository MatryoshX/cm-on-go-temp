# CP11 - Checks services and icons: fmt, clippy, tests, version, the new command-line options and
# the embedded icons through the server (no typing), then a manual check of the real window and of
# the command line.
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp11.ps1
#
# The script only uses TEST vaults in the TEMP folder (never the real vault). Parts 1 and 2 type
# nothing. In Parts 3 and 4 you type a test password of your own (never in the script), and for
# the old-format vault the public test password of the fixture.
#
# Part 1: automated checks without typing (fmt, clippy, tests, version, command-line options).
# Part 2: server checks without typing (icons file, access rules).
# Part 3: the real window (services, groups, icons).
# Part 4: the command line (list, add, edit, show) and a vault saved before services existed.

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

Write-Host 'CP11 - pemeriksaan layanan dan ikon'
Write-Host '-----------------------------------'
Write-Host 'Karang SEKARANG satu password uji untuk BAGIAN 3 dan 4, lalu pakai terus (JANGAN pakai password aslimu):'
Write-Host '  MASTER UJI : misalnya "uji-coba-12345" (minimal 12 karakter)'
Write-Host 'Bagian 1 dan 2 tidak meminta password. Bagian 3 dan 4 memintanya beberapa kali.'
Write-Host ''
Write-Host '===== BAGIAN 1 - OTOMATIS (tanpa mengetik) =====' -ForegroundColor Cyan

& cargo fmt --check
Report ($LASTEXITCODE -eq 0) 'cargo fmt --check bersih'

& cargo clippy --all-targets --quiet -- -D warnings
Report ($LASTEXITCODE -eq 0) 'cargo clippy --all-targets -D warnings bersih'

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus (tes unit dan tes integrasi, termasuk tes layanan dan ikon)'

$cargoVersion = Get-CargoVersion
Report ([version]$cargoVersion -ge [version]'1.4.0') ('Cargo.toml berversi 1.4.0 atau lebih baru ({0})' -f $cargoVersion)

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\debug\cm.exe').Path

foreach ($command in 'add', 'edit', 'list') {
    $run = Capture $exe @($command, '--help')
    Report (($run.Code -eq 0) -and ($run.Text -match '--service')) ('cm {0} --help menyebut --service' -f $command)
}

$dir = Join-Path $env:TEMP 'cm-verify-cp11'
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

        $reply = Send-Request $port 'GET' '/icons.json' @($hostHeader)
        Report (($reply.Status -eq 200) -and ($reply.Text -match 'Content-Type: application/json')) 'icons.json dilayani dari cm.exe sebagai JSON'
        Report (($reply.Text -match '"github":"M') -and ($reply.Text -match '"gmail":"M')) 'icons.json memuat ikon GitHub dan Gmail'
        $reply = Send-Request $port 'GET' '/icons.json' @('Host: evil.example')
        Report ($reply.Status -eq 403) 'icons.json dengan Host asing ditolak'
        $reply = Send-Request $port 'POST' '/api/entries' @($hostHeader) '{}'
        Report ($reply.Status -eq 401) '/api/entries tanpa token ditolak (401)'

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
Write-Host ' S1. Layar buka vault tampil SENDIRIAN (tanpa sidebar dan tanpa daftar di bawahnya). Setelah vault'
Write-Host '     dibuka, form itu hilang dan sidebar serta daftar entri muncul.'
Write-Host ' S2. Klik Add dan buat lima entri (password boleh dibuat dengan Generate). Kolom baru "Service" ada di form:'
Write-Host '       work     / Service: GitHub'
Write-Host '       personal / Service: github   (huruf kecil)'
Write-Host '       mail     / Service: Gmail'
Write-Host '       other    / Service: Zzz Unknown'
Write-Host '       Bank     / Service dikosongkan'
Write-Host ' S3. Daftar: satu baris grup "github (2)" dengan ikon GitHub, entri "personal" dan "work" menjorok di'
Write-Host '     bawahnya. work dan personal satu grup walau huruf besar/kecilnya beda; nama grup ditulis seperti'
Write-Host '     entri pertamanya, jadi "github" (huruf kecil) adalah wajar. Grup Gmail memakai ikon Gmail.'
Write-Host '     Grup "Zzz Unknown" memakai kotak huruf Z (tidak ada ikonnya). Entri Bank berdiri sendiri dengan kotak'
Write-Host '     huruf B. Urutan mengikuti abjad nama grup atau nama entri, dan anggota satu grup tidak terpisah'
Write-Host '     oleh entri lain.'
Write-Host ' S4. Klik baris grup GitHub: anggotanya tersembunyi dan panah berputar; klik lagi: muncul kembali.'
Write-Host '     Tutup grup GitHub, lalu ketik "work" di kolom cari: grup terbuka dan menampilkan entri itu.'
Write-Host '     Ketik "gmail" (nama layanan): entri mail muncul. Kosongkan kolom cari.'
Write-Host ' S5. Buka entri work: judul memakai ikon GitHub, baris "Service" berisi GitHub. Klik Edit, kosongkan Service,'
Write-Host '     Save: work keluar dari grup dan berdiri sendiri (hanya "personal" tersisa di grup GitHub (1)).'
Write-Host ' S6. Tekan F12, tab Network, muat ulang (Ctrl+R): ada permintaan /icons.json (status 200) dan tidak ada'
Write-Host '     domain lain; semua hanya ke 127.0.0.1:PORT. (Hanya /favicon.ico boleh 404.)'
Write-Host ' S7. Ganti tema Dark lalu Light: ikon dan kotak huruf berwarna teal dan terbaca jelas di keduanya.'
Write-Host ' S8. Klik "Lock and quit".'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server dan membuka jendela' | Out-Null
& $exe --vault $vault ui --idle-minutes 15
Report ($LASTEXITCODE -eq 0) 'server berhenti dengan normal (kode keluar 0; hasil S1 sampai S8: lapor manual)'

# --- Part 4: the command line ---
Write-Host ''
Write-Host '===== BAGIAN 4 - BARIS PERINTAH (ketik MASTER UJI di terminal) =====' -ForegroundColor Cyan
Step 'C1: daftar. Ketik MASTER UJI. Amati: kolom SERVICE ada; Bank (tanpa layanan) berdiri sendiri; work dan personal berurutan, keduanya GitHub.'
& $exe --vault $vault list
Report ($LASTEXITCODE -eq 0) 'cm list berhasil (hasil C1: lapor manual)'

Step 'C2: satu layanan. Ketik MASTER UJI. Amati: hanya entri berlayanan github (huruf besar/kecil diabaikan).'
& $exe --vault $vault list --service GITHUB
Report ($LASTEXITCODE -eq 0) 'cm list --service berhasil (hasil C2: lapor manual)'

Step 'C3: tambah entri. Ketik MASTER UJI.'
& $exe --vault $vault add cli-one --service GitHub --generate
Report ($LASTEXITCODE -eq 0) 'cm add --service berhasil'

Step 'C4: tampilkan. Ketik MASTER UJI. Amati: baris "Service  : GitHub".'
& $exe --vault $vault show cli-one
Report ($LASTEXITCODE -eq 0) 'cm show berhasil (hasil C4: lapor manual)'

Step 'C5: hapus layanan (bentuk --service=, karena PowerShell membuang argumen kosong). Ketik MASTER UJI.'
& $exe --vault $vault edit cli-one '--service='
Report ($LASTEXITCODE -eq 0) 'cm edit --service= berhasil'

Step 'C5b: daftar layanan GitHub. Ketik MASTER UJI. Amati: hanya personal dan work (cli-one sudah tanpa layanan), 2 entries.'
& $exe --vault $vault list --service GitHub
Report ($LASTEXITCODE -eq 0) 'cm list --service setelah penghapusan berhasil (hasil C5b: lapor manual)'

Step 'C6: layanan yang terlalu panjang ditolak. Ketik MASTER UJI. Amati: pesan "service is too long".'
$tooLong = 'x' * 101
& $exe --vault $vault edit cli-one --service $tooLong
Report ($LASTEXITCODE -ne 0) 'layanan 101 karakter ditolak dengan kode keluar bukan nol'

# A vault saved before services existed must still open, without a SERVICE column.
$fixture = Join-Path (Get-Location).Path 'tests\fixtures\v1-vault.cmv'
$old = Join-Path $dir 'old\vault.cmv'
New-Item -ItemType Directory -Force (Split-Path $old) | Out-Null
Copy-Item $fixture $old
Step 'C7: vault lama (format versi 1, tanpa layanan). Password-nya publik: test-master-12345. Amati: 3 entri tampil, tanpa kolom SERVICE.'
& $exe --vault $old list
Report ($LASTEXITCODE -eq 0) 'vault lama tetap terbuka (hasil C7: lapor manual)'

Remove-Item -Recurse -Force $dir

Write-Record
Write-Host 'Laporkan juga: hasil S1 sampai S8 dan C1 sampai C7 (OK atau apa yang berbeda), terutama S1 (layar buka vault'
Write-Host 'tampil sendirian), S3 (pengelompokan dan ikon), S4 (buka-tutup grup dan pencarian), dan C7 (vault lama).'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP11 selesai bila S1-S8 dan C1-C7 juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum melanjutkan.' -f $script:failed) -ForegroundColor Red
exit 1
