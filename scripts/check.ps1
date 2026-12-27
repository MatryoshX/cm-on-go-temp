# CP14 - The one definition of "passes": format, lint, tests, version, and an untouched tree.
# CI runs this same script, so "passes here" and "passes on GitHub" mean the same thing.
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\check.ps1
#
# It needs no typing and never touches a real vault (the tests make their own test vaults in
# the TEMP folder). Exit code 0 = everything passed, 1 = at least one check failed.

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

# The files `git status` reports. The checks must leave them exactly as they found them.
function Get-TreeState {
    return ((& git status --porcelain) -join "`n")
}

Write-Host 'check - pemeriksaan satu perintah (format, lint, tes, versi)'
Write-Host '------------------------------------------------------------'
$treeBefore = Get-TreeState

$rustc = (& rustc --version)
Write-Host $rustc
$pinned = (Select-String -Path 'rust-toolchain.toml' -Pattern '^channel = "([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
Report ($rustc -match ('^rustc ' + [regex]::Escape($pinned) + ' ')) ('rustc sama dengan versi di rust-toolchain.toml ({0})' -f $pinned)

& cargo fmt --check
Report ($LASTEXITCODE -eq 0) 'cargo fmt --check bersih'

& cargo clippy --locked --all-targets --quiet -- -D warnings
Report ($LASTEXITCODE -eq 0) 'cargo clippy --all-targets -D warnings bersih'

& cargo test --locked --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus (tes unit dan tes integrasi)'

# One version, three places: Cargo.toml, the top CHANGELOG entry, and the program itself.
$cargoVersion = Get-CargoVersion
$top = Select-String -Path 'CHANGELOG.md' -Pattern '^## (\d+\.\d+\.\d+) ' | Select-Object -First 1
$changelogVersion = ''
if ($null -ne $top) { $changelogVersion = $top.Matches[0].Groups[1].Value }
Report ($cargoVersion -eq $changelogVersion) ('versi Cargo.toml ({0}) sama dengan entri teratas CHANGELOG.md ({1})' -f $cargoVersion, $changelogVersion)

# Only the top entry may still wait for its date; every older one has its commit date.
$undated = @(Select-String -Path 'CHANGELOG.md' -Pattern '^## ' | Select-Object -Skip 1 |
    Where-Object { $_.Line -notmatch ' - \d{4}-\d{2}-\d{2}$' })
Report ($undated.Count -eq 0) ('entri CHANGELOG.md di bawah yang teratas sudah bertanggal ({0} belum)' -f $undated.Count)

$run = Capture 'cargo' @('run', '--locked', '--quiet', '--', '--version')
Report (($run.Code -eq 0) -and ($run.Text -match ('\b' + [regex]::Escape($cargoVersion) + '\b'))) ('cm --version menyebut {0}' -f $cargoVersion)

# Nothing above may create or change a file in the project (a build artifact outside
# .gitignore, a rewritten Cargo.lock, a test that leaves a file behind).
Report ($treeBefore -eq (Get-TreeState)) 'pemeriksaan tidak mengubah berkas apa pun di folder proyek'

Write-Record
if ($script:failed -eq 0) {
    Write-Host 'HASIL: semua pemeriksaan LULUS.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL.' -f $script:failed) -ForegroundColor Red
exit 1
