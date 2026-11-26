# CP1 - Cek generator password/PIN: tes otomatis dan beberapa uji perintah.
#
# Cara menjalankan (dari folder proyek, di PowerShell):
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp1.ps1
#
# Skrip ini membangun program, menjalankan "cargo test", lalu mencoba perintah cm
# dengan data acak. Tidak ada file yang diubah dan tidak ada yang disimpan.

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

Write-Host 'CP1 - pemeriksaan generator'
Write-Host '---------------------------'

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = '.\target\debug\cm.exe'

& cargo test --quiet
Lapor ($LASTEXITCODE -eq 0) 'cargo test lulus'

# gen --length 20 harus menghasilkan tepat 20 karakter.
$keluar = & $exe gen --length 20 2>$null
$pw = @($keluar)[0]
Lapor ($pw.Length -eq 20) ('gen --length 20 menghasilkan {0} karakter' -f $pw.Length)

# --no-ambiguous tidak boleh pernah menghasilkan 0 O 1 l I (100 kali percobaan).
$bocor = 0
for ($i = 0; $i -lt 100; $i++) {
    $keluar = & $exe gen --length 64 --no-ambiguous 2>$null
    if (@($keluar)[0] -cmatch '[0O1lI]') { $bocor++ }
}
Lapor ($bocor -eq 0) ('--no-ambiguous: {0} dari 100 hasil memuat karakter mirip' -f $bocor)

# pin --length 6 harus menghasilkan 6 digit angka.
$keluar = & $exe pin --length 6 2>$null
$pin = @($keluar)[0]
Lapor ($pin -match '^[0-9]{6}$') ('pin --length 6 menghasilkan "{0}"' -f $pin)

# --group 4 menghasilkan kelompok 4 karakter dipisah spasi.
$keluar = & $exe gen --length 16 --group 4 2>$null
Lapor (@($keluar)[0] -match '^\S{4} \S{4} \S{4} \S{4}$') '--group 4 memecah 16 karakter menjadi 4 kelompok'

# Semua jenis karakter dimatikan harus ditolak dengan kode keluar bukan nol.
& $exe gen --no-upper --no-lower --no-digits --no-symbols 2>$null | Out-Null
Lapor ($LASTEXITCODE -ne 0) 'semua jenis karakter dimatikan ditolak'

Write-Host '---------------------------'
if ($script:gagal -eq 0) {
    Write-Host 'HASIL: semua pemeriksaan LULUS. CP1 selesai.' -ForegroundColor Green
    exit 0
} else {
    Write-Host ("HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum lanjut ke CP2." -f $script:gagal) -ForegroundColor Red
    exit 1
}
