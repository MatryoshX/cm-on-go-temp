# CP6 - Checks the hardening features: automated tests, clipboard, export/import, the delay after
# wrong passwords, the web server's auto-lock, then manual checks (QR with a phone camera,
# browser, clipboard).
#
# Run from the project folder, in PowerShell:
#   powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp6.ps1
#
# The script creates TEST vaults in the TEMP folder (never the real vault). Passwords are typed
# at cm's hidden prompt and are never read by the script (about 32 times; every step says what
# to type). Steps that need typing call cm.exe directly, not through a function that captures
# output, so prompts and error messages show as they are; the result is judged from the exit
# code ($LASTEXITCODE) and from file contents. The "yes" answers to confirmation questions are
# piped in by the script. cm clears the screen in step 4 on purpose; every result is printed
# again in the summary at the end.
#
# Part 1: automated tests, test vault, clipboard, export/import, delay after wrong passwords.
# Part 2: web server auto-lock without typing any password (about 1 minute).
# Part 3: manual checks (QR + phone camera, browser, clipboard); the owner reports the results.

. (Join-Path $PSScriptRoot 'common.ps1')

# Move to the project folder (one level above the scripts folder).
Set-Location (Join-Path $PSScriptRoot '..')

Write-Host 'CP6 - pemeriksaan hardening'
Write-Host '---------------------------'
Write-Host 'Karang SEKARANG lima password uji, lalu pakai terus (JANGAN pakai password aslimu):'
Write-Host '  MASTER UJI     : misalnya "uji-coba-12345"   (minimal 12 karakter)'
Write-Host '  EXPORT UJI     : misalnya "export-uji-98765" (minimal 12 karakter, BEDA dari MASTER UJI)'
Write-Host '  MASTER DUA     : misalnya "master-dua-43210" (minimal 12 karakter; untuk vault uji kedua)'
Write-Host '  PASSWORD ENTRI : misalnya "entri-uji-1"      (bebas)'
Write-Host '  SALAH          : misalnya "salah-sengaja-1"  (sengaja salah)'

& cargo build --quiet
if ($LASTEXITCODE -ne 0) {
    Write-Host '[GAGAL] cargo build gagal. Perbaiki dulu sebelum lanjut.' -ForegroundColor Red
    exit 1
}
$exe = (Resolve-Path '.\target\debug\cm.exe').Path

& cargo test --quiet
Report ($LASTEXITCODE -eq 0) 'cargo test lulus'

$dir = Join-Path $env:TEMP 'cm-verify-cp6'
if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
New-Item -ItemType Directory -Force $dir | Out-Null
$vault = Join-Path $dir 'vault.cmv'
$vaultTwo = Join-Path $dir 'vault-two.cmv'
$exportFile = Join-Path $dir 'backup.cmx'

Write-Host ''
Write-Host '===== BAGIAN 1 - CLI =====' -ForegroundColor Cyan

Step 'LANGKAH 1: buat vault uji. Ketik MASTER UJI, lalu ketik lagi yang sama.'
& $exe --vault $vault init --target-ms 300
Report (($LASTEXITCODE -eq 0) -and (Test-Path $vault)) 'init membuat vault uji'

Step 'LANGKAH 2: tambah "sample-one" dengan password acak. Ketik MASTER UJI.'
& $exe --vault $vault add sample-one --username budi --generate
Report ($LASTEXITCODE -eq 0) 'add --generate berhasil'

Step 'LANGKAH 3: tambah "sample-two". Ketik MASTER UJI, lalu PASSWORD ENTRI dua kali.'
& $exe --vault $vault add sample-two --username sari
Report ($LASTEXITCODE -eq 0) 'add dengan password dari prompt berhasil'

Step 'LANGKAH 4: show --reveal selama 5 detik. Ketik MASTER UJI. Password tampil per 4 karakter, lalu LAYAR DIBERSIHKAN.'
Write-Host '   (Amati: password terlihat, hitungan 5 detik, lalu layar kosong. Hasil dicetak ulang di akhir.)'
& $exe --vault $vault show sample-one --reveal --group 4 --timeout 5
Report ($LASTEXITCODE -eq 0) 'show --reveal selesai (amati sendiri: password hilang dari layar setelah 5 detik)'

Step 'LANGKAH 5: validasi argumen tanpa prompt (semua harus ditolak).'
& $exe --vault $vault show sample-one --timeout 10
Report ($LASTEXITCODE -ne 0) '--timeout tanpa --reveal/--copy/--qr ditolak'
& $exe --vault $vault show sample-one --reveal --copy
Report ($LASTEXITCODE -ne 0) '--reveal bersama --copy ditolak'
& $exe --vault $vault show sample-one --group 4
Report ($LASTEXITCODE -ne 0) '--group tanpa --reveal ditolak'

Step 'LANGKAH 6: salin ke clipboard, timeout 5 detik. Ketik MASTER UJI, lalu BIARKAN 5 detik.'
Set-Clipboard -Value 'before-test'
& $exe --vault $vault show sample-one --copy --timeout 5
Report ($LASTEXITCODE -eq 0) 'show --copy selesai'
$clip = Get-Clipboard -Raw
Report ([string]::IsNullOrEmpty($clip) -or ($clip.Trim() -eq '')) 'clipboard kosong setelah waktu habis (password tidak tertinggal)'

Step 'LANGKAH 7: clipboard yang SUDAH DIGANTI tidak boleh dihapus. Ketik MASTER UJI dan biarkan (skrip mengganti clipboard sendiri 2 detik setelah cm menyalin).'
# A helper in a separate process (STA): waits until the clipboard differs from its start value
# (cm copied), waits 2 more seconds, then replaces it with other text.
$helper = Join-Path $dir 'swap-clipboard.ps1'
$helperLines = @(
    '$deadline = (Get-Date).AddSeconds(120)',
    'while ((Get-Date) -lt $deadline) {',
    '    $current = Get-Clipboard -Raw',
    '    if (($null -ne $current) -and ($current.Trim() -ne "") -and ($current.Trim() -ne "before-test")) { break }',
    '    Start-Sleep -Milliseconds 200',
    '}',
    'Start-Sleep -Seconds 2',
    'Set-Clipboard -Value "test-sentinel"'
)
Set-Content -Path $helper -Value $helperLines -Encoding ASCII
Set-Clipboard -Value 'before-test'
$helperArguments = '-STA -NoProfile -ExecutionPolicy Bypass -File "{0}"' -f $helper
Start-Process -FilePath 'powershell.exe' -WindowStyle Hidden -ArgumentList $helperArguments | Out-Null
& $exe --vault $vault show sample-one --copy --timeout 6
Report ($LASTEXITCODE -eq 0) 'show --copy (dengan clipboard diganti di tengah jalan) selesai'
$clip = Get-Clipboard -Raw
Report (($null -ne $clip) -and ($clip.Trim() -eq 'test-sentinel')) 'isi clipboard yang sudah diganti pengguna tidak disentuh'

Step 'LANGKAH 8: export. Ketik MASTER UJI, lalu EXPORT UJI dua kali.'
& $exe --vault $vault export $exportFile
Report (($LASTEXITCODE -eq 0) -and (Test-Path $exportFile)) 'export membuat file dan lolos verifikasi bawaan'

Step 'LANGKAH 9: export ke file yang sudah ada harus ditolak (tanpa prompt).'
& $exe --vault $vault export $exportFile
Report ($LASTEXITCODE -ne 0) 'export tidak menimpa file yang sudah ada'

Step 'LANGKAH 10: password export SAMA dengan master harus ditolak. Ketik MASTER UJI, lalu MASTER UJI dua kali.'
$rejectedExport = Join-Path $dir 'not-created.cmx'
& $exe --vault $vault export $rejectedExport
Report (($LASTEXITCODE -ne 0) -and (-not (Test-Path $rejectedExport))) 'password export yang sama dengan master ditolak, file tidak dibuat'

Step 'LANGKAH 11: file export dibuka dengan MASTER UJI; harus ditolak.'
& $exe --vault $exportFile check
Report ($LASTEXITCODE -ne 0) 'file export tidak bisa dibuka dengan master password'

Step 'LANGKAH 12: file export dibuka dengan EXPORT UJI; harus berhasil (formatnya sama dengan vault).'
& $exe --vault $exportFile check
Report ($LASTEXITCODE -eq 0) 'file export bisa dibuka dengan password export'

Step 'LANGKAH 13: buat vault uji KEDUA. Ketik MASTER DUA, lalu ketik lagi yang sama.'
& $exe --vault $vaultTwo init --target-ms 300
Report (($LASTEXITCODE -eq 0) -and (Test-Path $vaultTwo)) 'init vault kedua berhasil'

Step 'LANGKAH 14: import. Ketik MASTER DUA, lalu EXPORT UJI. Jawaban "yes" dikirim skrip.'
Write-Host '   (Amati: "Export file valid: 2 entries (2 new, 0 name conflicts will be skipped)." lalu "Import finished: 2 added, 0 replaced, 0 skipped.")'
'yes' | & $exe --vault $vaultTwo import $exportFile
Report ($LASTEXITCODE -eq 0) 'import berhasil'

Step 'LANGKAH 15: import yang sama lagi. Ketik MASTER DUA, lalu EXPORT UJI. Jawaban "yes" dikirim skrip.'
Write-Host '   (Amati: "2 name conflicts will be skipped" lalu "Import finished: 0 added, 0 replaced, 2 skipped.")'
'yes' | & $exe --vault $vaultTwo import $exportFile
Report ($LASTEXITCODE -eq 0) 'import ulang selesai (entri bentrok dilewati, tidak ada duplikat)'

Step 'LANGKAH 16: daftar vault kedua. Ketik MASTER DUA. Harus ada tepat sample-one dan sample-two ("2 entries").'
& $exe --vault $vaultTwo list
Report ($LASTEXITCODE -eq 0) 'list vault kedua berhasil (periksa sendiri: 2 entries)'

Step 'LANGKAH 17: import dengan password export SALAH. Ketik MASTER DUA, lalu SALAH.'
& $exe --vault $vaultTwo import $exportFile --yes
Report ($LASTEXITCODE -ne 0) 'import dengan password export salah ditolak'

Step 'LANGKAH 18: jeda password salah. Ketik SALAH tiga kali (tiga perintah berturut-turut).'
for ($i = 1; $i -le 3; $i++) {
    Write-Host ('   Percobaan salah ke-{0}: ketik SALAH.' -f $i)
    & $exe --vault $vault check
    Report ($LASTEXITCODE -ne 0) ('percobaan salah ke-{0} ditolak' -f $i)
}
Report (Test-Path ($vault + '.fail')) 'catatan percobaan salah (vault.cmv.fail) dibuat'

Step 'LANGKAH 19: percobaan ke-4 harus ditolak SEBELUM prompt (jeda 2 detik). Tidak perlu mengetik.'
& $exe --vault $vault check
Report ($LASTEXITCODE -ne 0) 'setelah 3 kali salah, percobaan berikutnya ditolak karena jeda (lihat pesan "try again in ... seconds")'

Step 'LANGKAH 20: tunggu 3 detik, lalu ketik MASTER UJI (benar); harus berhasil dan mereset hitungan.'
Start-Sleep -Seconds 3
& $exe --vault $vault check
Report ($LASTEXITCODE -eq 0) 'setelah jeda lewat, master password benar diterima'
Report (-not (Test-Path ($vault + '.fail'))) 'catatan percobaan salah dihapus setelah berhasil'

Write-Host ''
Write-Host '===== BAGIAN 2 - SERVER WEB (tanpa mengetik password; sekitar 1 menit) =====' -ForegroundColor Cyan

Step 'LANGKAH 21: server uji dengan auto-lock 1 menit.'
$server = Start-UiServer -Exe $exe -Vault $vault -Dir $dir -ExtraArguments '--idle-minutes 1'
try {
    Report (($server.Port -gt 0) -and ($server.Token.Length -eq 64)) 'server uji berjalan dan mencetak alamat dengan token'

    if ($server.Port -gt 0) {
        $port = $server.Port
        $hostHeader = "Host: 127.0.0.1:$port"
        $tokenHeader = "X-CM-Token: $($server.Token)"
        $originHeader = "Origin: http://127.0.0.1:$port"

        $reply = Send-Request $port 'POST' '/api/copy' @($hostHeader, $tokenHeader, $originHeader) '{"text":"x"}'
        Report ($reply.Status -eq 401) '/api/copy saat vault terkunci ditolak (401)'
        $reply = Send-Request $port 'POST' '/api/qr' @($hostHeader, $tokenHeader, $originHeader) '{"name":"sample-one"}'
        Report ($reply.Status -eq 401) '/api/qr saat vault terkunci ditolak (401)'
        $reply = Send-Request $port 'POST' '/api/copy' @($hostHeader, 'X-CM-Token: wrong', $originHeader) '{"text":"x"}'
        Report ($reply.Status -eq 401) '/api/copy tanpa token yang benar ditolak (401)'

        $wrongBody = '{"password":"wrong-on-purpose-123"}'
        for ($i = 1; $i -le 3; $i++) {
            $reply = Send-Request $port 'POST' '/api/unlock' @($hostHeader, $tokenHeader, $originHeader) $wrongBody
            Report ($reply.Status -eq 401) ('unlock dengan password salah ke-{0} ditolak (401)' -f $i)
        }
        $reply = Send-Request $port 'POST' '/api/unlock' @($hostHeader, $tokenHeader, $originHeader) $wrongBody
        Report ($reply.Status -eq 429) 'percobaan ke-4 ditolak karena jeda (429)'
        Report ($reply.Text -notlike '*wrong-on-purpose-123*') 'pesan error tidak memuat password yang dikirim'

        Write-Host '   Menunggu server berhenti sendiri (auto-lock 1 menit, paling lama 80 detik)...'
        $stopped = $server.Process.WaitForExit(80000)
        Report $stopped 'server berhenti sendiri setelah 1 menit tanpa aktivitas'
        if ($stopped) {
            Report ($server.Process.ExitCode -eq 0) 'server berhenti dengan kode keluar 0'
            $serverText = Get-Content $server.OutFile -Raw -ErrorAction SilentlyContinue
            Report ($serverText -match 'No activity') 'server mencetak alasan berhenti ("No activity")'
        }
    }
} finally {
    if (-not $server.Process.HasExited) { Stop-Process -Id $server.Process.Id -Force }
}

Write-Host ''
Write-Host '===== BAGIAN 3 - UJI MANUAL =====' -ForegroundColor Cyan
Write-Host 'Siapkan: HP Android dengan kamera (atau Google Lens), Notepad, dan Brave. Lakukan langkah berikut'
Write-Host 'dan LAPORKAN hasilnya (OK atau apa yang berbeda). Master di vault uji: MASTER UJI.'
Write-Host ''
Write-Host ' Q1. QR di terminal: skrip menjalankan "show sample-one --qr --timeout 60". Ketik MASTER UJI.'
Write-Host '     Pindai QR dengan kamera HP. Hasilnya harus teks password saja (tidak ada awalan lain).'
Write-Host '     Catat: terbaca atau tidak, dan dari jarak berapa. Setelah 60 detik layar dibersihkan.'
Write-Host '     Bila tidak terbaca di terminal gelap, catat tema terminalmu (gelap/terang).'
Write-Host ''
Read-Host 'Tekan Enter untuk menjalankan Q1' | Out-Null
& $exe --vault $vault show sample-one --qr --timeout 60
Report ($LASTEXITCODE -eq 0) 'show --qr selesai (hasil pindaian: lapor manual)'

Write-Host ''
Write-Host 'Selanjutnya server web uji dibuka dua kali. Putaran 1 (auto-lock 10 menit, clipboard dibersihkan 10 detik),'
Write-Host 'di browser (Brave) lewat alamat yang terbuka otomatis:'
Write-Host ' W1. Ketik MASTER UJI di kolom master: Brave TIDAK boleh menawarkan menyimpan password dan tidak'
Write-Host '     boleh ada ikon kunci di bilah alamat. Coba juga mengetik di kolom "Change master password" dan'
Write-Host '     kolom password pada form Add/Edit (tanpa menyimpan). Catat bila ada tawaran menyimpan.'
Write-Host ' W2. Buka sample-one, klik Show: password terlihat, lalu tersembunyi sendiri sekitar 15 detik.'
Write-Host ' W3. Klik "Large text": password besar, jarak tiap 4 karakter, angka biru dan simbol merah;'
Write-Host '     hilang sendiri sekitar 15 detik. Salin teksnya dengan mouse: tidak ada spasi di hasil salinan.'
Write-Host ' W4. Klik QR: pindai dengan HP; hasilnya harus sama dengan password. Hilang sendiri sekitar 30 detik.'
Write-Host ' W5. Klik Copy, tempel di Notepad (Ctrl+V): password. Tekan Win+V: password TIDAK boleh ada di'
Write-Host '     riwayat clipboard (bila riwayat clipboard Windows aktif). Tunggu 10 detik, tempel lagi: kosong.'
Write-Host ' W6. Klik Copy, lalu salin kata lain dari Notepad sebelum 10 detik: setelah 10 detik, kata lain itu'
Write-Host '     harus tetap ada di clipboard.'
Write-Host ' W7. Klik Copy, lalu langsung klik "Lock and quit": clipboard harus kosong (tempel di Notepad).'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server (putaran 1) dan membuka browser' | Out-Null
& $exe --vault $vault ui --idle-minutes 10 --clear-seconds 10
Report ($LASTEXITCODE -eq 0) 'server putaran 1 berhenti dengan normal (kode keluar 0)'

Write-Host ''
Write-Host 'Putaran 2 (auto-lock 1 menit):'
Write-Host ' W8. Ketik MASTER UJI, buka sample-one, lalu JANGAN klik apa pun selama 1 menit. Halaman harus'
Write-Host '     menjadi kosong dengan pesan "Locked because of inactivity; the server has stopped. Close this tab.",'
Write-Host '     dan terminal kembali ke skrip.'
Write-Host '     (Coba juga: tutup tab TANPA "Lock and quit", lalu lihat terminal: server berhenti sendiri.)'
Write-Host ''
Read-Host 'Tekan Enter untuk memulai server (putaran 2) dan membuka browser' | Out-Null
& $exe --vault $vault ui --idle-minutes 1
Report ($LASTEXITCODE -eq 0) 'server putaran 2 berhenti sendiri (auto-lock; kode keluar 0)'

Remove-Item -Recurse -Force $dir
# Set-Clipboard -Value '' fails (an empty value counts as null); clip accepts empty input.
cmd /c "echo off | clip"

Write-Record
Write-Host 'Laporkan juga: hasil Q1 dan W1 sampai W8 (OK atau apa yang berbeda), dan apakah layar'
Write-Host 'benar-benar bersih setelah langkah 4 (scroll ke atas di terminal: ada password tertinggal?).'
if ($script:failed -eq 0) {
    Write-Host 'HASIL OTOMATIS: semua pemeriksaan LULUS. CP6 selesai bila Q1 dan W1-W8 juga OK.' -ForegroundColor Green
    exit 0
}
Write-Host ('HASIL: {0} pemeriksaan GAGAL. Perbaiki dulu sebelum lanjut ke CP7.' -f $script:failed) -ForegroundColor Red
exit 1
