# CP3 - Checks credential management: automated tests plus the add, search, edit, delete and
# change-master-password cycle.
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp3.ps1
#
# The script creates a TEST vault in the TEMP folder (never the real vault). Passwords are typed
# at cm's hidden prompt and are never read by the script. The test vault is created from scratch
# on every run, so after a typing mistake the script can simply be run again.

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

# Runs cm on the test vault. The password prompt is read straight from the console, so it stays
# visible; only the text output is captured. $Stdin feeds questions that cm reads from standard input.
function Invoke-Cm {
    param([string[]]$Arguments, [string]$Vault = $script:vault, [string]$Stdin = $null)
    if ($null -ne $Stdin) {
        $text = $Stdin | & $script:exe --vault $Vault @Arguments 2>&1 | ForEach-Object { "$_" }
    } else {
        $text = & $script:exe --vault $Vault @Arguments 2>&1 | ForEach-Object { "$_" }
    }
    return [pscustomobject]@{ Code = $LASTEXITCODE; Text = ($text -join "`n") }
}

Write-Host 'CP3 - pemeriksaan pengelolaan credential'
Write-Host '----------------------------------------'
Write-Host 'Karang SEKARANG tiga password uji, lalu pakai terus (JANGAN pakai password aslimu):'
Write-Host '  MASTER UJI     : misalnya "uji-coba-12345" (minimal 12 karakter)'
Write-Host '  MASTER BARU    : misalnya "uji-baru-67890" (minimal 12 karakter, beda dari MASTER UJI)'
Write-Host '  PASSWORD ENTRI : misalnya "entri-uji-1" (bebas)'
Write-Host 'Skrip membuat vault UJI di folder TEMP dan sekitar 21 kali meminta password.'

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = '.\target\debug\cm.exe'

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus'

$dir = Join-Path $env:TEMP 'cm-verify-cp3'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null
$vault = Join-Path $dir 'vault.cmv'

Step 'LANGKAH 1: buat vault uji. Ketik MASTER UJI, lalu ketik lagi yang sama.'
$result = Invoke-Cm @('init', '--target-ms', '300')
Report (($result.Code -eq 0) -and (Test-Path $vault)) 'init membuat vault uji'

Step 'LANGKAH 2: tambah entri "sample-one" dengan password acak. Ketik MASTER UJI.'
$result = Invoke-Cm @('add', 'sample-one', '--username', 'budi', '--url', 'https://example.test', '--generate')
Report ($result.Code -eq 0) 'add --generate berhasil'

Step 'LANGKAH 3: tambah entri "sample-two" dengan password diketik. Ketik MASTER UJI, lalu PASSWORD ENTRI dua kali.'
$result = Invoke-Cm @('add', 'sample-two', '--username', 'sari')
Report ($result.Code -eq 0) 'add dengan password dari prompt berhasil'

Step 'LANGKAH 4: daftar entri. Ketik MASTER UJI.'
$result = Invoke-Cm @('list')
Report (($result.Code -eq 0) -and ($result.Text -match 'sample-one') -and ($result.Text -match 'sample-two') -and ($result.Text -match '2 entries')) 'list menampilkan kedua entri'
Report ($result.Text -notmatch 'Password') 'list tidak memuat password'

Step 'LANGKAH 5: cari "budi". Ketik MASTER UJI.'
$result = Invoke-Cm @('search', 'budi')
Report (($result.Code -eq 0) -and ($result.Text -match 'sample-one') -and ($result.Text -notmatch 'sample-two')) 'search menemukan hanya entri yang cocok'

Step 'LANGKAH 6: tampilkan "sample-two" tanpa --reveal. Ketik MASTER UJI.'
$result = Invoke-Cm @('show', 'sample-two')
Report (($result.Code -eq 0) -and ($result.Text -match '(?m)^Password\s*: \*{8}')) 'show menyembunyikan password'

Step 'LANGKAH 7: tampilkan "sample-one" dengan --reveal. Ketik MASTER UJI.'
$result = Invoke-Cm @('show', 'sample-one', '--reveal')
Report (($result.Code -eq 0) -and ($result.Text -match '(?m)^Password\s*: (?!\*)\S{20}\s*$')) 'show --reveal menampilkan password acak 20 karakter'

Step 'LANGKAH 8: ubah username "sample-one". Ketik MASTER UJI.'
$result = Invoke-Cm @('edit', 'sample-one', '--username', 'budi-baru')
Report ($result.Code -eq 0) 'edit berhasil'

Step 'LANGKAH 9: cari "budi-baru" (membuktikan perubahan tersimpan). Ketik MASTER UJI.'
$result = Invoke-Cm @('search', 'budi-baru')
Report (($result.Code -eq 0) -and ($result.Text -match 'sample-one')) 'perubahan username tersimpan'

Step 'LANGKAH 10: hapus "sample-two" tetapi jawab "no" (otomatis). Ketik MASTER UJI.'
$result = Invoke-Cm @('delete', 'sample-two') -Stdin 'no'
Report ($result.Code -ne 0) 'hapus dibatalkan bila jawabannya bukan "yes"'

Step 'LANGKAH 11: hapus "sample-two" dengan --yes. Ketik MASTER UJI.'
$result = Invoke-Cm @('delete', 'sample-two', '--yes')
Report ($result.Code -eq 0) 'delete --yes berhasil'

Step 'LANGKAH 12: daftar entri setelah program ditutup dan dibuka lagi. Ketik MASTER UJI.'
$result = Invoke-Cm @('list')
Report (($result.Code -eq 0) -and ($result.Text -match 'sample-one') -and ($result.Text -notmatch 'sample-two') -and ($result.Text -match '1 entry')) 'data tetap ada; entri yang dihapus sudah hilang'
Report (-not (Test-Path ($vault + '.tmp'))) 'tidak ada file .tmp yang tertinggal'
Report (Test-Path ($vault + '.bak')) 'file cadangan .bak ada'

Step 'LANGKAH 13: ganti master password. Ketik MASTER UJI (lama), lalu MASTER BARU dua kali.'
$result = Invoke-Cm @('passwd')
Report ($result.Code -eq 0) 'passwd berhasil'

Step 'LANGKAH 14: buka dengan MASTER UJI (yang LAMA); harus ditolak.'
$result = Invoke-Cm @('list')
Report ($result.Code -ne 0) 'master password lama tidak bisa membuka vault'

Step 'LANGKAH 15: buka dengan MASTER BARU; data harus utuh.'
$result = Invoke-Cm @('list')
Report (($result.Code -eq 0) -and ($result.Text -match 'sample-one')) 'master password baru membuka vault dan data utuh'

Step 'LANGKAH 16: buka file cadangan .bak dengan MASTER UJI (yang LAMA); harus ditolak.'
$result = Invoke-Cm @('check') -Vault ($vault + '.bak')
Report ($result.Code -ne 0) 'file .bak juga tidak bisa dibuka dengan password lama'

Remove-Item -Recurse -Force $dir

Write-Host ''
Write-Host '----------------------------------------'
if ($script:failed -eq 0) {
    Write-Host 'HASIL: semua pemeriksaan LULUS. CP3 selesai.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum lanjut ke CP4.' -f $script:failed) -ForegroundColor Red
exit 1
