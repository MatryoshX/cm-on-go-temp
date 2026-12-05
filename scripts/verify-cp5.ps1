# CP5 - Checks the local web UI: automated tests, server security checks, then manual checks in
# the browser.
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp5.ps1
#
# The script creates a TEST vault in the TEMP folder (never the real vault). Passwords are typed
# at cm's hidden prompt or on the web page and are never read by the script. Steps that need
# typing do not capture the output: the prompts and error messages show as they are, and the
# result is judged from the exit code.
#
# Part 1: automated tests and server security checks (the vault is never opened; the only
#         password sent is the fixed wrong text "wrong-on-purpose-123").
# Part 2: manual checks in the browser (the steps are printed on screen).
# Part 3: proves the CLI reads what was saved through the browser, and that the old master
#         password no longer works after it was changed in the browser.

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

Write-Host 'CP5 - pemeriksaan UI web lokal'
Write-Host '------------------------------'
Write-Host 'Karang SEKARANG dua password uji, lalu pakai terus (JANGAN pakai password aslimu):'
Write-Host '  MASTER UJI  : misalnya "uji-coba-12345" (minimal 12 karakter)'
Write-Host '  MASTER BARU : misalnya "uji-baru-67890" (minimal 12 karakter, beda dari MASTER UJI)'
Write-Host 'Di terminal: MASTER UJI dua kali (BAGIAN 1, membuat vault). Di BAGIAN 2 kamu mengetiknya di'
Write-Host 'halaman web. Di BAGIAN 3: MASTER UJI (harus ditolak), MASTER BARU tiga kali (list, show, show;'
Write-Host 'semuanya harus berhasil kecuali yang terakhir), lalu MASTER UJI untuk file .bak (harus ditolak).'

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\debug\cm.exe').Path

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus'

$dir = Join-Path $env:TEMP 'cm-verify-cp5'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null
$vault = Join-Path $dir 'vault.cmv'

Step 'BAGIAN 1 - LANGKAH 1: buat vault uji. Ketik MASTER UJI, lalu ketik lagi yang sama.'
& $exe --vault $vault init --target-ms 300
Report (($LASTEXITCODE -eq 0) -and (Test-Path $vault)) 'init membuat vault uji'

# The server runs in the background (no browser); it is always stopped in the finally block.
Step 'BAGIAN 1 - LANGKAH 2: menjalankan server uji (tanpa prompt).'
$server = Start-UiServer -Exe $exe -Vault $vault -Dir $dir
try {
    Report (($server.Port -gt 0) -and ($server.Token.Length -eq 64)) 'server mencetak alamat 127.0.0.1 dan token acak 64 karakter'

    if ($server.Port -gt 0) {
        $port = $server.Port
        $hostHeader = "Host: 127.0.0.1:$port"
        $tokenHeader = "X-CM-Token: $($server.Token)"
        $originHeader = "Origin: http://127.0.0.1:$port"

        $reply = Send-Request $port 'GET' '/' @($hostHeader)
        Report (($reply.Status -eq 200) -and ($reply.Text -match 'Content-Security-Policy')) 'halaman utama dilayani, lengkap dengan header CSP'
        $reply = Send-Request $port 'GET' '/app.js' @($hostHeader)
        Report ($reply.Status -eq 200) 'app.js dilayani dari cm.exe'
        $reply = Send-Request $port 'GET' '/style.css' @($hostHeader)
        Report ($reply.Status -eq 200) 'style.css dilayani dari cm.exe'
        $reply = Send-Request $port 'GET' '/no-such-page' @($hostHeader)
        Report ($reply.Status -eq 404) 'alamat yang tidak dikenal menghasilkan 404'

        $reply = Send-Request $port 'GET' '/' @('Host: evil.example')
        Report ($reply.Status -eq 403) 'Host asing ditolak (perlindungan DNS rebinding)'
        $reply = Send-Request $port 'GET' '/' @("Host: evil.example:$port")
        Report ($reply.Status -eq 403) 'Host asing dengan port yang sama ditolak'
        $reply = Send-Request $port 'GET' '/' @("Host: localhost:$port")
        Report ($reply.Status -eq 200) 'Host localhost:port diterima'

        $reply = Send-Request $port 'POST' '/api/entries' @($hostHeader) '{}'
        Report ($reply.Status -eq 401) 'API tanpa token ditolak (401)'
        $reply = Send-Request $port 'POST' '/api/entries' @($hostHeader, 'X-CM-Token: wrong') '{}'
        Report ($reply.Status -eq 401) 'API dengan token salah ditolak (401)'
        $reply = Send-Request $port 'POST' "/api/entries?t=$($server.Token)" @($hostHeader) '{}'
        Report ($reply.Status -eq 401) 'token lewat query string tidak dipakai (401)'
        $reply = Send-Request $port 'POST' '/api/entries' @($hostHeader, $tokenHeader, 'Origin: http://evil.example') '{}'
        Report ($reply.Status -eq 403) 'token benar tetapi Origin asing ditolak (CSRF)'
        $reply = Send-Request $port 'POST' '/api/entries' @('Host: evil.example', $tokenHeader) '{}'
        Report ($reply.Status -eq 403) 'token benar tetapi Host asing ditolak'
        $reply = Send-Request $port 'POST' '/api/entries' @($hostHeader, $tokenHeader, $originHeader) '{}'
        Report ($reply.Status -eq 401) 'token benar, vault masih terkunci (401, bukan 200)'

        $reply = Send-Request $port 'POST' '/api/unlock' @($hostHeader, $tokenHeader, $originHeader) '{"password":"wrong-on-purpose-123"}'
        Report ($reply.Status -eq 401) 'master password salah ditolak'
        Report ($reply.Text -notlike '*wrong-on-purpose-123*') 'pesan error tidak memuat password yang dikirim'

        $listening = @(Get-NetTCPConnection -State Listen -OwningProcess $server.Process.Id -ErrorAction SilentlyContinue)
        $outside = @($listening | Where-Object { $_.LocalAddress -ne '127.0.0.1' })
        Report (($listening.Count -gt 0) -and ($outside.Count -eq 0)) 'server hanya mendengarkan 127.0.0.1'
    }
} finally {
    if (-not $server.Process.HasExited) { Stop-Process -Id $server.Process.Id -Force }
}

Write-Host ''
Write-Host '------------------------------'
Write-Host 'BAGIAN 2 - uji manual di browser.' -ForegroundColor Cyan
Write-Host 'Setelah kamu menekan Enter, server dijalankan dan browser terbuka otomatis. Lakukan langkah berikut,'
Write-Host 'lalu tutup dengan tombol "Lock and quit" di halaman. Skrip lanjut ke BAGIAN 3 setelah itu.'
Write-Host ''
Write-Host ' M1. Tekan F12, buka tab Network, centang "Preserve log", lalu tekan Ctrl+R (muat ulang).'
Write-Host '     Periksa: semua permintaan hanya ke 127.0.0.1:PORT (/, app.js, style.css, api/...).'
Write-Host '     Hanya /favicon.ico boleh berstatus 404. Tidak boleh ada domain lain.'
Write-Host ' M2. Periksa bilah alamat: tidak ada "#..." panjang dan tidak ada password di alamat.'
Write-Host ' M3. Ketik password SALAH di kolom master: harus muncul pesan error merah.'
Write-Host ' M4. Ketik MASTER UJI: daftar muncul, tertulis "0 entries".'
Write-Host ' M5. Klik Add. Name: sample-web, Username: budi, URL: example.test. Klik Generate, lalu Save.'
Write-Host '     Detail muncul dengan password tersembunyi (********).'
Write-Host ' M6. Klik Show: password terlihat; klik Hide: tersembunyi lagi.'
Write-Host ' M7. Klik Copy, buka Notepad, tempel (Ctrl+V): harus password yang sama. Lalu bersihkan clipboard.'
Write-Host ' M8. Ketik "budi" di kolom cari: sample-web muncul. Ketik "zzz": daftar kosong.'
Write-Host ' M9. Klik Edit, ganti Username menjadi budi-baru (kosongkan password), Save: berubah di detail.'
Write-Host ' M10. Klik Generator, centang "Easy to type", panjang 16, Generate: hasil 4 kelompok 4 karakter,'
Write-Host '      tanpa 0 O 1 l I. Coba juga Kind: PIN.'
Write-Host ' M11. Tambah entri kedua bernama "temporary" (password bebas), lalu Delete: harus ada konfirmasi,'
Write-Host '      dan setelah dikonfirmasi entri hilang dari daftar.'
Write-Host ' M12. Klik "Change master password": isi MASTER UJI sebagai password saat ini, lalu MASTER BARU'
Write-Host '      dua kali. Coba dulu dengan password saat ini yang SALAH: harus ditolak dengan pesan merah.'
Write-Host ' M13. Klik "Lock and quit": halaman menampilkan pesan, dan terminal ini kembali ke skrip.'
Write-Host ''
Write-Host 'Pada M1 catat juga: jumlah permintaan dan apakah ada yang gagal selain favicon.'
Read-Host 'Tekan Enter untuk memulai server dan membuka browser' | Out-Null

& $exe --vault $vault ui
Report ($LASTEXITCODE -eq 0) 'server berhenti dengan normal setelah "Lock and quit" (kode keluar 0)'

Step 'BAGIAN 3 - LANGKAH 1: buka dengan MASTER UJI (yang LAMA); harus ditolak karena sudah diganti di M12.'
& $exe --vault $vault list
Report ($LASTEXITCODE -ne 0) 'master password lama tidak lagi membuka vault'

Step 'BAGIAN 3 - LANGKAH 2: baca vault dari CLI. Ketik MASTER BARU. Daftar tampil apa adanya.'
Write-Host '   (Periksa sendiri: ada sample-web dengan username budi-baru, dan tidak ada "temporary".)'
& $exe --vault $vault list
Report ($LASTEXITCODE -eq 0) 'master password baru membuka vault (kode keluar 0)'

Step 'BAGIAN 3 - LANGKAH 3: tampilkan sample-web. Ketik MASTER BARU lagi.'
& $exe --vault $vault show sample-web
Report ($LASTEXITCODE -eq 0) 'entri sample-web yang disimpan lewat browser ada di vault'

Step 'BAGIAN 3 - LANGKAH 4: tampilkan "temporary" (dihapus di browser); harus tidak ada. Ketik MASTER BARU lagi.'
& $exe --vault $vault show temporary
Report ($LASTEXITCODE -ne 0) 'entri temporary yang dihapus di browser sudah hilang'
Report (Test-Path ($vault + '.bak')) 'file cadangan .bak ada'
Report (-not (Test-Path ($vault + '.tmp'))) 'tidak ada file .tmp yang tertinggal'

Step 'BAGIAN 3 - LANGKAH 5: buka file .bak dengan MASTER UJI (yang LAMA); harus ditolak.'
& $exe --vault ($vault + '.bak') check
Report ($LASTEXITCODE -ne 0) 'file .bak juga tidak bisa dibuka dengan password lama'

Remove-Item -Recurse -Force $dir

Write-Host ''
Write-Host '------------------------------'
Write-Host 'Laporkan juga hasil langkah M1 sampai M13 (OK atau apa yang berbeda).'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP5 selesai bila M1-M13 juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum lanjut ke CP6.' -f $script:failed) -ForegroundColor Red
exit 1
