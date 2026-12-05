# CP7.1 - Checks the language alignment: fmt, clippy, tests, naming, English program text, then a
# short manual check on a TEST vault (CLI and web UI).
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp7-1.ps1
#
# The script creates a TEST vault in the TEMP folder (never the real vault). Passwords are typed
# at cm's hidden prompt (7 times in the terminal) or on the web page (once) and are never read by
# the script. The "no" and "yes" answers to confirmation questions are piped in by the script
# (as in verify-cp3), so they need no typing. Steps that need typing call cm.exe directly, so
# prompts and messages show as they are; the result is judged from the exit code.
#
# Part 1: automated checks without typing (fmt, clippy, tests, version, file names, leftover
#         Indonesian words, English program text).
# Part 2: manual CLI checks on the test vault.
# Part 3: manual web UI checks in the browser.

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

Write-Host 'CP7.1 - pemeriksaan penyeragaman bahasa'
Write-Host '---------------------------------------'
Write-Host 'Karang SEKARANG dua password uji, lalu pakai terus (JANGAN pakai password aslimu):'
Write-Host '  MASTER UJI : misalnya "uji-coba-12345"  (minimal 12 karakter)'
Write-Host '  SALAH      : misalnya "salah-sengaja-1" (sengaja salah)'
Write-Host 'Skrip membuat vault UJI di folder TEMP. Di terminal kamu mengetik password 7 kali, di browser 1 kali.'
Write-Host ''
Write-Host '===== BAGIAN 1 - OTOMATIS (tanpa mengetik) =====' -ForegroundColor Cyan

& cargo fmt --check
Report ($LASTEXITCODE -eq 0) 'cargo fmt --check bersih'

& cargo clippy --all-targets --quiet -- -D warnings
Report ($LASTEXITCODE -eq 0) 'cargo clippy --all-targets -D warnings bersih'

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus (tes unit dan tes integrasi)'

$cargoVersion = Get-CargoVersion
Report ([version]$cargoVersion -ge [version]'1.0.1') ('Cargo.toml berversi 1.0.1 atau lebih baru ({0})' -f $cargoVersion)
Report ((Test-Path 'tests\vault_integrity.rs') -and (-not (Test-Path 'tests\vault_integritas.rs'))) 'tests\vault_integrity.rs ada dan tests\vault_integritas.rs sudah hilang'

# No leftover Indonesian words in code files (the word list is small but covers the old texts).
$words = '\b(yang|dan|tidak|untuk|dengan|dari|bila|sudah|salah|benar|rahasia|entri|jeda|kosong|gagal|terkunci)\b'
$codeFiles = Get-ChildItem -Recurse -File -Path 'src', 'tests' -Include '*.rs', '*.js', '*.html', '*.css'
$hits = @($codeFiles | Select-String -Pattern $words)
Report ($hits.Count -eq 0) ('tidak ada sisa kata Indonesia di src\ dan tests\ ({0} temuan)' -f $hits.Count)
foreach ($hit in ($hits | Select-Object -First 10)) {
    Write-Host ('        {0}:{1}: {2}' -f $hit.Path, $hit.LineNumber, $hit.Line.Trim())
}

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\debug\cm.exe').Path

$run = Capture $exe @('--version')
Report (($run.Code -eq 0) -and ($run.Text.Trim() -eq "cm $cargoVersion")) ('cm.exe melaporkan "{0}"' -f $run.Text.Trim())
$run = Capture $exe @('--help')
Report (($run.Code -eq 0) -and ($run.Text -match 'Portable credential manager')) 'teks --help berbahasa Inggris'
$run = Capture $exe @('gen', '--length', '20')
Report (($run.Code -eq 0) -and ($run.Text -match 'Strength: about')) 'gen mencetak keterangan "Strength: about ..."'
$run = Capture $exe @('--vault', (Join-Path $env:TEMP 'cm-verify-cp7-1-missing.cmv'), 'check')
Report (($run.Code -ne 0) -and ($run.Text -match 'vault not found')) 'vault yang tidak ada ditolak dengan pesan "vault not found"'

Write-Host ''
Write-Host '===== BAGIAN 2 - CLI pada vault uji (ketik sesuai petunjuk) =====' -ForegroundColor Cyan

$dir = Join-Path $env:TEMP 'cm-verify-cp7-1'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null
$vault = Join-Path $dir 'vault.cmv'

Step 'LANGKAH 1: buat vault uji. Ketik MASTER UJI, lalu ketik lagi yang sama.'
& $exe --vault $vault init --target-ms 300
Report (($LASTEXITCODE -eq 0) -and (Test-Path $vault)) 'init membuat vault uji'

Step 'LANGKAH 2: tambah "sample-one" dengan password acak. Ketik MASTER UJI.'
& $exe --vault $vault add sample-one --username budi --generate
Report ($LASTEXITCODE -eq 0) 'add --generate berhasil'

Step 'LANGKAH 3: daftar entri. Ketik MASTER UJI. Amati: kepala tabel "NAME USERNAME URL" dan "1 entry".'
& $exe --vault $vault list
Report ($LASTEXITCODE -eq 0) 'list berhasil (periksa sendiri: teks berbahasa Inggris dan "1 entry")'

Step 'LANGKAH 4: hapus "sample-one"; skrip menjawab "no" sendiri. Ketik MASTER UJI saja. Harus dibatalkan.'
'no' | & $exe --vault $vault delete sample-one
Report ($LASTEXITCODE -ne 0) 'jawaban "no" membatalkan penghapusan'

Step 'LANGKAH 5: hapus "sample-one"; skrip menjawab "yes" sendiri. Ketik MASTER UJI saja. Harus berhasil.'
'yes' | & $exe --vault $vault delete sample-one
Report ($LASTEXITCODE -eq 0) 'jawaban "yes" menghapus entri'

Step 'LANGKAH 6: password salah. Ketik SALAH. Amati pesan "wrong master password, or the vault file is corrupt/modified".'
& $exe --vault $vault check
Report ($LASTEXITCODE -ne 0) 'password salah ditolak'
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
Report ($LASTEXITCODE -eq 0) 'server berhenti dengan normal setelah "Lock and quit" (kode keluar 0; hasil B1 sampai B6: lapor manual)'

Remove-Item -Recurse -Force $dir

Write-Record
Write-Host 'Laporkan juga: hasil B1 sampai B6 dan apa yang kamu amati di LANGKAH 3 dan 6 (teks Inggris).'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP7.1 selesai bila B1-B6 juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum melanjutkan.' -f $script:failed) -ForegroundColor Red
exit 1
