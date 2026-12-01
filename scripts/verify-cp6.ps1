# CP6 - Cek hardening: tes otomatis, clipboard, export/import, jeda password salah, auto-lock
# server web, lalu uji manual (QR dengan kamera HP, browser, clipboard).
#
# Cara menjalankan (dari folder proyek, di PowerShell):
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp6.ps1
#
# PENTING: skrip ini membuat vault UJI di folder TEMP (bukan vault aslimu). Karang SEKARANG
# lima password uji, lalu pakai terus:
#   MASTER UJI     : misalnya "uji-coba-12345"      (minimal 12 karakter)
#   EXPORT UJI     : misalnya "export-uji-98765"    (minimal 12 karakter, BEDA dari MASTER UJI)
#   MASTER DUA     : misalnya "master-dua-43210"    (minimal 12 karakter; untuk vault uji kedua)
#   PASSWORD ENTRI : misalnya "entri-uji-1"         (bebas)
#   SALAH          : misalnya "salah-sengaja-1"     (sengaja salah)
# JANGAN pakai password aslimu. Password diketik di prompt tersembunyi dan tidak pernah dibaca
# skrip. Sekitar 32 kali kamu diminta mengetik; setiap langkah menyebut apa yang harus diketik.
#
# Semua langkah yang butuh ketikanmu memanggil cm.exe langsung di skrip (bukan lewat fungsi yang
# ditangkap), jadi prompt dan pesan error program tampil apa adanya. Hasil [OK]/[GAGAL] dinilai dari
# kode keluar ($LASTEXITCODE) dan isi file.
# Layar sengaja dibersihkan oleh cm pada langkah 4 (itu fiturnya); semua hasil dicetak ulang
# di RINGKASAN pada akhir skrip.
#
# Bagian 1 : tes otomatis, vault uji, clipboard, export/import, jeda password salah.
# Bagian 2 : uji server web (auto-lock) tanpa mengetik password. Memakan sekitar 1 menit.
# Bagian 3 : uji manual (QR + kamera HP, browser, clipboard); kamu melaporkan hasilnya.

# Pindah ke folder proyek (satu tingkat di atas folder scripts).
Set-Location (Join-Path $PSScriptRoot '..')

$script:gagal = 0
$script:rekam = New-Object System.Collections.ArrayList

function Lapor {
    param([bool]$Lulus, [string]$Pesan)
    if ($Lulus) {
        Write-Host ("[OK]    {0}" -f $Pesan) -ForegroundColor Green
        [void]$script:rekam.Add(("[OK]    {0}" -f $Pesan))
    } else {
        Write-Host ("[GAGAL] {0}" -f $Pesan) -ForegroundColor Red
        [void]$script:rekam.Add(("[GAGAL] {0}" -f $Pesan))
        $script:gagal++
    }
}

function Langkah {
    param([string]$Teks)
    Write-Host ''
    Write-Host ('>> ' + $Teks) -ForegroundColor Cyan
}

# Mengirim satu permintaan HTTP mentah ke 127.0.0.1 (header Host bisa diatur bebas).
# Mengembalikan kode status (0 bila gagal) dan seluruh teks jawaban.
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

Write-Host 'CP6 - pemeriksaan hardening'
Write-Host '---------------------------'

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\debug\cm.exe').Path

& cargo test --quiet
Lapor ($LASTEXITCODE -eq 0) 'cargo test lulus'

$dir = Join-Path $env:TEMP 'cm-verify-cp6'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null
$vault = Join-Path $dir 'vault.cmv'
$vaultB = Join-Path $dir 'vault-b.cmv'
$ekspor = Join-Path $dir 'cadangan.cmx'

Write-Host ''
Write-Host '===== BAGIAN 1 - CLI =====' -ForegroundColor Cyan

Langkah 'LANGKAH 1: buat vault uji. Ketik MASTER UJI, lalu ketik lagi yang sama.'
& $exe --vault $vault init --target-ms 300
$k = $LASTEXITCODE
Lapor (($k -eq 0) -and (Test-Path $vault)) 'init membuat vault uji'

Langkah 'LANGKAH 2: tambah "contoh-satu" dengan password acak. Ketik MASTER UJI.'
& $exe --vault $vault add contoh-satu --username budi --generate
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'add --generate berhasil'

Langkah 'LANGKAH 3: tambah "contoh-dua". Ketik MASTER UJI, lalu PASSWORD ENTRI dua kali.'
& $exe --vault $vault add contoh-dua --username sari
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'add dengan password dari prompt berhasil'

Langkah 'LANGKAH 4: show --reveal selama 5 detik. Ketik MASTER UJI. Password tampil per 4 karakter, lalu LAYAR DIBERSIHKAN.'
Write-Host '   (Amati: password terlihat, hitungan 5 detik, lalu layar kosong. Hasil dicetak ulang di akhir.)'
& $exe --vault $vault show contoh-satu --reveal --group 4 --timeout 5
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'show --reveal selesai (amati sendiri: password hilang dari layar setelah 5 detik)'

Langkah 'LANGKAH 5: validasi argumen tanpa prompt (semua harus ditolak).'
& $exe --vault $vault show contoh-satu --timeout 10
$k = $LASTEXITCODE
Lapor ($k -ne 0) '--timeout tanpa --reveal/--copy/--qr ditolak'
& $exe --vault $vault show contoh-satu --reveal --copy
$k = $LASTEXITCODE
Lapor ($k -ne 0) '--reveal bersama --copy ditolak'
& $exe --vault $vault show contoh-satu --group 4
$k = $LASTEXITCODE
Lapor ($k -ne 0) '--group tanpa --reveal ditolak'

Langkah 'LANGKAH 6: salin ke clipboard, timeout 5 detik. Ketik MASTER UJI, lalu BIARKAN 5 detik.'
Set-Clipboard -Value 'sebelum-uji'
& $exe --vault $vault show contoh-satu --copy --timeout 5
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'show --copy selesai'
$isi = Get-Clipboard -Raw
Lapor (([string]::IsNullOrEmpty($isi)) -or ($isi.Trim() -eq '')) 'clipboard kosong setelah waktu habis (password tidak tertinggal)'

Langkah 'LANGKAH 7: clipboard yang SUDAH DIGANTI tidak boleh dihapus. Ketik MASTER UJI dan biarkan (skrip mengganti clipboard sendiri 2 detik setelah cm menyalin).'
# Pembantu di proses terpisah (STA): menunggu sampai clipboard berubah dari nilai awal (cm menyalin),
# menunggu 2 detik, lalu menggantinya dengan teks lain.
$aux = Join-Path $dir 'ganti-clipboard.ps1'
$isiAux = @(
    '$batas = (Get-Date).AddSeconds(120)',
    'while ((Get-Date) -lt $batas) {',
    '    $c = Get-Clipboard -Raw',
    '    if (($null -ne $c) -and ($c.Trim() -ne "") -and ($c.Trim() -ne "sebelum-uji")) { break }',
    '    Start-Sleep -Milliseconds 200',
    '}',
    'Start-Sleep -Seconds 2',
    'Set-Clipboard -Value "tes-sentinel"'
)
Set-Content -Path $aux -Value $isiAux -Encoding ASCII
Set-Clipboard -Value 'sebelum-uji'
$argAux = '-STA -NoProfile -ExecutionPolicy Bypass -File "{0}"' -f $aux
Start-Process -FilePath 'powershell.exe' -WindowStyle Hidden -ArgumentList $argAux | Out-Null
& $exe --vault $vault show contoh-satu --copy --timeout 6
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'show --copy (dengan clipboard diganti di tengah jalan) selesai'
$isi = Get-Clipboard -Raw
Lapor (($null -ne $isi) -and ($isi.Trim() -eq 'tes-sentinel')) 'isi clipboard yang sudah diganti pengguna tidak disentuh'

Langkah 'LANGKAH 8: export. Ketik MASTER UJI, lalu EXPORT UJI dua kali.'
& $exe --vault $vault export $ekspor
$k = $LASTEXITCODE
Lapor (($k -eq 0) -and (Test-Path $ekspor)) 'export membuat file dan lolos verifikasi bawaan'

Langkah 'LANGKAH 9: export ke file yang sudah ada harus ditolak (tanpa prompt).'
& $exe --vault $vault export $ekspor
$k = $LASTEXITCODE
Lapor ($k -ne 0) 'export tidak menimpa file yang sudah ada'

Langkah 'LANGKAH 10: password export SAMA dengan master harus ditolak. Ketik MASTER UJI, lalu MASTER UJI dua kali.'
& $exe --vault $vault export (Join-Path $dir 'tidak-jadi.cmx')
$k = $LASTEXITCODE
Lapor (($k -ne 0) -and (-not (Test-Path (Join-Path $dir 'tidak-jadi.cmx')))) 'password export yang sama dengan master ditolak, file tidak dibuat'

Langkah 'LANGKAH 11: file export dibuka dengan MASTER UJI; harus ditolak.'
& $exe --vault $ekspor check
$k = $LASTEXITCODE
Lapor ($k -ne 0) 'file export tidak bisa dibuka dengan master password'

Langkah 'LANGKAH 12: file export dibuka dengan EXPORT UJI; harus berhasil (formatnya sama dengan vault).'
& $exe --vault $ekspor check
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'file export bisa dibuka dengan password export'

Langkah 'LANGKAH 13: buat vault uji KEDUA. Ketik MASTER DUA, lalu ketik lagi yang sama.'
& $exe --vault $vaultB init --target-ms 300
$k = $LASTEXITCODE
Lapor (($k -eq 0) -and (Test-Path $vaultB)) 'init vault kedua berhasil'

Langkah 'LANGKAH 14: import. Ketik MASTER DUA, lalu EXPORT UJI, lalu ya (huruf terlihat) dan Enter.'
Write-Host '   (Amati: "File export valid: 2 entri (2 baru, 0 bentrok ...)" lalu "Import selesai: 2 ditambah".)'
& $exe --vault $vaultB import $ekspor
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'import berhasil'

Langkah 'LANGKAH 15: import yang sama lagi. Ketik MASTER DUA, EXPORT UJI, lalu ya.'
Write-Host '   (Amati: "2 bentrok nama akan dilewati" lalu "0 ditambah, 0 diganti, 2 dilewati".)'
& $exe --vault $vaultB import $ekspor
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'import ulang selesai (entri bentrok dilewati, tidak ada duplikat)'

Langkah 'LANGKAH 16: daftar vault kedua. Ketik MASTER DUA. Harus ada tepat contoh-satu dan contoh-dua ("2 entri").'
& $exe --vault $vaultB list
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'list vault kedua berhasil (periksa sendiri: 2 entri)'

Langkah 'LANGKAH 17: import dengan password export SALAH. Ketik MASTER DUA, lalu SALAH.'
& $exe --vault $vaultB import $ekspor --yes
$k = $LASTEXITCODE
Lapor ($k -ne 0) 'import dengan password export salah ditolak'

Langkah 'LANGKAH 18: jeda password salah. Ketik SALAH tiga kali (tiga perintah berturut-turut).'
for ($i = 1; $i -le 3; $i++) {
    Write-Host ("   Percobaan salah ke-{0}: ketik SALAH." -f $i)
    & $exe --vault $vault check
    $k = $LASTEXITCODE
    Lapor ($k -ne 0) ("percobaan salah ke-{0} ditolak" -f $i)
}
Lapor (Test-Path ($vault + '.fail')) 'catatan percobaan salah (vault.cmv.fail) dibuat'

Langkah 'LANGKAH 19: percobaan ke-4 harus ditolak SEBELUM prompt (jeda 2 detik). Tidak perlu mengetik.'
& $exe --vault $vault check
$k = $LASTEXITCODE
Lapor ($k -ne 0) 'setelah 3 kali salah, percobaan berikutnya ditolak karena jeda (lihat pesan "coba lagi dalam ... detik")'

Langkah 'LANGKAH 20: tunggu 3 detik, lalu ketik MASTER UJI (benar); harus berhasil dan mereset hitungan.'
Start-Sleep -Seconds 3
& $exe --vault $vault check
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'setelah jeda lewat, master password benar diterima'
Lapor (-not (Test-Path ($vault + '.fail'))) 'catatan percobaan salah dihapus setelah berhasil'

Write-Host ''
Write-Host '===== BAGIAN 2 - SERVER WEB (tanpa mengetik password; sekitar 1 menit) =====' -ForegroundColor Cyan

Langkah 'LANGKAH 21: server uji dengan auto-lock 1 menit.'
$keluar = Join-Path $dir 'ui-keluar.txt'
$galat = Join-Path $dir 'ui-galat.txt'
$argumen = '--vault "{0}" ui --no-open --idle-minutes 1' -f $vault
$proses = Start-Process -FilePath $exe -ArgumentList $argumen -RedirectStandardOutput $keluar -RedirectStandardError $galat -PassThru -WindowStyle Hidden
$null = $proses.Handle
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
    Lapor (($port -gt 0) -and ($token.Length -eq 64)) 'server uji berjalan dan mencetak alamat dengan token'

    if ($port -gt 0) {
        $hostOk = "Host: 127.0.0.1:$port"
        $hdrToken = "X-CM-Token: $token"
        $hdrOrigin = "Origin: http://127.0.0.1:$port"

        $h = Minta $port 'POST' '/api/copy' @($hostOk, $hdrToken, $hdrOrigin) '{"text":"x"}'
        Lapor ($h.Kode -eq 401) '/api/copy saat vault terkunci ditolak (401)'
        $h = Minta $port 'POST' '/api/qr' @($hostOk, $hdrToken, $hdrOrigin) '{"name":"contoh-satu"}'
        Lapor ($h.Kode -eq 401) '/api/qr saat vault terkunci ditolak (401)'
        $h = Minta $port 'POST' '/api/copy' @($hostOk, 'X-CM-Token: salah', $hdrOrigin) '{"text":"x"}'
        Lapor ($h.Kode -eq 401) '/api/copy tanpa token yang benar ditolak (401)'

        for ($i = 1; $i -le 3; $i++) {
            $h = Minta $port 'POST' '/api/unlock' @($hostOk, $hdrToken, $hdrOrigin) '{"password":"salah-sengaja-123"}'
            Lapor ($h.Kode -eq 401) ("unlock dengan password salah ke-{0} ditolak (401)" -f $i)
        }
        $h = Minta $port 'POST' '/api/unlock' @($hostOk, $hdrToken, $hdrOrigin) '{"password":"salah-sengaja-123"}'
        Lapor ($h.Kode -eq 429) 'percobaan ke-4 ditolak karena jeda (429)'
        Lapor ($h.Teks -notlike '*salah-sengaja-123*') 'pesan error tidak memuat password yang dikirim'

        Write-Host '   Menunggu server berhenti sendiri (auto-lock 1 menit, paling lama 80 detik)...'
        $selesai = $proses.WaitForExit(80000)
        Lapor $selesai 'server berhenti sendiri setelah 1 menit tanpa aktivitas'
        if ($selesai) {
            Lapor ($proses.ExitCode -eq 0) 'server berhenti dengan kode keluar 0'
            $teksKeluar = Get-Content $keluar -Raw -ErrorAction SilentlyContinue
            Lapor ($teksKeluar -match 'Tidak ada aktivitas') 'server mencetak alasan berhenti (tidak ada aktivitas)'
        }
    }
} finally {
    if (-not $proses.HasExited) { Stop-Process -Id $proses.Id -Force }
}

Write-Host ''
Write-Host '===== BAGIAN 3 - UJI MANUAL =====' -ForegroundColor Cyan
Write-Host 'Siapkan: HP Android dengan kamera (atau Google Lens), Notepad, dan Brave. Lakukan langkah berikut'
Write-Host 'dan LAPORKAN hasilnya (OK atau apa yang berbeda). Master di vault uji: MASTER UJI.'
Write-Host ''
Write-Host ' Q1. QR di terminal: skrip menjalankan "show contoh-satu --qr --timeout 60". Ketik MASTER UJI.'
Write-Host '     Pindai QR dengan kamera HP. Hasilnya harus teks password saja (tidak ada awalan lain).'
Write-Host '     Catat: terbaca atau tidak, dan dari jarak berapa. Setelah 60 detik layar dibersihkan.'
Write-Host '     Bila tidak terbaca di terminal gelap, catat tema terminalmu (gelap/terang).'
Write-Host ''
Read-Host 'Tekan Enter untuk menjalankan Q1' | Out-Null
& $exe --vault $vault show contoh-satu --qr --timeout 60
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'show --qr selesai (hasil pindaian: lapor manual)'

Write-Host ''
Write-Host 'Selanjutnya server web uji dibuka dua kali. Putaran 1 (auto-lock 10 menit, clipboard dibersihkan 10 detik),'
Write-Host 'di browser (Brave) lewat alamat yang terbuka otomatis:'
Write-Host ' W1. Ketik MASTER UJI di kolom master: Brave TIDAK boleh menawarkan "Simpan password?" dan tidak'
Write-Host '     boleh ada ikon kunci di bilah alamat. Coba juga mengetik di kolom Ganti master password dan'
Write-Host '     kolom password pada form Tambah/Ubah (tanpa menyimpan). Catat bila ada tawaran menyimpan.'
Write-Host ' W2. Buka contoh-satu, klik Tampilkan: password terlihat, lalu tersembunyi sendiri sekitar 15 detik.'
Write-Host ' W3. Klik "Huruf besar": password besar, jarak tiap 4 karakter, angka biru dan simbol merah;'
Write-Host '     hilang sendiri sekitar 15 detik. Salin teksnya dengan mouse: tidak ada spasi di hasil salinan.'
Write-Host ' W4. Klik QR: pindai dengan HP; hasilnya harus sama dengan password. Hilang sendiri sekitar 30 detik.'
Write-Host ' W5. Klik Salin, tempel di Notepad (Ctrl+V): password. Tekan Win+V: password TIDAK boleh ada di'
Write-Host '     riwayat clipboard (bila riwayat clipboard Windows aktif). Tunggu 10 detik, tempel lagi: kosong.'
Write-Host ' W6. Klik Salin, lalu salin kata lain dari Notepad sebelum 10 detik: setelah 10 detik, kata lain itu'
Write-Host '     harus tetap ada di clipboard.'
Write-Host ' W7. Klik Salin, lalu langsung klik "Kunci dan keluar": clipboard harus kosong (tempel di Notepad).'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server (putaran 1) dan membuka browser' | Out-Null
& $exe --vault $vault ui --idle-minutes 10 --clear-seconds 10
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'server putaran 1 berhenti dengan normal (kode keluar 0)'

Write-Host ''
Write-Host 'Putaran 2 (auto-lock 1 menit):'
Write-Host ' W8. Ketik MASTER UJI, buka contoh-satu, lalu JANGAN klik apa pun selama 1 menit. Halaman harus'
Write-Host '     menjadi kosong dengan pesan "Dikunci karena tidak ada aktivitas", dan terminal kembali ke skrip.'
Write-Host '     (Coba juga: tutup tab TANPA "Kunci dan keluar", lalu lihat terminal: server berhenti sendiri.)'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server (putaran 2) dan membuka browser' | Out-Null
& $exe --vault $vault ui --idle-minutes 1
$k = $LASTEXITCODE
Lapor ($k -eq 0) 'server putaran 2 berhenti sendiri (auto-lock; kode keluar 0)'

Remove-Item -Recurse -Force $dir
# Set-Clipboard -Value '' gagal (nilai kosong dianggap null); clip menerima masukan kosong.
cmd /c "echo off | clip"

Write-Host ''
Write-Host '=============== RINGKASAN ===============' -ForegroundColor Cyan
foreach ($baris in $script:rekam) {
    if ($baris.StartsWith('[GAGAL]')) {
        Write-Host $baris -ForegroundColor Red
    } else {
        Write-Host $baris -ForegroundColor Green
    }
}
Write-Host '-----------------------------------------'
Write-Host 'Laporkan juga: hasil Q1 dan W1 sampai W8 (OK atau apa yang berbeda), dan apakah layar'
Write-Host 'benar-benar bersih setelah langkah 4 (scroll ke atas di terminal: ada password tertinggal?).'
if ($script:gagal -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP6 selesai bila Q1 dan W1-W8 juga OK.' -ForegroundColor Green
    exit 0
} else {
    Write-Host ("HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum lanjut ke CP7." -f $script:gagal) -ForegroundColor Red
    exit 1
}
