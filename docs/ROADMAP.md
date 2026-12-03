# Credential Manager (`cm`) - Roadmap Proyek

Versi dokumen: 1.0 | Dikunci: 25 November 2026 | Status: lihat bagian 12 (Pelacak status)

Lanjutan setelah v1.0.0 (CP8 dan seterusnya): lihat `docs/ROADMAP-V2.md`. Bagian 12 dan 13 di sini dibekukan untuk CP0-CP7.

Dokumen ini adalah acuan tunggal proyek. Nomor dan cakupan CP0-CP7 tidak berubah selama
proyek berjalan (lihat bagian 9). Dokumen ini ditujukan untuk dibaca pemilik proyek dan
juga oleh asisten AI yang membantu (lihat bagian 11).

## 1. Ringkasan

Tool portabel yang mirip password manager sekaligus generator password/PIN.
Berjalan dari USB flashdisk di Windows tanpa instalasi. Data disimpan di vault terenkripsi.
Untuk Android, credential dipindahkan dari PC lewat QR code atau diketik manual.

## 2. Konteks pemilik proyek

- Bukan programmer. Mengenal Python, Lua, dan Dart. Proyek sebelumnya dikerjakan dengan bantuan AI.
- Windows 11, VSCode. Hasil akhir dijalankan di Windows.
- Mobile: Android. Alur pemakaian: buka tool di PC/laptop, lalu pindahkan credential ke HP
  (QR code atau ketik manual), terutama untuk password yang rumit.
- Implikasi: kode dibuat sederhana, komentar berbahasa Indonesia, petunjuk langkah demi langkah,
  dan setiap paket punya cara verifikasi yang jelas.

## 3. Keputusan terkunci

| Hal | Keputusan |
|---|---|
| Bahasa | Rust, edition 2021 |
| OS target | Windows 10/11 x64 (MSVC toolchain). Linux/macOS di luar cakupan v1.0 |
| Editor | VSCode + rust-analyzer |
| Antarmuka | CLI (CP1-CP4), lalu UI web lokal di `127.0.0.1` (CP5). CLI tetap tersedia |
| Kripto | Argon2id (master password menjadi kunci) + XChaCha20-Poly1305 (enkripsi vault) |
| Parameter Argon2id | Diukur di CP2 agar membuka vault sekitar 1 detik di PC pemilik; disimpan di header vault |
| Format vault | JSON terenkripsi dengan header berversi (magic, versi, parameter KDF, salt, nonce). Header ikut diautentikasi (AAD) |
| Lokasi data | Folder `vault\` di sebelah folder `bin\` pada USB |
| Pustaka utama | `clap`, `rpassword`, `rand` (OsRng), `argon2`, `chacha20poly1305`, `zeroize`, `serde`, `serde_json`, `tiny_http` (CP5), `arboard` dan `qrcode` (CP6) |
| Versi program | CP0 = 0.0.0, CP1 = 0.1.0, ... CP6 = 0.6.0, CP7 = 1.0.0 |
| Mobile | Tampilan mudah diketik (CP1) dan QR code di layar (CP6). Tanpa jaringan atau cloud |

## 4. Model ancaman (apa yang dilindungi dan tidak)

Dilindungi:
- Flashdisk hilang, dicuri, atau dibaca orang lain (isi vault terenkripsi).
- Password tertinggal di clipboard (auto-clear di CP6).

Tidak dilindungi (batasan yang harus dipahami):
- Komputer yang sudah terinfeksi keylogger atau malware.
- Orang yang mengintip layar saat password ditampilkan.
- Master password yang lemah.
- Flashdisk rusak atau hilang tanpa backup (data hilang). Karena itu backup (CP6) wajib dibiasakan.

## 5. Aturan keamanan yang tidak boleh dilanggar

1. Tidak membuat algoritma kripto sendiri. Hanya primitif standar dari pustaka mapan.
2. Password tidak pernah lewat argumen perintah (tersimpan di riwayat shell). Selalu lewat prompt tersembunyi.
3. Rahasia tidak ditulis ke log, pesan error, atau file sementara.
4. Tidak ada koneksi keluar. Server UI hanya di `127.0.0.1`. Tidak ada telemetri atau CDN.
5. Penyimpanan vault harus atomik (tulis file sementara lalu rename) dan menyisakan `.bak`.
6. Format vault berversi. Perubahan format wajib disertai migrasi.
7. Dependensi dibatasi dan dikunci lewat `Cargo.lock`. Dependensi baru di luar daftar butuh alasan tertulis.
8. Vault dan file rahasia tidak boleh masuk git.

## 6. Struktur target (akhir CP7, indikatif)

Nama file bisa disesuaikan tanpa mengubah cakupan CP.

```
credential-manager/
  Cargo.toml, Cargo.lock
  src/
    main.rs          pintu masuk
    lib.rs           pustaka (modul; hanya vault dibuka untuk tes integrasi)
    generator.rs     CP1
    vault/           CP2-CP3 (format, kripto, penyimpanan, entri)
    cli.rs           CP3
    web/             CP5 (server + aset HTML/JS)
    security.rs      CP6 (auto-lock, clipboard, QR)
  tests/             CP7 (tes integrasi)
  scripts/           verify-cp0.ps1, build.ps1 (CP4)
  docs/              ROADMAP.md, SETUP-WINDOWS.md, panduan lain
  dist/              hasil build (tidak masuk git)
```

Isi USB (hasil CP4):

```
USB:\
  bin\cm.exe
  vault\vault.cmv     dibuat otomatis (ekstensi bisa berubah di CP2)
  README.txt
```

## 7. Roadmap CP0-CP7

Ukuran adalah perkiraan baris yang berubah per paket.

### CP0 - Persiapan dan keputusan (versi 0.0.0)
- Isi: panduan instal (`docs/SETUP-WINDOWS.md`), kerangka Cargo (program "Hello"), `.gitignore`,
  README, skrip `scripts/verify-cp0.ps1`, dokumen ini.
- Ukuran: dokumen saja, kode sekitar 10 baris.
- Konsep Rust: cargo, `Cargo.toml`, `fn main`, `println!`.
- Selesai bila: `cargo run` menampilkan `cm 0.0.0 - Credential Manager (CP0: toolchain OK)`,
  `verify-cp0.ps1` semua `[OK]`, dan tag git `cp0` dibuat.

### CP1 - Kerangka + generator password/PIN (versi 0.1.0, sekitar 250 baris)
- Isi: modul `generator`; perintah `cm gen` dan `cm pin`; opsi panjang, jenis karakter,
  `--no-symbols`, `--no-ambiguous` (mengecualikan `0/O`, `1/l/I`), `--group N` (dikelompokkan
  per N karakter agar mudah diketik), `--count`; pengacakan dari OS tanpa bias; minimal satu
  karakter dari tiap kelompok yang aktif; estimasi kekuatan (entropi) ditampilkan; tes otomatis.
- Dependensi baru: `clap`, `rand`.
- Konsep Rust: modul, `struct`, `Result`, `#[test]`, derive.
- Selesai bila: `cargo test` lulus; `cm gen --length 20` menghasilkan 20 karakter;
  `--no-ambiguous` tidak pernah menghasilkan karakter mirip; `cm pin --length 6` menghasilkan 6 digit.

### CP2 - Format vault + enkripsi (versi 0.2.0, sekitar 400 baris)
- Isi: `cm init` (buat vault, master password lewat prompt tersembunyi + konfirmasi); header
  berversi; XChaCha20-Poly1305 dengan header sebagai AAD; tulis atomik + `.bak`; penghapusan
  rahasia dari memori (`zeroize`); `cm check` untuk menguji pembukaan vault; tes untuk password
  salah, file terpotong, dan header yang diubah.
- Dependensi baru: `argon2`, `chacha20poly1305`, `zeroize`, `serde`, `serde_json`, `rpassword`.
- Konsep Rust: `Vec<u8>` vs `String`, operator `?`, serde, `Drop`/`Zeroize`.
- Selesai bila: init lalu check berhasil; password salah ditolak dengan pesan jelas; mengubah
  satu byte file vault terdeteksi dan ditolak; seluruh tes lulus.

### CP3 - Kelola kredensial lewat CLI (versi 0.3.0, sekitar 450 baris)
- Isi: `cm add`, `list`, `show`, `search`, `edit`, `delete`, `passwd` (ganti master password);
  entri berisi nama, username, password, URL, catatan, waktu dibuat/diubah; `--generate`
  menghubungkan generator ke tambah/ubah; `show` menyembunyikan password kecuali `--reveal`.
- Konsep Rust: `enum`, `match`, `Option`, koleksi `Vec` berisi `struct`, subperintah clap.
- Selesai bila: siklus tambah, cari, ubah, hapus berjalan; data tetap ada setelah program ditutup;
  setelah `passwd`, master password lama tidak bisa membuka vault; tes lulus.

### CP4 - Build portable + tata letak USB (versi 0.4.0, sekitar 120 baris + skrip)
- Isi: `scripts\build.ps1` (build release lalu menyusun `dist\USB\`); profil release (ukuran kecil);
  path vault relatif terhadap lokasi `cm.exe` (aman di drive berhuruf apa pun) dengan opsi
  `--vault <path>` sebagai pengganti; `README.txt` untuk USB; checksum SHA-256 untuk `cm.exe`.
- Catatan: `cm.exe` tidak ditandatangani, jadi SmartScreen mungkin memperingatkan. Penandatanganan
  kode di luar cakupan v1.0.
- Konsep Rust: `std::env::current_exe`, `PathBuf`, `std::fs`, profil release.
- Selesai bila: isi `dist\USB\` disalin ke flashdisk dan berjalan dari drive lain tanpa instalasi;
  vault terbentuk di `vault\` pada flashdisk.

### CP5 - UI web lokal (versi 0.5.0, sekitar 600 baris termasuk HTML/JS)
- Isi: `cm ui` memulai server di `127.0.0.1` pada port acak lalu membuka browser; token sesi acak;
  pemeriksaan header Host/Origin; layar buka vault, daftar dan pencarian, detail (password
  tersembunyi + tombol salin), form tambah/ubah/hapus, generator (dengan mode mudah diketik);
  seluruh aset HTML/CSS/JS di-embed di `cm.exe` (tanpa sumber eksternal); tombol "Kunci dan keluar".
- Dependensi baru: `tiny_http`.
- Konsep Rust: server HTTP sinkron, `include_str!`, state bersama (`Arc<Mutex>`), JSON.
- Selesai bila: seluruh fungsi CP3 bisa dipakai dari browser; permintaan tanpa token atau dari
  alamat lain ditolak; tidak ada permintaan jaringan keluar (diperiksa lewat tab Network browser).

### CP6 - Hardening + fitur pemakaian (versi 0.6.0, sekitar 400 baris)
- Isi: auto-lock saat idle (bawaan 5 menit, bisa diatur); auto-clear clipboard (bawaan 20 detik)
  dengan pengecualian dari riwayat/cloud clipboard Windows bila didukung pustaka; password
  ditampilkan sementara lalu tersembunyi otomatis; mode huruf besar untuk dibaca sambil mengetik;
  QR code (terminal dan UI web) berisi password saja dan hilang otomatis; export terenkripsi
  (password export terpisah) dan import dengan verifikasi; jeda bertahap setelah password salah berulang.
- Catatan jujur: jeda percobaan hanya mencegah salah ketik berulang. Ia tidak melindungi dari
  serangan offline pada salinan file vault; itu tugas Argon2id dan master password yang kuat.
- Dependensi baru: `arboard`, `qrcode`.
- Konsep Rust: `Instant`/`Duration`, thread, state penguncian.
- Selesai bila: vault terkunci otomatis; clipboard terhapus sesuai waktu; QR terbaca kamera
  Android dan hilang otomatis; hasil export bisa di-import kembali dengan utuh.

### CP7 - Uji akhir + rilis (versi 1.0.0, sekitar 150 baris + dokumen)
- Isi: tes integrasi di `tests/` (vault korup, penulisan terputus, password sangat panjang,
  karakter Unicode, sekitar 1000 entri); `cargo fmt` dan `cargo clippy` bersih; panduan pemakaian
  harian; panduan backup dan pemulihan; prosedur bila flashdisk hilang; `docs/RELEASE-CHECKLIST.md`;
  paket rilis final beserta checksum.
- Konsep Rust: tes integrasi, `clippy`, `rustfmt`.
- Selesai bila: seluruh daftar periksa rilis lulus dan latihan memulihkan dari backup berhasil.

## 8. Di luar cakupan v1.0

Sinkronisasi cloud, ekstensi browser/autofill, aplikasi Android native, Linux/macOS/iOS,
penandatanganan kode, TOTP/2FA, berbagi vault antar pengguna. Boleh dikerjakan setelah v1.0
sebagai CP tambahan tanpa mengubah CP0-CP7.

## 9. Aturan konsistensi roadmap

1. Nomor, nama, dan cakupan CP0-CP7 tidak diubah selama proyek berjalan.
2. Jika perlu perubahan atau ada masalah yang menuntut pekerjaan baru, tidak ada penyisipan atau
   penomoran ulang. Dicatat sebagai CP tambahan (misalnya `CP3.1`) lengkap dengan alasannya,
   lalu dicatat di bagian 13.
3. Ukuran perubahan per CP dijaga terukur: tidak dipecah terlalu kecil dan tidak digabung terlalu besar.

## 10. Format paket per CP

Setiap CP dikirim sebagai satu zip dengan struktur:

```
cm-cpN.zip
  cm-cpN/
    APPLY.md     cara penerapan, daftar file, cara verifikasi, cara kembali (baca dulu)
    project/     file yang ditambah atau diubah, dengan struktur folder sama seperti proyek
cm-cpN.patch     patch git, file terpisah (opsional, mulai CP1)
```

Cara menerapkan (ringkas): ekstrak zip, salin isi `project\` ke folder proyek (timpa jika ditanya),
jalankan langkah verifikasi di `APPLY.md`, lalu `git add -A`, `git commit`, `git tag cpN`.
Cara kembali: `git reset --hard cp(N-1)` (membuang perubahan yang belum di-commit).

## 11. Aturan untuk asisten AI pada proyek ini

- Baca dokumen ini di awal sesi dan patuhi nomor, cakupan, dan ukuran CP.
- Satu CP menghasilkan satu paket sesuai format pada bagian 10.
- Jaga kode sederhana: tanpa `unsafe`, tanpa async, fitur lanjutan seminimal mungkin; komentar berbahasa Indonesia.
- Tes unit ditulis di file terpisah (`#[cfg(test)] mod tests;` dengan isi di `<modul>/tests.rs`), bukan di file kode utama.
- Kode bersih dan tidak "slop": komentar menjelaskan alasan (bukan mengulang kode), tanpa kode mati atau duplikasi, nama yang tidak menyesatkan, visibilitas (`pub`) secukupnya. `cargo clippy --all-targets -- -D warnings` dan `cargo fmt --check` harus bersih di setiap paket.
- Jelaskan istilah teknis dengan bahasa awam, dan sertakan "konsep Rust yang muncul" per CP.
- Jangan menambah dependensi di luar daftar bagian 3 tanpa alasan tertulis.
- Katakan dengan jujur apa yang sudah dan belum diuji (misalnya tes di Linux sandbox, bukan di Windows pemilik).
- Jika menemukan masalah keamanan pada CP sebelumnya, laporkan dan usulkan CP tambahan.
- Jangan pernah meminta pemilik proyek mengirim master password, isi vault, atau credential asli.

## 12. Pelacak status

| CP | Status | Tag git | Tanggal |
|---|---|---|---|
| CP0 | Selesai (diverifikasi pemilik di Windows 11) | cp0 | 2026-11-25 |
| CP1 | Selesai (diverifikasi pemilik di Windows 11) | cp1 | 2026-11-26 |
| CP2 | Selesai (diverifikasi pemilik di Windows 11) | cp2 | 2026-11-26 |
| CP2.1 | Selesai (diverifikasi pemilik di Windows 11) | cp2.1 | 2026-11-27 |
| CP3 | Selesai (diverifikasi pemilik di Windows 11) | cp3 | 2026-11-27 |
| CP4 | Selesai (diverifikasi pemilik di Windows 11) | cp4 | 2026-11-28 |
| CP5 | Selesai (diverifikasi pemilik di Windows 11) | cp5 | 2026-11-29 |
| CP6 | Selesai (diverifikasi pemilik di Windows 11) | cp6 | 2026-12-01 |
| CP7 | Selesai (diverifikasi pemilik di Windows 11) | cp7 / v1.0.0 | 2026-12-01 |

## 13. Catatan perubahan roadmap

- 2026-11-25, v1.0: roadmap dikunci. Dibanding rencana awal di percakapan: target dipersempit ke
  Windows karena memilih Rust (build lintas OS lebih repot); mobile = Android; fitur mudah diketik
  ditempatkan di CP1 dan QR code di CP6.
- 2026-11-25, klarifikasi (cakupan CP tidak berubah): nama paket diselaraskan menjadi `cm-cpN.zip`
  (sebelumnya tertulis `cmN/`), sesuai paket CP0 yang sudah dipakai.
- 2026-11-26, klarifikasi CP2 (cakupan CP tidak berubah): opsi global `--vault <path>` dipakai sejak
  CP2 karena verifikasi harus memakai vault uji, bukan vault asli; CP4 tetap yang mengubah lokasi
  bawaan menjadi relatif terhadap `cm.exe`. Master password baru minimal 12 karakter. Pengukuran
  Argon2id dilakukan otomatis oleh `cm init` (`--target-ms`, bawaan 1000). Batas atas parameter
  Argon2id yang diterima saat membuka vault: 256 MiB, 100 iterasi, 8 jalur. Ditambah modul `clock`
  (waktu dan tanggal) yang juga dipakai CP3. `*.tmp` masuk `.gitignore`. Profil dev mengoptimalkan
  dependensi (`[profile.dev.package."*"]`) agar Argon2id di build debug sama cepat dengan build
  rilis; tanpa itu pengukuran parameter menghasilkan iterasi terlalu sedikit. Pengingat untuk CP4:
  profil release "ukuran kecil" harus dicek agar Argon2id tidak melambat, dan vault asli dibuat
  dengan `cm.exe` hasil build final.
- 2026-11-27, CP tambahan CP2.1 (versi 0.2.1, tanpa perubahan perilaku; permintaan pemilik setelah
  CP2 lulus): tes unit dipindah ke file terpisah per modul; temuan audit dirapikan (nama konstanta
  iterasi yang ganda, `io_error` dipindah ke `VaultError::from_io`, pembantu tes bersama di
  `src/vault/test_support.rs`, offset header diturunkan dari ukuran bidang, visibilitas `pub`
  dikecilkan, komentar yang tidak akurat diperbaiki). Dua aturan baru di bagian 11 (tes terpisah,
  kode bersih). Pengingat untuk CP7: tes integrasi di `tests/` hanya bisa memanggil pustaka, jadi
  perlu memecah proyek menjadi `src/lib.rs` + `src/main.rs`; keputusan dan caranya dibahas di CP7.
- 2026-11-27, klarifikasi CP3 (cakupan CP tidak berubah): perintah dipindah dari `main.rs` ke `cli.rs`
  (`main.rs` hanya pintu masuk). Daftar entri disimpan sebagai bidang JSON baru `entries` dengan
  `#[serde(default)]`; format file vault tetap versi 1 karena header dan enkripsi tidak berubah, dan
  vault CP2 (tanpa entri) tetap terbuka (migrasi otomatis saat pertama kali disimpan). Entri dirujuk
  lewat nama yang unik (huruf besar/kecil diabaikan). `--generate [--length N]` memakai semua jenis
  karakter; jenis lain dibuat dengan `cm gen` lalu diketik lewat `--password`. `delete` meminta
  konfirmasi ("ya"), dilewati dengan `--yes`. `passwd` menulis ulang `.bak` agar tidak lagi bisa
  dibuka dengan password lama. Password hasil generator dikembalikan sebagai `Zeroizing<String>`.
- 2026-11-27, klarifikasi CP4 (cakupan CP tidak berubah): lokasi vault bawaan dihitung dari
  `std::env::current_exe` (modul baru `location`): `<folder di atas folder program>\vault\vault.cmv`;
  bila program berada langsung di akar drive, `vault\` di folder program. `--vault` tetap
  menggantikannya. Pada build dev (`cargo run`) vault bawaan jatuh di `target\vault\`, sehingga
  vault uji wajib memakai `--vault`. Folder `vault\` dibuat oleh `cm init` (penyimpanan atomik sudah
  membuat folder induk). Profil release: `opt-level = 3`, `lto`, `codegen-units = 1`,
  `panic = "abort"`, `strip`. Diukur di sandbox Linux pada vault yang sama: `opt-level` "s"/"z"
  membuat Argon2id sekitar 50% lebih lambat (1,0 menjadi 1,5 detik), dan override `opt-level` per
  pustaka tidak berlaku bila LTO aktif; karena `cm init` menyesuaikan jumlah iterasi dengan waktu,
  binary yang lebih lambat berarti iterasi lebih sedikit, yaitu KDF lebih lemah. Maka "ukuran kecil"
  dicapai lewat strip, LTO, dan abort, bukan lewat opt-level. `cm init` memperingatkan bila dijalankan
  dari build debug. Tambahan di `dist\USB\`: `SHA256.txt`; sumber `README.txt` ada di
  `scripts/usb-readme.txt`. `build.ps1` tidak pernah menyentuh `dist\USB\vault\`. Vault asli
  dibuat dengan `cm.exe` dari `dist\USB\` di flashdisk (bukan dari build debug); format vault
  berversi, jadi rilis berikutnya tetap membukanya.
- 2026-11-28, klarifikasi CP5 (cakupan CP tidak berubah): perintah baru `cm ui [--no-open]`, modul
  `web` (`mod.rs` server, `guard.rs` pemeriksaan Host/Origin/token, `api.rs` sesi dan endpoint,
  `assets/` HTML/CSS/JS yang di-embed lewat `include_str!`). Server `tiny_http` 0.12.0 (fitur bawaan
  dimatikan; dependensi turunan baru: `ascii` 1.1.0, `chunked_transfer` 1.5.0, `httpdate` 1.0.3,
  `log` 0.4.35; versi pustaka lain di `Cargo.lock` tidak berubah) mendengarkan `127.0.0.1` pada
  port acak dan melayani satu permintaan pada satu waktu: tanpa thread tambahan dan tanpa
  `Arc<Mutex>` (sesi dimiliki loop server, jadi konsep itu tidak diperlukan). Browser dibuka lewat
  `rundll32 url.dll,FileProtocolHandler` (bawaan Windows, tanpa dependensi); bila tidak dibuka
  (`--no-open` atau gagal), alamat lengkap dicetak. Token sesi acak 256 bit (`OsRng`) dibawa di
  bagian `#` alamat awal (tidak dikirim ke server dan tidak masuk Referer), dipindah halaman ke
  `sessionStorage`, dan dikirim di header `X-CM-Token` pada setiap panggilan API; bukan cookie
  (dikirim otomatis dari situs lain) dan bukan query string (masuk riwayat). Host harus
  `127.0.0.1:PORT` atau `localhost:PORT` (melawan DNS rebinding), Origin bila ada harus sama dengan
  Host (melawan CSRF), CSP ketat (`default-src 'none'`; skrip, gaya, dan koneksi hanya dari server
  sendiri), `Cache-Control: no-store`. Halaman statis tidak berisi rahasia sehingga disajikan tanpa
  token, tetapi tetap lewat pemeriksaan Host. Semua panggilan API memakai POST + JSON. Master
  password hanya dikirim di badan POST `/api/unlock` dan ditahan di memori (`Zeroizing`) selama sesi,
  karena setiap penyimpanan membuat salt baru sehingga kunci Argon2id harus diturunkan ulang;
  format vault tetap versi 1. Daftar dan detail entri tidak memuat password; password hanya keluar
  lewat `/api/password` atas permintaan. Penyimpanan yang gagal mengunci sesi kembali. Logika
  tambah/ubah/hapus/cari dipindah ke `VaultData` (`add`, `update`, `remove`, `search` yang terurut)
  dan dipakai bersama CLI dan web; `MIN_MASTER_PASSWORD_CHARS` pindah ke modul `vault`. `passwd`
  tersedia di browser dengan meminta password saat ini sekali lagi. UI tidak membuat vault baru
  (`cm init` tetap lewat CLI karena kalibrasi Argon2id harus dijalankan cm.exe release). Auto-lock,
  auto-clear clipboard, jeda percobaan salah, dan QR tetap di CP6.
- 2026-11-30, klarifikasi CP6 (cakupan CP tidak berubah): modul baru `clipboard` (`arboard`; trait
  `Board` supaya logika pembersihan bisa dites dengan clipboard palsu), `qr` (`qrcode`), dan
  `vault/throttle`; tambahan di `vault` (`export`, `open_throttled`, `VaultData::merge`) dan
  `web` (endpoint `/api/copy` dan `/api/qr`, loop server dengan batas waktu). Tidak ada thread:
  CLI memakai `sleep`, server memakai `recv_timeout` sampai kejadian terjadwal berikutnya.
  Auto-lock: hanya relevan untuk `cm ui` karena perintah CLI lain sekali jalan dan tidak menahan
  vault. Tanpa panggilan API berizin (token benar) selama `--idle-minutes` (bawaan 5, 1 sampai
  120), vault dikunci (master password dan isi ditimpa nol), clipboard dibersihkan, dan server
  BERHENTI (bukan hanya kembali ke layar buka), supaya tab yang ditinggalkan tidak menyisakan
  proses; halaman juga membersihkan dirinya sendiri dengan hitungan yang sama. Permintaan tanpa
  token atau berasal dari Host/Origin asing tidak menunda penguncian. Ctrl+C mematikan proses
  tanpa menjalankan zeroize (tidak ada penangan sinyal; itu butuh `unsafe` atau pustaka baru);
  memori dikembalikan ke sistem operasi tanpa ditimpa nol, dan clipboard tidak dibersihkan.
  Clipboard: tombol Salin di UI kini memanggil server (`/api/copy`), bukan `navigator.clipboard`,
  agar bisa dikecualikan dari riwayat dan cloud clipboard Windows (`exclude_from_history` dan
  `exclude_from_cloud`) dan dibersihkan (bawaan 20 detik, `--clear-seconds`). `show --copy` di CLI
  menahan program sampai waktunya (`--timeout`). Clipboard hanya dikosongkan bila isinya masih sama
  dengan yang disalin. Tidak dijamin: program lain yang sudah membaca clipboard, riwayat bila
  pengecualian diabaikan aplikasi lain, dan pembersihan bila proses dihentikan paksa. Password
  tampil sementara: `show --reveal` menunggu 15 detik lalu membersihkan layar (`cls`); UI
  menyembunyikan dalam 15 detik. Bila keluaran bukan terminal (pipe atau file) tidak ada
  penantian dan layar tidak dibersihkan. "Mode huruf besar" ditafsirkan sebagai tampilan besar di
  UI (huruf besar, jarak tiap 4 karakter, angka dan simbol berwarna); terminal tidak bisa diperbesar
  oleh program, jadi di CLI padanannya `--reveal --group N`. QR: berisi password saja,
  digambar lokal (terminal: karakter blok untuk terminal gelap; UI: kanvas hitam-putih), hilang
  setelah 30 detik (layar dibersihkan atau kanvas disembunyikan). Export memakai format vault
  berversi yang sama (header, Argon2id, XChaCha20-Poly1305 dengan header sebagai AAD) dengan
  password export tersendiri (minimal 12 karakter dan berbeda dari master), jadi tidak ada kripto
  atau format baru (aturan 1 dan 6) dan file export bisa dibuka dengan `--vault`; ekstensi saran
  `.cmx` (masuk `.gitignore`), tidak pernah menimpa file yang ada, dan dibaca ulang untuk
  verifikasi setelah ditulis. Import menggabungkan: nama yang sudah ada dilewati (atau diganti
  dengan `--replace`), menampilkan ringkasan dan meminta konfirmasi (`--yes` melewatinya), dan
  tidak menyentuh vault bila gagal. Jeda: dua kesalahan pertama bebas, mulai ketiga berturut-turut
  jeda 2, 4, 8, 16, 32, lalu 60 detik, dicatat di `<vault>.fail` (dua angka), dipakai CLI dan UI
  (HTTP 429), dihapus saat berhasil; hanya mencegah salah ketik berulang, bukan serangan offline
  pada salinan file vault, dan berkas `.fail` bisa dihapus. Penawaran "simpan password" browser:
  kolom rahasia di UI berupa input teks yang disamarkan CSS (`-webkit-text-security`), bukan
  `type="password"`; bila browser tidak mendukung CSS itu, halaman kembali ke `type="password"`.
  Browser tidak bisa dipaksa: pengaturan manajer password browser tetap yang berkuasa. Dependensi:
  `arboard` 3.7.0 dan `qrcode` 0.14.1, keduanya `default-features = false` (tanpa pustaka
  gambar); di Windows hanya `clipboard-win` 5.4.3 dan `error-code` 3.4.0 yang ikut (`log` dan
  `windows-sys` sudah ada); paket lain yang masuk ke `Cargo.lock` hanya dipakai di Linux/macOS.
  Setiap simpan di UI masih memakan waktu buka vault (Argon2id); usulan perbaikan tanpa mengubah
  format (menahan kunci turunan selama sesi dan memakai salt yang sama dengan nonce baru) tidak
  dikerjakan di CP6 dan dicatat untuk CP tambahan bila diinginkan. Perbaikan `scripts/verify-cp5.ps1`:
  langkah yang membutuhkan ketikan tidak lagi menangkap keluaran (prompt dan pesan error tampil),
  dinilai dari kode keluar. Ukuran CP6 melebihi perkiraan: sekitar 635 baris efektif di luar tes
  dan dokumen (perkiraan 400), terutama CLI, clipboard, dan JavaScript UI.
- 2026-12-01, klarifikasi CP7 (cakupan CP tidak berubah): versi 1.0.0. Proyek dipecah menjadi
  pustaka dan biner: `src/lib.rs` mendeklarasikan semua modul (hanya `vault` dan fungsi `run` yang
  `pub`), `src/main.rs` tinggal memanggil `cm::run()`. Tidak ada perubahan perilaku, dependensi,
  profil release, atau format vault; tes unit (94) tetap di pustaka. Tes integrasi di `tests/`:
  `vault_integritas.rs`, `vault_data.rs`, `cli.rs`, dan `common/mod.rs`. Biner dites lewat
  `CARGO_BIN_EXE_cm` hanya untuk yang tidak meminta password (rpassword membaca dari terminal,
  bukan dari stdin): keluaran `gen`/`pin`, kode keluar, dan penolakan yang terjadi sebelum prompt;
  selebihnya lewat pustaka. "Penulisan terputus" ditiru tanpa mematikan proses: sisa `.tmp`, vault
  dipotong lalu dipulihkan dari `.bak`, dan file rusak. Temuan yang masuk panduan: (1) `.bak` satu
  penyimpanan lebih lama dan setelah `passwd` memakai password baru, sedangkan salinan yang dibuat
  sebelumnya tetap memakai password lama; (2) percobaan membuka file rusak dihitung sebagai
  password salah, jadi `<vault>.fail` menunda password benar sampai 60 detik setelah vault
  dipulihkan, kecuali `.fail` dihapus; (3) `cm` tidak menormalkan Unicode: "e" + aksen terpisah
  dan "é" tunggal adalah master password yang berbeda. Dokumen baru: `docs/PANDUAN-HARIAN.md`,
  `docs/BACKUP-PEMULIHAN.md`, `docs/FLASHDISK-HILANG.md` (lihat catatan penutup di bawah untuk
  `docs/RELEASE-CHECKLIST.md`); skrip baru
  `scripts/verify-cp7.ps1` (fmt, clippy, tes, build release, latihan pemulihan pada vault uji,
  auto-lock setelah tab ditutup tanpa "Kunci dan keluar"). Perbaikan `scripts/verify-cp6.ps1`:
  baris akhir memakai `cmd /c "echo off | clip"`. `README.txt` USB menambahkan catatan `cls` dan
  Ctrl+C. Usulan CP6 (menahan kunci turunan selama sesi UI agar simpan tidak menunggu Argon2id)
  tidak dikerjakan di CP7; bila diinginkan menjadi CP tambahan setelah v1.0 (bagian 8), tanpa
  mengubah format. Ukuran CP7 melebihi perkiraan: sekitar 445 baris tes integrasi dan 22 baris
  `lib.rs`/`main.rs` (perkiraan 150), karena cakupan CP7 meminta enam kelompok tes.
- 2026-12-01, catatan penutup CP7 (penyimpangan dari cakupan, dicatat sesuai bagian 9 butir 2):
  `docs/RELEASE-CHECKLIST.md` yang tercantum di bagian 7 sengaja TIDAK disertakan. Pemilik
  memutuskan demikian karena mekanisme backup-restore kemungkinan diubah lewat CP tambahan dan
  proyek masih berjalan. Berkas itu sempat ada di paket CP7, tetapi dihapus sebelum commit dan
  commit CP7 sudah di-push, jadi riwayat tidak ditulis ulang: tag `cp7` menunjuk commit tanpa
  checklist. Pemeriksaan yang tadinya ada di checklist tetap dikerjakan: bagian otomatis oleh
  `scripts/verify-cp7.ps1`, dan bagian manual dilaporkan pemilik saat verifikasi CP7 (flashdisk
  asli dijalankan dari drive D:, latihan backup-restore pada salinan vault asli, U1, U2, dan W8;
  uji di komputer lain tidak dilakukan karena hanya ada satu komputer). Konsekuensinya: tidak ada
  daftar periksa tertulis di repo, dan `verify-cp7.ps1` tidak lagi memeriksa berkas itu. Bila
  daftar periksa dibutuhkan lagi (mis. untuk rilis berikutnya), dibuat sebagai dokumen baru
  bersama CP tambahan.

## 14. Glosarium singkat

- **Vault**: file terenkripsi tempat semua credential disimpan.
- **Master password**: satu password yang membuka vault. Jika lupa, data tidak bisa dipulihkan.
- **Argon2id (KDF)**: cara mengubah master password menjadi kunci enkripsi dengan sengaja dibuat lambat dan
  boros memori agar sulit ditebak massal.
- **XChaCha20-Poly1305 (AEAD)**: algoritma yang mengenkripsi sekaligus menjamin data tidak diubah orang lain.
- **Salt dan nonce**: angka acak pelengkap agar hasil enkripsi selalu unik dan aman.
- **Zeroize**: menimpa data rahasia di memori dengan nol setelah selesai dipakai.
- **Tulis atomik**: menyimpan lewat file sementara lalu mengganti file asli sekaligus, supaya file tidak rusak
  jika proses terputus.
- **Checkpoint (CP)**: satu tahap pekerjaan dengan paket sendiri dan kriteria "selesai bila".
- **Kurva belajar**: seberapa berat usaha yang dibutuhkan untuk menjadi mahir pada sesuatu.
- **Crate**: pustaka/paket kode di Rust. **Cargo**: pengelola proyek dan crate.
