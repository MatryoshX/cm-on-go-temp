# Roadmap V5: GUI native, tampilan baru, pemasangan di awal, dan rilis

Aturan di ROADMAP sampai ROADMAP-V4 tetap berlaku. Angka dalam kurung = nomor permintaan pemilik
(2026-12-24). Acuan cara kerja: `CODING-AND-GIT-GUIDELINES.md` 1.5 di repo
`MatryoshX/mtrshx-project-guidelines`, tingkat **Ketat**.

## 1. Keputusan pemilik (2026-12-24)

1. Aplikasi **native penuh**: tidak membuka browser dan tidak memakai mesin web (WebView2 juga
   tidak). Halaman HTML dan server lokal akhirnya dihapus. CLI tetap ada.
2. Palet **Glacier**.
3. Opsi generator bergaya Bitwarden (kotak centang berlabel), tersusun vertikal tetapi ringkas.
4. Tombol − dan + pada Length diganti spin box seperti di Bitwarden: kotak angka dengan dua panah
   kecil (atas dan bawah) di sisi kanan. Bukan slider.
5. Jumlah kanji pada password bisa diatur, dan bawaannya seimbang dengan jenis karakter lain.

Akibatnya seluruh tampilan ditulis ulang. Semua permintaan tampilan dikerjakan langsung di GUI
native; halaman web tidak dipoles lagi (hanya perbaikan bila ada kerusakan).

## 2. Daftar checkpoint

Ukuran = perkiraan baris efektif (di luar tes, dokumen, dan skrip verifikasi).

| CP | Versi | Isi | Ukuran | Selesai bila | Status |
|---|---|---|---|---|---|
| CP28 | - | Uji coba toolkit (15), dokumen saja | - | `docs/NATIVE.md` memuat hasil ukur (bagian 3) dan toolkit dipilih pemilik | Selesai (2026-12-25) |
| CP29 | 3.8.0 | Logika aplikasi dipisah dari HTTP, tanpa perubahan tampilan (15) | 400 | halaman web berperilaku sama; lapisan baru dites tanpa HTTP | Selesai (2026-12-25) |
| CP30 | 3.9.0 | Kerangka jendela native: tema Glacier (14), font, buka/buat/restore, Install di layar awal (13) | 500 | `cm gui` jalan tanpa browser; Install bekerja sebelum vault ada; kunci otomatis bekerja | Selesai (2026-12-26) |
| CP31 | 3.10.0 | Sidebar (1, 2) dan daftar entri (4-8) | 500 | panah di logo; satu tombol tema; tabel hanya Name; pencarian username dan email tetap bekerja | Selesai (2026-12-26) |
| CP32 | 3.11.0 | Rincian mengambang (9, 10): lihat, salin, QR, hapus | 450 | `Esc` dan klik latar menutup; rahasia tersembunyi lagi; clipboard tetap dibersihkan | Selesai (diverifikasi pemilik, 2026-12-27) |
| CP33 | 3.12.0 | Form Add/Edit dan pemilih ikon | 500 | semua bidang vault v4 bisa diisi dan diubah; tidak ada data hilang saat disimpan | Selesai (diverifikasi pemilik, 2026-12-27) |
| CP34 | 3.13.0 | Generator (11, 12, dan keputusan 3-5) | 450 | teks opsi tidak bergeser; Length 4-256 bisa diketik dan diubah dengan panah; jumlah kanji sesuai pilihan (dites); perkiraan bit memperhitungkannya | Selesai (diverifikasi pemilik, 2026-12-28) |
| CP35 | 3.14.0 | Ganti password, backup/restore, Install, About (3), pintasan keyboard | 450 | semua fitur halaman web ada di GUI (daftar periksa di `APPLY.md`) | Selesai (diverifikasi pemilik, 2026-12-28) |
| CP35.1 | 3.14.1 | Koreksi audit dependensi (`zbus`), tanpa perubahan fitur | - | `check.ps1` dan CI lulus; workflow Audit hijau | Selesai (diverifikasi pemilik: CI dan workflow Audit hijau) |
| CP36 | 4.0.0 | Peralihan: klik dua kali membuka GUI native; halaman web, server, dan opsi browser dihapus | 300 | tidak ada port dibuka; `tiny_http` hilang dari `Cargo.lock`; CLI tetap bekerja | Selesai (diverifikasi pemilik, 2026-12-29) |
| CP37 | 4.1.0 | Pengamanan aplikasi native dan dokumen keamanan (15) | 300 | `docs/KEAMANAN.md` diperbarui; tiap pengamanan punya tes atau langkah manual | Selesai (diverifikasi pemilik, 2026-12-29) |
| CP38 | 4.2.0 | Workflow rilis (16) | 200 | tag `v4.2.0` menghasilkan rilis draf; berkas unduhan jalan di Windows 11 | Menunggu verifikasi |

Sejak CP36 klik dua kali membuka GUI native. Uji tetap memakai vault uji.

## 3. Toolkit (diputuskan di CP28)

| | `egui` (eframe) | Slint |
|---|---|---|
| Cara menulis tampilan | kode Rust | bahasa deklaratif `.slint`, logika tetap Rust |
| Lisensi | MIT / Apache 2.0 | GPLv3, berbayar, atau Royalty-free dengan syarat atribusi (`AboutSlint` di About atau lencana) |
| Perkiraan awal | sederhana; gaya khusus butuh usaha | lebih enak untuk tampilan berdesain; alat build lebih banyak |

Kecenderungan awal: Slint, karena tampilan terpisah dari logika. Ini belum diuji.

CP28 membuat layar buka vault dan daftar entri dengan **keduanya**, tidak di-commit ke `main`, lalu
mencatat:

- Tampilan di Windows 11 menurut pemilik, termasuk skala layar dan huruf Jepang. Font yang ter-embed
  berformat WOFF2 dan kemungkinan harus diganti TTF/OTF (ukur selisih ukurannya).
- Ukuran `cm.exe`, waktu build, jumlah paket baru, `cargo audit`, dan apakah Rust 1.100.1 cukup.
- Apakah `#![forbid(unsafe_code)]` bisa dipertahankan di kode `cm` (kode hasil Slint perlu dicek;
  bila bentrok, tampilan dipisah ke crate sendiri dan diputuskan tertulis).
- Ikon SVG, dropdown, dialog, scrollbar, pembaca layar, tema sistem.
- Dialog pilih/simpan berkas (kemungkinan butuh dependensi `rfd`).
- Kolom rahasia: salinan teks apa yang disimpan toolkit. `egui` diketahui menyimpan salinan untuk
  undo yang tidak ditimpa nol.

Dependensi baru butuh persetujuan pemilik (diminta di akhir CP28).

## 4. Rincian per butir

**(1) Sidebar.** Logo adalah tombol lipat; saat hover atau fokus keyboard berganti panah kiri/kanan.

**(2) Tema.** Satu tombol berikon tema yang dipakai; klik: System, Light, Dark.

**(3) About.** Nama, versi, lisensi program (MIT), font (OFL 1.1), daftar kata EFF (CC BY 3.0 US),
ikon Simple Icons (CC0; merek dagang tetap milik pemiliknya), dan toolkit. `Help` hanya pintasan.

**(4)-(8) Daftar.** Satu kartu; kepala tabel "Name" di kiri dan "12 entries" di kanan; tombol
"+ Add". Nama berwarna teks biasa tanpa garis bawah, ikon sedikit lebih besar, seluruh baris bisa
diklik dan dijangkau keyboard, hover memberi latar lembut dan panah `>` di ujung kanan.

**(9)-(10) Rincian.** Jendela mengambang di tengah; ikon tanpa bingkai, ukuran seragam, area klik
minimal 32 px. Notifikasi harus tampil di atasnya.

**(11)-(12) Generator.**

```
Length
  [ 20                      ▲▼ ]
Include
  [x] a-z          [ ] Hiragana
  [x] A-Z          [ ] Katakana
  [x] 0-9          [ ] Kanji
  [x] !@#
Kanji characters
  [ 4                       ▲▼ ]
```

Length adalah spin box (4-256): angka bisa diketik, diubah dengan panah di kanan (tahan untuk
berulang), tombol panah keyboard, atau roda mouse saat kotaknya terfokus. Kolom "Kanji characters"
memakai model yang sama. Dua kolom (Latin dan Jepang) membuat panel tetap pendek. Tombol buat ulang
ada di sebelah hasil. CP28 memeriksa apakah spin box bawaan toolkit bisa mengikuti tema.

**Jumlah kanji.** Sekarang karakter diambil dari satu kumpulan gabungan, dan 2136 dari 2214
karakter adalah kanji (Latin dan kanji dicentang), jadi sekitar 96% hasilnya kanji. Rencana: kolom
"Kanji characters" (tampil bila Kanji dicentang) berisi jumlah kanji yang pasti. Bawaannya Length
dibagi jumlah jenis yang dicentang (20 dan lima jenis: 4). Bila hanya Kanji dicentang, semuanya
kanji. CLI mendapat `--kanji-count` dengan bawaan yang sama. Kekuatan turun tetapi tetap besar:
untuk 20 karakter Latin + kanji, dari sekitar 222 bit menjadi sekitar 157 bit (4 kanji).

**(13) Install di awal.** Tanpa vault di sebelah program, layar awal menawarkan Install, Create, dan
Restore. Aturan server saat ini (Install butuh vault terbuka) diubah hanya untuk keadaan tanpa
vault. Menu Install tetap ada untuk membuat flashdisk kedua.

**(15) Keamanan native.** Yang hilang: port lokal, token di baris perintah, profil dan ekstensi
browser (T4, T6, A3, A4). Yang harus dibuat ulang: kunci otomatis, pembersihan clipboard, kunci
instans, penyamaran kolom rahasia. CP37: rahasia ditimpa nol sejauh toolkit mengizinkan, kunci saat
diminimalkan (pilihan), dan blokir tangkapan layar bila bisa tanpa `unsafe` di kode `cm`. Tetap
tidak dilindungi: komputer yang terinfeksi malware atau keylogger.

**(16) Rilis.** Dipicu tag `v*`: `check.ps1`, cocokkan tag dengan versi, `cargo build --release
--locked`, uji asap, zip berisi lisensi (termasuk pustaka Rust), `SHA256SUMS.txt`, attestation, lalu
rilis **draf** yang diterbitkan pemilik. Actions dipatok ke hash commit. `cm.exe` tidak bertanda
tangan kode.

## 5. Palet Glacier (14)

| Token | Terang | Gelap |
|---|---|---|
| bg | `#f4f6fb` | `#0b101a` |
| surface | `#ffffff` | `#121a29` |
| text | `#141a26` | `#e6ebf5` |
| muted | `#4a566b` | `#9fabc2` |
| line | `#d8deea` | `#222d42` |
| control | `#66748f` | `#7484a3` |
| accent | `#2f55d4` | `#8aa8ff` |
| on-accent | `#ffffff` | `#08122b` |

Teks, muted, dan aksen minimal 4,5:1; `control` minimal 3:1. Tes kontras yang sekarang membaca CSS
dipindah ke token GUI.

## 6. Di luar cakupan

Tanda tangan kode berbayar, K7 dan K8 (`docs/KEAMANAN.md`), sinkronisasi, dan isi otomatis.

## 7. Catatan perubahan

- 2026-12-24: roadmap disusun dari 16 permintaan pemilik.
- 2026-12-24, revisi: pemilik memilih native penuh (bukan WebView2), palet Glacier, generator
  bergaya Bitwarden, dan pengganti tombol − dan +. CP28-CP36 disusun ulang menjadi CP28-CP38.
  Dokumen saja; versi tetap 3.7.0. Tag `v3.6.0` tidak ada di GitHub.
- 2026-12-24, tambahan: pemilih Length digulir (bukan slider) dan pengaturan jumlah kanji (CP34).
- 2026-12-24, tambahan: model Length ditetapkan spin box (contoh dari Bitwarden), bukan deretan angka
  yang digulir.
- 2026-12-25, CP28 (dokumen saja, versi tetap 3.7.0): prototipe `egui` dan Slint dibuat di luar `main`;
  hasil ukur di `docs/NATIVE.md`.
- 2026-12-25, verifikasi CP28: V1-V8 sesuai di Windows 11 (skala 100%). Toolkit dipilih pemilik: `egui`;
  dependensi `eframe`, `egui`, `egui_extras`, `rfd` disetujui untuk CP30.
- 2026-12-25, CP29 (3.8.0): (1) `src/app/` berisi `Session` dengan pemanggilan bertipe (buka, entri, salin, ganti
  password, cadangan, pemulihan, Install, generator); `web/api.rs` hanya menerjemahkan JSON dan kode status.
  (2) Galat kini berjenis (`ErrorKind`), bukan angka HTTP. (3) Peringatan (clipboard gagal dibersihkan, vault
  ditingkatkan) dikumpulkan lewat `take_notices` supaya GUI bisa menampilkannya; halaman web tetap mencetaknya
  di terminal. (4) Penjadwalan kunci otomatis tetap di `web/` dan diputuskan di CP30. Tanpa dependensi, format
  data, atau profil release baru.
  Ukuran: sekitar 420 baris efektif di `src/app/` (perkiraan 400); `web/api.rs` turun dari sekitar 556 ke 363.
  Diuji di sandbox Linux dengan Rust 1.100.1: `cargo fmt --check`, `clippy -D warnings`, seluruh tes, dan
  54 permintaan ke server versi lama dan baru dengan salinan fixture v3 (balasan sama).
  BELUM diuji: `check.ps1` dan CI di Windows, clipboard sungguhan, Install ke drive, dan tampilan di Brave.
- 2026-12-25, verifikasi CP29: `check.ps1` semua `[OK]`, P1-P8 sesuai (P7: Install ke folder di `C:` ditolak,
  Install ke flashdisk berhasil), CI hijau.
- 2026-12-25, CP30 (3.9.0): (1) `src/gui/` berisi jendela native; semua pekerjaan vault lewat `app::Session`.
  (2) Argon2id dan penulisan drive berjalan di thread terpisah. (3) Kunci otomatis dihitung dari input jendela,
  berjalan di `App::logic` sehingga tetap aktif saat jendela tersembunyi; jendela kembali ke layar awal (tidak
  menutup). (4) Install boleh tanpa membuka vault hanya bila vault belum ada (juga lewat API web). (5) Tombol
  tema dimajukan dari CP31. (6) `egui_extras` ditunda ke CP yang memakai ikon. (7) Satu TTF Noto Sans JP
  (722.740 byte) untuk semua teks; font mono menyusul saat password ditampilkan.
  Ukuran: sekitar 850 baris efektif (perkiraan 500). Selisihnya ada di kode tata letak layar dan penghubung
  aksinya, yang diperkirakan terlalu kecil. Perkiraan CP31-CP34 perlu ditinjau.
  Diuji di sandbox Linux dengan Rust 1.100.1: `cargo fmt --check`, `clippy -D warnings` (target Linux dan
  Windows), seluruh tes, dan jendela sungguhan di layar virtual (buat, kunci otomatis 1 menit, password salah).
  BELUM diuji: apa pun di Windows (tampilan, jendela pilih berkas, jendela diminimalkan, Install, CI).
- 2026-12-26, verifikasi CP30: `check.ps1` semua `[OK]`, P1-P11 sesuai, CI hijau.
- 2026-12-26, CP31 (3.10.0): (1) Sidebar dan daftar entri di `src/gui/browse.rs`, ikon di `src/gui/icons.rs`.
  (2) Sidebar hanya memuat menu yang sudah berfungsi (Entries, tema, Lock); "+ Add" tampil nonaktif sampai CP33,
  dan klik baris menampilkan pesan sampai CP32. (3) Pengelompokan per layanan tetap seperti halaman web.
  (4) Huruf pengganti ikon memakai satu warna aksen. (5) Daftar alias ikon sementara ada dua (`app.js` dan
  `icons.rs`); `icons.json` dan `favicon.svg` harus dipindah dari `web/` di CP36. (6) Dependensi `egui_extras`
  (fitur `svg`). (7) Pengiriman pertama lewat branch `cp31` dan pull request.
  Ukuran: sekitar 500 baris efektif (perkiraan 750).
  Diuji di sandbox Linux dengan Rust 1.100.1: `cargo fmt --check`, `clippy -D warnings` (target Linux dan
  Windows), seluruh tes, dan jendela sungguhan di layar virtual (tema gelap, daftar, sidebar terlipat).
  Ukuran: sekitar 390 baris efektif di luar tes (perkiraan 450). Tidak ada dependensi baru.
  BELUM diuji: apa pun di Windows, tema terang di jendela sungguhan, keyboard, pembaca layar, dan CI.
- 2026-12-26, verifikasi CP31: `check.ps1` semua `[OK]`, P1-P10 sesuai, CI hijau; commit `db529fc`.
- CP32 (3.11.0): (1) Rincian entri di `src/gui/detail.rs`; aksinya lewat `app::Session`. (2) Waktu tampil
  sama dengan halaman web: rahasia 15 detik, QR 30 detik; hanya satu yang terbuka. (3) Nilai rahasia tidak
  bisa diseleksi, jadi menyalin hanya lewat tombol yang membersihkan clipboard. (4) Hapus dikonfirmasi di
  jendela yang sama; `Esc` membatalkan pertanyaan lebih dulu. (5) Font mono belum ditambahkan (lihat
  catatan CP30): huruf `l` dan `I` mirip di Noto Sans JP. (6) Permintaan pemilik: entri CHANGELOG diberi
  tanggal setelah verifikasi; CP0, CP25, CP28 dilengkapi, tanggal CP30 dikoreksi ke 2026-12-26.
  Ukuran: sekitar 400 baris efektif (perkiraan 450). Diuji di sandbox Linux dengan Rust 1.100.1:
  `check.ps1`, `clippy -D warnings` (target Linux dan Windows), 308 tes, dan jendela di layar virtual.
  Ukuran: sekitar 390 baris efektif di luar tes (perkiraan 450). Tidak ada dependensi baru.
  BELUM diuji: apa pun di Windows, tema terang, keyboard, pembaca layar, clipboard sungguhan, dan CI.
- 2026-12-27, verifikasi CP32: `check.ps1` semua `[OK]`, Q1-Q12 sesuai, CI hijau; commit `707e0ec`.
- CP33 (3.12.0): (1) Keputusan pemilik: form berupa jendela mengambang seperti rincian, dan isian yang belum
  disimpan ditanyakan dulu sebelum dibuang (`Esc`, klik di luar, X, Cancel). (2) Form di `src/gui/form.rs`,
  pemilih ikon di `src/gui/picker.rs`; simpan lewat `app::Session`. (3) Saat mengubah, hanya bidang yang
  berbeda yang dikirim; entri yang tidak diubah tidak ditulis ulang. (4) Jenis rahasia dipilih lewat tiga
  tombol, bukan daftar turun, supaya `Esc` tidak berebut dengan menu. (5) Kolom rahasia menampung 1024
  karakter agar secret key berkelompok tidak terpotong diam-diam; batas sebenarnya diperiksa vault.
  (6) Menutup jendela program (tombol X sistem) dan kunci otomatis tetap membuang isian tanpa bertanya.
  (7) `Ctrl+C` dan `Ctrl+X` diabaikan pada kolom rahasia yang sedang ditampilkan: sebelumnya salinan lewat
  keyboard tidak dibersihkan otomatis (ditemukan saat memeriksa, dikunci dengan tes).
  Ukuran: sekitar 540 baris efektif (perkiraan 550). Diuji di sandbox Linux dengan Rust 1.100.1:
  `fmt`, `clippy -D warnings` (target Linux dan Windows), 322 tes, dan jendela di layar virtual.
  Ukuran: sekitar 390 baris efektif di luar tes (perkiraan 450). Tidak ada dependensi baru.
  BELUM diuji: apa pun di Windows, `check.ps1`, tema terang, pembaca layar, IME, dan CI.
- 2026-12-27, verifikasi CP33: `check.ps1` semua `[OK]`, R1-R12 sesuai, CI hijau; commit `b6ab18f`.
- CP34 (3.13.0): (1) Generator di `src/gui/generate_panel.rs`, spin box di `src/gui/spin.rs`. Tombol di
  samping kolom rahasia mengisi kolom dan membuka opsi; mengubah opsi mengisi ulang. Secret key tidak
  dibuatkan. Opsi kembali ke bawaan di setiap form baru. (2) Kanji diambil dengan jumlah pasti; bawaan
  Length dibagi jumlah jenis (20 karakter, lima jenis: 4 kanji, sekitar 157 bit). Berlaku juga di CLI
  (`--kanji-count`) dan halaman web. (3) PIN 4-32 digit, bawaan 6. (4) Roda mouse hanya bekerja bila
  kotak terfokus dan kursor di atasnya, supaya menggulir form tidak mengubah angka.
  Diuji di sandbox Linux dengan Rust 1.100.1: `fmt`, `clippy -D warnings` (target Linux dan Windows),
  seluruh tes, dan jendela di layar virtual (tema gelap, 880x640).
  Ukuran: sekitar 390 baris efektif di luar tes (perkiraan 450). Tidak ada dependensi baru.
  BELUM diuji: apa pun di Windows, `check.ps1`, tema terang, pembaca layar, dan CI.
- 2026-12-28, verifikasi CP34: `check.ps1` semua `[OK]`, S1-S12 sesuai, CI hijau; commit `d7ec677`.
- CP35 (3.14.0): (1) Keputusan pemilik: ganti password, backup/restore, dan Install berupa halaman
  penuh lewat sidebar (`src/gui/pages.rs`). (2) Nama cadangan selalu berakhiran `.cmb`, sehingga jendela
  Save tidak bisa menimpa vault; ditulis ke `.tmp` lalu diganti nama. (3) Saat jendela entri terbuka
  hanya pintasan `c` dan `Esc` yang bekerja. (4) `vault.cmv.settings` yang ikut ter-commit di CP34
  dikeluarkan dan `*.cmv.settings` masuk `.gitignore`. Tanpa dependensi baru; format vault tetap.
  Ukuran: sekitar 626 baris efektif (perkiraan 450): `pages.rs` dan aksi halaman di `view.rs` lebih besar
  dari perkiraan. Diuji di Linux: `cargo test`, `clippy -D warnings` (target Linux dan Windows),
  `fmt`, dan jendela di layar virtual. BELUM diuji: semuanya di Windows asli dan `check.ps1`.
- 2026-12-28, verifikasi CP35: `check.ps1` semua `[OK]`, S1-S12 sesuai, CI hijau; commit `c301127`.
- CP35.1 (3.14.1): (1) Audit gagal karena RUSTSEC-2026-0724 (`zbus` 5.19.0); diperbaiki dengan 5.19.1,
  hanya `zbus` dan `zbus_macros` yang berubah di `Cargo.lock`. (2) Tiga peringatan "unmaintained"
  (RUSTSEC-2026-0370, -0371, -0372) diabaikan di `.cargo/audit.toml` sampai `accesskit_unix` pindah ke
  `zbus` 6. (3) `accesskit` tidak dimatikan supaya pembaca layar tetap bekerja.
  Diuji di sandbox Linux: `cargo-audit` 0.22.2 `audit --deny warnings` lulus; `zbus` 5.19.1 lolos
  `cargo check` (Rust 1.97). BELUM diuji: build dan tes seluruh proyek, Rust 1.100.1, Windows, dan CI.
- CP36 (4.0.0): (1) `src/web/` dan perintah `cm ui` dihapus; `tiny_http` beserta tiga paket turunannya
  keluar dari `Cargo.lock`. `icons.json`, `favicon.svg`, dan `OFL.txt` pindah ke `src/gui/assets/`.
  (2) Kode yang hanya dipakai web dihapus (`base64.rs`, jenis galat `ErrorKind`, `copy_text`).
  (3) Tambahan: bila jendela gagal dibuka setelah klik dua kali, kotak pesan menjelaskan sebabnya
  (dulu pesan itu hilang di proses tersembunyi). (4) Keputusan pemilik (2026-12-29): tag `cpN` tidak
  dipakai lagi dan yang lama dihapus; hanya tag versi `vX.Y.Z`. Ini menyimpang dari guideline 3.5.
- 2026-12-29: riwayat `main` dari CP31 sampai CP35.1 ditulis ulang oleh pemilik (rebase). Isi berkas tiap
  commit sama persis. Yang berubah: hash (hash di catatan ini sudah disesuaikan), tanggal commit di
  GitHub (menjadi 2026-12-29; tanggal author tetap), committer, dan pesan CP31, CP32, CP35, CP35.1
  (bertambah nomor PR `(#2)` sampai `(#5)`). Keputusan pemilik: tidak ditulis ulang lagi; tanggal di
  pelacak dan `CHANGELOG.md` tetap tanggal aslinya.
- 2026-12-29, verifikasi CP36: `check.ps1` semua `[OK]`, W1-W8 sesuai, CI hijau; commit `bb9772e`.
- CP37 (4.1.0): (1) `ContentProtected` diminta sejak jendela dibuat, tanpa pengaturan (keputusan pemilik).
  (2) "Lock on minimize" di sidebar, bawaan mati, disimpan di `vault.cmv.settings`. Kunci ini tidak
  mengosongkan clipboard lebih awal, supaya salin lalu minimalkan lalu tempel tetap bisa. (3) Bidang form
  dan rincian ditimpa nol saat dibuang; riwayat undo kolom teks dilepas saat form ditutup (tidak bisa
  ditimpa nol). (4) Pengiriman lewat patch saja (permintaan pemilik). Tanpa dependensi baru.
  Diuji di sandbox Linux dengan Rust 1.100.1: `fmt`, `clippy -D warnings` (target Linux dan Windows),
  257 tes. BELUM diuji: `check.ps1`, CI, dan semua perilaku di Windows.
- 2026-12-29, verifikasi CP37: `check.ps1` semua `[OK]`, X1-X9 sesuai, CI hijau; commit `bf3145d`.
- CP38 (4.2.0): (1) `release.yml` memanggil `check.ps1`, `cargo build --release --locked`, lalu
  `scripts/package.ps1` (cocokkan tag, kumpulkan lisensi, zip, uji asap dari isi zip, checksum). (2) Dua job:
  yang membangun hanya bisa membaca; yang menulis rilis tidak menjalankan kode pihak ketiga. (3) Tanpa cache.
  (4) Bisa dijalankan manual tanpa menerbitkan. (5) Lisensi pustaka dikumpulkan dengan `cargo tree`, tanpa alat
  baru; 16 pustaka tidak menyertakan berkas lisensi dan diberi teks standar (`scripts/licenses/`).
  (6) Acuan tambahan: Native Desktop Implementation Guidelines 0.1.0 bagian 13.
