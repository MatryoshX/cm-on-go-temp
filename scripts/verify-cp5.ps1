# CP5 - Cek UI web lokal: tes otomatis, uji keamanan server, lalu uji manual di browser.
#
# Cara menjalankan (dari folder proyek, di PowerShell):
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp5.ps1
#
# PENTING: skrip ini membuat vault UJI di folder TEMP (bukan vault aslimu). Karang SEKARANG
# dua password uji, lalu pakai terus:
#   MASTER UJI  : misalnya "uji-coba-12345"  (minimal 12 karakter)
#   MASTER BARU : misalnya "uji-baru-67890"  (minimal 12 karakter, harus beda dari MASTER UJI)
# JANGAN pakai password aslimu. Password diketik di prompt tersembunyi atau di halaman web dan
# tidak pernah dibaca skrip. Di terminal skrip meminta: MASTER UJI dua kali (BAGIAN 1, membuat
# vault), lalu di BAGIAN 3 MASTER UJI (harus ditolak), MASTER BARU tiga kali (list, show, show;
# semuanya harus berhasil kecuali yang terakhir), dan MASTER UJI lagi untuk file .bak (harus
# ditolak). Di BAGIAN 2 kamu mengetiknya di halaman web.
#
# Langkah yang membutuhkan ketikanmu TIDAK menangkap keluaran: prompt dan pesan error program
# tampil apa adanya, dan hasilnya dinilai dari kode keluar.
#
# Bagian 1 : tes otomatis + uji keamanan server (tanpa membuka vault; hanya password SALAH
#            yang dikirim, yaitu teks tetap "salah-sengaja-123").
# Bagian 2 : uji manual di browser (daftar langkah dicetak di layar).
# Bagian 3 : membuktikan CLI membaca data yang kamu simpan lewat browser dan bahwa password
#            lama tidak lagi berlaku setelah kamu menggantinya di browser.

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

function Langkah {
    param([string]$Teks)
    Write-Host ''
    Write-Host ('>> ' + $Teks) -ForegroundColor Cyan
}

# Mengirim satu permintaan HTTP mentah ke 127.0.0.1 supaya header Host dan Origin bisa
# diatur bebas (Invoke-WebRequest tidak mengizinkan mengubah Host). Mengembalikan kode
# status (0 bila gagal) dan seluruh teks jawaban.
function Minta {
    param([int]$Port, [string]$Metode, [string]$Path, [string[]]$Header = @(), [string]$Isi = '')
    $semua = ''
    try {
        $klien = New-Object System.Net.Sockets.TcpClient('127.0.0.1', $Port)
        try {
            $klien.ReceiveTimeout = 15000
            $aliran = $klien.GetStream()
            $baris = New-Object System.Collections.Generic.List[string]
            $baris.Add("$Metode $Path HTTP/1.1")
            foreach ($h in $Header) { $baris.Add($h) }
            if ($Metode -eq 'POST') {
                $baris.Add('Content-Length: ' + [System.Text.Encoding]::UTF8.GetByteCount($Isi))
            }
            $baris.Add('Connection: close')
            $teks = ($baris -join "`r`n") + "`r`n`r`n" + $Isi
            $bytes = [System.Text.Encoding]::UTF8.GetBytes($teks)
            $aliran.Write($bytes, 0, $bytes.Length)
            $pembaca = New-Object System.IO.StreamReader($aliran, [System.Text.Encoding]::UTF8)
            $semua = $pembaca.ReadToEnd()
        } finally {
            $klien.Close()
        }
    } catch {
        return [pscustomobject]@{ Kode = 0; Teks = '' }
    }
    $kode = 0
    if ($semua -match '^HTTP/1\.[01] (\d{3})') { $kode = [int]$Matches[1] }
    return [pscustomobject]@{ Kode = $kode; Teks = $semua }
}

Write-Host 'CP5 - pemeriksaan UI web lokal'
Write-Host '------------------------------'

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\debug\cm.exe').Path

& cargo test --quiet
Lapor ($LASTEXITCODE -eq 0) 'cargo test lulus'

$dir = Join-Path $env:TEMP 'cm-verify-cp5'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null
$vault = Join-Path $dir 'vault.cmv'

Langkah 'BAGIAN 1 - LANGKAH 1: buat vault uji. Ketik MASTER UJI, lalu ketik lagi yang sama.'
& $exe --vault $vault init --target-ms 300
Lapor (($LASTEXITCODE -eq 0) -and (Test-Path $vault)) 'init membuat vault uji'

# Menjalankan server di latar belakang (tanpa membuka browser); alamat + token dibaca dari
# keluarannya. Server selalu dihentikan di blok finally.
Langkah 'BAGIAN 1 - LANGKAH 2: menjalankan server uji (tanpa prompt).'
$keluar = Join-Path $dir 'ui-keluar.txt'
$galat = Join-Path $dir 'ui-galat.txt'
$argumen = '--vault "{0}" ui --no-open' -f $vault
$proses = Start-Process -FilePath $exe -ArgumentList $argumen -RedirectStandardOutput $keluar -RedirectStandardError $galat -PassThru -WindowStyle Hidden
$port = 0
$token = ''
try {
    for ($i = 0; $i -lt 60; $i++) {
        Start-Sleep -Milliseconds 250
        if ($proses.HasExited) { break }
        $isi = Get-Content $keluar -Raw -ErrorAction SilentlyContinue
        if ($isi -match 'http://127\.0\.0\.1:(\d+)/#([0-9a-f]{64})') {
            $port = [int]$Matches[1]
            $token = $Matches[2]
            break
        }
    }
    Lapor (($port -gt 0) -and ($token.Length -eq 64)) 'server mencetak alamat 127.0.0.1 dan token acak 64 karakter'

    if ($port -gt 0) {
        $hostOk = "Host: 127.0.0.1:$port"
        $hdrToken = "X-CM-Token: $token"
        $hdrOrigin = "Origin: http://127.0.0.1:$port"

        $h = Minta $port 'GET' '/' @($hostOk)
        Lapor (($h.Kode -eq 200) -and ($h.Teks -match 'Content-Security-Policy')) 'halaman utama dilayani, lengkap dengan header CSP'
        $h = Minta $port 'GET' '/app.js' @($hostOk)
        Lapor ($h.Kode -eq 200) 'app.js dilayani dari cm.exe'
        $h = Minta $port 'GET' '/style.css' @($hostOk)
        Lapor ($h.Kode -eq 200) 'style.css dilayani dari cm.exe'
        $h = Minta $port 'GET' '/tidak-ada' @($hostOk)
        Lapor ($h.Kode -eq 404) 'alamat yang tidak dikenal menghasilkan 404'

        $h = Minta $port 'GET' '/' @('Host: evil.example')
        Lapor ($h.Kode -eq 403) 'Host asing ditolak (perlindungan DNS rebinding)'
        $h = Minta $port 'GET' '/' @("Host: evil.example:$port")
        Lapor ($h.Kode -eq 403) 'Host asing dengan port yang sama ditolak'
        $h = Minta $port 'GET' '/' @("Host: localhost:$port")
        Lapor ($h.Kode -eq 200) 'Host localhost:port diterima'

        $h = Minta $port 'POST' '/api/entries' @($hostOk) '{}'
        Lapor ($h.Kode -eq 401) 'API tanpa token ditolak (401)'
        $h = Minta $port 'POST' '/api/entries' @($hostOk, 'X-CM-Token: salah') '{}'
        Lapor ($h.Kode -eq 401) 'API dengan token salah ditolak (401)'
        $h = Minta $port 'POST' "/api/entries?t=$token" @($hostOk) '{}'
        Lapor ($h.Kode -eq 401) 'token lewat query string tidak dipakai (401)'
        $h = Minta $port 'POST' '/api/entries' @($hostOk, $hdrToken, 'Origin: http://evil.example') '{}'
        Lapor ($h.Kode -eq 403) 'token benar tetapi Origin asing ditolak (CSRF)'
        $h = Minta $port 'POST' '/api/entries' @('Host: evil.example', $hdrToken) '{}'
        Lapor ($h.Kode -eq 403) 'token benar tetapi Host asing ditolak'
        $h = Minta $port 'POST' '/api/entries' @($hostOk, $hdrToken, $hdrOrigin) '{}'
        Lapor ($h.Kode -eq 401) 'token benar, vault masih terkunci (401, bukan 200)'

        $h = Minta $port 'POST' '/api/unlock' @($hostOk, $hdrToken, $hdrOrigin) '{"password":"salah-sengaja-123"}'
        Lapor ($h.Kode -eq 401) 'master password salah ditolak'
        Lapor ($h.Teks -notlike '*salah-sengaja-123*') 'pesan error tidak memuat password yang dikirim'

        $dengar = @(Get-NetTCPConnection -State Listen -OwningProcess $proses.Id -ErrorAction SilentlyContinue)
        $luar = @($dengar | Where-Object { $_.LocalAddress -ne '127.0.0.1' })
        Lapor (($dengar.Count -gt 0) -and ($luar.Count -eq 0)) 'server hanya mendengarkan 127.0.0.1'
    }
} finally {
    if (-not $proses.HasExited) { Stop-Process -Id $proses.Id -Force }
}

Write-Host ''
Write-Host '------------------------------'
Write-Host 'BAGIAN 2 - uji manual di browser.' -ForegroundColor Cyan
Write-Host 'Setelah kamu menekan Enter, server dijalankan dan browser terbuka otomatis. Lakukan langkah berikut,'
Write-Host 'lalu tutup dengan tombol "Kunci dan keluar" di halaman. Skrip lanjut ke BAGIAN 3 setelah itu.'
Write-Host ''
Write-Host ' M1. Tekan F12, buka tab Network, centang "Preserve log", lalu tekan Ctrl+R (muat ulang).'
Write-Host '     Periksa: semua permintaan hanya ke 127.0.0.1:PORT (/, app.js, style.css, api/...).'
Write-Host '     Hanya /favicon.ico boleh berstatus 404. Tidak boleh ada domain lain.'
Write-Host ' M2. Periksa bilah alamat: tidak ada "#..." panjang dan tidak ada password di alamat.'
Write-Host ' M3. Ketik password SALAH di kolom master: harus muncul pesan error merah.'
Write-Host ' M4. Ketik MASTER UJI: daftar muncul, tertulis "0 entri".'
Write-Host ' M5. Klik Tambah. Nama: contoh-web, Username: budi, URL: contoh.test. Klik "Buat acak",'
Write-Host '     lalu Simpan. Detail muncul dengan password tersembunyi (********).'
Write-Host ' M6. Klik Tampilkan: password terlihat; klik Sembunyikan: tersembunyi lagi.'
Write-Host ' M7. Klik Salin, buka Notepad, tempel (Ctrl+V): harus password yang sama. Lalu bersihkan clipboard.'
Write-Host ' M8. Ketik "budi" di kolom cari: contoh-web muncul. Ketik "zzz": daftar kosong.'
Write-Host ' M9. Klik Ubah, ganti Username menjadi budi-baru (kosongkan password), Simpan: berubah di detail.'
Write-Host ' M10. Klik Generator, centang "Mudah diketik", panjang 16, Buat: hasil 4 kelompok 4 karakter,'
Write-Host '      tanpa 0 O 1 l I. Coba juga jenis PIN.'
Write-Host ' M11. Tambah entri kedua bernama "sementara" (password bebas), lalu Hapus: harus ada konfirmasi,'
Write-Host '      dan setelah dikonfirmasi entri hilang dari daftar.'
Write-Host ' M12. Klik "Ganti master password": isi MASTER UJI sebagai password saat ini, lalu MASTER BARU'
Write-Host '      dua kali. Coba dulu dengan password saat ini yang SALAH: harus ditolak dengan pesan merah.'
Write-Host ' M13. Klik "Kunci dan keluar": halaman menampilkan pesan, dan terminal ini kembali ke skrip.'
Write-Host ''
Write-Host 'Pada M1 catat juga: jumlah permintaan dan apakah ada yang gagal selain favicon.'
Read-Host 'Tekan Enter untuk memulai server dan membuka browser' | Out-Null

& $exe --vault $vault ui
Lapor ($LASTEXITCODE -eq 0) 'server berhenti dengan normal setelah "Kunci dan keluar" (kode keluar 0)'

Langkah 'BAGIAN 3 - LANGKAH 1: buka dengan MASTER UJI (yang LAMA); harus ditolak karena sudah diganti di M12.'
& $exe --vault $vault list
Lapor ($LASTEXITCODE -ne 0) 'master password lama tidak lagi membuka vault'

Langkah 'BAGIAN 3 - LANGKAH 2: baca vault dari CLI. Ketik MASTER BARU. Daftar tampil apa adanya.'
Write-Host '   (Periksa sendiri: ada contoh-web dengan username budi-baru, dan tidak ada "sementara".)'
& $exe --vault $vault list
Lapor ($LASTEXITCODE -eq 0) 'master password baru membuka vault (kode keluar 0)'

Langkah 'BAGIAN 3 - LANGKAH 3: tampilkan contoh-web. Ketik MASTER BARU lagi.'
& $exe --vault $vault show contoh-web
Lapor ($LASTEXITCODE -eq 0) 'entri contoh-web yang disimpan lewat browser ada di vault'

Langkah 'BAGIAN 3 - LANGKAH 4: tampilkan "sementara" (dihapus di browser); harus tidak ada. Ketik MASTER BARU lagi.'
& $exe --vault $vault show sementara
Lapor ($LASTEXITCODE -ne 0) 'entri sementara yang dihapus di browser sudah hilang'
Lapor (Test-Path ($vault + '.bak')) 'file cadangan .bak ada'
Lapor (-not (Test-Path ($vault + '.tmp'))) 'tidak ada file .tmp yang tertinggal'

Langkah 'BAGIAN 3 - LANGKAH 5: buka file .bak dengan MASTER UJI (yang LAMA); harus ditolak.'
& $exe --vault ($vault + '.bak') check
Lapor ($LASTEXITCODE -ne 0) 'file .bak juga tidak bisa dibuka dengan password lama'

Remove-Item -Recurse -Force $dir

Write-Host ''
Write-Host '------------------------------'
Write-Host 'Laporkan juga hasil langkah M1 sampai M13 (OK atau apa yang berbeda).'
if ($script:gagal -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP5 selesai bila M1-M13 juga OK.' -ForegroundColor Green
    exit 0
} else {
    Write-Host ("HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum lanjut ke CP6." -f $script:gagal) -ForegroundColor Red
    exit 1
}
