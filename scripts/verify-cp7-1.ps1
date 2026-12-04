# CP7.1 - Cek penyeragaman bahasa: fmt, clippy, tes, penamaan, teks program berbahasa Inggris,
# lalu uji manual singkat pada vault UJI (CLI dan UI web).
#
# Cara menjalankan (dari folder proyek, di PowerShell):
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp7-1.ps1
#
# PENTING: skrip ini membuat vault UJI di folder TEMP (bukan vault aslimu). Karang SEKARANG
# dua password uji, lalu pakai terus:
#   MASTER UJI : misalnya "uji-coba-12345"   (minimal 12 karakter)
#   SALAH      : misalnya "salah-sengaja-1"  (sengaja salah)
# JANGAN pakai password aslimu. Password diketik di prompt tersembunyi (terminal) atau di halaman
# web dan tidak pernah dibaca skrip. Di terminal kamu mengetik password 7 kali (setiap langkah
# menyebutnya); jawaban "no" dan "yes" untuk pertanyaan konfirmasi dikirim skrip lewat pipa
# (seperti verify-cp3), jadi tidak perlu diketik. Di browser kamu mengetik password 1 kali.
#
# Langkah yang butuh ketikanmu memanggil cm.exe langsung (bukan lewat fungsi yang menangkap
# keluaran), jadi prompt dan pesan program tampil apa adanya; hasilnya dinilai dari kode keluar.
#
# Bagian 1 : otomatis tanpa mengetik (fmt, clippy, tes, versi, nama berkas, sisa kata Indonesia,
#            teks program berbahasa Inggris).
# Bagian 2 : uji manual CLI pada vault uji.
# Bagian 3 : uji manual UI web di browser.

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

$script:failed = 0
$script:record = New-Object System.Collections.ArrayList

function Report {
    param([bool]$Passed, [string]$Message)
    if ($Passed) {
        Write-Host ("[OK]    {0}" -f $Message) -ForegroundColor Green
        [void]$script:record.Add(("[OK]    {0}" -f $Message))
    } else {
        Write-Host ("[GAGAL] {0}" -f $Message) -ForegroundColor Red
        [void]$script:record.Add(("[GAGAL] {0}" -f $Message))
        $script:failed++
    }
}

function Step {
    param([string]$Text)
    Write-Host ''
    Write-Host ('>> ' + $Text) -ForegroundColor Cyan
}

# Runs a command that needs no typing and returns its exit code and all output as text.
function Capture {
    param([string]$Exe, [string[]]$Arguments)
    $text = & $Exe @Arguments 2>&1 | ForEach-Object { "$_" }
    return [pscustomobject]@{ Code = $LASTEXITCODE; Text = ($text -join "`n") }
}

Write-Host 'CP7.1 - pemeriksaan penyeragaman bahasa'
Write-Host '---------------------------------------'
Write-Host ''
Write-Host '===== BAGIAN 1 - OTOMATIS (tanpa mengetik) =====' -ForegroundColor Cyan

& cargo fmt --check
Report ($LASTEXITCODE -eq 0) 'cargo fmt --check bersih'

& cargo clippy --all-targets --quiet -- -D warnings
Report ($LASTEXITCODE -eq 0) 'cargo clippy --all-targets -D warnings bersih'

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus (tes unit dan tes integrasi)'

Report (Select-String -Path 'Cargo.toml' -Pattern '^version = "1\.0\.1"' -Quiet) 'Cargo.toml berversi 1.0.1'
Report ((Test-Path 'tests\vault_integrity.rs') -and (-not (Test-Path 'tests\vault_integritas.rs'))) 'tests\vault_integrity.rs ada dan tests\vault_integritas.rs sudah hilang'

# No leftover Indonesian words in code files (word list is small but covers the old texts).
$words = '\b(yang|dan|tidak|untuk|dengan|dari|bila|sudah|salah|benar|rahasia|entri|jeda|kosong|gagal|terkunci)\b'
$files = Get-ChildItem -Recurse -File -Path 'src', 'tests' -Include '*.rs', '*.js', '*.html', '*.css'
$hits = @($files | Select-String -Pattern $words)
Report ($hits.Count -eq 0) ('tidak ada sisa kata Indonesia di src\ dan tests\ ({0} temuan)' -f $hits.Count)
foreach ($hit in ($hits | Select-Object -First 10)) { Write-Host ('        {0}:{1}: {2}' -f $hit.Path, $hit.LineNumber, $hit.Line.Trim()) }

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\debug\cm.exe').Path

$r = Capture $exe @('--version')
Report (($r.Code -eq 0) -and ($r.Text.Trim() -eq 'cm 1.0.1')) ('cm.exe melaporkan "{0}"' -f $r.Text.Trim())
$r = Capture $exe @('--help')
Report (($r.Code -eq 0) -and ($r.Text -match 'Portable credential manager')) 'teks --help berbahasa Inggris'
$r = Capture $exe @('gen', '--length', '20')
Report (($r.Code -eq 0) -and ($r.Text -match 'Strength: about')) 'gen mencetak keterangan "Strength: about ..."'
$r = Capture $exe @('--vault', (Join-Path $env:TEMP 'cm-verify-cp7-1-tidak-ada.cmv'), 'check')
Report (($r.Code -ne 0) -and ($r.Text -match 'vault not found')) 'vault yang tidak ada ditolak dengan pesan "vault not found"'

Write-Host ''
Write-Host '===== BAGIAN 2 - CLI pada vault uji (ketik sesuai petunjuk) =====' -ForegroundColor Cyan

$dir = Join-Path $env:TEMP 'cm-verify-cp7-1'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null
$vault = Join-Path $dir 'vault.cmv'

Step 'LANGKAH 1: buat vault uji. Ketik MASTER UJI, lalu ketik lagi yang sama.'
& $exe --vault $vault init --target-ms 300
$k = $LASTEXITCODE
Report (($k -eq 0) -and (Test-Path $vault)) 'init membuat vault uji'

Step 'LANGKAH 2: tambah "contoh-satu" dengan password acak. Ketik MASTER UJI.'
& $exe --vault $vault add contoh-satu --username budi --generate
$k = $LASTEXITCODE
Report ($k -eq 0) 'add --generate berhasil'

Step 'LANGKAH 3: daftar entri. Ketik MASTER UJI. Amati: kepala tabel "NAME USERNAME URL" dan "1 entry".'
& $exe --vault $vault list
$k = $LASTEXITCODE
Report ($k -eq 0) 'list berhasil (periksa sendiri: teks berbahasa Inggris dan "1 entry")'

Step 'LANGKAH 4: hapus "contoh-satu"; skrip menjawab "no" sendiri. Ketik MASTER UJI saja. Harus dibatalkan.'
'no' | & $exe --vault $vault delete contoh-satu
$k = $LASTEXITCODE
Report ($k -ne 0) 'jawaban "no" membatalkan penghapusan'

Step 'LANGKAH 5: hapus "contoh-satu"; skrip menjawab "yes" sendiri. Ketik MASTER UJI saja. Harus berhasil.'
'yes' | & $exe --vault $vault delete contoh-satu
$k = $LASTEXITCODE
Report ($k -eq 0) 'jawaban "yes" menghapus entri'

Step 'LANGKAH 6: password salah. Ketik SALAH. Amati pesan "wrong master password, or the vault file is corrupt/modified".'
& $exe --vault $vault check
$k = $LASTEXITCODE
Report ($k -ne 0) 'password salah ditolak'
if (Test-Path ($vault + '.fail')) { Remove-Item ($vault + '.fail') -Force }

Write-Host ''
Write-Host '===== BAGIAN 3 - UI WEB di browser (ketik MASTER UJI di halaman) =====' -ForegroundColor Cyan
Write-Host 'Setelah kamu menekan Enter, server dijalankan dan browser terbuka. Periksa:'
Write-Host ' B1. Halaman buka vault berbahasa Inggris ("Enter the master password to unlock the vault.", tombol "Unlock").'
Write-Host ' B2. Setelah dibuka: tombol Add, Generator, "Change master password", "Lock and quit"; kolom cari berbahasa Inggris;'
Write-Host '     tertulis "0 entries".'
Write-Host ' B3. Klik Add: isi Name "web-test", klik Generate, lalu Save. Detail tampil; tombol Show, Copy, "Large text", QR, Edit, Delete.'
Write-Host '     Tertulis "Saved." dan tabel menampilkan "1 entry".'
Write-Host ' B4. Buka Generator, centang "Easy to type", klik Generate: hasil dan keterangan "Strength: about ... bits (...)" berbahasa Inggris.'
Write-Host ' B5. Ketik password SALAH di halaman buka vault (setelah tekan Lock and quit dan jalankan lagi bila perlu):'
Write-Host '     pesan error merah berbahasa Inggris.'
Write-Host ' B6. Klik "Lock and quit": halaman menampilkan "Vault locked and server stopped. Close this tab." dan terminal kembali ke skrip.'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server dan membuka browser' | Out-Null
& $exe --vault $vault ui
$k = $LASTEXITCODE
Report ($k -eq 0) 'server berhenti dengan normal setelah "Lock and quit" (kode keluar 0; hasil B1 sampai B6: lapor manual)'

Remove-Item -Recurse -Force $dir

Write-Host ''
Write-Host '=============== RINGKASAN ===============' -ForegroundColor Cyan
foreach ($line in $script:record) {
    if ($line.StartsWith('[GAGAL]')) {
        Write-Host $line -ForegroundColor Red
    } else {
        Write-Host $line -ForegroundColor Green
    }
}
Write-Host '-----------------------------------------'
Write-Host 'Laporkan juga: hasil B1 sampai B6 dan apa yang kamu amati di LANGKAH 3 dan 6 (teks Inggris).'
Write-Host 'Catatan: skrip verify-cp0 sampai verify-cp7 sengaja belum diselaraskan (CP7.2).'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP7.1 selesai bila B1-B6 juga OK.' -ForegroundColor Green
    exit 0
} else {
    Write-Host ("HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum melanjutkan." -f $script:failed) -ForegroundColor Red
    exit 1
}
