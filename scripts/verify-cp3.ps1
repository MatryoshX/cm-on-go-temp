# CP3 - Cek pengelolaan credential: tes otomatis dan siklus tambah, cari, ubah, hapus, ganti master password.
#
# Cara menjalankan (dari folder proyek, di PowerShell):
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp3.ps1
#
# PENTING: skrip ini membuat vault UJI di folder TEMP (bukan vault aslimu) dan akan sekitar
# 21 kali meminta password. Karang SEKARANG tiga password uji, lalu pakai terus:
#   MASTER UJI   : misalnya "uji-coba-12345"   (minimal 12 karakter)
#   MASTER BARU  : misalnya "uji-baru-67890"   (minimal 12 karakter, harus beda dari MASTER UJI)
#   PASSWORD ENTRI : misalnya "entri-uji-1"    (bebas)
# JANGAN pakai password aslimu. Password diketik di prompt tersembunyi (tidak tampil di layar)
# dan tidak pernah dibaca skrip. Jika salah ketik, skrip melaporkan [GAGAL]; jalankan ulang
# (vault uji dibuat dari awal setiap kali).

# Pindah ke folder proyek (satu tingkat di atas folder scripts).
Set-Location (Join-Path $PSScriptRoot '..')

$script:gagal = 0

function Lapor {
    param([bool]$Lulus, [string]$Pesan)
    if ($Lulus) {
        Write-Host ("[OK]    {0}" -f $Pesan) -ForegroundColor Green
    } else {
        Write-Host ("[GAGAL] {0}" -f $Pesan) -ForegroundColor Red
        $script:gagal++
    }
}

function Langkah {
    param([string]$Teks)
    Write-Host ''
    Write-Host ('>> ' + $Teks) -ForegroundColor Cyan
}

# Menjalankan cm pada vault uji. Prompt password tampil di layar (dibaca langsung dari
# konsol); yang ditangkap hanya teks keluaran, lengkap dengan kode keluarnya.
function Jalankan {
    param([string[]]$Argumen, [string]$Vault = $script:vault, [string]$Masukan = $null)
    if ($null -ne $Masukan) {
        $teks = $Masukan | & $script:exe --vault $Vault @Argumen 2>&1 | ForEach-Object { "$_" }
    } else {
        $teks = & $script:exe --vault $Vault @Argumen 2>&1 | ForEach-Object { "$_" }
    }
    return [pscustomobject]@{ Kode = $LASTEXITCODE; Teks = ($teks -join "`n") }
}

Write-Host 'CP3 - pemeriksaan pengelolaan credential'
Write-Host '----------------------------------------'

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = '.\target\debug\cm.exe'

& cargo test --quiet
Lapor ($LASTEXITCODE -eq 0) 'cargo test lulus'

$dir = Join-Path $env:TEMP 'cm-verify-cp3'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null
$vault = Join-Path $dir 'vault.cmv'

Langkah 'LANGKAH 1: buat vault uji. Ketik MASTER UJI, lalu ketik lagi yang sama.'
$h = Jalankan @('init', '--target-ms', '300')
Lapor (($h.Kode -eq 0) -and (Test-Path $vault)) 'init membuat vault uji'

Langkah 'LANGKAH 2: tambah entri "contoh-satu" dengan password acak. Ketik MASTER UJI.'
$h = Jalankan @('add', 'contoh-satu', '--username', 'budi', '--url', 'https://contoh.test', '--generate')
Lapor ($h.Kode -eq 0) 'add --generate berhasil'

Langkah 'LANGKAH 3: tambah entri "contoh-dua" dengan password diketik. Ketik MASTER UJI, lalu PASSWORD ENTRI dua kali.'
$h = Jalankan @('add', 'contoh-dua', '--username', 'sari')
Lapor ($h.Kode -eq 0) 'add dengan password dari prompt berhasil'

Langkah 'LANGKAH 4: daftar entri. Ketik MASTER UJI.'
$h = Jalankan @('list')
Lapor (($h.Kode -eq 0) -and ($h.Teks -match 'contoh-satu') -and ($h.Teks -match 'contoh-dua') -and ($h.Teks -match '2 entri')) 'list menampilkan kedua entri'
Lapor ($h.Teks -notmatch 'Password') 'list tidak memuat password'

Langkah 'LANGKAH 5: cari "budi". Ketik MASTER UJI.'
$h = Jalankan @('search', 'budi')
Lapor (($h.Kode -eq 0) -and ($h.Teks -match 'contoh-satu') -and ($h.Teks -notmatch 'contoh-dua')) 'search menemukan hanya entri yang cocok'

Langkah 'LANGKAH 6: tampilkan "contoh-dua" tanpa --reveal. Ketik MASTER UJI.'
$h = Jalankan @('show', 'contoh-dua')
Lapor (($h.Kode -eq 0) -and ($h.Teks -match '(?m)^Password\s*: \*{8}')) 'show menyembunyikan password'

Langkah 'LANGKAH 7: tampilkan "contoh-satu" dengan --reveal. Ketik MASTER UJI.'
$h = Jalankan @('show', 'contoh-satu', '--reveal')
Lapor (($h.Kode -eq 0) -and ($h.Teks -match '(?m)^Password\s*: (?!\*)\S{20}\s*$')) 'show --reveal menampilkan password acak 20 karakter'

Langkah 'LANGKAH 8: ubah username "contoh-satu". Ketik MASTER UJI.'
$h = Jalankan @('edit', 'contoh-satu', '--username', 'budi-baru')
Lapor ($h.Kode -eq 0) 'edit berhasil'

Langkah 'LANGKAH 9: cari "budi-baru" (membuktikan perubahan tersimpan). Ketik MASTER UJI.'
$h = Jalankan @('search', 'budi-baru')
Lapor (($h.Kode -eq 0) -and ($h.Teks -match 'contoh-satu')) 'perubahan username tersimpan'

Langkah 'LANGKAH 10: hapus "contoh-dua" tetapi jawab "tidak" (otomatis). Ketik MASTER UJI.'
$h = Jalankan @('delete', 'contoh-dua') -Masukan 'tidak'
Lapor ($h.Kode -ne 0) 'hapus dibatalkan bila jawabannya bukan "ya"'

Langkah 'LANGKAH 11: hapus "contoh-dua" dengan --yes. Ketik MASTER UJI.'
$h = Jalankan @('delete', 'contoh-dua', '--yes')
Lapor ($h.Kode -eq 0) 'delete --yes berhasil'

Langkah 'LANGKAH 12: daftar entri setelah program ditutup dan dibuka lagi. Ketik MASTER UJI.'
$h = Jalankan @('list')
Lapor (($h.Kode -eq 0) -and ($h.Teks -match 'contoh-satu') -and ($h.Teks -notmatch 'contoh-dua') -and ($h.Teks -match '1 entri')) 'data tetap ada; entri yang dihapus sudah hilang'
Lapor (-not (Test-Path ($vault + '.tmp'))) 'tidak ada file .tmp yang tertinggal'
Lapor (Test-Path ($vault + '.bak')) 'file cadangan .bak ada'

Langkah 'LANGKAH 13: ganti master password. Ketik MASTER UJI (lama), lalu MASTER BARU dua kali.'
$h = Jalankan @('passwd')
Lapor ($h.Kode -eq 0) 'passwd berhasil'

Langkah 'LANGKAH 14: buka dengan MASTER UJI (yang LAMA); harus ditolak.'
$h = Jalankan @('list')
Lapor ($h.Kode -ne 0) 'master password lama tidak bisa membuka vault'

Langkah 'LANGKAH 15: buka dengan MASTER BARU; data harus utuh.'
$h = Jalankan @('list')
Lapor (($h.Kode -eq 0) -and ($h.Teks -match 'contoh-satu')) 'master password baru membuka vault dan data utuh'

Langkah 'LANGKAH 16: buka file cadangan .bak dengan MASTER UJI (yang LAMA); harus ditolak.'
$h = Jalankan @('check') -Vault ($vault + '.bak')
Lapor ($h.Kode -ne 0) 'file .bak juga tidak bisa dibuka dengan password lama'

Remove-Item -Recurse -Force $dir

Write-Host ''
Write-Host '----------------------------------------'
if ($script:gagal -eq 0) {
    Write-Host 'HASIL: semua pemeriksaan LULUS. CP3 selesai.' -ForegroundColor Green
    exit 0
} else {
    Write-Host ("HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum lanjut ke CP4." -f $script:gagal) -ForegroundColor Red
    exit 1
}
