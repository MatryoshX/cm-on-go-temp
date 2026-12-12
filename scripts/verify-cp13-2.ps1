# CP13.2 - Checks installing cm to a drive: fmt, clippy, tests, version, the `install` command,
# the server's /api/install call, and the real window, also running the installed copy.
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp13-2.ps1
#
# The script only uses TEST vaults in the TEMP folder (never the real vault). Passwords are typed
# on the page and are never read by the script. It never starts the installed program without
# --vault: a program in a subfolder looks for its vault in the folder above it (location.rs),
# which on a flash drive could be the real one.
#
# Part 1: automated checks without typing (fmt, clippy, tests, version, rejections).
# Part 2: the install command on a drive you name (no typing).
# Part 3: server checks without typing (/api/install).
# Part 4: the real window (the Install page, then running the installed copy).

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

Write-Host 'CP13.2 - pemeriksaan pemasangan ke flashdisk'
Write-Host '--------------------------------------------'
Write-Host 'Siapkan SEKARANG: flashdisk terpasang, dan satu password uji karanganmu (JANGAN pakai password aslimu):'
Write-Host '  MASTER UJI : misalnya "uji-coba-12345" (minimal 12 karakter), diketik di halaman pada bagian 4.'
Write-Host 'Bagian 1 sampai 3 tidak meminta password. Skrip akan menanyakan tujuan pemasangan (bagian 2).'
Write-Host ''
Write-Host '===== BAGIAN 1 - OTOMATIS (tanpa mengetik) =====' -ForegroundColor Cyan

& cargo fmt --check
Report ($LASTEXITCODE -eq 0) 'cargo fmt --check bersih'

& cargo clippy --all-targets --quiet -- -D warnings
Report ($LASTEXITCODE -eq 0) 'cargo clippy --all-targets -D warnings bersih'

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus (tes unit dan tes integrasi, termasuk modul install)'

$cargoVersion = Get-CargoVersion
Report ([version]$cargoVersion -ge [version]'2.0.0') ('Cargo.toml berversi 2.0.0 atau lebih baru ({0})' -f $cargoVersion)

Write-Host 'Membangun versi release (build pertama butuh beberapa menit; ukurannya kecil, jadi cepat disalin ke flashdisk)...'
& cargo build --release --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build --release gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\release\cm.exe').Path

$run = Capture $exe @('--help')
Report (($run.Code -eq 0) -and ($run.Text -match '\binstall\b')) 'cm --help menyebut perintah install'

$systemDrive = $env:SystemDrive
$run = Capture $exe @('install', ($systemDrive + '\'), '--yes')
Report (($run.Code -ne 0) -and ($run.Text -match 'holds Windows')) ('install ke drive Windows ({0}) ditolak' -f $systemDrive)
$run = Capture $exe @('install', (Join-Path $env:TEMP 'cm-verify-cp13-2-never'), '--yes')
Report (($run.Code -ne 0) -and (-not (Test-Path (Join-Path $env:TEMP 'cm-verify-cp13-2-never')))) 'install ke folder di drive Windows (TEMP) ditolak tanpa membuat apa pun'

$dir = Join-Path $env:TEMP 'cm-verify-cp13-2'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null

# --- Part 2: the install command ---
Write-Host ''
Write-Host '===== BAGIAN 2 - PERINTAH install (tanpa mengetik password) =====' -ForegroundColor Cyan
Write-Host 'Ketik tujuan pemasangan uji: folder di flashdisk, BUKAN akar drive, misalnya D:\cm-install-test'
Write-Host '(folder dibuat otomatis oleh skrip bila belum ada; isinya cm.exe dan README.txt, dihapus lagi di akhir)'
$typed = (Read-Host 'Tujuan').Trim().Trim('"')
$target = ''
if ($typed -ne '') {
    $root = [System.IO.Path]::GetPathRoot($typed)
    if ($root -and $root.StartsWith($systemDrive, [System.StringComparison]::OrdinalIgnoreCase)) {
        Write-Host ('[GAGAL] {0} ada di drive Windows. Ulangi skrip dengan folder di flashdisk.' -f $typed) -ForegroundColor Red
        exit 1
    }
    if ($typed.TrimEnd('\').Length -le 2) {
        Write-Host '[GAGAL] Itu akar drive. Pakai sebuah folder khusus uji, misalnya D:\cm-install-test.' -ForegroundColor Red
        exit 1
    }
    if ((Test-Path (Join-Path $typed 'cm.exe')) -or (Test-Path (Join-Path $typed 'README.txt'))) {
        Write-Host '[GAGAL] Folder itu sudah berisi cm.exe atau README.txt; skrip menghapusnya di akhir. Pakai folder lain.' -ForegroundColor Red
        exit 1
    }
    New-Item -ItemType Directory -Force $typed | Out-Null
    $target = (Resolve-Path $typed).Path
}
if ($target -eq '') {
    Write-Host '[GAGAL] Tidak ada tujuan; bagian 2 sampai 4 butuh flashdisk. Ulangi skrip.' -ForegroundColor Red
    exit 1
}
$installed = Join-Path $target 'cm.exe'
$readme = Join-Path $target 'README.txt'

# The vault this copy would use: beside the folder it lives in (location.rs). It must stay as it is.
$programDir = Split-Path $installed -Parent
$vaultParent = Split-Path $programDir -Parent
if (-not $vaultParent) { $vaultParent = $programDir }
$vaultFile = Join-Path $vaultParent 'vault\vault.cmv'
$vaultExisted = Test-Path $vaultFile
$vaultHash = ''
if ($vaultExisted) { $vaultHash = (Get-FileHash -Algorithm SHA256 -Path $vaultFile).Hash }

$run = Capture $exe @('install', $target, '--yes')
Report (($run.Code -eq 0) -and ($run.Text -match 'Installed and checked')) 'install berhasil dan melaporkan "Installed and checked"'
Report ((Test-Path $installed) -and ((Get-FileHash -Algorithm SHA256 -Path $installed).Hash -eq (Get-FileHash -Algorithm SHA256 -Path $exe).Hash)) 'cm.exe di flashdisk identik dengan program yang memasangnya (SHA-256)'
Report ((Test-Path $readme) -and ((Get-Content $readme -Raw) -match 'SmartScreen') -and ((Get-Content $readme -Raw) -match 'Get-FileHash')) 'README.txt ada dan memuat catatan SmartScreen dan cara mencocokkan checksum'
Report ($null -eq (Get-ChildItem $target -Filter '*.tmp' -ErrorAction SilentlyContinue)) 'tidak ada berkas sementara (*.tmp) tertinggal'
$expectedVault = $vaultFile
Report ($run.Text.IndexOf($expectedVault, [System.StringComparison]::OrdinalIgnoreCase) -ge 0) ('laporan menyebut vault yang akan dipakai: {0}' -f $expectedVault)

$version = Capture $installed @('--version')
$expected = Capture $exe @('--version')
Report (($version.Code -eq 0) -and ($version.Text -eq $expected.Text)) ('cm.exe di flashdisk bisa dijalankan dan melaporkan versi yang sama ({0})' -f $version.Text)

$run = Capture $exe @('install', $target, '--yes')
Report (($run.Code -eq 0) -and ($run.Text -match 'older copy was replaced')) 'pemasangan kedua menggantikan salinan lama'

$vaultAfter = Test-Path $vaultFile
$sameVault = ($vaultAfter -eq $vaultExisted)
if ($vaultExisted -and $vaultAfter) { $sameVault = ((Get-FileHash -Algorithm SHA256 -Path $vaultFile).Hash -eq $vaultHash) }
Report $sameVault 'vault di lokasi itu tidak berubah (tidak dibuat, tidak diubah)'

$run = Capture $exe @('install', (Join-Path $target 'no-such-folder'), '--yes')
Report (($run.Code -ne 0) -and ($run.Text -match 'does not exist')) 'folder yang tidak ada ditolak'

# --- Part 3: server checks without typing ---
Write-Host ''
Write-Host '===== BAGIAN 3 - SERVER (tanpa mengetik) =====' -ForegroundColor Cyan
$apiVault = Join-Path $dir 'api\vault.cmv'
New-Item -ItemType Directory -Force (Split-Path $apiVault) | Out-Null
$apiPassword = 'api-master-12345'
$jsonTarget = $target.Replace('\', '\\')

$server = Start-UiServer -Exe $exe -Vault $apiVault -Dir $dir
try {
    Report (($server.Port -gt 0) -and ($server.Token.Length -eq 64)) 'server berjalan'
    if ($server.Port -gt 0) {
        $port = $server.Port
        $headers = @("Host: 127.0.0.1:$port", "X-CM-Token: $($server.Token)", "Origin: http://127.0.0.1:$port", 'Content-Type: application/json')
        $body = '{"target":"' + $jsonTarget + '"}'

        $reply = Send-Request $port 'POST' '/api/create' $headers ('{"password":"' + $apiPassword + '"}')
        Report ($reply.Status -eq 200) 'vault uji dibuat lewat API'
        $reply = Send-Request $port 'POST' '/api/install' @("Host: 127.0.0.1:$port", "Origin: http://127.0.0.1:$port", 'Content-Type: application/json') $body
        Report ($reply.Status -eq 401) 'install tanpa token ditolak'
        $reply = Send-Request $port 'POST' '/api/install' $headers '{"target":"Z:\\folder-fiktif"}'
        Report (($reply.Status -eq 400) -and ($reply.Text -match 'does not exist')) 'install ke drive/folder yang tidak ada ditolak (400)'
        $reply = Send-Request $port 'POST' '/api/install' $headers ('{"target":"' + $systemDrive + '\\"}')
        Report (($reply.Status -eq 400) -and ($reply.Text -match 'holds Windows')) 'install ke drive Windows ditolak (400)'
        $reply = Send-Request $port 'POST' '/api/install' $headers $body
        Report (($reply.Status -eq 200) -and ($reply.Text -match '"replaced":true') -and ($reply.Text -match '"program"')) 'install lewat API berhasil dan menggantikan salinan yang ada'
        Report ((Get-FileHash -Algorithm SHA256 -Path $installed).Hash -eq (Get-FileHash -Algorithm SHA256 -Path $exe).Hash) 'cm.exe di flashdisk tetap identik setelah pemasangan lewat API'

        $reply = Send-Request $port 'POST' '/api/quit' $headers '{}'
        Report ($reply.Status -eq 200) 'quit dijawab (200)'
        Report ($server.Process.WaitForExit(10000) -and ($server.Process.ExitCode -eq 0)) 'server berhenti dengan kode keluar 0'
    }
} finally {
    if (-not $server.Process.HasExited) { Stop-Process -Id $server.Process.Id -Force }
}

# --- Part 4: the real window ---
Write-Host ''
Write-Host '===== BAGIAN 4 - JENDELA ASLI (ketik MASTER UJI di halaman) =====' -ForegroundColor Cyan
Remove-Item $installed, $readme -Force
$windowVault = Join-Path $dir 'window\vault.cmv'
New-Item -ItemType Directory -Force (Split-Path $windowVault) | Out-Null
Write-Host ('Tujuan uji: {0} (cm.exe dan README.txt dihapus dulu, jadi kosong)' -f $target)
Write-Host 'Jendela menawarkan membuat vault: ketik MASTER UJI dua kali, Create vault.'
Write-Host ' I1. Sidebar punya tombol "Install to a drive". Klik, halaman menjelaskan bahwa vault tidak ikut disalin.'
Write-Host (' I2. Di kolom, ketik {0} lalu klik "Install...". Dialog bertanya. Klik Cancel: tidak ada pesan hasil.' -f $target)
Write-Host ' I3. Klik "Install..." lagi, lalu "Install" di dialog. Muncul baris hasil: "Installed and checked: ...cm.exe (... KB)",'
Write-Host '     lalu baris yang menyebut vault yang dipakai salinan itu, dan (bila ada) catatan folder bin.'
Write-Host ' I4. Ketik huruf drive Windows (misalnya C:) lalu Install... dan Install. Harus muncul pesan merah "that drive holds Windows".'
Write-Host ' I5. Ketik folder yang tidak ada (misalnya Z:\ngawur). Harus muncul pesan merah "does not exist or is not ready".'
Write-Host ' I6. Pindah ke halaman lain lalu kembali ke "Install to a drive": kolom dan hasil sudah kosong. Klik "Lock and quit".'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server dan membuka jendela' | Out-Null
& $exe --vault $windowVault ui --idle-minutes 15
Report ($LASTEXITCODE -eq 0) 'server berhenti dengan normal (kode keluar 0; hasil I1 sampai I6: lapor manual)'
Report ((Test-Path $installed) -and ((Get-FileHash -Algorithm SHA256 -Path $installed).Hash -eq (Get-FileHash -Algorithm SHA256 -Path $exe).Hash) -and (Test-Path $readme)) 'hasil pemasangan lewat jendela: cm.exe identik dan README.txt ada'

Write-Host ''
Write-Host 'Terakhir: jalankan salinan di flashdisk itu sendiri (dengan vault uji, BUKAN vault di flashdisk).'
Write-Host ' I7. Jendela terbuka dari cm.exe di flashdisk. Buat vault uji (MASTER UJI dua kali), pastikan aplikasi bekerja,'
Write-Host '     lalu klik "Lock and quit". Windows boleh menampilkan peringatan SmartScreen: itu normal untuk program'
Write-Host '     yang tidak ditandatangani; klik "More info" lalu "Run anyway". Beri tahu bila antivirus memblokir.'
Write-Host ''
Read-Host 'Tekan Enter untuk menjalankan salinan di flashdisk' | Out-Null
$runVault = Join-Path $dir 'from-usb\vault.cmv'
New-Item -ItemType Directory -Force (Split-Path $runVault) | Out-Null
& $installed --vault $runVault ui --idle-minutes 15
Report (($LASTEXITCODE -eq 0) -and (Test-Path $runVault)) 'salinan di flashdisk berjalan dan membuat vault uji (hasil I7: lapor manual)'

# Remove only what this script put there (the folder itself stays).
Remove-Item $installed, $readme -Force -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force $dir

Write-Record
Write-Host 'Beri tahu juga: hasil I1 sampai I7 (OK atau apa yang berbeda), terutama I3 (baris hasil), I4 dan I5'
Write-Host '(pesan merah), dan I7 (salinan di flashdisk berjalan, ada tidaknya peringatan antivirus atau SmartScreen).'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP13.2 selesai bila I1-I7 juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum melanjutkan.' -f $script:failed) -ForegroundColor Red
exit 1
