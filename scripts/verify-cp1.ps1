# CP1 - Checks the password/PIN generator: automated tests plus a few command checks.
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp1.ps1
#
# The script builds the program, runs "cargo test", then tries the cm commands with random data.
# No file is changed and nothing is saved.

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

Write-Host 'CP1 - pemeriksaan generator'
Write-Host '---------------------------'

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = '.\target\debug\cm.exe'

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus'

# gen --length 20 must print exactly 20 characters (the password is the first stdout line).
$password = @(& $exe gen --length 20 2>$null)[0]
Report ($password.Length -eq 20) ('gen --length 20 menghasilkan {0} karakter' -f $password.Length)

# --no-ambiguous must never print 0 O 1 l I (100 tries; -cmatch is case-sensitive).
$leaks = 0
for ($i = 0; $i -lt 100; $i++) {
    if (@(& $exe gen --length 64 --no-ambiguous 2>$null)[0] -cmatch '[0O1lI]') { $leaks++ }
}
Report ($leaks -eq 0) ('--no-ambiguous: {0} dari 100 hasil memuat karakter mirip' -f $leaks)

# pin --length 6 must print 6 digits.
$pin = @(& $exe pin --length 6 2>$null)[0]
Report ($pin -match '^[0-9]{6}$') ('pin --length 6 menghasilkan "{0}"' -f $pin)

# --group 4 prints groups of 4 characters separated by spaces.
$grouped = @(& $exe gen --length 16 --group 4 2>$null)[0]
Report ($grouped -match '^\S{4} \S{4} \S{4} \S{4}$') '--group 4 memecah 16 karakter menjadi 4 kelompok'

# Turning every character type off must be rejected with a non-zero exit code.
& $exe gen --no-upper --no-lower --no-digits --no-symbols 2>$null | Out-Null
Report ($LASTEXITCODE -ne 0) 'semua jenis karakter dimatikan ditolak'

Write-Host '---------------------------'
if ($script:failed -eq 0) {
    Write-Host 'HASIL: semua pemeriksaan LULUS. CP1 selesai.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum lanjut ke CP2.' -f $script:failed) -ForegroundColor Red
exit 1
