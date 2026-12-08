# CP9 - Checks the application without a terminal: fmt, clippy, tests, creating a vault from the
# page, the instance lock, the closing notice that stops the server, and a manual check of the real
# window (double-click, close, forced kill, clean profile).
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp9.ps1
#
# The script only uses TEST vaults in the TEMP folder (never the real vault). Parts 1 and 2 type
# nothing: the server checks use a fixed test password that belongs to the script. In Part 3 you
# type a test password of your own in the page of the application (never in the script).
# The release build makes the script take a few minutes.
#
# Part 1: automated checks without typing (fmt, clippy, tests, version, release build).
# Part 2: server checks without typing (create vault, lock, closing notice).
# Part 3: the real window, on a copy of dist\USB in TEMP (double-click, typing on the page).

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')
$project = (Get-Location).Path

# The cm.exe processes that run from one exe path (the stick copy used in Part 3).
function Get-AppProcesses {
    param([string]$ExePath)
    return @(Get-Process -Name 'cm' -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $ExePath })
}

# Waits until no cm.exe from $ExePath is left; returns the seconds it took, or -1 on timeout.
function Wait-AppGone {
    param([string]$ExePath, [int]$TimeoutSeconds)
    $stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
    while ($stopwatch.Elapsed.TotalSeconds -lt $TimeoutSeconds) {
        if ((Get-AppProcesses $ExePath).Count -eq 0) { return $stopwatch.Elapsed.TotalSeconds }
        Start-Sleep -Milliseconds 500
    }
    return -1
}

Write-Host 'CP9 - pemeriksaan aplikasi tanpa terminal'
Write-Host '-----------------------------------------'
Write-Host 'Karang SEKARANG satu password uji untuk BAGIAN 3, lalu pakai terus (JANGAN pakai password aslimu):'
Write-Host '  MASTER UJI : misalnya "uji-coba-12345" (minimal 12 karakter)'
Write-Host 'Bagian 1 dan 2 tidak meminta password. Di BAGIAN 3 kamu mengetiknya di halaman aplikasi.'
Write-Host ''
Write-Host '===== BAGIAN 1 - OTOMATIS (tanpa mengetik) =====' -ForegroundColor Cyan

& cargo fmt --check
Report ($LASTEXITCODE -eq 0) 'cargo fmt --check bersih'

& cargo clippy --all-targets --quiet -- -D warnings
Report ($LASTEXITCODE -eq 0) 'cargo clippy --all-targets -D warnings bersih'

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus (tes unit dan tes integrasi)'

$cargoVersion = Get-CargoVersion
Report ([version]$cargoVersion -ge [version]'1.2.0') ('Cargo.toml berversi 1.2.0 atau lebih baru ({0})' -f $cargoVersion)

foreach ($source in 'src\lib.rs', 'src\main.rs') {
    $found = Select-String -Path $source -Pattern '^#!\[forbid\(unsafe_code\)\]' -Quiet
    Report $found ('{0} masih memuat #![forbid(unsafe_code)]' -f $source)
}

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$debugExe = (Resolve-Path '.\target\debug\cm.exe').Path

$dir = Join-Path $env:TEMP 'cm-verify-cp9'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null

# Commands that save must be refused for a missing vault before a lock or a folder is made.
$missing = Join-Path $dir 'missing\vault.cmv'
$run = Capture $debugExe @('--vault', $missing, 'add', 'x', '--generate')
Report (($run.Code -ne 0) -and ($run.Text -match 'vault not found')) 'add pada vault yang belum ada ditolak sebelum prompt'
Report (-not (Test-Path (Join-Path $dir 'missing'))) 'penolakan itu tidak membuat folder atau file kunci'

Step 'Membangun lewat scripts\build.ps1 (beberapa menit)'
& (Join-Path $PSScriptRoot 'build.ps1')
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] build.ps1 gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$usb = Join-Path $project 'dist\USB'

# --- Part 2: server checks without typing ---
Write-Host ''
Write-Host '===== BAGIAN 2 - SERVER (tanpa mengetik) =====' -ForegroundColor Cyan
$apiPassword = 'uji-api-12345'
$apiVault = Join-Path $dir 'api\vault\vault.cmv'
$apiLock = $apiVault + '.lock'

# The vault and even its folder do not exist yet, as on a new stick.
$server = Start-UiServer -Exe $debugExe -Vault $apiVault -Dir $dir
try {
    Report (($server.Port -gt 0) -and ($server.Token.Length -eq 64)) 'server berjalan walau vault belum ada'
    if ($server.Port -gt 0) {
        $port = $server.Port
        $headers = @("Host: 127.0.0.1:$port", "X-CM-Token: $($server.Token)", "Origin: http://127.0.0.1:$port")

        $reply = Send-Request $port 'POST' '/api/status' $headers '{}'
        Report (($reply.Status -eq 200) -and ($reply.Text -match '"exists":false')) '/api/status: vault belum ada'
        Report (Test-Path $apiLock) 'file kunci vault.cmv.lock dibuat selama server berjalan'

        $reply = Send-Request $port 'POST' '/api/create' $headers '{"password":"short"}'
        Report (($reply.Status -eq 400) -and (-not (Test-Path $apiVault))) 'password terlalu pendek ditolak, vault tidak dibuat'

        $reply = Send-Request $port 'POST' '/api/create' $headers ('{"password":"' + $apiPassword + '"}')
        Report ($reply.Status -eq 200) 'vault dibuat dari halaman (termasuk pengukuran Argon2id)'
        Report ($reply.Text -notlike "*$apiPassword*") 'jawaban tidak memuat password'
        Report (Test-Path $apiVault) 'file vault terbentuk (folder dibuat otomatis)'

        $reply = Send-Request $port 'POST' '/api/create' $headers ('{"password":"' + $apiPassword + '"}')
        Report ($reply.Status -eq 409) 'membuat vault kedua kali ditolak (409)'

        $reply = Send-Request $port 'POST' '/api/add' $headers '{"name":"via-api","password":"api-secret-1"}'
        Report ($reply.Status -eq 200) 'vault yang baru dibuat langsung terbuka dan bisa diisi'

        # A second program must be refused while this server runs.
        $run = Capture $debugExe @('--vault', $apiVault, 'ui', '--no-open')
        Report (($run.Code -ne 0) -and ($run.Text -match 'already open')) 'server kedua pada vault yang sama ditolak'
        $run = Capture $debugExe @('--vault', $apiVault, 'add', 'x', '--generate')
        Report (($run.Code -ne 0) -and ($run.Text -match 'already open')) 'cm add ditolak selama server berjalan (sebelum prompt)'

        # Closing notice (CP9.1): only a notice with the right token counts.
        $reply = Send-Request $port 'POST' '/api/closed' @("Host: 127.0.0.1:$port", 'X-CM-Token: wrong') ''
        Report ($reply.Status -eq 401) 'pemberitahuan tutup tanpa token yang benar ditolak (401)'
        $reply = Send-Request $port 'POST' '/api/closed' $headers ''
        Report ($reply.Status -eq 200) 'pemberitahuan tutup dengan token yang benar dijawab (200)'

        Write-Host '   Menunggu server berhenti sendiri setelah pemberitahuan tutup (paling lama 20 detik)...'
        $stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
        $stopped = $server.Process.WaitForExit(20000)
        $seconds = $stopwatch.Elapsed.TotalSeconds
        Report $stopped 'server berhenti sendiri setelah pemberitahuan tutup'
        if ($stopped) {
            Report (($seconds -ge 3) -and ($seconds -le 12)) ('berhenti setelah {0:N0} detik (diharapkan sekitar 5)' -f $seconds)
            Report ($server.Process.ExitCode -eq 0) 'kode keluar 0'
            $serverText = Get-Content $server.OutFile -Raw -ErrorAction SilentlyContinue
            Report ($serverText -match 'window was closed') 'server mencetak alasan berhenti ("The window was closed")'
            Report (-not (Test-Path $apiLock)) 'file kunci dihapus setelah server berhenti'
        }
    }
} finally {
    if (-not $server.Process.HasExited) { Stop-Process -Id $server.Process.Id -Force }
}

# --- Part 3: the real window ---
Write-Host ''
Write-Host '===== BAGIAN 3 - JENDELA ASLI (ketik MASTER UJI di halaman) =====' -ForegroundColor Cyan
$stick = Join-Path $dir 'Test Stick'
Copy-Item -Recurse $usb $stick
$stickExe = Join-Path $stick 'bin\cm.exe'
$stickVault = Join-Path $stick 'vault\vault.cmv'
Write-Host 'Skrip menyalin dist\USB ke flashdisk uji di folder TEMP. Semua langkah klik dua kali memakai berkas ini:'
Write-Host ('  ' + $stickExe)
Write-Host 'Buka File Explorer ke folder bin di atas supaya mudah diklik dua kali.'

Step 'K1: klik dua kali cm.exe. Sebuah jendela hitam boleh berkedip sebentar; setelah itu jendela aplikasi (tanpa tab dan tanpa bilah alamat) harus muncul, dan tidak ada jendela hitam yang tertinggal.'
Read-Host 'Tekan Enter setelah jendela aplikasi muncul' | Out-Null
Report ((Get-AppProcesses $stickExe).Count -ge 1) 'cm.exe berjalan dari flashdisk uji'

Step 'K2: halaman menawarkan membuat vault ("No vault was found..."). Ketik MASTER UJI dua kali, klik Create vault (beberapa detik), lalu Add satu entri bernama "k-test" dengan Generate dan Save.'
Read-Host 'Tekan Enter setelah entri tersimpan' | Out-Null
Report (Test-Path $stickVault) 'vault terbentuk di vault\ pada flashdisk uji'
Report (Test-Path ($stickVault + '.lock')) 'file kunci ada selama aplikasi berjalan'

Step 'K3: klik dua kali cm.exe SEKALI LAGI. Jendela hitam dengan tulisan "Error: the vault is already open..." harus terbaca sekitar 3 detik sebelum menutup sendiri, dan TIDAK ada jendela aplikasi kedua.'
Read-Host 'Tekan Enter setelah itu' | Out-Null
Report ((Get-AppProcesses $stickExe).Count -eq 1) 'hanya satu proses cm.exe berjalan (klik kedua tidak menjalankan server kedua)'

Step 'K4: tutup jendela aplikasi dengan tombol X (JANGAN klik "Lock and quit"). Skrip menunggu proses cm.exe berhenti sendiri (paling lama 40 detik).'
Read-Host 'Tekan Enter setelah jendela ditutup' | Out-Null
$seconds = Wait-AppGone $stickExe 40
Report ($seconds -ge 0) ('proses cm.exe berhenti sendiri setelah jendela ditutup ({0:N0} detik)' -f $seconds)
Report (-not (Test-Path ($stickVault + '.lock'))) 'file kunci dihapus setelah berhenti'

Step 'K5: klik dua kali cm.exe lagi. Kali ini halaman meminta membuka vault: ketik MASTER UJI; entri "k-test" harus ada. Setelah itu skrip mematikan paksa cm.exe (seperti End task di Task Manager); jendela lama yang tertinggal hanya menampilkan "Cannot reach the server" dan boleh ditutup dengan X.'
Read-Host 'Tekan Enter setelah entri terlihat' | Out-Null
Get-AppProcesses $stickExe | Stop-Process -Force
Start-Sleep -Seconds 1
$server = Start-UiServer -Exe $stickExe -Vault $stickVault -Dir $dir
try {
    Report ($server.Port -gt 0) 'setelah dimatikan paksa, vault langsung bisa dipakai lagi (kunci dilepas Windows)'
} finally {
    if (-not $server.Process.HasExited) { Stop-Process -Id $server.Process.Id -Force }
}

Get-AppProcesses $stickExe | Stop-Process -Force -ErrorAction SilentlyContinue
Write-Host ''
Write-Host ' K6 (manual): jendela yang diminimalkan lama. Skrip menjalankan aplikasi dengan batas tidak aktif 15 menit,'
Write-Host '     supaya kunci otomatis 5 menit tidak ikut berperan. Di jendela: ketik MASTER UJI, buka entri "k-test",'
Write-Host '     lalu MINIMALKAN jendela selama 6 menit atau lebih, pulihkan, dan klik entri itu lagi.'
Write-Host '     - Jendela masih bekerja dan terminal ini TIDAK menampilkan "The window was closed": OK.'
Write-Host '     - Terminal ini menampilkan "The window was closed" sebelum kamu menutup jendela, atau muncul'
Write-Host '       "Cannot reach the server": laporkan. CP9.1 sudah menghapus heartbeat; langkah ini diulang di verify-cp9-1.'
Write-Host '     Setelah selesai, tutup jendela dengan tombol X.'
Read-Host 'Tekan Enter untuk memulai K6' | Out-Null
& $stickExe --vault $stickVault ui --idle-minutes 15
Report ($LASTEXITCODE -eq 0) 'server K6 berhenti dengan normal (kode keluar 0; hasil minimalkan: lapor manual)'

Step 'K7: opsi --clean-profile. Jendela aplikasi terbuka dengan profil browser kosong (tidak ada ekstensi atau login browsermu). Bila Edge menampilkan ajakan masuk atau sinkronisasi ("Got it" / "Customize"), laporkan. Tutup dengan X; skrip memeriksa folder profil sementara.'
Get-AppProcesses $stickExe | Stop-Process -Force -ErrorAction SilentlyContinue
$before = @(Get-ChildItem $env:TEMP -Filter 'cm-profile-*' -ErrorAction SilentlyContinue).Count
& $stickExe --vault $stickVault ui --clean-profile
Report ($LASTEXITCODE -eq 0) 'server --clean-profile berhenti dengan normal (kode keluar 0)'
$after = @(Get-ChildItem $env:TEMP -Filter 'cm-profile-*' -ErrorAction SilentlyContinue).Count
Report ($after -le $before) 'folder profil sementara dihapus setelah selesai'

Get-AppProcesses $stickExe | Stop-Process -Force -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force $dir

Write-Record
Write-Host 'Laporkan juga: hasil K1 sampai K7 (terutama K6: apakah jendela yang diminimalkan 6 menit masih bekerja, dan K7: apakah ajakan masuk Edge muncul),'
Write-Host 'apakah jendela hitam sempat terlihat saat klik dua kali (K1), dan peringatan antivirus bila ada.'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP9 selesai bila K1-K7 juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum melanjutkan.' -f $script:failed) -ForegroundColor Red
exit 1
