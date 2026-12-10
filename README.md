# cm - Credential Manager portabel

Tool mirip password manager sekaligus generator password/PIN, ditulis dengan Rust.
Dirancang untuk berjalan dari USB flashdisk di Windows tanpa instalasi.
Vault dienkripsi, tidak ada koneksi internet, tidak ada sinkronisasi cloud.

**Status saat ini: CP13.1, versi 1.6.0** (generator password/PIN, vault terenkripsi, pengelolaan credential lewat CLI, build portabel untuk USB, UI web lokal, pengerasan: auto-lock, auto-clear clipboard, password tampil sementara, QR code, cadangan dan pemulihan terenkripsi, jeda setelah password salah). CP7.1 dan CP7.2 menyeragamkan penamaan dan bahasa kode dan skrip (lihat "Konvensi bahasa" di bawah). CP8 mengganti format vault ke versi 2: data dienkripsi dengan kunci data acak yang dibungkus kunci turunan master password, sehingga menyimpan tidak lagi menunggu Argon2id dan UI tidak menahan master password. Vault versi 1 tetap terbuka dan di-upgrade otomatis pada penyimpanan pertama (salinan aslinya disimpan sebagai `vault.cmv.v1`). CP9 menjadikan `cm.exe` aplikasi biasa: klik dua kali membuka jendela tanpa terminal, vault baru dibuat dari halaman, menutup jendela menghentikan program, dan satu vault hanya dipakai satu program pada satu waktu (file kunci). CP9.1 memperbaiki deteksi jendela yang ditutup: halaman memberi tahu server saat ditutup (bukan lagi sinyal berkala yang mati bila jendela diminimalkan lama), dan batas tidak aktif bawaan menjadi 2 menit. CP10 memoles tampilan (palet teal, tema Sistem/Terang/Gelap yang diingat, font Noto ter-embed, sidebar, dialog dan notifikasi, pintasan keyboard) dan menaikkan batas tidak aktif bawaan menjadi 5 menit. CP11 menambah field `service` (opsional) pada entri: entri satu layanan tampil dalam satu baris grup yang bisa dibuka-tutup, dengan ikon layanan yang ter-embed (tanpa jaringan) atau kotak huruf bila tidak ada ikonnya; `add --service`, `edit --service`, dan `list --service` tersedia di terminal. Vault lama tetap terbuka tanpa migrasi. CP12 menambah karakter Jepang di generator, bersifat pilihan (tidak ikut kecuali dicentang atau diminta): hiragana, katakana, dan 2136 kanji jōyō, di terminal (`gen --hiragana --katakana --kanji`) dan di halaman Generator; font kanji ikut ter-embed sehingga tampil seragam tanpa jaringan. CP13.1 mengganti `export` dan `import` dengan `backup` dan `restore`, di terminal dan di halaman "Backup and restore": cadangan (`.cmb`) disimpan dan dipilih lewat jendela Save/Open bawaan browser, dibuka dengan master password saat cadangan dibuat, dan pemulihan mengganti seluruh vault (vault yang digantikan disimpan sebagai `vault.cmv.before-restore-...`); di drive baru tanpa vault, layar awal menawarkan pemulihan.

## Konvensi bahasa

| Bagian | Bahasa |
|---|---|
| Nama file, folder, fungsi, variabel, nama tes, data uji, komentar di kode (`.rs`, `.js`, `.html`, `.css`, `.toml`, `.ps1`) | Inggris |
| Teks yang tampil dari program: pesan CLI, error, teks `--help`, halaman web `cm ui` | Inggris (opsi bahasa Indonesia untuk UI bisa dipertimbangkan kelak) |
| Isi dokumen `.md` dan `.txt` (README, `docs/`, `README.txt` USB) | Indonesia |
| Pesan dan petunjuk yang dicetak skrip `.ps1` | Indonesia |

Nama file di `docs/` boleh Indonesia atau Inggris. Pertanyaan konfirmasi di CLI dijawab dengan `yes`.

## Dokumen penting

| File | Isi |
|---|---|
| `docs/ROADMAP.md` | Roadmap lengkap CP0-CP7, keputusan terkunci, aturan keamanan dan aturan kerja |
| `docs/ROADMAP-V2.md` | Roadmap lanjutan setelah v1.0.0 (CP7.1, CP7.2, CP8 dan seterusnya), pelacak status baru |
| `docs/SETUP-WINDOWS.md` | Cara memasang Rust, Git, dan VSCode di Windows 11 |
| `scripts/common.ps1` | Fungsi bersama skrip verifikasi (hasil [OK]/[GAGAL], permintaan HTTP mentah, server uji); tidak dijalankan sendiri |
| `scripts/verify-cp0.ps1` | Skrip pengecekan lingkungan dan build |
| `scripts/verify-cp1.ps1` | Skrip pengecekan generator (tes + uji perintah) |
| `scripts/verify-cp2.ps1` | Skrip pengecekan vault (tes + uji `init`/`check` pada vault uji) |
| `scripts/verify-cp3.ps1` | Skrip pengecekan pengelolaan credential (siklus tambah/cari/ubah/hapus + `passwd` pada vault uji) |
| `scripts/build.ps1` | Membangun `cm.exe` release dan menyusun `dist\USB\` (program, README.txt, checksum) |
| `scripts/usb-readme.txt` | Sumber `README.txt` yang ikut ke flashdisk |
| `scripts/verify-cp4.ps1` | Skrip pengecekan build portable (isi `dist\USB\`, jalan dari folder lain, vault uji) |
| `scripts/verify-cp5.ps1` | Skrip pengecekan UI web (tes + uji keamanan server + langkah manual di browser, vault uji) |
| `scripts/verify-cp6.ps1` | Skrip pengecekan hardening (clipboard, jeda, auto-lock server, langkah manual QR/browser, vault uji) |
| `scripts/verify-cp7.ps1` | Skrip pengecekan rilis (fmt, clippy, tes, build release, latihan pemulihan, auto-lock tab ditutup, vault uji) |
| `scripts/verify-cp7-1.ps1` | Skrip pengecekan CP7.1 (fmt, clippy, tes, penamaan, teks Inggris di program, vault uji) |
| `scripts/verify-cp7-2.ps1` | Skrip pengecekan CP7.2 (sintaks, ASCII, bahasa, dan sisa teks lama di semua skrip; menjalankan verify-cp0 dan verify-cp1; tanpa mengetik) |
| `scripts/verify-cp8.ps1` | Skrip pengecekan CP8 (vault baru versi 2, upgrade fixture versi 1 lewat CLI dan API web, `passwd`, simpan di browser tanpa menunggu Argon2id; vault uji) |
| `scripts/verify-cp9.ps1` | Skrip pengecekan CP9 (buat vault dari halaman, kunci instans, pemberitahuan jendela ditutup, jendela asli: klik dua kali, tutup, matikan paksa, `--clean-profile`; vault uji) |
| `scripts/verify-cp9-1.ps1` | Skrip pengecekan CP9.1 (server: pemberitahuan tutup, tenggang muat ulang, batas tidak aktif; jendela asli: muat ulang, minimalkan 6 menit, tutup dengan X, browser dimatikan paksa; vault uji) |
| `scripts/verify-cp10.ps1` | Skrip pengecekan CP10 (aset dan font dilayani, pengaturan tema, batas tidak aktif 5 menit; tampilan terang/gelap, dialog, notifikasi, pintasan di jendela asli; vault uji) |
| `scripts/verify-cp11.ps1` | Skrip pengecekan CP11 (layanan dan ikon: tes, `--service` di terminal, ikon dan daftar di jendela; vault uji) |
| `scripts/verify-cp12.ps1` | Skrip pengecekan CP12 (generator hiragana, katakana, kanji: tes, opsi `gen`, font kanji, jendela; vault uji) |
| `scripts/verify-cp13-1.ps1` | Skrip pengecekan CP13.1 (cadangan dan pemulihan: tes, API server tanpa mengetik, CLI, dan jendela asli; vault uji) |
| `docs/PANDUAN-HARIAN.md` | Pemakaian sehari-hari dan batasan keamanan yang harus dipahami |
| `docs/BACKUP-PEMULIHAN.md` | Cara membuat backup dan memulihkan vault |
| `docs/FLASHDISK-HILANG.md` | Langkah bila flashdisk hilang |
| `docs/FONTS.md` | Asal, lisensi, dan cara membuat ulang font yang ter-embed |
| `docs/ICONS.md` | Asal, lisensi, daftar, dan cara membuat ulang ikon layanan yang ter-embed |

Catatan: skrip `verify-cp0` sampai `verify-cp10` memeriksa versi dengan membandingkan `Cargo.toml`
dan `cm --version`, sehingga tidak perlu diubah setiap kali versi naik.

## Pemakaian (CP1)

```powershell
cargo run -- gen --length 20                  # password 20 karakter
cargo run -- gen --length 16 --no-ambiguous   # tanpa karakter mirip (0 O 1 l I)
cargo run -- gen --length 16 --group 4        # tampil per 4 karakter, mudah diketik
cargo run -- gen --no-symbols --count 5       # 5 password tanpa simbol
cargo run -- gen --kanji --hiragana           # tambah kanji jōyō dan hiragana (juga --katakana)
cargo run -- pin --length 6                   # PIN 6 digit
cargo run -- gen --help                       # daftar semua opsi
```

Tanda `--` memisahkan opsi `cargo` dari opsi program `cm`. Setelah `cargo build`,
program juga bisa dijalankan langsung: `.\target\debug\cm.exe gen --length 20`.

## Pemakaian (CP2)

```powershell
cargo run -- init                  # buat vault di lokasi bawaan (lihat CP4; minta master password 2 kali)
cargo run -- check                 # uji membuka vault; menampilkan parameter dan lama membuka
cargo run -- init --target-ms 1500 # ukur ulang untuk target 1,5 detik (hanya untuk vault baru)
cargo run -- --vault D:\x\v.cmv check   # pakai file vault lain
```

Master password selalu diminta lewat prompt tersembunyi, tidak pernah lewat argumen perintah.
`init` tidak pernah menimpa vault yang sudah ada.

## Pemakaian (CP3)

Setiap perintah di bawah meminta master password lewat prompt tersembunyi.

```powershell
cargo run -- add bank --username budi --url https://bank.contoh --generate   # password acak 20 karakter
cargo run -- add email --username budi@contoh.com                            # password diketik (2 kali)
cargo run -- list                                                            # daftar entri, tanpa password
cargo run -- search budi                                                     # cari di nama/username/URL/catatan
cargo run -- show bank                                                       # password disembunyikan
cargo run -- show bank --reveal                                              # password ditampilkan sementara (lihat CP6)
cargo run -- edit bank --username budi2 --generate --length 30               # ubah username dan password
cargo run -- edit bank --rename bank-utama --password                        # ganti nama, ketik password baru
cargo run -- delete bank                                                     # minta konfirmasi (ketik "yes")
cargo run -- passwd                                                          # ganti master password
```

Entri dirujuk lewat namanya (huruf besar/kecil diabaikan, nama harus unik). Password entri tidak pernah
lewat argumen perintah: diketik di prompt tersembunyi atau dibuat dengan `--generate`.
Opsi `--notes` memang lewat argumen dan tersimpan di riwayat shell, jadi jangan isi rahasia.

## Pemakaian (CP4)

Build portabel untuk flashdisk:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build.ps1
```

Hasilnya di `dist\USB\` (`bin\cm.exe`, `README.txt`, `SHA256.txt`). Salin isinya ke flashdisk;
folder `vault\` dibuat otomatis saat vault pertama dibuat.

Lokasi vault bawaan mengikuti lokasi `cm.exe`, bukan folder kerja: `<folder di atas bin>\vault\vault.cmv`
(contoh: `E:\bin\cm.exe` memakai `E:\vault\vault.cmv`). `--vault PATH` tetap menggantikannya.

Saat mengembangkan lewat `cargo run`, vault bawaan jatuh di `target\vault\vault.cmv` dan ikut terhapus
oleh `cargo clean`. Untuk vault uji, selalu pakai `--vault` ke folder TEMP; vault sungguhan dibuat
dengan `dist\USB\bin\cm.exe` (lihat `APPLY.md` CP4).

## Pemakaian (CP5)

UI web lokal untuk semua fungsi CP3 (daftar, cari, lihat, tambah, ubah, hapus, ganti master password)
plus generator.

```powershell
cargo run -- ui                        # server di 127.0.0.1 (port acak), jendela terbuka otomatis
cargo run -- ui --no-open              # tanpa membuka jendela; alamat lengkap dicetak di terminal
cargo run -- --vault D:\x\v.cmv ui     # pakai file vault lain
```

Dari flashdisk: `E:\bin\cm.exe ui`. Master password diketik di halaman (bukan di terminal dan bukan
di alamat). Tutup dengan tombol **Lock and quit**; itu mengunci vault dan menghentikan server.
Halaman hanya bisa dibuka lewat alamat yang berisi token acak sesi itu; membuka alamat yang sama dari
program lain di komputer yang sama tanpa token ditolak. Batasan keamanannya dijelaskan di `APPLY.md` CP5.

## Pemakaian (CP6)

```powershell
cargo run -- show bank --reveal                  # password tampil 15 detik, lalu layar dibersihkan
cargo run -- show bank --reveal --group 4        # tampil per 4 karakter (spasi bukan bagian password)
cargo run -- show bank --copy                    # salin ke clipboard; dikosongkan setelah 20 detik
cargo run -- show bank --qr                      # QR code password untuk kamera HP; hilang setelah 30 detik
cargo run -- show bank --qr --timeout 60         # --timeout DETIK mengubah lamanya (5 sampai 300)
cargo run -- backup cadangan.cmb                 # cadangan terenkripsi (master password saat dibuat)
cargo run -- restore cadangan.cmb                # ganti seluruh vault dengan cadangan; yang lama disimpan
cargo run -- ui --idle-minutes 2 --clear-seconds 20   # auto-lock server dan lama clipboard (bawaan)
```

`--copy` menahan jendela terminal sampai clipboard dibersihkan (Ctrl+C membatalkan pembersihan).
Clipboard hanya dikosongkan bila isinya masih password yang disalin. Setelah tiga kali salah
memasukkan master password, ada jeda 2 sampai 60 detik; ini hanya mencegah salah ketik berulang,
bukan pelindung dari penyalinan file vault. File cadangan (`.cmb`) memuat semua password: simpan
terpisah dari vault. Batasan keamanan tiap fitur dijelaskan di `APPLY.md` CP6.

## Pemakaian (CP9)

Aplikasi tanpa terminal. Di Windows, klik dua kali `cm.exe` (atau jalankan tanpa argumen):

```powershell
.\bin\cm.exe                        # membuka aplikasi: jendela tanpa tab, tanpa jendela hitam yang tertinggal
.\bin\cm.exe ui --clean-profile     # jendela dengan profil browser sementara yang kosong (tanpa ekstensimu)
.\bin\cm.exe --help                 # daftar perintah (bantuan tidak lagi tampil bila tanpa argumen)
```

- Jendela adalah browser dalam mode aplikasi (`--app=`): Edge dulu, lalu Brave; bila keduanya tidak
  ada, halaman terbuka sebagai tab di browser bawaan (kecuali `--clean-profile`, yang butuh salah satunya).
- Bila vault belum ada, halaman menawarkan membuatnya (master password dua kali; komputer diukur dulu
  untuk parameter Argon2id, beberapa detik). `cm ui` tidak lagi menolak vault yang belum ada.
- Saat jendela ditutup (tombol X), halaman memberi tahu server (`/api/closed`, tidak menunda auto-lock).
  Server menunggu sekitar 5 detik, lalu mengunci vault dan berhenti; bila halaman memanggil server lagi
  dalam waktu itu (muat ulang dengan F5), server tetap berjalan. Jendela yang hanya diminimalkan tidak
  mengirim apa pun, jadi tidak membuat server berhenti. Bila browser dimatikan paksa atau mogok,
  pemberitahuan tidak terkirim dan berlaku batas tidak aktif (bawaan 5 menit, `--idle-minutes`).
- Satu vault, satu program: `cm ui` dan perintah yang menyimpan (`add`, `edit`, `delete`, `restore`,
  `passwd`) mengambil kunci `vault.cmv.lock`. Di Windows kunci itu dipegang sistem operasi dan lepas
  sendiri bila `cm` mati mendadak. Perintah yang hanya membaca tidak butuh kunci.

## Format vault (CP8)

File vault versi 2 berisi header 134 byte (marker, versi, parameter Argon2id, salt, DEK terbungkus,
nonce) lalu data terenkripsi. Data dienkripsi dengan kunci data acak (DEK); DEK dibungkus dengan kunci
yang diturunkan dari master password lewat Argon2id. Akibatnya menyimpan perubahan tidak menjalankan
Argon2id dan tidak butuh master password; `cm passwd` membuat DEK baru dan membungkusnya dengan kunci
dari password baru. Tata letak lengkap ada di komentar kepala `src/vault/format.rs`.

Vault versi 1 (CP2 sampai CP7) tetap terbuka. Membukanya tidak mengubah berkas; penyimpanan pertama
menulis versi 2 dan menyimpan berkas asli sebagai `vault.cmv.v1` (tidak pernah ditimpa; salinan itu
tetap memakai master password lama). Program lama tidak bisa membuka vault versi 2.

## Struktur tes

Tes unit ada di file terpisah di samping modulnya: `src/<modul>/tests.rs` (untuk `src/vault/mod.rs`
tesnya di `src/vault/tests.rs`, untuk `src/web/mod.rs` di `src/web/tests.rs`). Pembantu tes vault ada
di `src/vault/test_support.rs`, dan clipboard palsu untuk tes di `src/clipboard/test_support.rs`.

Tes integrasi ada di `tests/`: `vault_integrity.rs` (file rusak, terpotong, penulisan terputus,
pemulihan dari `.bak`), `vault_data.rs` (password sangat panjang, Unicode, 1000 entri),
`vault_migration.rs` (upgrade vault versi 1, memakai fixture `tests/fixtures/v1-vault.cmv`, vault uji
dengan password uji `test-master-12345`), dan `cli.rs` (biner `cm` untuk perintah yang tidak meminta
password). Pembantu bersama di `tests/common/mod.rs`. Proyek terdiri dari pustaka (`src/lib.rs`) dan
biner (`src/main.rs`); tes integrasi hanya memanggil modul `vault` dari pustaka.

## Perintah dasar

```powershell
cargo run -- --version   # jalankan program (tanpa tambahan apa pun, program membuka aplikasi)
cargo build              # build mode debug
cargo test               # jalankan tes otomatis
```

## Aturan penting

- Jangan pernah memasukkan file vault ke git (sudah dicegah oleh `.gitignore`; satu-satunya
  pengecualian adalah fixture uji `tests/fixtures/v1-vault.cmv`).
- Selama proyek berjalan, semua uji dan verifikasi memakai vault uji di folder TEMP, bukan vault asli.
- Kode kita tidak memakai `unsafe` (`#![forbid(unsafe_code)]`).
- Setiap perubahan datang sebagai paket checkpoint (CP). Lihat `docs/ROADMAP.md` dan `docs/ROADMAP-V2.md`.
