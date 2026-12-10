# CP13.1 - Checks backup and restore: fmt, clippy, tests, version, the server's backup and restore
# calls (no typing), the command line (typing test passwords), then the real window.
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp13-1.ps1
#
# The script only uses TEST vaults in the TEMP folder (never the real vault). Passwords are typed
# at cm's hidden prompt or on the page and are never read by the script.
#
# Part 1: automated checks without typing (fmt, clippy, tests, version, command line rejections).
# Part 2: server checks without typing (create, backup, restore through the API).
# Part 3: the command line with typing (backup, restore, wrong password, replacing a vault).
# Part 4: the real window (Save and Open dialogs, restore inside the app and on a new drive).

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

Write-Host 'CP13.1 - pemeriksaan cadangan dan pemulihan'
Write-Host '------------------------------------------'
Write-Host 'Karang SEKARANG dua password uji, lalu pakai terus (JANGAN pakai password aslimu):'
Write-Host '  MASTER UJI : misalnya "uji-coba-12345"  (minimal 12 karakter)'
Write-Host '  SALAH      : misalnya "salah-sengaja-1" (sengaja salah)'
Write-Host 'Bagian 1 dan 2 tidak meminta password. Bagian 3 dan 4 memintanya beberapa kali.'
Write-Host ''
Write-Host '===== BAGIAN 1 - OTOMATIS (tanpa mengetik) =====' -ForegroundColor Cyan

& cargo fmt --check
Report ($LASTEXITCODE -eq 0) 'cargo fmt --check bersih'

& cargo clippy --all-targets --quiet -- -D warnings
Report ($LASTEXITCODE -eq 0) 'cargo clippy --all-targets -D warnings bersih'

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus (tes unit dan tes integrasi, termasuk base64, cadangan, dan pemulihan)'

$cargoVersion = Get-CargoVersion
Report ([version]$cargoVersion -ge [version]'1.6.0') ('Cargo.toml berversi 1.6.0 atau lebih baru ({0})' -f $cargoVersion)

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\debug\cm.exe').Path

$run = Capture $exe @('--help')
Report (($run.Code -eq 0) -and ($run.Text -match '\bbackup\b') -and ($run.Text -match '\brestore\b') -and ($run.Text -notmatch '\bexport\b') -and ($run.Text -notmatch '\bimport\b')) 'cm --help menyebut backup dan restore, bukan lagi export dan import'

$dir = Join-Path $env:TEMP 'cm-verify-cp13-1'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null

$missing = Join-Path $dir 'none\vault.cmv'
$run = Capture $exe @('--vault', $missing, 'backup', (Join-Path $dir 'x.cmb'))
Report (($run.Code -ne 0) -and ($run.Text -match 'vault not found')) 'backup tanpa vault ditolak sebelum prompt'
$run = Capture $exe @('--vault', $missing, 'restore', (Join-Path $dir 'missing.cmb'))
Report (($run.Code -ne 0) -and ($run.Text -match 'cannot be read')) 'restore dengan file yang tidak ada ditolak sebelum prompt'

# --- Part 2: server checks without typing ---
Write-Host ''
Write-Host '===== BAGIAN 2 - SERVER (tanpa mengetik) =====' -ForegroundColor Cyan
$apiVault = Join-Path $dir 'api\vault.cmv'
New-Item -ItemType Directory -Force (Split-Path $apiVault) | Out-Null
$apiPassword = 'api-master-12345'

$server = Start-UiServer -Exe $exe -Vault $apiVault -Dir $dir
try {
    Report (($server.Port -gt 0) -and ($server.Token.Length -eq 64)) 'server berjalan'
    if ($server.Port -gt 0) {
        $port = $server.Port
        $headers = @("Host: 127.0.0.1:$port", "X-CM-Token: $($server.Token)", "Origin: http://127.0.0.1:$port", 'Content-Type: application/json')

        $reply = Send-Request $port 'POST' '/api/create' $headers ('{"password":"' + $apiPassword + '"}')
        Report ($reply.Status -eq 200) 'vault uji dibuat lewat API'
        $reply = Send-Request $port 'POST' '/api/add' $headers '{"name":"api-entry","password":"api-secret-1"}'
        Report ($reply.Status -eq 200) 'entri uji ditambahkan'

        $reply = Send-Request $port 'POST' '/api/backup' $headers '{}'
        $file = ''
        if ($reply.Text -match '"file":"([A-Za-z0-9+/=]+)"') { $file = $Matches[1] }
        Report (($reply.Status -eq 200) -and ($file.StartsWith('Q01CQUNLVV'))) 'backup menghasilkan file berpenanda CMBACKUP (base64 diawali Q01CQUNLVV)'

        $reply = Send-Request $port 'POST' '/api/delete' $headers '{"name":"api-entry"}'
        Report ($reply.Status -eq 200) 'entri uji dihapus setelah cadangan dibuat'

        $reply = Send-Request $port 'POST' '/api/restore' $headers ('{"file":"' + $file + '","password":"salah-sengaja-1"}')
        Report (($reply.Status -eq 400) -and ($reply.Text -match 'wrong password for this backup') -and ($reply.Text -notmatch 'salah-sengaja-1')) 'restore dengan password salah ditolak tanpa mengulang password'
        $reply = Send-Request $port 'POST' '/api/restore' $headers ('{"file":"AAAA","password":"' + $apiPassword + '"}')
        Report (($reply.Status -eq 400) -and ($reply.Text -match 'not a backup made by cm')) 'restore dengan file yang bukan cadangan ditolak'
        $reply = Send-Request $port 'POST' '/api/restore' @("Host: 127.0.0.1:$port", "Origin: http://127.0.0.1:$port") ('{"file":"' + $file + '","password":"' + $apiPassword + '"}')
        Report ($reply.Status -eq 401) 'restore tanpa token ditolak'

        $reply = Send-Request $port 'POST' '/api/restore' $headers ('{"file":"' + $file + '","password":"' + $apiPassword + '"}')
        Report (($reply.Status -eq 200) -and ($reply.Text -match '"count":1') -and ($reply.Text -match 'before-restore')) 'restore berhasil: 1 entri kembali, vault lama disimpan (before-restore)'
        $reply = Send-Request $port 'POST' '/api/entries' $headers '{}'
        Report (($reply.Status -eq 200) -and ($reply.Text -match 'api-entry')) 'entri yang sempat dihapus muncul lagi'

        $reply = Send-Request $port 'POST' '/api/quit' $headers '{}'
        Report ($reply.Status -eq 200) 'quit dijawab (200)'
        Report ($server.Process.WaitForExit(10000) -and ($server.Process.ExitCode -eq 0)) 'server berhenti dengan kode keluar 0'
    }
} finally {
    if (-not $server.Process.HasExited) { Stop-Process -Id $server.Process.Id -Force }
}
Report ($null -ne (Get-ChildItem (Split-Path $apiVault) -Filter 'vault.cmv.before-restore-*')) 'file vault.cmv.before-restore-... ada di folder vault'

# --- Part 3: the command line ---
Write-Host ''
Write-Host '===== BAGIAN 3 - BARIS PERINTAH (ketik password uji) =====' -ForegroundColor Cyan
$vault = Join-Path $dir 'cli\vault.cmv'
$vaultTwo = Join-Path $dir 'two\vault.cmv'
$backupFile = Join-Path $dir 'backup.cmb'

Step 'LANGKAH 1: buat vault uji. Ketik MASTER UJI, lalu ketik lagi yang sama.'
& $exe --vault $vault init --target-ms 300
Report (($LASTEXITCODE -eq 0) -and (Test-Path $vault)) 'init membuat vault uji'

Step 'LANGKAH 2: tambah "sample-one" dengan password acak. Ketik MASTER UJI.'
& $exe --vault $vault add sample-one --username budi --generate
Report ($LASTEXITCODE -eq 0) 'add --generate berhasil'

Step 'LANGKAH 3: buat cadangan. Ketik MASTER UJI.'
& $exe --vault $vault backup $backupFile
Report (($LASTEXITCODE -eq 0) -and (Test-Path $backupFile)) 'backup membuat file dan lolos pemeriksaan bawaan'

Step 'LANGKAH 4: backup ke file yang sudah ada harus ditolak (tanpa prompt).'
& $exe --vault $vault backup $backupFile
Report ($LASTEXITCODE -ne 0) 'backup tidak menimpa file yang sudah ada'

Step 'LANGKAH 5: salinan biasa vault bukan cadangan; restore harus menolaknya (tanpa prompt).'
$plainCopy = Join-Path $dir 'plain.cmb'
Copy-Item $vault $plainCopy
& $exe --vault $vault restore $plainCopy
Report ($LASTEXITCODE -ne 0) 'file yang bukan cadangan buatan cm ditolak'

Step 'LANGKAH 6: restore ke vault baru (belum ada). Ketik MASTER UJI. Jawaban "yes" dikirim skrip.'
Write-Host '   (Amati: "Backup valid: 1 entry." lalu "Vault restored from the backup: 1 entry.")'
'yes' | & $exe --vault $vaultTwo restore $backupFile
Report (($LASTEXITCODE -eq 0) -and (Test-Path $vaultTwo)) 'restore membuat vault baru dari cadangan'

Step 'LANGKAH 7: daftar vault baru. Ketik MASTER UJI. Harus ada sample-one ("1 entry").'
& $exe --vault $vaultTwo list
Report ($LASTEXITCODE -eq 0) 'list vault hasil restore berhasil (periksa sendiri: sample-one, 1 entry)'

Step 'LANGKAH 8: restore dengan password SALAH. Ketik SALAH.'
& $exe --vault $vaultTwo restore $backupFile --yes
Report ($LASTEXITCODE -ne 0) 'restore dengan password cadangan salah ditolak'

Step 'LANGKAH 9: ubah vault pertama: tambah "sample-two". Ketik MASTER UJI.'
& $exe --vault $vault add sample-two --generate
Report ($LASTEXITCODE -eq 0) 'add sample-two berhasil'

Step 'LANGKAH 10: restore cadangan ke vault pertama (menggantikannya). Ketik MASTER UJI. Jawab dengan mengetik yes sendiri.'
Write-Host '   (Amati: "This replaces the whole vault ..." lalu "The vault it replaced is kept as ...before-restore-...")'
& $exe --vault $vault restore $backupFile
Report ($LASTEXITCODE -eq 0) 'restore ke vault yang ada berhasil'
Report ($null -ne (Get-ChildItem (Split-Path $vault) -Filter 'vault.cmv.before-restore-*')) 'vault yang digantikan disimpan sebagai vault.cmv.before-restore-...'

Step 'LANGKAH 11: daftar vault pertama. Ketik MASTER UJI. Harus hanya sample-one ("1 entry"); sample-two sudah tidak ada.'
& $exe --vault $vault list
Report ($LASTEXITCODE -eq 0) 'list setelah restore berhasil (periksa sendiri: hanya sample-one)'

# --- Part 4: the real window ---
Write-Host ''
Write-Host '===== BAGIAN 4 - JENDELA ASLI (ketik MASTER UJI di halaman) =====' -ForegroundColor Cyan
$windowVault = Join-Path $dir 'window\vault.cmv'
New-Item -ItemType Directory -Force (Split-Path $windowVault) | Out-Null
Write-Host 'Jendela menawarkan membuat vault: ketik MASTER UJI dua kali, Create vault.'
Write-Host ' B1. Klik Add, isi nama "uji-satu" dan password "isi-bebas-1", Save. Klik "Backup and restore" di sidebar.'
Write-Host ' B2. Klik "Save backup...". Muncul jendela Save bawaan browser: pilih folder SENDIRI (misalnya Desktop)'
Write-Host '     dan simpan. Muncul notifikasi "Backup saved (1 entry)". Catat folder dan nama berkasnya (.cmb).'
Write-Host ' B3. Klik Entries, lalu Add entri kedua "uji-dua". Daftar kini berisi 2 entri.'
Write-Host ' B4. Klik "Backup and restore", pilih berkas .cmb tadi di kolom Backup file, isi password SALAH, klik'
Write-Host '     "Restore...", lalu "Replace vault". Harus muncul pesan merah "wrong password for this backup".'
Write-Host ' B5. Ulangi dengan MASTER UJI. Harus berhasil: daftar kembali berisi 1 entri (uji-satu), dan muncul'
Write-Host '     notifikasi yang menyebut vault lama disimpan sebagai ...before-restore-...'
Write-Host ' B6. Tampilkan password uji-satu: harus "isi-bebas-1". Klik "Lock and quit".'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server dan membuka jendela' | Out-Null
& $exe --vault $windowVault ui --idle-minutes 15
Report ($LASTEXITCODE -eq 0) 'server berhenti dengan normal (kode keluar 0; hasil B1 sampai B6: lapor manual)'
Report ($null -ne (Get-ChildItem (Split-Path $windowVault) -Filter 'vault.cmv.before-restore-*')) 'vault.cmv.before-restore-... ada setelah restore di jendela'

Write-Host ''
Write-Host 'Sekarang drive baru: vault dihapus, lalu cadangan dari B2 dipulihkan dari layar awal.'
Remove-Item (Join-Path (Split-Path $windowVault) 'vault.cmv*') -Force
Write-Host ' B7. Layar awal menampilkan "No vault was found". Klik "Restore from a backup instead".'
Write-Host ' B8. Pilih berkas .cmb dari B2, isi MASTER UJI, klik "Restore vault". Aplikasi terbuka dengan 1 entri'
Write-Host '     (uji-satu).'
Write-Host ' B9. Klik "Lock and quit".'
Write-Host ''
Read-Host 'Tekan Enter untuk membuka jendela lagi' | Out-Null
& $exe --vault $windowVault ui --idle-minutes 15
Report (($LASTEXITCODE -eq 0) -and (Test-Path $windowVault)) 'vault dibuat dari cadangan di layar awal (hasil B7 sampai B9: lapor manual)'

Remove-Item -Recurse -Force $dir

Write-Record
Write-Host 'Laporkan juga: hasil B1 sampai B9 (OK atau apa yang berbeda), terutama B2 (jendela Save muncul dan'
Write-Host 'berkas tersimpan di folder pilihanmu), B5 (entri kembali), dan B8 (restore di layar awal).'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP13.1 selesai bila B1-B9 juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum melanjutkan.' -f $script:failed) -ForegroundColor Red
exit 1
