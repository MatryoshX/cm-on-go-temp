# CP17 - Checks the secret key and the version 3 vault format: check.ps1, an upgrade of the
# version 2 test vault through the real server, the key kept apart from lists and searches, and
# the real window (key field, key row, edit, remove).
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp17.ps1
#
# The script only uses COPIES of the version 2 test vault (tests\fixtures\v2-vault.cmv) in the
# TEMP folder, never the real vault. The fixture password is fixed and public (it belongs to the
# test file in the repo); no password of yours is needed or read.
#
# Part 1: scripts\check.ps1 and the version (no typing).
# Part 2: server and command line checks without typing (upgrade to version 3, the key API).
# Part 3: the real window, steps T1-T8 (type the fixture password on the page).
#
# What happens on GitHub (the CI result) cannot be checked from here; APPLY.md lists that step (G1).

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

function Get-VaultVersion {
    param([string]$Path)
    $bytes = [System.IO.File]::ReadAllBytes($Path)
    return [int]$bytes[8] + 256 * [int]$bytes[9]
}

function Get-Sha {
    param([string]$Path)
    return (Get-FileHash -Algorithm SHA256 -Path $Path).Hash
}

$fixturePassword = 'test-master-12345'

Write-Host 'CP17 - pemeriksaan kunci rahasia dan format vault versi 3'
Write-Host '---------------------------------------------------------'
Write-Host ('Tidak ada password milikmu yang dipakai. Vault uji berasal dari fixture; passwordnya tetap: {0}' -f $fixturePassword)
Write-Host ''
Write-Host '===== BAGIAN 1 - OTOMATIS (tanpa mengetik) =====' -ForegroundColor Cyan

& .\scripts\check.ps1
Report ($LASTEXITCODE -eq 0) 'scripts\check.ps1 lulus (format, lint, tes, versi, pohon bersih)'

$cargoVersion = Get-CargoVersion
Report ([version]$cargoVersion -ge [version]'2.3.0') ('Cargo.toml berversi 2.3.0 atau lebih baru ({0})' -f $cargoVersion)

$fixture = Join-Path (Get-Location).Path 'tests\fixtures\v2-vault.cmv'
Report ((Test-Path $fixture) -and ((Get-VaultVersion $fixture) -eq 2)) 'fixture tests\fixtures\v2-vault.cmv ada dan berformat versi 2'
$fixtureHash = Get-Sha $fixture

& cargo build --locked --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\debug\cm.exe').Path

$dir = Join-Path $env:TEMP 'cm-verify-cp17'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null

# --- Part 2: server and command line without typing ---
Write-Host ''
Write-Host '===== BAGIAN 2 - SERVER DAN CLI (tanpa mengetik) =====' -ForegroundColor Cyan
$apiVault = Join-Path $dir 'api\vault.cmv'
New-Item -ItemType Directory -Force (Split-Path $apiVault) | Out-Null
Copy-Item $fixture $apiVault

# Refused before any prompt, so nothing is typed.
$result = Capture $exe @('--vault', $apiVault, 'show', 'bank', '--secret-key')
Report (($result.Code -ne 0) -and ($result.Text -match '--secret-key only works with')) 'show --secret-key tanpa --reveal, --copy, atau --qr ditolak sebelum meminta password'
$result = Capture $exe @('--vault', $apiVault, 'add', 'x', '--no-password')
Report ($result.Code -ne 0) 'add --no-password tanpa --secret-key ditolak'
Report ((Get-Sha $apiVault) -eq $fixtureHash) 'penolakan tidak mengubah vault'

$server = Start-UiServer -Exe $exe -Vault $apiVault -Dir $dir
try {
    Report (($server.Port -gt 0) -and ($server.Token.Length -eq 64)) 'server berjalan'
    if ($server.Port -gt 0) {
        $port = $server.Port
        $headers = @("Host: 127.0.0.1:$port", "X-CM-Token: $($server.Token)", "Origin: http://127.0.0.1:$port", 'Content-Type: application/json')
        $key = 'AB12 cd34-EF56 7890 abcd ef01 2345 6789 abcd ef01 2345 6789 abcd ef01 2345 6789'
        $clean = 'AB12cd34EF567890abcdef0123456789abcdef0123456789abcdef0123456789'

        $reply = Send-Request $port 'POST' '/api/unlock' $headers ('{"password":"' + $fixturePassword + '"}')
        Report (($reply.Status -eq 200) -and ($reply.Text -match '"count":3')) 'vault versi 2 terbuka lewat API (3 entri)'
        Report ((Get-Sha $apiVault) -eq $fixtureHash) 'membuka saja tidak mengubah berkas'

        $reply = Send-Request $port 'POST' '/api/add' $headers ('{"name":"whatsapp","username":"uji","secret_key":"' + $key + '"}')
        Report ($reply.Status -eq 200) 'entri hanya dengan kunci rahasia (tanpa password) tersimpan'
        Report ((Get-VaultVersion $apiVault) -eq 3) 'berkas vault sekarang versi 3'
        Report ((Test-Path ($apiVault + '.v2')) -and ((Get-Sha ($apiVault + '.v2')) -eq $fixtureHash)) 'vault.cmv.v2 ada dan sama persis dengan fixture asli'

        $reply = Send-Request $port 'POST' '/api/entry' $headers '{"name":"whatsapp"}'
        Report (($reply.Text -match '"has_key":true') -and ($reply.Text -match '"has_password":false')) 'rincian hanya menyebut ada kunci, bukan isinya'
        Report ($reply.Text -notmatch 'AB12') 'rincian tidak memuat kunci'
        $reply = Send-Request $port 'POST' '/api/entries' $headers '{"query":""}'
        Report (($reply.Status -eq 200) -and ($reply.Text -notmatch 'AB12')) 'daftar tidak memuat kunci'
        $reply = Send-Request $port 'POST' '/api/entries' $headers '{"query":"cd34"}'
        Report (($reply.Status -eq 200) -and ($reply.Text -match '"entries":\[\]')) 'pencarian tidak mencari di kunci'

        $reply = Send-Request $port 'POST' '/api/secret-key' $headers '{"name":"whatsapp"}'
        Report (($reply.Status -eq 200) -and ($reply.Text -match ('"secret_key":"' + $clean + '"'))) 'kunci keluar hanya lewat /api/secret-key, tanpa spasi dan tanda hubung (64 karakter)'

        $reply = Send-Request $port 'POST' '/api/edit' $headers '{"name":"whatsapp","clear_secret_key":true}'
        Report ($reply.Status -eq 400) 'menghapus satu-satunya rahasia (tanpa password) ditolak (400)'
        $reply = Send-Request $port 'POST' '/api/add' $headers '{"name":"kosong"}'
        Report ($reply.Status -eq 400) 'entri tanpa password dan tanpa kunci ditolak (400)'

        $reply = Send-Request $port 'POST' '/api/secret-key' @('Host: evil.example') '{"name":"whatsapp"}'
        Report ($reply.Status -eq 403) 'permintaan dengan header Host asing ditolak (403)'

        $reply = Send-Request $port 'POST' '/api/quit' $headers '{}'
        Report ($reply.Status -eq 200) 'quit dijawab (200)'
        Report ($server.Process.WaitForExit(10000) -and ($server.Process.ExitCode -eq 0)) 'server berhenti dengan kode keluar 0'
    }
} finally {
    if (-not $server.Process.HasExited) { Stop-Process -Id $server.Process.Id -Force }
}

# --- Part 3: the real window ---
Write-Host ''
Write-Host '===== BAGIAN 3 - JENDELA ASLI (ketik password fixture di halaman) =====' -ForegroundColor Cyan
$windowVault = Join-Path $dir 'window\vault.cmv'
New-Item -ItemType Directory -Force (Split-Path $windowVault) | Out-Null
Copy-Item $fixture $windowVault
Write-Host ('Jendela membuka SALINAN fixture versi 2. Password: {0}. Laporkan hasil per label.' -f $fixturePassword)
Write-Host ' T1. Buka kunci. Ada tiga entri (bank, email, cafe). Klik +: di bawah Password ada kolom "Secret key" dengan tombol Show'
Write-Host '     (kolom tertutup seperti Password).'
Write-Host ' T2. Name "uji-wa", kosongkan Password, tempel/ketik ke Secret key: AB12 cd34-EF56 7890 abcd ef01 2345 6789 abcd ef01 2345 6789 abcd ef01 2345 6789'
Write-Host '     Di bawah kolom tertulis "64 characters" (tanpa catatan "not 64 hexadecimal"). Hapus dua karakter terakhir: tulisan'
Write-Host '     jadi "62 characters (not 64 hexadecimal ...)". Ketik lagi dua karakter itu, lalu klik Save: entri tersimpan.'
Write-Host ' T3. Rincian uji-wa: tidak ada baris Password; ada baris Secret key berisi ********. Klik Show: kunci tampil dalam kelompok'
Write-Host '     4 karakter dengan spasi; tombol berubah jadi Hide dan kunci tersembunyi sendiri setelah sekitar 15 detik.'
Write-Host ' T4. Klik Copy di baris Secret key, tempel di Notepad: satu deretan 64 karakter TANPA spasi (lalu kosongkan Notepad).'
Write-Host '     Tekan c (di luar kolom ketik): hasilnya kunci yang sama, karena entri ini tanpa password.'
Write-Host ' T5. Cari "cd34" dan "AB12" di kolom pencarian: tidak ada entri yang cocok; kunci tidak tampil di daftar.'
Write-Host ' T6. Klik Edit pada uji-wa: kolom Secret key kosong dengan tulisan "empty = unchanged", kolom Password kosong tanpa tulisan itu,'
Write-Host '     ada kotak "Remove the secret key". Centang kotak itu lalu Save: muncul galat bahwa entri butuh password atau kunci,'
Write-Host '     dan entri tidak berubah. Isi Password dengan satu dadu (klik dadu), Save: kini rincian menampilkan Password DAN Secret key.'
Write-Host ' T7. Edit lagi, centang "Remove the secret key", Save: baris Secret key hilang dari rincian; Password tetap ada.'
Write-Host '     Entri bank (dari fixture) tidak punya baris Secret key dan tampil seperti biasa (Show, Copy, QR berfungsi).'
Write-Host ' T8. Klik "Lock and quit". Di jendela terminal ini muncul pemberitahuan "Vault upgraded to format version 3 ... kept as ...vault.cmv.v2".'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server dan membuka jendela' | Out-Null
& $exe --vault $windowVault ui --idle-minutes 15
Report ($LASTEXITCODE -eq 0) 'server berhenti dengan normal (kode keluar 0; hasil T1 sampai T8: lapor manual)'
Report ((Get-VaultVersion $windowVault) -eq 3) 'vault jendela sekarang versi 3'
Report ((Test-Path ($windowVault + '.v2')) -and ((Get-Sha ($windowVault + '.v2')) -eq $fixtureHash)) 'vault.cmv.v2 di folder jendela sama persis dengan fixture asli'

Remove-Item -Recurse -Force $dir

Write-Record
Write-Host 'Beri tahu juga: hasil T1 sampai T8 (OK atau apa yang berbeda), terutama T2 (penghitung karakter), T3 (kelompok 4 karakter) dan T6 (galat saat menghapus satu-satunya rahasia).'
Write-Host 'Setelah commit dan push: langkah G1 di APPLY.md (CI hijau).'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP17 selesai bila T1-T8 dan G1 juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum melanjutkan.' -f $script:failed) -ForegroundColor Red
exit 1
