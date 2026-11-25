# CP0 - Cek apakah alat yang dibutuhkan sudah terpasang dan proyek bisa di-build.
#
# Cara menjalankan (dari folder proyek, di PowerShell):
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp0.ps1
#
# Skrip ini hanya MEMBACA versi alat dan menjalankan "cargo build".
# Tidak ada yang diinstal atau diubah di komputermu.

# Pindah ke folder proyek (satu tingkat di atas folder scripts).
Set-Location (Join-Path $PSScriptRoot '..')

$script:gagal = 0

function Cek-Alat {
    param(
        [string]$Nama,
        [string]$Perintah,
        [bool]$Wajib = $true
    )
    $cmd = Get-Command $Perintah -ErrorAction SilentlyContinue
    if ($null -eq $cmd) {
        if ($Wajib) {
            Write-Host ("[GAGAL] {0}: perintah '{1}' tidak ditemukan" -f $Nama, $Perintah) -ForegroundColor Red
            $script:gagal++
        } else {
            Write-Host ("[INFO]  {0}: perintah '{1}' tidak ditemukan (opsional)" -f $Nama, $Perintah) -ForegroundColor Yellow
        }
        return
    }
    $versi = & $Perintah --version 2>&1 | Select-Object -First 1
    Write-Host ("[OK]    {0}: {1}" -f $Nama, $versi) -ForegroundColor Green
}

Write-Host 'CP0 - pemeriksaan lingkungan'
Write-Host '----------------------------'
Cek-Alat -Nama 'Rust compiler' -Perintah 'rustc'
Cek-Alat -Nama 'Cargo' -Perintah 'cargo'
Cek-Alat -Nama 'Git' -Perintah 'git'
Cek-Alat -Nama 'VSCode (perintah code)' -Perintah 'code' -Wajib $false

if (Get-Command cargo -ErrorAction SilentlyContinue) {
    Write-Host ''
    Write-Host 'Mencoba build proyek (ini juga menguji Build Tools / linker)...'
    & cargo build --quiet
    if ($LASTEXITCODE -eq 0) {
        Write-Host '[OK]    cargo build berhasil' -ForegroundColor Green
        & cargo run --quiet
    } else {
        Write-Host '[GAGAL] cargo build gagal. Lihat bagian "Masalah umum" di docs\SETUP-WINDOWS.md' -ForegroundColor Red
        $script:gagal++
    }
}

Write-Host '----------------------------'
if ($script:gagal -eq 0) {
    Write-Host 'HASIL: semua pemeriksaan wajib LULUS. CP0 selesai.' -ForegroundColor Green
    exit 0
} else {
    Write-Host ("HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum lanjut ke CP1." -f $script:gagal) -ForegroundColor Red
    exit 1
}
