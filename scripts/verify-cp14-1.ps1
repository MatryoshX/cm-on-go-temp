# CP14.1 - Checks the dependency audit fix: version, Cargo.lock, audit.yml, and cargo audit.
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp14-1.ps1
#
# No typing and no vault: this CP changes no program code. Everything here is automatic.
# What happens on GitHub (the CI result, the first run of audit.yml) cannot be checked from
# here; APPLY.md lists those steps (G1-G3).

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

# The version of one package in Cargo.lock ('' when it is not there).
function Get-LockVersion {
    param([string]$Name)
    $lock = Get-Content 'Cargo.lock' -Raw
    $m = [regex]::Match($lock, '(?m)^name = "' + [regex]::Escape($Name) + '"\r?\nversion = "([^"]+)"')
    if ($m.Success) { return $m.Groups[1].Value }
    return ''
}

Write-Host 'CP14.1 - pemeriksaan koreksi audit dependensi'
Write-Host '---------------------------------------------'

& .\scripts\check.ps1
Report ($LASTEXITCODE -eq 0) 'scripts\check.ps1 lulus (format, lint, tes, versi, pohon bersih)'

$cargoVersion = Get-CargoVersion
Report ([version]$cargoVersion -ge [version]'2.0.2') ('Cargo.toml berversi 2.0.2 atau lebih baru ({0})' -f $cargoVersion)

# serde_json 1.0.157 fixes all three advisories; 1.0.229 of the serde crates was yanked.
$json = Get-LockVersion 'serde_json'
Report (($json -ne '') -and ([version]$json -ge [version]'1.0.157')) ('serde_json di Cargo.lock 1.0.157 atau lebih baru ({0})' -f $json)
foreach ($name in @('serde', 'serde_core', 'serde_derive')) {
    $v = Get-LockVersion $name
    Report (($v -ne '') -and ($v -ne '1.0.229')) ('{0} di Cargo.lock bukan 1.0.229 yang ditarik ({1})' -f $name, $v)
}

Report (Test-Path '.github\workflows\audit.yml') '.github\workflows\audit.yml ada'
$audit = Get-Content '.github\workflows\audit.yml' -Raw
Report (($audit -match 'schedule:') -and ($audit -match 'workflow_dispatch:')) 'audit.yml berjalan terjadwal dan bisa dijalankan manual'
Report (($audit -match 'contents: read') -and ($audit -match '--locked') -and ($audit -match 'cargo-audit audit')) 'audit.yml: izin hanya-baca, cargo install --locked, memanggil cargo-audit'

# cargo audit is optional on this computer (APPLY.md, A1). Without it this is not a failure.
if (Get-Command cargo-audit -ErrorAction SilentlyContinue) {
    $run = Capture 'cargo' @('audit', '--deny', 'warnings')
    Report ($run.Code -eq 0) 'cargo audit --deny warnings bersih'
} else {
    Write-Host '[LEWAT] cargo-audit belum terpasang; jalankan langkah A1 di APPLY.md.' -ForegroundColor Yellow
}

Write-Record
if ($script:failed -eq 0) {
    Write-Host 'HASIL: semua pemeriksaan LULUS.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL.' -f $script:failed) -ForegroundColor Red
exit 1
