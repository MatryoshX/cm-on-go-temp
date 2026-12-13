# CP14 - Checks the CI base and the display name: check.ps1, the files this CP adds, the icon and
# CSP served by the real server, and the real window (title, icon, logo) in Brave.
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp14.ps1
#
# The script only uses TEST vaults in the TEMP folder (never the real vault). Passwords are typed
# on the page and are never read by the script.
#
# Part 1: scripts\check.ps1 and the files this CP adds (no typing).
# Part 2: server checks without typing (/favicon.svg, the page title, the CSP header).
# Part 3: the real window, first with your browser profile, then with --clean-profile.
#
# What happens on GitHub (the CI result, the tags, the repository settings) cannot be checked
# from here; APPLY.md lists those steps (S1-S2, G1-G5, and the optional A1).

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

Write-Host 'CP14 - pemeriksaan dasar CI, nama tampilan, dan jendela Brave'
Write-Host '--------------------------------------------------------------'
Write-Host 'Siapkan SEKARANG: satu password uji karanganmu (JANGAN pakai password aslimu):'
Write-Host '  MASTER UJI : misalnya "uji-coba-12345" (minimal 12 karakter), diketik di halaman pada bagian 3.'
Write-Host 'Bagian 1 dan 2 tidak meminta password.'
Write-Host ''
Write-Host '===== BAGIAN 1 - OTOMATIS (tanpa mengetik) =====' -ForegroundColor Cyan

& .\scripts\check.ps1
Report ($LASTEXITCODE -eq 0) 'scripts\check.ps1 lulus (format, lint, tes, versi, pohon bersih)'

$cargoVersion = Get-CargoVersion
Report ([version]$cargoVersion -ge [version]'2.0.1') ('Cargo.toml berversi 2.0.1 atau lebih baru ({0})' -f $cargoVersion)

foreach ($file in @('LICENSE', 'SECURITY.md', 'rust-toolchain.toml', '.github\workflows\ci.yml', 'src\web\assets\favicon.svg')) {
    Report (Test-Path $file) ('{0} ada' -f $file)
}
Report ((Get-Content 'LICENSE' -Raw) -match 'MIT License') 'LICENSE berisi teks lisensi MIT'
$workflow = Get-Content '.github\workflows\ci.yml' -Raw
Report (($workflow -match 'scripts/check\.ps1') -and ($workflow -match 'contents: read')) 'ci.yml memanggil scripts/check.ps1 dengan izin hanya-baca'

& cargo build --locked --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\debug\cm.exe').Path

$dir = Join-Path $env:TEMP 'cm-verify-cp14'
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

        $reply = Send-Request $port 'GET' '/favicon.svg' $host127
        Report (($reply.Status -eq 200) -and ($reply.Text -match '(?i)Content-Type: image/svg\+xml') -and ($reply.Text -match '<svg ')) '/favicon.svg dilayani sebagai image/svg+xml'
        Report ($reply.Text -match "img-src 'self'") 'CSP memuat img-src ''self'''

        $reply = Send-Request $port 'GET' '/' $host127
        Report ($reply.Text -match '<title>Credential Manager</title>') 'judul halaman: Credential Manager'
        Report ($reply.Text -match '<link rel="icon" type="image/svg\+xml" href="/favicon\.svg">') 'halaman menautkan /favicon.svg sebagai ikon'

        $reply = Send-Request $port 'GET' '/favicon.svg' @('Host: evil.example')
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
Write-Host '===== BAGIAN 3 - JENDELA ASLI, BRAVE (ketik MASTER UJI di halaman) =====' -ForegroundColor Cyan
$windowVault = Join-Path $dir 'window\vault.cmv'
New-Item -ItemType Directory -Force (Split-Path $windowVault) | Out-Null
Write-Host 'Jendela pertama memakai profil browsermu. Vault uji belum ada, jadi jendela menawarkan membuatnya.'
Write-Host ' T1. Jendela terbuka sebagai jendela BRAVE (bukan Edge), tanpa tab dan bilah alamat. Judul jendela: "Credential Manager".'
Write-Host ' T2. Ikon di taskbar (dan di pojok jendela) adalah gembok putih di kotak hijau-teal, bukan globe.'
Write-Host ' T3. Layar buka vault: logo gembok di samping tulisan "Credential Manager". Buat vault uji (MASTER UJI dua kali, Create vault).'
Write-Host ' T4. Sidebar: logo dan "Credential Manager" terbaca penuh, tidak terpotong. Coba tema Light, Dark, dan System: logo tetap jelas.'
Write-Host ' T5. Persempit jendela sampai sidebar berubah menjadi baris di atas: logo dan nama tetap rapi.'
Write-Host '     Lalu klik "Lock and quit".'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server dan membuka jendela' | Out-Null
& $exe --vault $windowVault ui --idle-minutes 15
Report ($LASTEXITCODE -eq 0) 'server berhenti dengan normal (kode keluar 0; hasil T1 sampai T5: lapor manual)'

Write-Host ''
Write-Host 'Jendela kedua memakai profil sementara yang kosong (--clean-profile), dengan vault uji yang sama.'
Write-Host ' T6. Jendela terbuka di Brave tanpa halaman sambutan, ajakan masuk, atau ajakan sinkronisasi, dan tanpa ekstensimu.'
Write-Host '     Brave boleh menampilkan SEKALI pemberitahuan analitik di bagian atas (dari Brave, bukan dari cm): klik "Got it" atau "Disable".'
Write-Host '     Judul dan ikon taskbar sama seperti T1 dan T2. Buka vault uji (MASTER UJI), lalu TUTUP JENDELA DENGAN TOMBOL X.'
Write-Host '     Jangan klik "Lock and quit" di langkah ini: tombol itu menghentikan program selagi jendela masih terbuka,'
Write-Host '     sehingga folder profil sementara tertinggal. Setelah X, program berhenti sendiri sekitar 5 detik kemudian.'
Write-Host ''
$profilesBefore = @(Get-ChildItem $env:TEMP -Filter 'cm-profile-*' -Directory -ErrorAction SilentlyContinue).Count
Read-Host 'Tekan Enter untuk membuka jendela dengan profil bersih' | Out-Null
& $exe --vault $windowVault ui --clean-profile --idle-minutes 15
Report ($LASTEXITCODE -eq 0) 'server berhenti dengan normal (kode keluar 0; hasil T6: lapor manual)'
# The browser may need a moment to let go of its files; wait up to 15 seconds.
$profilesAfter = $profilesBefore + 1
for ($i = 0; $i -lt 15; $i++) {
    $profilesAfter = @(Get-ChildItem $env:TEMP -Filter 'cm-profile-*' -Directory -ErrorAction SilentlyContinue).Count
    if ($profilesAfter -le $profilesBefore) { break }
    Start-Sleep -Seconds 1
}
Report ($profilesAfter -le $profilesBefore) 'folder profil sementara dihapus setelah jendela ditutup dengan X'
if ($profilesAfter -gt $profilesBefore) {
    Write-Host 'Folder profil yang tertinggal (aman dihapus setelah Brave tertutup):'
    Get-ChildItem $env:TEMP -Filter 'cm-profile-*' -Directory | ForEach-Object { Write-Host ('  ' + $_.FullName) }
}

Remove-Item -Recurse -Force $dir

Write-Record
Write-Host 'Beri tahu juga: hasil T1 sampai T6 (OK atau apa yang berbeda), terutama T2 (ikon taskbar di Brave) dan T6.'
Write-Host 'Setelah commit dan push: langkah S1-S2 dan G1-G5 di APPLY.md (pengaturan repo, CI, tag); A1 (cargo audit) opsional.'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP14 selesai bila T1-T6, S1-S2, dan G1-G5 juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum melanjutkan.' -f $script:failed) -ForegroundColor Red
exit 1
