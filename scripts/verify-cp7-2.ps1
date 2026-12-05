# CP7.2 - Checks the verification scripts themselves: fmt, clippy, tests, version, and that every
# script in scripts\ parses, is ASCII-only, follows the language convention, and no longer
# matches the old Indonesian program text. verify-cp0 and verify-cp1 (no typing needed) are
# really run.
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp7-2.ps1
#
# The script asks for no password and uses no vault. The scripts that need typing (verify-cp2
# through verify-cp7-1) are run by the owner one by one; see APPLY.md.

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

# Names and test data from the Indonesian-named scripts (1.0.0 and 1.0.1); none may come back.
# Matched case-sensitively, so the lowercase words in the Indonesian messages do not count.
$oldNames = '\b(Lapor|Langkah|Jalankan|Minta|Cek-Alat)\b|\$(gagal|rekam|keluar|proses|salinan|aliran|klien|pembaca|ekspor)\b|contoh-(satu|dua|tiga|web)|tidak-ada|sebelum-uji|tes-sentinel'
# Program and page texts from version 1.0.0, which were Indonesian.
$oldProgramText = 'Waktu membuka|Tidak ada aktivitas|Import selesai|File export valid|Kunci dan keluar|Huruf besar'
# Common Indonesian words; none may appear in comments.
$indonesianWords = '\b(yang|dan|tidak|untuk|dengan|dari|bila|sudah|salah|benar|rahasia|entri|jeda|kosong|gagal|terkunci)\b'

Write-Host 'CP7.2 - pemeriksaan skrip verifikasi'
Write-Host '------------------------------------'
Write-Host 'Skrip ini tidak meminta password dan tidak memakai vault.'

& cargo fmt --check
Report ($LASTEXITCODE -eq 0) 'cargo fmt --check bersih'

& cargo clippy --all-targets --quiet -- -D warnings
Report ($LASTEXITCODE -eq 0) 'cargo clippy --all-targets -D warnings bersih'

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus (tes unit dan tes integrasi)'

$cargoVersion = Get-CargoVersion
Report ([version]$cargoVersion -ge [version]'1.0.2') ('Cargo.toml berversi 1.0.2 atau lebih baru ({0})' -f $cargoVersion)

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$run = Capture '.\target\debug\cm.exe' @('--version')
Report (($run.Code -eq 0) -and ($run.Text.Trim() -eq "cm $cargoVersion")) ('cm.exe melaporkan "{0}"' -f $run.Text.Trim())

Step 'Memeriksa setiap skrip di scripts\ (sintaks, ASCII, bahasa, sisa teks lama)'
$self = 'verify-cp7-2.ps1'
foreach ($script in Get-ChildItem 'scripts' -Filter '*.ps1') {
    $tokens = $null
    $errors = $null
    $null = [System.Management.Automation.Language.Parser]::ParseFile($script.FullName, [ref]$tokens, [ref]$errors)
    Report ($errors.Count -eq 0) ('{0}: sintaks valid' -f $script.Name)
    foreach ($problem in ($errors | Select-Object -First 3)) {
        Write-Host ('        baris {0}: {1}' -f $problem.Extent.StartLineNumber, $problem.Message)
    }

    # Windows PowerShell 5.1 reads a file without a BOM as ANSI, so non-ASCII text would be garbled.
    $nonAscii = @([System.IO.File]::ReadAllBytes($script.FullName) | Where-Object { $_ -gt 127 }).Count
    Report ($nonAscii -eq 0) ('{0}: hanya karakter ASCII' -f $script.Name)

    # This script lists the old names itself, so only the other scripts are checked for them.
    if ($script.Name -eq $self) { continue }
    $leftovers = @(Select-String -Path $script.FullName -Pattern $oldNames, $oldProgramText -CaseSensitive)
    Report ($leftovers.Count -eq 0) ('{0}: tanpa nama Indonesia lama dan tanpa teks program lama ({1} temuan)' -f $script.Name, $leftovers.Count)
    foreach ($hit in ($leftovers | Select-Object -First 3)) {
        Write-Host ('        baris {0}: {1}' -f $hit.LineNumber, $hit.Line.Trim())
    }

    $commentText = ($tokens | Where-Object { $_.Kind -eq 'Comment' } | ForEach-Object { $_.Text }) -join "`n"
    $wordHits = [regex]::Matches($commentText, $indonesianWords, 'IgnoreCase').Count
    Report ($wordHits -eq 0) ('{0}: komentar berbahasa Inggris ({1} kata Indonesia)' -f $script.Name, $wordHits)
}

# The scripts that need no typing are run for real, as a separate process like the owner runs them.
foreach ($name in 'verify-cp0.ps1', 'verify-cp1.ps1') {
    Step ('Menjalankan {0} (tanpa mengetik)' -f $name)
    & powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot $name)
    Report ($LASTEXITCODE -eq 0) ('{0} lulus' -f $name)
}

Write-Record
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP7.2 selesai bila verify-cp2 sampai verify-cp7-1 juga lulus (lihat APPLY.md).' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum melanjutkan.' -f $script:failed) -ForegroundColor Red
exit 1
