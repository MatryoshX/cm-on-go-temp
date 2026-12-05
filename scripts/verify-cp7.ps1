# CP7 - Checks the 1.0.0 release: fmt, clippy, tests (including integration tests), the release
# build, a recovery drill on a TEST vault, and a web server check (tab closed without "Lock and
# quit").
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp7.ps1
#
# The script creates a TEST vault in the TEMP folder (never the real vault). Passwords are typed
# at cm's hidden prompt (9 times in the terminal; every step says so) or on the web page (twice)
# and are never read by the script. Steps that need typing call cm.exe directly, so prompts and
# error messages show as they are; the result is judged from the exit code ($LASTEXITCODE) and
# from file contents. Every result is printed again in the summary at the end. The release build
# makes the script take a few minutes.
#
# Part 1: automated checks without typing (fmt, clippy, tests, version, guides, release build).
# Part 2: recovery drill (the test vault is truncated, then restored from .bak and from a copy).
# Part 3: web server: manual check of Unicode and a 256-character password, then the auto-lock
#         after a tab is closed without "Lock and quit" (the W8 variation).

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')
$project = (Get-Location).Path

Write-Host 'CP7 - pemeriksaan rilis'
Write-Host '-----------------------'
Write-Host 'Karang SEKARANG satu password uji, lalu pakai terus (JANGAN pakai password aslimu):'
Write-Host '  MASTER UJI : misalnya "uji-coba-12345" (minimal 12 karakter)'
Write-Host 'Skrip membuat vault UJI di folder TEMP. Di terminal kamu mengetiknya 9 kali, di browser 2 kali.'
Write-Host ''
Write-Host '===== BAGIAN 1 - OTOMATIS (tanpa mengetik) =====' -ForegroundColor Cyan

& cargo fmt --check
Report ($LASTEXITCODE -eq 0) 'cargo fmt --check bersih'

& cargo clippy --all-targets --quiet -- -D warnings
Report ($LASTEXITCODE -eq 0) 'cargo clippy --all-targets -D warnings bersih'

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus (tes unit dan tes integrasi di tests\)'

$cargoVersion = Get-CargoVersion
Report ([version]$cargoVersion -ge [version]'1.0.0') ('Cargo.toml berversi 1.0.0 atau lebih baru ({0})' -f $cargoVersion)

foreach ($guide in 'PANDUAN-HARIAN.md', 'BACKUP-PEMULIHAN.md', 'FLASHDISK-HILANG.md') {
    Report (Test-Path (Join-Path 'docs' $guide)) ('docs\{0} ada' -f $guide)
}

Step 'Membangun lewat scripts\build.ps1 (beberapa menit)'
& (Join-Path $PSScriptRoot 'build.ps1')
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] build.ps1 gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$usb = Join-Path $project 'dist\USB'
$exe = Join-Path $usb 'bin\cm.exe'
$reportedVersion = "$(& $exe --version)".Trim()
Report ($reportedVersion -eq "cm $cargoVersion") ('cm.exe release melaporkan "{0}"' -f $reportedVersion)
$recorded = (Get-Content (Join-Path $usb 'SHA256.txt') -TotalCount 1).Split(' ')[0]
$actual = (Get-FileHash -Algorithm SHA256 -Path $exe).Hash
Report ($recorded -eq $actual) 'checksum di SHA256.txt cocok dengan cm.exe'

# --- Part 2: recovery drill ---
Write-Host ''
Write-Host '===== BAGIAN 2 - LATIHAN PEMULIHAN (vault uji; ketik MASTER UJI) =====' -ForegroundColor Cyan

$dir = Join-Path $env:TEMP 'cm-verify-cp7'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null
$vault = Join-Path $dir 'vault.cmv'
$bak = $vault + '.bak'
$tmp = $vault + '.tmp'
$backupCopy = Join-Path $dir 'backup-copy.cmv'

Step 'LANGKAH 1: buat vault uji. Ketik MASTER UJI, lalu ketik lagi yang sama.'
& $exe --vault $vault init --target-ms 300
Report (($LASTEXITCODE -eq 0) -and (Test-Path $vault)) 'init membuat vault uji'

Step 'LANGKAH 2: tambah "sample-one" dengan password acak. Ketik MASTER UJI.'
& $exe --vault $vault add sample-one --username budi --generate
Report ($LASTEXITCODE -eq 0) 'add sample-one berhasil'

Step 'LANGKAH 3: tambah "sample-two". Ketik MASTER UJI.'
& $exe --vault $vault add sample-two --username sari --generate
Report ($LASTEXITCODE -eq 0) 'add sample-two berhasil'
Report (Test-Path $bak) 'file cadangan .bak ada'

Copy-Item $vault $backupCopy
Write-Host '   (Skrip menyalin vault.cmv sebagai "salinan backup": isinya sample-one dan sample-two.)'

Step 'LANGKAH 4: vault dipotong setengah oleh skrip. Ketik MASTER UJI (BENAR); harus ditolak.'
$bytes = [System.IO.File]::ReadAllBytes($vault)
$half = New-Object byte[] ([int]($bytes.Length / 2))
[Array]::Copy($bytes, $half, $half.Length)
[System.IO.File]::WriteAllBytes($vault, $half)
& $exe --vault $vault check
Report ($LASTEXITCODE -ne 0) 'vault terpotong ditolak walau password benar'

Step 'LANGKAH 5: pulihkan dari .bak. Ketik MASTER UJI untuk "show sample-one" (harus berhasil).'
Copy-Item $bak $vault -Force
& $exe --vault $vault show sample-one
Report ($LASTEXITCODE -eq 0) 'setelah dipulihkan dari .bak, sample-one ada'

Step 'LANGKAH 6: ketik MASTER UJI untuk "show sample-two" (harus GAGAL: .bak satu penyimpanan lebih lama).'
& $exe --vault $vault show sample-two
Report ($LASTEXITCODE -ne 0) 'sample-two (perubahan terakhir) tidak ada di .bak, sesuai panduan'

Step 'LANGKAH 7: pulihkan dari salinan backup. Ketik MASTER UJI untuk "show sample-two" (harus berhasil).'
Copy-Item $backupCopy $vault -Force
& $exe --vault $vault show sample-two
Report ($LASTEXITCODE -eq 0) 'setelah dipulihkan dari salinan backup, sample-two ada'

Step 'LANGKAH 8: sisa penulisan terputus (vault.cmv.tmp) tidak boleh mengganggu. Ketik MASTER UJI.'
Set-Content -Path $tmp -Value 'interrupted write leftover' -Encoding ASCII
& $exe --vault $vault add sample-three --generate
Report ($LASTEXITCODE -eq 0) 'add berhasil walau ada sisa .tmp'
Report (-not (Test-Path $tmp)) 'sisa .tmp hilang setelah penyimpanan berikutnya'

# --- Part 3: web server ---
Write-Host ''
Write-Host '===== BAGIAN 3 - SERVER WEB (browser; ketik MASTER UJI di halaman) =====' -ForegroundColor Cyan
Write-Host 'Putaran 1 (auto-lock 10 menit). Di browser, ketik MASTER UJI, lalu:'
Write-Host ' U1. Klik Add dan beri nama yang memuat huruf non-Latin dan huruf beraksen (misalnya salin'
Write-Host '     beberapa huruf kanji dan huruf e beraksen dari halaman web mana pun), password bebas. Save,'
Write-Host '     cari nama itu di kolom cari, buka detailnya: nama harus tampil utuh. Klik Edit, ubah Username'
Write-Host '     menjadi teks beraksen, Save, buka lagi: tetap utuh.'
Write-Host ' U2. Buka Generator, Kind: Password, Length: 256, Generate, klik Copy (clipboard dibersihkan 60 detik).'
Write-Host '     Klik Add, nama "long", tempel (Ctrl+V) di kolom Password, Save. Buka detailnya, klik Show:'
Write-Host '     password sepanjang 256 karakter tampil dan tidak error. Lalu klik "Lock and quit".'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server (putaran 1) dan membuka browser' | Out-Null
& $exe --vault $vault ui --idle-minutes 10 --clear-seconds 60
Report ($LASTEXITCODE -eq 0) 'server putaran 1 berhenti dengan normal (kode keluar 0; hasil U1 dan U2: lapor manual)'
cmd /c "echo off | clip"

Write-Host ''
Write-Host 'Putaran 2 (auto-lock 1 menit) - variasi W8:'
Write-Host ' W8. Ketik MASTER UJI di halaman, buka satu entri, lalu TUTUP TAB (jangan klik "Lock and quit").'
Write-Host '     Lalu tunggu; jangan menyentuh halaman lain milik cm. Dalam sekitar 1 menit terminal ini harus'
Write-Host '     menampilkan "No activity: vault locked and server stopped." dan kembali ke skrip.'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server (putaran 2) dan membuka browser' | Out-Null
$stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
& $exe --vault $vault ui --idle-minutes 1
$exitCode = $LASTEXITCODE
$stopwatch.Stop()
Report ($exitCode -eq 0) ('server putaran 2 berhenti sendiri (kode keluar 0) setelah {0:N0} detik sejak dijalankan' -f $stopwatch.Elapsed.TotalSeconds)

Remove-Item -Recurse -Force $dir

Write-Record
Write-Host 'Catat SHA-256 cm.exe (dicetak build.ps1 di atas) di tempat TERPISAH dari flashdisk.'
Write-Host 'Laporkan juga: hasil U1 dan U2, waktu server putaran 2 berhenti, serta uji manual flashdisk'
Write-Host 'di drive lain, latihan backup-restore, dan komputer lain (bila ada).'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP7 selesai bila U1, U2, dan butir manual juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum merilis.' -f $script:failed) -ForegroundColor Red
exit 1
