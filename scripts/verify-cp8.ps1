# CP8 - Checks vault format version 2 and the upgrade from version 1: fmt, clippy, tests, the
# upgrade on copies of the version 1 test fixture, a web API check without typing, and a short
# manual check that saving in the browser no longer waits for Argon2id.
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp8.ps1
#
# The script uses TEST vaults in the TEMP folder (never the real vault). Two kinds of password:
# - the fixture password, which is fixed and public (it belongs to the test file in the repo);
#   steps with it say "FIXTURE";
# - passwords you make up for this run (MASTER UJI, MASTER BARU).
# Passwords are typed at cm's hidden prompt and are never read by the script. Steps that need
# typing call cm.exe directly, so prompts and messages show as they are; the result is judged
# from the exit code and from the files on disk. Every result is printed again in the summary.
#
# Part 1: automated checks without typing (fmt, clippy, tests, version, forbid(unsafe_code)).
# Part 2: a new vault is version 2 (typing).
# Part 3: upgrade of the version 1 fixture through the CLI (typing).
# Part 4: upgrade and change of master password through the web API (no typing).
# Part 5: manual check in the browser (typing on the page).

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

$fixturePassword = 'test-master-12345'

# The format version stored in a vault file: bytes 8 and 9, little-endian.
function Get-VaultVersion {
    param([string]$Path)
    $bytes = [System.IO.File]::ReadAllBytes($Path)
    return [int]$bytes[8] + 256 * [int]$bytes[9]
}

function Get-Sha {
    param([string]$Path)
    return (Get-FileHash -Algorithm SHA256 -Path $Path).Hash
}

Write-Host 'CP8 - pemeriksaan format vault versi 2'
Write-Host '--------------------------------------'
Write-Host 'Karang SEKARANG dua password uji, lalu pakai terus (JANGAN pakai password aslimu):'
Write-Host '  MASTER UJI : misalnya "uji-coba-12345" (minimal 12 karakter)'
Write-Host '  MASTER BARU: misalnya "uji-baru-67890" (minimal 12 karakter, beda dari MASTER UJI)'
Write-Host ('Selain itu, langkah berlabel FIXTURE memakai password tetap: {0}' -f $fixturePassword)
Write-Host 'Skrip membuat vault UJI di folder TEMP. Di terminal kamu mengetik password sekitar 15 kali.'
Write-Host ''
Write-Host '===== BAGIAN 1 - OTOMATIS (tanpa mengetik) =====' -ForegroundColor Cyan

& cargo fmt --check
Report ($LASTEXITCODE -eq 0) 'cargo fmt --check bersih'

& cargo clippy --all-targets --quiet -- -D warnings
Report ($LASTEXITCODE -eq 0) 'cargo clippy --all-targets -D warnings bersih'

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus (tes unit dan tes integrasi, termasuk tests\vault_migration.rs)'

$cargoVersion = Get-CargoVersion
Report ([version]$cargoVersion -ge [version]'1.1.0') ('Cargo.toml berversi 1.1.0 atau lebih baru ({0})' -f $cargoVersion)

foreach ($source in 'src\lib.rs', 'src\main.rs') {
    $found = Select-String -Path $source -Pattern '^#!\[forbid\(unsafe_code\)\]' -Quiet
    Report $found ('{0} memuat #![forbid(unsafe_code)]' -f $source)
}

$fixture = Join-Path (Get-Location).Path 'tests\fixtures\v1-vault.cmv'
Report ((Test-Path $fixture) -and ((Get-VaultVersion $fixture) -eq 1)) 'fixture tests\fixtures\v1-vault.cmv ada dan berformat versi 1'
$fixtureHash = Get-Sha $fixture

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\debug\cm.exe').Path
$run = Capture $exe @('--version')
Report (($run.Code -eq 0) -and ($run.Text.Trim() -eq "cm $cargoVersion")) ('cm.exe melaporkan "{0}"' -f $run.Text.Trim())

$dir = Join-Path $env:TEMP 'cm-verify-cp8'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null

# --- Part 2: a new vault ---
Write-Host ''
Write-Host '===== BAGIAN 2 - VAULT BARU (ketik MASTER UJI) =====' -ForegroundColor Cyan
$vault = Join-Path $dir 'vault.cmv'

Step 'LANGKAH 1: buat vault uji (target 1 detik). Ketik MASTER UJI, lalu ketik lagi yang sama.'
& $exe --vault $vault init --target-ms 1000
Report (($LASTEXITCODE -eq 0) -and (Test-Path $vault)) 'init membuat vault uji'
Report ((Test-Path $vault) -and ((Get-VaultVersion $vault) -eq 2)) 'vault baru berformat versi 2'

Step 'LANGKAH 2: tambah "sample-one" dengan password acak. Ketik MASTER UJI.'
& $exe --vault $vault add sample-one --username budi --generate
Report ($LASTEXITCODE -eq 0) 'add --generate berhasil'

Step 'LANGKAH 3: periksa vault. Ketik MASTER UJI. Amati: "Format: version 2".'
& $exe --vault $vault check
Report ($LASTEXITCODE -eq 0) 'check berhasil (periksa sendiri: Format version 2)'
Report (-not (Test-Path ($vault + '.v1'))) 'vault versi 2 tidak membuat berkas .v1'

# --- Part 3: upgrade of the fixture through the CLI ---
Write-Host ''
Write-Host '===== BAGIAN 3 - UPGRADE FIXTURE VERSI 1 (ketik password FIXTURE) =====' -ForegroundColor Cyan
$old = Join-Path $dir 'old.cmv'
$oldCopy = $old + '.v1'
$oldBak = $old + '.bak'
Copy-Item $fixture $old

Step 'LANGKAH 4 (FIXTURE): daftar entri fixture. Hanya membuka: berkas tidak boleh berubah.'
& $exe --vault $old list
Report ($LASTEXITCODE -eq 0) 'list membuka fixture versi 1 (periksa sendiri: 3 entries)'
Report ((Get-Sha $old) -eq $fixtureHash) 'membuka saja tidak mengubah berkas'
Report (-not (Test-Path $oldCopy)) 'membuka saja tidak membuat berkas .v1'

Step 'LANGKAH 5 (FIXTURE): tambah "upgrade-test". Simpan pertama harus meng-upgrade; amati pesan "Vault upgraded".'
& $exe --vault $old add upgrade-test --generate
Report ($LASTEXITCODE -eq 0) 'add pada fixture versi 1 berhasil'
Report ((Get-VaultVersion $old) -eq 2) 'berkas vault sekarang berformat versi 2'
Report ((Test-Path $oldCopy) -and ((Get-Sha $oldCopy) -eq $fixtureHash)) 'vault.cmv.v1 ada dan sama persis dengan fixture asli'
Report ((Test-Path $oldBak) -and ((Get-Sha $oldBak) -eq $fixtureHash)) 'vault.cmv.bak berisi versi sebelum simpan (fixture asli)'

Step 'LANGKAH 6 (FIXTURE): daftar entri. Amati: 4 entries.'
& $exe --vault $old list
Report ($LASTEXITCODE -eq 0) 'vault hasil upgrade terbuka (periksa sendiri: 4 entries)'

Step 'LANGKAH 7 (FIXTURE): simpan kedua. Tidak boleh ada pesan "Vault upgraded" lagi.'
& $exe --vault $old add second-save --generate
Report ($LASTEXITCODE -eq 0) 'simpan kedua berhasil'
Report ((Get-Sha $oldCopy) -eq $fixtureHash) 'vault.cmv.v1 tidak berubah oleh simpan kedua'

Step 'LANGKAH 8: ganti master password. Ketik password FIXTURE (lama), lalu MASTER BARU dua kali.'
& $exe --vault $old passwd
Report ($LASTEXITCODE -eq 0) 'passwd berhasil'

Step 'LANGKAH 9: buka dengan password FIXTURE (yang LAMA); harus ditolak.'
& $exe --vault $old list
Report ($LASTEXITCODE -ne 0) 'password lama tidak lagi membuka vault'

Step 'LANGKAH 10: buka dengan MASTER BARU; data harus utuh.'
& $exe --vault $old list
Report ($LASTEXITCODE -eq 0) 'master password baru membuka vault (periksa sendiri: 5 entries)'

Step 'LANGKAH 11: buka vault.cmv.v1 dengan password FIXTURE; harus berhasil (salinan lama memakai password lama).'
& $exe --vault $oldCopy check
Report ($LASTEXITCODE -eq 0) 'vault.cmv.v1 tetap terbuka dengan password lama'

# --- Part 4: web API without typing ---
Write-Host ''
Write-Host '===== BAGIAN 4 - API WEB pada salinan fixture (tanpa mengetik) =====' -ForegroundColor Cyan
$web = Join-Path $dir 'web.cmv'
$webCopy = $web + '.v1'
Copy-Item $fixture $web
$server = Start-UiServer -Exe $exe -Vault $web -Dir $dir
try {
    Report (($server.Port -gt 0) -and ($server.Token.Length -eq 64)) 'server uji berjalan'
    if ($server.Port -gt 0) {
        $port = $server.Port
        $headers = @("Host: 127.0.0.1:$port", "X-CM-Token: $($server.Token)", "Origin: http://127.0.0.1:$port")
        $unlockBody = '{"password":"' + $fixturePassword + '"}'

        $reply = Send-Request $port 'POST' '/api/unlock' $headers $unlockBody
        Report ($reply.Status -eq 200) 'unlock fixture versi 1 lewat API berhasil'
        Report ((Get-Sha $web) -eq $fixtureHash) 'unlock saja tidak mengubah berkas'

        $reply = Send-Request $port 'POST' '/api/add' $headers '{"name":"via-api","password":"api-secret-1"}'
        Report ($reply.Status -eq 200) 'add lewat API berhasil'
        Report ((Get-VaultVersion $web) -eq 2) 'simpan pertama lewat API meng-upgrade ke versi 2'
        Report ((Test-Path $webCopy) -and ((Get-Sha $webCopy) -eq $fixtureHash)) 'vault.cmv.v1 sama persis dengan fixture asli'

        $reply = Send-Request $port 'POST' '/api/passwd' $headers '{"current":"wrong-on-purpose-123","new":"uji-baru-67890"}'
        Report ($reply.Status -eq 401) 'passwd dengan password saat ini yang salah ditolak (401)'
        $reply = Send-Request $port 'POST' '/api/passwd' $headers ('{"current":"' + $fixturePassword + '","new":"uji-baru-67890"}')
        Report ($reply.Status -eq 200) 'passwd dengan password saat ini yang benar berhasil'

        $reply = Send-Request $port 'POST' '/api/add' $headers '{"name":"after-passwd","password":"api-secret-2"}'
        Report ($reply.Status -eq 200) 'simpan sesudah passwd berhasil tanpa membuka vault lagi'
        $reply = Send-Request $port 'POST' '/api/entries' $headers '{}'
        Report (($reply.Status -eq 200) -and ($reply.Text -like '*after-passwd*') -and ($reply.Text -like '*via-api*')) 'daftar memuat entri dari kedua simpanan'
        Report ($reply.Text -notlike '*api-secret*') 'daftar tidak memuat password'

        $reply = Send-Request $port 'POST' '/api/quit' $headers '{}'
        Report ($reply.Status -eq 200) 'quit berhasil'
        Report ($server.Process.WaitForExit(10000) -and ($server.Process.ExitCode -eq 0)) 'server berhenti dengan kode keluar 0'
    }
} finally {
    if (-not $server.Process.HasExited) { Stop-Process -Id $server.Process.Id -Force }
}

# --- Part 5: manual check in the browser ---
Write-Host ''
Write-Host '===== BAGIAN 5 - BROWSER (ketik MASTER UJI di halaman) =====' -ForegroundColor Cyan
Write-Host 'Vault uji dari BAGIAN 2 dibuat dengan target 1 detik, jadi membukanya butuh sekitar 1 detik.'
Write-Host ' B1. Ketik MASTER UJI dan klik Unlock: ada jeda sekitar 1 detik (Argon2id), wajar.'
Write-Host ' B2. Klik Add, isi Name "speed-test", klik Generate, lalu Save: detail muncul SEKETIKA'
Write-Host '     ("Saved."), tanpa jeda 1 detik seperti B1. Ulangi dengan Edit lalu Save, dan Delete.'
Write-Host ' B3. Klik "Change master password": MASTER UJI sebagai password saat ini, MASTER BARU dua kali.'
Write-Host '     Jedanya sekitar 2 detik (membuka ulang dan menurunkan kunci baru), wajar. Setelah itu Add'
Write-Host '     entri lagi: tetap seketika.'
Write-Host ' B4. Klik "Lock and quit": terminal kembali ke skrip.'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server dan membuka browser' | Out-Null
& $exe --vault $vault ui
Report ($LASTEXITCODE -eq 0) 'server berhenti dengan normal (kode keluar 0; hasil B1 sampai B4: lapor manual)'

Remove-Item -Recurse -Force $dir

Write-Record
Write-Host 'Laporkan juga: hasil B1 sampai B4 (terutama apakah Save di B2 seketika) dan pesan yang kamu amati'
Write-Host 'di LANGKAH 5 dan 7 ("Vault upgraded ..." hanya sekali).'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP8 selesai bila B1-B4 juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum melanjutkan.' -f $script:failed) -ForegroundColor Red
exit 1
