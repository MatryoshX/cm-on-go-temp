# CP38 - Packs the release build into the files of a GitHub release.
#
# Run from the project folder, in PowerShell, after `cargo build --release --locked`:
#   powershell -ExecutionPolicy Bypass -File .\scripts\package.ps1
#
# Result in dist\release\:
#   cm-vX.Y.Z-windows-x64.zip   cm.exe, README.txt, LICENSE.txt, THIRD-PARTY-LICENSES.txt
#   SHA256SUMS.txt              checksum of the zip
#   cm.exe                      the same program, so the release workflow can attest it
#   release-notes.md            the CHANGELOG entry and both checksums
# It never touches a vault. -Tag makes it refuse a tag that is not the version in Cargo.toml.
param(
    [string]$Tag = '',
    [string]$Exe = 'target\release\cm.exe'
)

. (Join-Path $PSScriptRoot 'common.ps1')
Set-Location (Join-Path $PSScriptRoot '..')
$root = (Get-Location).Path
$utf8 = New-Object System.Text.UTF8Encoding($false)
$target = 'x86_64-pc-windows-msvc'

function Stop-Packaging {
    param([string]$Message)
    Write-Host ('[GAGAL] ' + $Message) -ForegroundColor Red
    exit 1
}

function Read-Text {
    param([string]$Path)
    return [System.IO.File]::ReadAllText($Path, $utf8).Replace("`r`n", "`n").TrimEnd()
}

function Write-Text {
    param([string]$Path, [string]$Text)
    [System.IO.File]::WriteAllText($Path, $Text + "`n", $utf8)
}

function Get-Sha256 {
    param([string]$Path)
    return (Get-FileHash -Algorithm SHA256 -Path $Path).Hash.ToLowerInvariant()
}

$version = Get-CargoVersion
if (($Tag -ne '') -and ($Tag -cne "v$version")) {
    Stop-Packaging "tag $Tag tidak sama dengan versi di Cargo.toml (v$version)."
}
if (-not (Test-Path $Exe)) {
    Stop-Packaging "$Exe tidak ada. Jalankan dulu: cargo build --release --locked"
}

# CP40: the program must start on a clean Windows, so it may not need the C runtime as a DLL.
if ($Exe -like '*.exe') {
    $imports = @(Get-PeImports $Exe)
    if ($imports.Count -eq 0) { Stop-Packaging "daftar impor $Exe kosong; pemeriksaan tidak bisa dipercaya." }
    $runtime = @($imports | Where-Object { $_ -match '^(vcruntime|msvcp|ucrtbase|api-ms-win-crt-)' })
    if ($runtime.Count -gt 0) {
        Stop-Packaging "$Exe masih butuh $($runtime -join ', '). Periksa .cargo\config.toml dan variabel RUSTFLAGS."
    }
    Write-Host ('[OK]    tanpa DLL runtime C; impor: ' + (($imports | Sort-Object) -join ', ')) -ForegroundColor Green
}

# The CHANGELOG entry of this version, without its heading.
$notes = New-Object System.Collections.Generic.List[string]
$inside = $false
foreach ($line in (Read-Text (Join-Path $root 'CHANGELOG.md')).Split("`n")) {
    if ($line.StartsWith('## ')) { $inside = $line.StartsWith("## $version ") }
    elseif ($inside) { $notes.Add($line) }
}
if (($notes -join '').Trim() -eq '') { Stop-Packaging "CHANGELOG.md tidak punya entri untuk $version." }

$out = Join-Path $root 'dist\release'
$stage = Join-Path $out 'stage'
if (Test-Path $out) {
    # A vault made by trying the program here would be deleted with the folder.
    $vaults = @(Get-ChildItem -Path $out -Recurse -Directory -Force | Where-Object { $_.Name -eq 'vault' })
    if ($vaults.Count -gt 0) {
        Stop-Packaging "ada folder vault di $($vaults[0].FullName). Pindahkan atau hapus dulu."
    }
    Remove-Item $out -Recurse -Force
}
New-Item -ItemType Directory -Force $stage | Out-Null

# Licenses of every library that is built into the Windows program.
$cargoHome = $env:CARGO_HOME
if (-not $cargoHome) { $cargoHome = Join-Path $HOME '.cargo' }
$registry = Join-Path $cargoHome 'registry\src'

$tree = & cargo tree --locked --edges normal --target $target --prefix none --format '{p}|{l}'
if ($LASTEXITCODE -ne 0) { Stop-Packaging 'cargo tree gagal.' }
$packages = @($tree | ForEach-Object {
        if ($_ -match '^(\S+) v(\S+)[^|]*\|(.*)$') {
            if ($Matches[1] -ne 'cm') {
                '{0}|{1}|{2}' -f $Matches[1], $Matches[2], ($Matches[3] -replace ' \(\*\)$', '')
            }
        }
    } | Sort-Object -Unique)
if ($packages.Count -eq 0) { Stop-Packaging 'daftar pustaka kosong.' }

$text = New-Object System.Text.StringBuilder
function Add-Section {
    param([string]$Title, [string]$Body)
    [void]$text.Append("`n" + ('=' * 78) + "`n" + $Title + "`n" + ('=' * 78) + "`n`n" + $Body + "`n")
}

[void]$text.Append("Third-party material built into cm.exe $version`n`n")
[void]$text.Append("Fonts: Atkinson Hyperlegible Next and Mono, IBM Plex Sans JP (as CM Sans JP), BIZ UDPGothic, SIL Open Font License 1.1 (text below).`n")
[void]$text.Append("Passphrase words: EFF Large Wordlist, Electronic Frontier Foundation, CC BY 3.0 US`n")
[void]$text.Append("  https://www.eff.org/dice  https://creativecommons.org/licenses/by/3.0/us/`n")
[void]$text.Append("Kanji list: joyo kanji taken from KANJIDIC2, Electronic Dictionary Research and`n")
[void]$text.Append("  Development Group, CC BY-SA 4.0  https://www.edrdg.org/wiki/index.php/KANJIDIC_Project`n")
[void]$text.Append("Service icons: Simple Icons, CC0 1.0. Trademarks belong to their owners.`n")
[void]$text.Append("The Rust standard library: MIT OR Apache-2.0.`n`n")
[void]$text.Append("Rust libraries ($($packages.Count)):`n")
foreach ($package in $packages) {
    $name, $number, $license = $package.Split('|')
    [void]$text.Append("  $name $number ($license)`n")
}
Add-Section 'Fonts - OFL 1.1' (Read-Text (Join-Path $root 'src\gui\assets\OFL.txt'))

# Some published libraries ship without a license file. They get the standard text of a license
# they offer; a library that offers neither stops the packaging.
$withoutFile = @{ 'Apache-2.0' = @(); 'BSL-1.0' = @() }
# Many libraries carry the very same license text; each text is printed once, under all their names.
$sections = [ordered]@{}
foreach ($package in $packages) {
    $name, $number, $license = $package.Split('|')
    $folder = Get-ChildItem -Path $registry -Directory | ForEach-Object { Join-Path $_.FullName "$name-$number" } |
        Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $folder) { Stop-Packaging "sumber $name $number tidak ditemukan di $registry." }
    $files = @(Get-ChildItem -Path $folder |
        Where-Object { $_.Name -match '^(LICEN[CS]E|COPYING|COPYRIGHT|NOTICE|UNLICENSE)' } |
        ForEach-Object {
            if ($_.PSIsContainer) { Get-ChildItem -Path $_.FullName -Recurse -File } else { $_ }
        } | Sort-Object FullName)
    if ($files.Count -eq 0) {
        $standard = $withoutFile.Keys | Where-Object { $license -match [regex]::Escape($_) } | Select-Object -First 1
        if (-not $standard) { Stop-Packaging "$name $number ($license) tidak punya berkas lisensi." }
        $withoutFile[$standard] += "$name $number"
        continue
    }
    foreach ($file in $files) {
        $body = Read-Text $file.FullName
        if (-not $sections.Contains($body)) { $sections[$body] = New-Object System.Collections.Generic.List[string] }
        $sections[$body].Add(('{0} {1} - {2}' -f $name, $number, $file.Name))
    }
}
foreach ($entry in $sections.GetEnumerator()) {
    Add-Section ($entry.Value -join "`n") $entry.Key
}
foreach ($standard in ($withoutFile.Keys | Sort-Object)) {
    $body = "Applies to these libraries, which are published without a license file:`n  " +
        ($withoutFile[$standard] -join "`n  ") + "`n`n" +
        (Read-Text (Join-Path $root "scripts\licenses\$standard.txt"))
    Add-Section "$standard (standard text)" $body
}

$program = if ($Exe -like '*.exe') { 'cm.exe' } else { 'cm' }
Copy-Item $Exe (Join-Path $stage $program)
Copy-Item 'scripts\usb-readme.txt' (Join-Path $stage 'README.txt')
Copy-Item 'LICENSE' (Join-Path $stage 'LICENSE.txt')
Write-Text (Join-Path $stage 'THIRD-PARTY-LICENSES.txt') $text.ToString().TrimEnd()

$zipName = "cm-v$version-windows-x64.zip"
$zip = Join-Path $out $zipName
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip

# Smoke test of what people will download: unpack the zip and run the program from there.
$check = Join-Path ([System.IO.Path]::GetTempPath()) ('cm-package-' + [guid]::NewGuid().ToString('N'))
try {
    Expand-Archive -Path $zip -DestinationPath $check
    foreach ($name in @($program, 'README.txt', 'LICENSE.txt', 'THIRD-PARTY-LICENSES.txt')) {
        if (-not (Test-Path (Join-Path $check $name))) { Stop-Packaging "$name tidak ada di dalam zip." }
    }
    $unpacked = Join-Path $check $program
    if ($program -eq 'cm') { & chmod +x $unpacked }
    $run = Capture $unpacked @('--version')
    if (($run.Code -ne 0) -or ($run.Text -notmatch ('\b' + [regex]::Escape($version) + '\b'))) {
        Stop-Packaging "program di dalam zip tidak menyebut versi $version."
    }
    $run = Capture $unpacked @('gen', '--length', '24')
    if ($run.Code -ne 0) { Stop-Packaging 'program di dalam zip gagal membuat password.' }
} finally {
    if (Test-Path $check) { Remove-Item $check -Recurse -Force }
}

Copy-Item (Join-Path $stage $program) (Join-Path $out $program)
Remove-Item $stage -Recurse -Force

$zipHash = Get-Sha256 $zip
$programHash = Get-Sha256 (Join-Path $out $program)
Write-Text (Join-Path $out 'SHA256SUMS.txt') "$zipHash  $zipName"
Write-Text (Join-Path $out 'release-notes.md') (@(
        ($notes -join "`n").Trim()
        ''
        '## Checksum (SHA-256)'
        ''
        "- ``$zipName``: ``$zipHash``"
        "- ``cm.exe`` (di dalam zip): ``$programHash``"
        ''
        '`cm.exe` tidak ditandatangani digital, jadi Windows SmartScreen bisa memperingatkan.'
    ) -join "`n")

Write-Host ('[OK]    {0} ({1} pustaka, lisensi disertakan)' -f $zipName, $packages.Count) -ForegroundColor Green
Write-Host ('        SHA-256 zip    : ' + $zipHash)
Write-Host ('        SHA-256 cm.exe : ' + $programHash)
Write-Host ('        Hasil di       : ' + $out)
exit 0
