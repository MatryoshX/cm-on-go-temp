# CP0 - Checks that the required tools are installed and that the project builds.
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp0.ps1
#
# The script only READS tool versions and runs "cargo build". Nothing is installed or changed.

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

# Reports the version of a tool on the PATH. A missing optional tool only gives an [INFO] line.
function Test-Tool {
    param([string]$Label, [string]$Command, [bool]$Required = $true)
    if ($null -eq (Get-Command $Command -ErrorAction SilentlyContinue)) {
        if ($Required) {
            Report $false ("{0}: perintah '{1}' tidak ditemukan" -f $Label, $Command)
        } else {
            Write-Host ("[INFO]  {0}: perintah '{1}' tidak ditemukan (opsional)" -f $Label, $Command) -ForegroundColor Yellow
        }
        return
    }
    $version = & $Command --version 2>&1 | Select-Object -First 1
    Report $true ('{0}: {1}' -f $Label, $version)
}

Write-Host 'CP0 - pemeriksaan lingkungan'
Write-Host '----------------------------'
Test-Tool -Label 'Rust compiler' -Command 'rustc'
Test-Tool -Label 'Cargo' -Command 'cargo'
Test-Tool -Label 'Git' -Command 'git'
Test-Tool -Label 'VSCode (perintah code)' -Command 'code' -Required $false

if (Get-Command cargo -ErrorAction SilentlyContinue) {
    Write-Host ''
    Write-Host 'Mencoba build proyek (ini juga menguji Build Tools / linker)...'
    & cargo build --quiet
    if ($LASTEXITCODE -eq 0) {
        Report $true 'cargo build berhasil'
        $run = Capture 'cargo' @('run', '--quiet', '--', '--version')
        Report (($run.Code -eq 0) -and ($run.Text -match '^cm \d+\.\d+\.\d+')) ('program berjalan: {0}' -f $run.Text.Trim())
    } else {
        Report $false 'cargo build gagal. Lihat bagian "Masalah umum" di docs\SETUP-WINDOWS.md'
    }
}

Write-Host '----------------------------'
if ($script:failed -eq 0) {
    Write-Host 'HASIL: semua pemeriksaan wajib LULUS. CP0 selesai.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum lanjut ke CP1.' -f $script:failed) -ForegroundColor Red
exit 1
