# CP9.1 - Checks that the window is detected as closed without a heartbeat: fmt, clippy, tests,
# version, server checks without typing (closing notice, reload grace period, idle limit), then
# a manual check of the real window (reload, minimized 6 minutes, closing with X, browser killed).
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp9-1.ps1
#
# The script only uses TEST vaults in the TEMP folder (never the real vault). Parts 1 and 2 type
# nothing. In Part 3 you type a test password of your own in the page of the application (never
# in the script). The release build and the waiting make the script take about 20 minutes.
#
# Part 1: automated checks without typing (fmt, clippy, tests, version, default idle limit).
# Part 2: server checks without typing (closing notice, reload, idle limit).
# Part 3: the real window, on a copy of dist\USB in TEMP (typing on the page).

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')
$project = (Get-Location).Path

# The cm.exe processes that run from one exe path (the stick copy used in Part 3).
function Get-AppProcesses {
    param([string]$ExePath)
    return @(Get-Process -Name 'cm' -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $ExePath })
}

# The three headers every authorized API call carries.
function Get-ApiHeaders {
    param($Server)
    $port = $Server.Port
    return @("Host: 127.0.0.1:$port", "X-CM-Token: $($Server.Token)", "Origin: http://127.0.0.1:$port")
}

# Starts a test server on a vault that does not exist (the page would offer to create it), in its
# own folder so the output files of the servers never collide.
function Start-TestServer {
    param([string]$Exe, [string]$Name, [string]$ExtraArguments = '')
    $folder = Join-Path $script:dir $Name
    New-Item -ItemType Directory -Force $folder | Out-Null
    return Start-UiServer -Exe $Exe -Vault (Join-Path $folder 'vault.cmv') -Dir $folder -ExtraArguments $ExtraArguments
}

Write-Host 'CP9.1 - pemeriksaan deteksi jendela ditutup'
Write-Host '-------------------------------------------'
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
Report ([version]$cargoVersion -ge [version]'1.2.1') ('Cargo.toml berversi 1.2.1 atau lebih baru ({0})' -f $cargoVersion)

foreach ($source in 'src\lib.rs', 'src\main.rs') {
    $found = Select-String -Path $source -Pattern '^#!\[forbid\(unsafe_code\)\]' -Quiet
    Report $found ('{0} masih memuat #![forbid(unsafe_code)]' -f $source)
}

$appScript = Get-Content 'src\web\assets\app.js' -Raw
Report (($appScript -match 'pagehide') -and ($appScript -match 'keepalive') -and ($appScript -notmatch '/api/ping')) 'app.js memberi tahu server lewat pagehide dan tidak lagi memakai ping'

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$debugExe = (Resolve-Path '.\target\debug\cm.exe').Path

$run = Capture $debugExe @('ui', '--help')
Report (($run.Code -eq 0) -and ($run.Text -match '(?s)--idle-minutes.*?\[default: 5\]')) 'batas tidak aktif bawaan cm ui adalah 5 menit'

$dir = Join-Path $env:TEMP 'cm-verify-cp9-1'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null

Step 'Membangun lewat scripts\build.ps1 (beberapa menit)'
& (Join-Path $PSScriptRoot 'build.ps1')
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] build.ps1 gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$usb = Join-Path $project 'dist\USB'

# --- Part 2: server checks without typing ---
Write-Host ''
Write-Host '===== BAGIAN 2 - SERVER (tanpa mengetik; sekitar 2 menit) =====' -ForegroundColor Cyan

Step 'S1: pemberitahuan tutup menghentikan server setelah tenggang sekitar 5 detik.'
$server = Start-TestServer -Exe $debugExe -Name 's1'
try {
    Report (($server.Port -gt 0) -and ($server.Token.Length -eq 64)) 'server S1 berjalan'
    if ($server.Port -gt 0) {
        $port = $server.Port
        $reply = Send-Request $port 'POST' '/api/closed' @("Host: 127.0.0.1:$port", 'X-CM-Token: wrong') ''
        Report ($reply.Status -eq 401) 'pemberitahuan tanpa token yang benar ditolak (401)'
        Start-Sleep -Seconds 7
        Report (-not $server.Process.HasExited) 'pemberitahuan yang ditolak tidak menghentikan server'

        $reply = Send-Request $port 'POST' '/api/closed' (Get-ApiHeaders $server) ''
        Report ($reply.Status -eq 200) 'pemberitahuan dengan token yang benar dijawab (200)'
        $stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
        $stopped = $server.Process.WaitForExit(20000)
        $seconds = $stopwatch.Elapsed.TotalSeconds
        Report $stopped 'server berhenti sendiri setelah pemberitahuan'
        if ($stopped) {
            Report (($seconds -ge 3) -and ($seconds -le 12)) ('berhenti setelah {0:N1} detik (diharapkan sekitar 5)' -f $seconds)
            Report ($server.Process.ExitCode -eq 0) 'kode keluar 0'
            $serverText = Get-Content $server.OutFile -Raw -ErrorAction SilentlyContinue
            Report ($serverText -match 'window was closed') 'server mencetak alasan berhenti ("The window was closed")'
        }
    }
} finally {
    if (-not $server.Process.HasExited) { Stop-Process -Id $server.Process.Id -Force }
}

Step 'S2: panggilan bertoken dalam tenggang (muat ulang dengan F5) membatalkan penghentian.'
$server = Start-TestServer -Exe $debugExe -Name 's2'
try {
    Report ($server.Port -gt 0) 'server S2 berjalan'
    if ($server.Port -gt 0) {
        $port = $server.Port
        $headers = Get-ApiHeaders $server
        $reply = Send-Request $port 'POST' '/api/closed' $headers ''
        Report ($reply.Status -eq 200) 'pemberitahuan dijawab (200)'
        Start-Sleep -Seconds 2
        $reply = Send-Request $port 'POST' '/api/status' $headers '{}'
        Report ($reply.Status -eq 200) 'panggilan bertoken dalam tenggang dijawab (200)'
        Start-Sleep -Seconds 8
        Report (-not $server.Process.HasExited) 'server tetap berjalan setelah tenggang lewat'
        $reply = Send-Request $port 'POST' '/api/quit' $headers '{}'
        Report ($reply.Status -eq 200) 'quit dijawab (200)'
        Report ($server.Process.WaitForExit(10000) -and ($server.Process.ExitCode -eq 0)) 'server berhenti dengan kode keluar 0'
    }
} finally {
    if (-not $server.Process.HasExited) { Stop-Process -Id $server.Process.Id -Force }
}

Step 'S3: panggilan TANPA token dalam tenggang tidak membatalkan penghentian.'
$server = Start-TestServer -Exe $debugExe -Name 's3'
try {
    Report ($server.Port -gt 0) 'server S3 berjalan'
    if ($server.Port -gt 0) {
        $port = $server.Port
        $reply = Send-Request $port 'POST' '/api/closed' (Get-ApiHeaders $server) ''
        Report ($reply.Status -eq 200) 'pemberitahuan dijawab (200)'
        Start-Sleep -Seconds 1
        $reply = Send-Request $port 'POST' '/api/status' @("Host: 127.0.0.1:$port") '{}'
        Report ($reply.Status -eq 401) 'panggilan tanpa token ditolak (401)'
        Report ($server.Process.WaitForExit(20000)) 'server tetap berhenti setelah tenggang'
    }
} finally {
    if (-not $server.Process.HasExited) { Stop-Process -Id $server.Process.Id -Force }
}

Step 'S4: tanpa pemberitahuan apa pun, batas tidak aktif 1 menit menghentikan server (paling lama 80 detik).'
$server = Start-TestServer -Exe $debugExe -Name 's4' -ExtraArguments '--idle-minutes 1'
try {
    Report ($server.Port -gt 0) 'server S4 berjalan'
    if ($server.Port -gt 0) {
        $stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
        $stopped = $server.Process.WaitForExit(80000)
        $seconds = $stopwatch.Elapsed.TotalSeconds
        Report $stopped 'server berhenti sendiri karena tidak ada aktivitas'
        if ($stopped) {
            Report (($seconds -ge 50) -and ($seconds -le 75)) ('berhenti setelah {0:N0} detik (diharapkan sekitar 60)' -f $seconds)
            $serverText = Get-Content $server.OutFile -Raw -ErrorAction SilentlyContinue
            Report ($serverText -match 'No activity') 'server mencetak alasan berhenti ("No activity")'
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
Write-Host 'Skrip menyalin dist\USB ke flashdisk uji di folder TEMP. Semua langkah memakai berkas ini:'
Write-Host ('  ' + $stickExe)
Write-Host 'Bagian K3 sampai K5 dijalankan oleh skrip di terminal ini, dan jendelanya terbuka dari sana.'

Step 'K1: klik dua kali cm.exe. Halaman menawarkan membuat vault: ketik MASTER UJI dua kali, klik Create vault, lalu Add satu entri bernama "k-test" (Generate, Save).'
Read-Host 'Tekan Enter setelah entri tersimpan' | Out-Null
Report ((Get-AppProcesses $stickExe).Count -ge 1) 'cm.exe berjalan dari flashdisk uji'

Step 'K2: muat ulang jendela dengan F5 (atau Ctrl+R). Halaman kembali ke layar buka vault. Ketik MASTER UJI lagi; entri "k-test" harus terlihat. Tekan Enter setelah itu.'
Read-Host 'Tekan Enter setelah F5 dan entri terlihat lagi' | Out-Null
Report ((Get-AppProcesses $stickExe).Count -ge 1) 'cm.exe masih berjalan setelah muat ulang (F5 tidak menghentikan server)'
Get-AppProcesses $stickExe | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 1

Write-Host ''
Write-Host ' K3: jendela yang diminimalkan lama. Skrip menjalankan aplikasi dengan batas tidak aktif 15 menit,'
Write-Host '     supaya batas bawaan 5 menit tidak ikut berperan. Di jendela: ketik MASTER UJI, buka entri "k-test",'
Write-Host '     lalu MINIMALKAN jendela selama 6 menit atau lebih, pulihkan, dan klik entri itu lagi.'
Write-Host '     - Jendela masih bekerja dan terminal ini TIDAK menampilkan "The window was closed": OK.'
Write-Host '     - Terminal menampilkan "The window was closed" selagi jendela diminimalkan, atau muncul'
Write-Host '       "Cannot reach the server": GAGAL, laporkan.'
Write-Host '     Setelah selesai, tutup jendela dengan tombol X (itu juga bahan K4: lihat berapa detik'
Write-Host '     terminal ini kembali ke skrip; diharapkan sekitar 5 detik).'
Read-Host 'Tekan Enter untuk memulai K3' | Out-Null
& $stickExe --vault $stickVault ui --idle-minutes 15
Report ($LASTEXITCODE -eq 0) 'server K3 berhenti dengan normal setelah jendela ditutup dengan X (kode keluar 0; hasil minimalkan dan lama berhenti: lapor manual)'

Write-Host ''
Write-Host ' K4: ulangi penutupan dengan tenggang yang lebih terukur. Ketik MASTER UJI, lalu TUTUP dengan X dan hitung'
Write-Host '     detik sampai terminal ini kembali ke skrip dan menampilkan "The window was closed".'
Read-Host 'Tekan Enter untuk memulai K4' | Out-Null
$stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
& $stickExe --vault $stickVault ui
$exitCode = $LASTEXITCODE
$stopwatch.Stop()
Report ($exitCode -eq 0) ('server K4 berhenti setelah jendela ditutup (kode keluar 0; total {0:N0} detik sejak dimulai)' -f $stopwatch.Elapsed.TotalSeconds)

Write-Host ''
Write-Host ' K5: browser dimatikan paksa. Skrip menjalankan aplikasi dengan batas tidak aktif 1 menit. Di jendela:'
Write-Host '     ketik MASTER UJI, buka entri "k-test". Lalu buka Task Manager (Ctrl+Shift+Esc) dan akhiri tugas'
Write-Host '     browser yang menampilkan jendela aplikasi (Edge atau Brave; End task mematikan SEMUA jendelanya,'
Write-Host '     jadi simpan pekerjaan di jendela lain dulu). Terminal ini harus menampilkan'
Write-Host '     "No activity: vault locked and server stopped." sekitar 1 menit setelah klik terakhirmu di halaman,'
Write-Host '     bukan seketika dan bukan lebih dari 2 menit.'
Read-Host 'Tekan Enter untuk memulai K5' | Out-Null
$stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
& $stickExe --vault $stickVault ui --idle-minutes 1
$exitCode = $LASTEXITCODE
$stopwatch.Stop()
Report ($exitCode -eq 0) ('server K5 berhenti sendiri (kode keluar 0; total {0:N0} detik sejak dimulai, termasuk waktumu mengetik)' -f $stopwatch.Elapsed.TotalSeconds)
Report (-not (Test-Path ($stickVault + '.lock'))) 'file kunci dihapus setelah server berhenti'

Get-AppProcesses $stickExe | Stop-Process -Force -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force $dir

Write-Record
Write-Host 'Laporkan juga: hasil K1 sampai K5, terutama K3 (jendela diminimalkan 6 menit masih bekerja?), berapa detik'
Write-Host 'terminal kembali setelah menutup dengan X (K3 dan K4), dan di K5 apakah server berhenti sekitar 1 menit setelah klik terakhir.'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP9.1 selesai bila K1-K5 juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum melanjutkan.' -f $script:failed) -ForegroundColor Red
exit 1
