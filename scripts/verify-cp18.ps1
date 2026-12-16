# CP18 - Checks the icons: check.ps1, the page, script, style sheet, and icon data served by the real
# server, the icon field through the API, and the real window (icon buttons, picker, matching, letters).
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp18.ps1
#
# The script only uses a COPY of the test fixture in the TEMP folder (never the real vault). The fixture
# password is fixed and printed below; nothing of yours is typed.
#
# Part 1: scripts\check.ps1 and the version (no typing).
# Part 2: server checks without typing (assets, icon data, the icon field of add/edit/entries).
# Part 3: the real window, steps T1-T9 (type the fixture password on the page).
#
# What happens on GitHub (the CI result) cannot be checked from here; APPLY.md lists that step (G1).

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

$fixturePassword = 'test-master-12345'

Write-Host 'CP18 - pemeriksaan ikon'
Write-Host '-----------------------'
Write-Host ('Tidak ada password milikmu yang dipakai. Vault uji berasal dari fixture; passwordnya tetap: {0}' -f $fixturePassword)
Write-Host ''
Write-Host '===== BAGIAN 1 - OTOMATIS (tanpa mengetik) =====' -ForegroundColor Cyan

& .\scripts\check.ps1
Report ($LASTEXITCODE -eq 0) 'scripts\check.ps1 lulus (format, lint, tes, versi, pohon bersih)'

$cargoVersion = Get-CargoVersion
Report ([version]$cargoVersion -ge [version]'2.4.0') ('Cargo.toml berversi 2.4.0 atau lebih baru ({0})' -f $cargoVersion)

$fixture = Join-Path (Get-Location).Path 'tests\fixtures\v2-vault.cmv'
Report (Test-Path $fixture) 'fixture tests\fixtures\v2-vault.cmv ada'

$iconFile = Join-Path (Get-Location).Path 'src\web\assets\icons.json'
$iconBytes = (Get-Item $iconFile).Length
Report (($iconBytes -gt 200000) -and ($iconBytes -lt 286720)) ('icons.json berukuran {0} byte (diharapkan sekitar 252301, batas 286720)' -f $iconBytes)

& cargo build --locked --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\debug\cm.exe').Path

$dir = Join-Path $env:TEMP 'cm-verify-cp18'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null

# --- Part 2: server checks without typing ---
Write-Host ''
Write-Host '===== BAGIAN 2 - SERVER (tanpa mengetik) =====' -ForegroundColor Cyan
$apiVault = Join-Path $dir 'api\vault.cmv'
New-Item -ItemType Directory -Force (Split-Path $apiVault) | Out-Null
Copy-Item $fixture $apiVault

$server = Start-UiServer -Exe $exe -Vault $apiVault -Dir $dir
try {
    Report (($server.Port -gt 0) -and ($server.Token.Length -eq 64)) 'server berjalan'
    if ($server.Port -gt 0) {
        $port = $server.Port
        $host127 = @("Host: 127.0.0.1:$port")

        $reply = Send-Request $port 'GET' '/' $host127
        Report (($reply.Status -eq 200) -and ($reply.Text -match 'id="icon-panel"') -and ($reply.Text -match 'id="f-icon-choose"') -and ($reply.Text -match 'id="f-icon-auto"')) 'halaman memuat baris Icon dan panel pemilih di form'
        Report ($reply.Text -match 'id="icon-search" form="no-form"') 'kolom cari ikon berada di luar form entri (Enter tidak menyimpan)'
        foreach ($id in @('d-reveal', 'd-copy', 'd-qr-btn', 'd-key-reveal', 'd-key-copy', 'd-edit', 'd-delete', 'f-show', 'f-key-show')) {
            Report ($reply.Text -match ('<button type="button" id="' + $id + '" class="icon[^"]*" data-icon="[a-z]+" aria-label="[^"]+" title="[^"]+"></button>')) ('tombol ' + $id + ' berupa ikon dengan aria-label dan title, tanpa teks')
        }
        Report ($reply.Text -match "img-src 'self'") 'CSP tetap memuat img-src ''self'''
        Report ($reply.Text -notmatch '(?i)unsafe|data:|blob:') 'CSP tidak dilonggarkan'

        $reply = Send-Request $port 'GET' '/app.js' $host127
        Report (($reply.Status -eq 200) -and ($reply.Text -match 'function resolveIcon') -and ($reply.Text -match 'const ALIASES') -and ($reply.Text -match 'function setReveal') -and ($reply.Text -notmatch 'innerHTML')) 'app.js dilayani dengan pencocokan ikon, alias, dan tombol mata, tanpa innerHTML'
        Report (($reply.Text -match 'eyeoff') -and ($reply.Text -match 'trash') -and ($reply.Text -match 'qr:')) 'app.js memuat ikon antarmuka baru (eye, eyeoff, copy, qr, edit, trash)'

        $reply = Send-Request $port 'GET' '/style.css' $host127
        Report (($reply.Status -eq 200) -and ($reply.Text -match '--tone-5:') -and ($reply.Text -match '\.icon-grid')) 'style.css dilayani dengan warna huruf dan grid pemilih'

        $reply = Send-Request $port 'GET' '/icons.json' $host127
        # The server sends this file in chunks: drop the headers and the chunk size lines before reading the JSON.
        $body = ($reply.Text -split "`r`n`r`n", 2)[1]
        $body = $body -replace '^[0-9a-fA-F]+\r\n', '' -replace '\r\n[0-9a-fA-F]+\r\n', ''
        $icons = $null
        try { $icons = $body | ConvertFrom-Json } catch { }
        $names = @()
        if ($null -ne $icons) { $names = @($icons.PSObject.Properties.Name) }
        Report (($reply.Status -eq 200) -and ($names.Count -eq 290)) ('/icons.json dilayani dengan 290 ikon (ditemukan {0})' -f $names.Count)
        Report (($names -contains 'github') -and ($names -contains 'spotify') -and ($names -contains 'whatsapp') -and ($names -contains 'googledrive')) 'ikon lama dan baru ada (github, spotify, whatsapp, googledrive)'
        Report (($names -notcontains 'microsoft') -and ($names -notcontains 'linkedin') -and ($names -notcontains 'slack')) 'merek yang tidak ada di Simple Icons memang tidak ada (microsoft, linkedin, slack)'

        $headers = @("Host: 127.0.0.1:$port", "X-CM-Token: $($server.Token)", "Origin: http://127.0.0.1:$port", 'Content-Type: application/json')
        $reply = Send-Request $port 'POST' '/api/unlock' $headers ('{"password":"' + $fixturePassword + '"}')
        Report (($reply.Status -eq 200) -and ($reply.Text -match '"count":3')) 'vault fixture terbuka lewat API (3 entri)'

        $reply = Send-Request $port 'POST' '/api/add' $headers '{"name":"uji-ikon","password":"pw","icon":"spotify"}'
        Report ($reply.Status -eq 200) 'entri dengan icon "spotify" tersimpan'
        $reply = Send-Request $port 'POST' '/api/entries' $headers '{"query":"uji-ikon"}'
        Report (($reply.Status -eq 200) -and ($reply.Text -match '"icon":"spotify"')) 'daftar mengembalikan icon "spotify"'
        $reply = Send-Request $port 'POST' '/api/edit' $headers '{"name":"uji-ikon","icon":""}'
        Report ($reply.Status -eq 200) 'icon dikosongkan lewat edit (kembali ke otomatis)'
        $reply = Send-Request $port 'POST' '/api/entry' $headers '{"name":"uji-ikon"}'
        Report (($reply.Status -eq 200) -and ($reply.Text -match '"icon":""')) 'rincian mengembalikan icon kosong'
        $reply = Send-Request $port 'POST' '/api/add' $headers '{"name":"uji-buruk","password":"pw","icon":"Bad Name"}'
        Report ($reply.Status -eq 400) 'nama ikon dengan huruf besar dan spasi ditolak (400)'

        $reply = Send-Request $port 'POST' '/api/entries' @('Host: evil.example') '{"query":""}'
        Report ($reply.Status -eq 403) 'permintaan dengan header Host asing ditolak (403)'

        $reply = Send-Request $port 'POST' '/api/quit' $headers '{}'
        Report ($reply.Status -eq 200) 'quit dijawab (200)'
        Report ($server.Process.WaitForExit(10000) -and ($server.Process.ExitCode -eq 0)) 'server berhenti dengan kode keluar 0'
    }
} finally {
    if (-not $server.Process.HasExited) { Stop-Process -Id $server.Process.Id -Force }
}

# --- Part 3: the real window ---
Write-Host ''
Write-Host '===== BAGIAN 3 - JENDELA ASLI (ketik password fixture di halaman) =====' -ForegroundColor Cyan
$windowVault = Join-Path $dir 'window\vault.cmv'
New-Item -ItemType Directory -Force (Split-Path $windowVault) | Out-Null
Copy-Item $fixture $windowVault
Write-Host ('Jendela membuka SALINAN fixture. Password: {0}. Laporkan hasil per label.' -f $fixturePassword)
Write-Host ' T1. Buka kunci. Di daftar, entri (bank, email, cafe) memakai ikon bila layanannya dikenal, atau kotak huruf berwarna.'
Write-Host '     Klik satu entri: di rincian, tombol Show/Copy/QR, Edit, dan Delete berupa ikon (mata, dua lembar, kotak berpola,'
Write-Host '     pensil, tempat sampah) tanpa tulisan. Arahkan mouse ke tiap tombol: muncul nama ("Show password", "Edit entry", ...).'
Write-Host '     Tekan Tab berulang: tiap tombol berikon mendapat cincin fokus yang terlihat.'
Write-Host ' T2. Klik mata: password tampil, ikon menjadi mata dicoret dan tooltip menjadi "Hide password"; klik lagi: tersembunyi.'
Write-Host '     Tampilkan lagi dan tunggu sekitar 15 detik: tersembunyi sendiri dan ikon kembali ke mata biasa. Klik dua lembar: muncul'
Write-Host '     pemberitahuan Copied. Klik kotak berpola: QR tampil. Klik pensil: form Edit terbuka. Klik Cancel.'
Write-Host ' T3. Klik tempat sampah: muncul dialog konfirmasi. Klik Cancel: entri tetap ada. (Jangan menghapus entri fixture.)'
Write-Host ' T4. Klik +. Di bawah Service ada baris Icon dengan kotak pratinjau, "Choose icon..." dan "Automatic", dan catatan'
Write-Host '     "Automatic: no icon matches ...". Isi Service: Twitter. Catatan menjadi "Automatic: x ..." dan pratinjau berganti'
Write-Host '     ikon X. Kosongkan Service dan isi URL: mail.proton.me (catatan: proton), lalu shopee.co.id (shopee), lalu'
Write-Host '     https://accounts.google.com/x (google). Kosongkan URL dan isi Service: Microsoft: pratinjau berupa huruf M berwarna.'
Write-Host ' T5. Klik "Choose icon...": panel terbuka dengan kolom cari dan deretan ikon. Ketik "spot": hanya ikon dengan nama itu'
Write-Host '     tersisa. Ketik "zzzz": muncul "No icon has this name." Hapus isi kolom. Tekan Enter di kolom cari: entri TIDAK tersimpan.'
Write-Host '     Tekan Esc: panel menutup dan form tetap terbuka. Buka panel lagi, klik ikon Spotify: panel menutup, pratinjau'
Write-Host '     Spotify, catatan "Chosen by hand: spotify." Isi Name: uji-ikon, Password: apa saja, klik Save. Di daftar dan rincian'
Write-Host '     entri itu memakai ikon Spotify (walau Service Microsoft).'
Write-Host ' T6. Klik Edit pada uji-ikon: catatan tetap "Chosen by hand: spotify." Buka panel: ikon Spotify bertanda (bingkai aksen).'
Write-Host '     Klik Automatic: catatan kembali ke "Automatic: ..." (huruf M). Save: di daftar entri itu kini berupa huruf M.'
Write-Host ' T7. Buat entri dengan Name "uji-gh", Service kosong, URL github.com/uji, Password apa saja, Save: di daftar memakai ikon GitHub.'
Write-Host '     Buat entri dengan Service "Zebra" (tanpa ikon): kotak huruf Z; buat juga "Slack" dan "Adobe": huruf S dan A. Warna huruf'
Write-Host '     beragam dan nama yang sama selalu berwarna sama setelah muat ulang (F5 lalu buka kunci lagi).'
Write-Host ' T8. Ganti tema Light, Dark, System: ikon dan huruf berwarna terbaca di ketiganya (huruf tidak pudar di latar putih'
Write-Host '     maupun gelap). Persempit jendela: panel pemilih membungkus ke baris baru tanpa gulir ke samping.'
Write-Host ' T9. Di form Add, ketik di kolom Password lalu klik tombol mata di sebelahnya: ikon dan tulisan berganti (tampil/'
Write-Host '     tersembunyi). Sama untuk kolom Secret key. Buka form Add lagi: kolom kembali tertutup dan ikon kembali mata biasa.'
Write-Host '     Di akhir, klik "Lock and quit".'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server dan membuka jendela' | Out-Null
& $exe --vault $windowVault ui --idle-minutes 15
Report ($LASTEXITCODE -eq 0) 'server berhenti dengan normal (kode keluar 0; hasil T1 sampai T9: lapor manual)'

Remove-Item -Recurse -Force $dir

Write-Record
Write-Host 'Beri tahu juga: hasil T1 sampai T9 (OK atau apa yang berbeda), terutama T1 (cincin fokus), T4 (pratinjau dan catatan), T5 (panel pemilih) dan T8 (warna huruf di Light dan Dark).'
Write-Host 'Setelah commit dan push: langkah G1 di APPLY.md (CI hijau).'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP18 selesai bila T1-T9 dan G1 juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum melanjutkan.' -f $script:failed) -ForegroundColor Red
exit 1
