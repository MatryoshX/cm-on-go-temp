# cm - Credential Manager portabel

[![CI](https://github.com/MatryoshX/cm-on-go-temp/actions/workflows/ci.yml/badge.svg)](https://github.com/MatryoshX/cm-on-go-temp/actions/workflows/ci.yml)

Tool mirip password manager sekaligus generator password/PIN, ditulis dengan Rust.
Dirancang untuk berjalan dari USB flashdisk di Windows tanpa instalasi.
Vault dienkripsi, tidak ada koneksi internet, tidak ada sinkronisasi cloud.

**Status saat ini: CP34, versi 3.13.0** (penilaian keamanan: `docs/KEAMANAN.md`). Fase berjalan: `docs/ROADMAP-V5.md`.
Password manager portabel: generator password/PIN (termasuk kana dan kanji), vault terenkripsi versi 4, kunci rahasia, terminal dan aplikasi berjendela tanpa instalasi, auto-lock, clipboard dibersihkan otomatis, QR code, layanan dan ikon, cadangan dan pemulihan terenkripsi, dan pemasangan ke flashdisk dari aplikasi.
Riwayat per versi: `CHANGELOG.md`. Keputusan, alasan, dan angka hasil ukur: `docs/ROADMAP.md`, `docs/ROADMAP-V2.md`, dan `docs/ROADMAP-V3.md`.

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
| `CHANGELOG.md` | Riwayat per versi, satu sampai tiga baris |
| `LICENSE`, `SECURITY.md` | Lisensi MIT; cara melaporkan kerentanan dan ringkasan model ancaman |
| `rust-toolchain.toml`, `.github/workflows/ci.yml` | Versi Rust yang dikunci; CI di GitHub (Windows) yang menjalankan `scripts/check.ps1` |
| `.github/workflows/audit.yml` | `cargo audit` terjadwal mingguan dan manual (terpisah dari CI, karena hasilnya berubah menurut waktu) |
| `docs/ROADMAP.md` | Roadmap lengkap CP0-CP7, keputusan terkunci, aturan keamanan dan aturan kerja |
| `docs/ROADMAP-V2.md` | Roadmap lanjutan setelah v1.0.0 (CP7.1, CP7.2, CP8 dan seterusnya), pelacak status baru |
| `docs/ROADMAP-V3.md` | Roadmap fase setelah v2.0.0 (CP14-CP19: CI, tampilan baru, kunci rahasia, ikon), pelacak status baru |
| `docs/ROADMAP-V4.md` | Roadmap CP20-CP27: tampilan lanjutan, bidang email, keamanan |
| `docs/ROADMAP-V5.md` | Roadmap CP28-CP38: GUI native, tampilan baru, pemasangan di awal, rilis |
| `docs/NATIVE.md` | Uji coba toolkit GUI native: hasil ukur dan pilihan |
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
| `scripts/verify-cp13-2.ps1` | Skrip pengecekan CP13.2 (perintah `install`, `/api/install`, halaman Install, menjalankan salinan di flashdisk; vault uji) |
| `scripts/verify-cp14-1.ps1` | Skrip pengecekan CP14.1 (versi, `Cargo.lock` tanpa paket rentan atau yanked, `audit.yml`, `cargo audit` bila terpasang; tanpa mengetik, tanpa vault) |
| `scripts/verify-cp15.ps1` | Skrip pengecekan CP15 (versi, `check.ps1`, workflow memakai checkout v6, halaman dan CSP dari server tanpa mengetik; langkah manual tata letak, ciut sidebar, pintasan, tema di jendela asli; vault uji) |
| `scripts/verify-cp16.ps1` | Skrip pengecekan CP16 (versi, `check.ps1`, halaman, skrip, dan gaya dari server, pembuatan password lewat API tanpa mengetik; langkah manual generator di form entri di jendela asli; vault uji) |
| `scripts/verify-cp18.ps1` | Skrip pengecekan CP18 (versi, `check.ps1`, halaman dan ikon dari server, ikon lewat API tanpa mengetik; langkah manual tombol ikon, pemilih ikon, pencocokan lewat layanan dan URL, kotak huruf di jendela asli) |
| `scripts/verify-cp17.ps1` | Skrip pengecekan CP17 (versi, `check.ps1`, peningkatan salinan fixture versi 2 ke versi 3 lewat server, kunci rahasia lewat API tanpa mengetik; langkah manual kolom dan baris kunci di jendela asli; salinan fixture) |
| `scripts/check.ps1` | Satu perintah "lulus": format, lint, tes, versi (Cargo.toml = CHANGELOG = `cm --version`), pohon proyek tidak berubah; dipakai komputer dan CI |
| `scripts/verify-cp14.ps1` | Skrip pengecekan CP14 (`check.ps1`, berkas baru, ikon dan CSP dari server, jendela Brave dan `--clean-profile`; vault uji) |
| `docs/KEAMANAN.md` | Model ancaman, temuan, perbandingan dengan 1Password/Bitwarden, kandidat perbaikan |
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
cargo run -- gen --kanji --kanji-count 3      # tepat 3 kanji (bawaan: dibagi rata antar jenis)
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

Hasilnya di `dist\USB\` (`bin\cm.exe`, `README.txt`, `SHA256.txt`). Salin isinya ke flashdisk, atau pasang dari aplikasi (lihat CP13.2 di bawah);
folder `vault\` dibuat otomatis saat vault pertama dibuat.

Lokasi vault bawaan mengikuti lokasi `cm.exe`, bukan folder kerja: `<folder di atas bin>\vault\vault.cmv`
(contoh: `E:\bin\cm.exe` dan `E:\cm.exe` sama-sama memakai `E:\vault\vault.cmv`). `--vault PATH` tetap menggantikannya.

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
.\cm.exe                            # membuka aplikasi: jendela tanpa tab, tanpa jendela hitam yang tertinggal
.\cm.exe ui --browser-profile       # jendela dengan profil browser harianmu (termasuk ekstensinya)
.\cm.exe gui                        # jendela native (dikembangkan bertahap: vault, daftar, rincian, tambah/ubah entri, ganti password, cadangan, Install)
.\cm.exe --help                     # daftar perintah (bantuan tidak lagi tampil bila tanpa argumen)
```

- Jendela adalah browser dalam mode aplikasi (`--app=`): Brave dulu, lalu Edge; bila keduanya tidak
  ada, halaman terbuka sebagai tab di browser bawaan (dengan ekstensinya; program mencetak peringatan).
  Jendela memakai profil sementara yang kosong, tanpa ekstensimu (`--browser-profile` untuk profil harian).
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

## Pemakaian (CP13.2)

Memasang `cm` ke flashdisk dari program yang sedang berjalan, tanpa menyalin `dist\USB\` lewat Explorer:

```powershell
.\cm.exe install E:          # salin cm.exe dan README.txt ke akar flashdisk E: (menanyakan yes)
.\cm.exe install E: --yes    # tanpa pertanyaan
```

Di aplikasi: **Install to a drive** di sidebar. Tujuan diketik (huruf drive atau folder; `E`, `E:`, dan `E:\` berarti drive itu).

- Setelah disalin, berkas dibaca ulang dan dibandingkan byte demi byte; penyalinan lewat berkas sementara sehingga `cm.exe` lama tidak rusak bila penulisan gagal.
- Vault tidak disalin dan folder `vault\` di tujuan tidak disentuh; untuk membawa isinya pakai cadangan dan pemulihan (CP13.1).
- Drive yang berisi Windows (`%SystemDrive%`) ditolak. Tidak ada pemeriksaan ruang kosong di depan (butuh `unsafe` atau dependensi baru; flashdisk penuh ketahuan saat menulis).
- Tujuan berupa subfolder memakai vault di folder induknya (aturan `location.rs`); hasil pemasangan menyebut vault yang akan dipakai.

## Format vault (CP8, CP17)

File vault versi 3 (dan 2) berisi header 134 byte (marker, versi, parameter Argon2id, salt, DEK terbungkus,
nonce) lalu data terenkripsi. Data dienkripsi dengan kunci data acak (DEK); DEK dibungkus dengan kunci
yang diturunkan dari master password lewat Argon2id. Akibatnya menyimpan perubahan tidak menjalankan
Argon2id dan tidak butuh master password; `cm passwd` membuat DEK baru dan membungkusnya dengan kunci
dari password baru. Tata letak lengkap ada di komentar kepala `src/vault/format.rs`.

Vault versi 1 (CP2 sampai CP7) tetap terbuka. Membukanya tidak mengubah berkas; penyimpanan pertama
menulis versi 2 dan menyimpan berkas asli sebagai `vault.cmv.v1` (tidak pernah ditimpa; salinan itu
tetap memakai master password lama). Program lama tidak bisa membuka vault versi 2 atau 3.

Versi 3 (CP17) memakai tata letak berkas yang sama dengan versi 2; yang bertambah ada di dalam data
terenkripsi: kolom `secret_key` dan `icon` pada tiap entri. Versi dinaikkan (bukan kolom opsional)
supaya program versi 2 menolak membuka vault ini; bila membukanya, ia akan membuang kolom baru itu
diam-diam saat menyimpan, dan kunci yang hilang tanpa kabar lebih berbahaya daripada program lama
yang menolak. Nomor versi ikut disahkan oleh DEK terbungkus, jadi berkas versi 3 tidak bisa
diberi label versi 2. Vault versi 2 terbuka tanpa berubah; penyimpanan pertama menulis versi 3 dan
menyimpan berkas asli sebagai `vault.cmv.v2` (tidak pernah ditimpa, tetap memakai master password lama).
Cadangan `.cmb` buatan versi 2 tetap bisa dipulihkan; cadangan baru (versi 3) tidak bisa dibuka program lama.

## Kunci rahasia (CP17)

Untuk kunci yang **dibuat oleh layanan**, misalnya kunci cadangan terenkripsi WhatsApp (64 karakter
heksadesimal); bukan hasil generator. Entri boleh punya password, PIN, kunci rahasia, atau beberapa sekaligus.
Email dan PIN di terminal: `add --email ... --pin`, `show --pin --copy`, `edit --clear-password` atau `--clear-pin`.
Kunci disimpan tanpa spasi dan tanda hubung (batas 256 karakter), tertutup secara bawaan, tidak
muncul di daftar dan pencarian, dan hanya diminta server saat ditampilkan atau disalin.

```powershell
.\cm.exe add whatsapp --username +62... --secret-key --no-password   # kunci diketik di prompt tersembunyi
.\cm.exe show whatsapp --secret-key --copy                           # salin kunci (dibersihkan otomatis)
.\cm.exe show whatsapp --secret-key --reveal                         # tampil per 4 karakter, lalu layar dibersihkan
.\cm.exe edit whatsapp --secret-key                                  # ganti kunci (--clear-secret-key menghapus)
```

Di aplikasi: kolom **Secret key** di form Add/Edit (dengan penghitung karakter) dan baris **Secret key**
di rincian entri (tombol mata dan tombol salin; tampil per 4 karakter).

## Struktur tes

Logika aplikasi ada di `src/app/` (CP29); `src/web/` menerjemahkannya untuk halaman web dan `src/gui/`
(CP30) untuk jendela native.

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
.\scripts\check.ps1       # format, lint, tes, dan versi sekaligus (sama dengan CI)
```

## Lisensi

Kode proyek ini berlisensi MIT (`LICENSE`). Font dan ikon layanan yang ikut dikemas punya lisensi
sendiri (`docs/FONTS.md`, `docs/ICONS.md`); merek dagang tetap milik pemiliknya masing-masing.

## Aturan penting

- Jangan pernah memasukkan file vault ke git (sudah dicegah oleh `.gitignore`; satu-satunya
  pengecualian adalah fixture uji `tests/fixtures/v1-vault.cmv`).
- Selama proyek berjalan, semua uji dan verifikasi memakai vault uji di folder TEMP, bukan vault asli.
- Kode kita tidak memakai `unsafe` (`#![forbid(unsafe_code)]`).
- Setiap perubahan datang sebagai paket checkpoint (CP). Lihat `docs/ROADMAP.md` dan `docs/ROADMAP-V2.md`.
