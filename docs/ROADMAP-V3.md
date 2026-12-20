# Credential Manager - Roadmap V3 (setelah v2.0.0)

Dikunci: 12 Desember 2026 | Pelacak status dan catatan perubahan CP14 dan seterusnya ada di bagian 8 dan 9

Dokumen ini melanjutkan `docs/ROADMAP-V2.md` (CP7.1-CP13.2, selesai, v2.0.0). Aturan di
`ROADMAP.md` bagian 5, 9, 10, 11 dan `ROADMAP-V2.md` bagian 4 (aturan tambahan 1-11) tetap
berlaku, dengan tambahan di bagian 4 dokumen ini. Pelacak dan catatan perubahan untuk CP14 dan
seterusnya dicatat DI SINI. Panduan kerja umum: `PROJECT-GUIDELINES.md` v1.1 (tingkat **Ketat**).

## 1. Tujuan

Merombak tampilan dan alur pemakaian aplikasi (v2.0.0 sudah lengkap fiturnya, tetapi tampilannya
masih sederhana) tanpa mengubah model keamanannya: tiap menu tampil penuh, tampilan lebih padat
dan modern, ikon menggantikan tombol teks, generator pindah ke form entri, ada penunjuk ikon
untuk semua layanan, ada tempat menyimpan kunci rahasia 64 karakter, dan repo punya CI.

Di luar cakupan fase ini: jendela WebView (CP14 lama di ROADMAP-V2, **ditunda** tanpa nomor, lihat
bagian 7), TOTP, riwayat password, tempat sampah, impor CSV, bahasa Indonesia untuk UI.

## 2. Status awal

- v2.0.0 (CP13.2) selesai dan diverifikasi pemilik di Windows 11: verifikasi otomatis semua `[OK]`,
  I1-I7 sesuai, tanpa peringatan antivirus/SmartScreen/Defender; pemasangan ke akar flashdisk
  dicoba dan berhasil (flashdisk belum dipakai sungguhan karena proyek masih berjalan).
- Isi repo yang relevan (dibaca dari commit `af5460a`): `src/web/assets/` = `index.html` (183 baris),
  `app.js` (724), `style.css` (118), `icons.json` (90 ikon, 75 KB), 12 font woff2. Ikon layanan
  dan kotak huruf sebagai cadangan **sudah ada** sejak CP11. Format vault versi 2; entri punya
  `name`, `service`, `username`, `password`, `url`, `notes`. Belum ada `.github/` (CI).

## 3. Pemetaan 15 permintaan ke CP

| # | Permintaan | CP |
|---|---|---|
| 1 | Tiap menu tampil penuh | CP15 |
| 2 | Opsi penempatan tombol Add dan search bar | CP15 (keputusan di awal CP, opsi di bagian 6) |
| 3 | Nama tampilan "Credential Manager" | CP14 |
| 4 | Generator pindah ke form entri, menu Generator dihapus | CP16 |
| 5 | Tombol teks diganti ikon | CP18 |
| 6 | Penjelasan di menu diringkas | CP19 |
| 7 | `Kind` menjadi `Type` | CP16 |
| 8 | Layout lebih compact | CP15 |
| 9 | Hapus opsi Large text di entries | CP15 |
| 10 | Ikon untuk semua layanan, solusi bila tidak ada | CP18 (data: CP17) |
| 11 | Nama opsi kombinasi generator singkat dan konsisten, warna checkmark sesuai palet | CP16 |
| 12 | UI lebih modern | CP15 (dasar), CP19 (penyelesaian) |
| 13 | Animasi dan transisi | CP19 |
| 14 | Kunci rahasia 64 karakter (bukan hasil generator) | CP17 |
| 15 | CI GitHub sesuai guideline | CP14 |

Tambahan dari penyusun (bagian 7) ditandai [Saran] dan boleh dibuang.

## 4. Aturan tambahan

1. Aturan keamanan tidak berubah, kecuali satu arahan CSP (aturan 2). Tidak ada dependensi baru, tidak ada `unsafe`, tidak ada
   koneksi keluar. Aset baru (ikon antarmuka, ikon layanan tambahan) ikut di dalam `cm.exe`,
   dicatat asal, versi, lisensi, dan cara membuat ulangnya di `docs/ICONS.md`.
2. Sisi browser tetap `textContent` dan DOM, tanpa `innerHTML`; CSP tidak dilonggarkan, kecuali `img-src 'self'` yang disetujui pemilik pada
   2026-12-12 untuk ikon halaman dan logo (bagian 9). Keadaan
   tampilan diatur lewat kelas CSS, bukan atribut `style` di HTML. Ikon antarmuka digambar lewat
   elemen SVG yang dibuat dengan DOM, bukan string HTML.
3. Tombol berupa ikon wajib punya nama tertulis (`aria-label`) dan tooltip (`title`), bisa
   difokuskan dengan keyboard, dan punya cincin fokus yang terlihat. Aksi yang merusak atau
   tidak bisa dibatalkan (hapus, pulihkan) tetap memakai dialog konfirmasi bahasa biasa.
4. Animasi hanya CSS, berdurasi 100-200 ms, dan dimatikan oleh `prefers-reduced-motion`.
   Animasi tidak boleh menyembunyikan penundaan nyata: Argon2id sekitar 1 detik saat membuka
   vault tidak dipercepat (itu pengaman, lihat ROADMAP.md CP4) dan ditampilkan jujur sebagai
   indikator "sedang membuka".
5. Kontras teks minimal 4,5:1 (sudah diuji di CP10) tetap diuji ulang setelah perubahan token.
6. Perubahan format vault hanya di CP17, dengan versi baru, migrasi otomatis, dan fixture lama
   (ROADMAP-V2 bagian 4 aturan 2 dan bagian 5).
7. Selama fase ini verifikasi tetap memakai vault uji (ROADMAP-V2 aturan 11).
8. Tiap CP yang mengubah tampilan memperbarui tangkapan layar yang dipakai pemilik sebagai bahan
   uji (pemilik melaporkan per label, seperti CP10).
9. Mulai fase ini tag rilis `vX.Y.Z` memakai tag beranotasi (`git tag -a`); tag `cpN` tetap ringan
   (PROJECT-GUIDELINES bagian 5.1).

## 5. Keputusan yang diminta di awal tiap CP

Tidak dikunci sekarang; asisten menanyakannya di awal chat CP yang bersangkutan dengan
rekomendasi.

| CP | Keputusan | Rekomendasi |
|---|---|---|
| CP14 | Versi toolchain Rust di CI dan `rust-toolchain.toml`; lisensi repo; apakah repo memang publik | Kunci ke versi di komputer pemilik; lihat catatan bagian 7 |
| CP15 | Penempatan Add dan search (bagian 6); sidebar bisa diciutkan ke rel ikon | Opsi A, sidebar bisa diciutkan |
| CP16 | Opsi generator terakhir dipakai disimpan di berkas pengaturan atau tidak | Disimpan (bukan rahasia) |
| CP17 | Cara menyimpan kolom baru: format v3 atau tetap v2 dengan kolom opsional | v3 (bagian 6.3) |
| CP18 | Ikon layanan: berapa banyak ditambah, apakah pemilih ikon manual dibuat | Tambah sekitar 100-150, buat pemilih |
| CP19 | Apakah ada pengaturan "kurangi animasi" di aplikasi selain mengikuti sistem | Hanya mengikuti sistem |

## 6. Catatan desain

### 6.1 Penempatan tombol Add dan search bar (permintaan 2)

Karena tiap menu tampil penuh, search dan Add hanya ada di halaman Entries (tidak lagi tampil di
menu lain seperti sekarang).

| Opsi | Bentuk | Kelebihan | Kekurangan |
|---|---|---|---|
| **A** | Search melebar di atas daftar, tombol ikon `+` di ujung kanannya; pintasan `/` dan `n` | Paling dekat dengan sekarang, ringkas, mudah dijangkau | Tombol kecil bila hanya ikon |
| B | Search di atas, tombol `+` mengambang di kanan bawah daftar | Gaya aplikasi mobile, besar dan jelas | Menutupi baris terakhir, kurang lazim di desktop |
| C | Tombol "New entry" di sidebar (bawah logo); search di atas | Aksi utama selalu terlihat di semua menu | Sidebar yang diciutkan hanya menyisakan ikon |
| D | Paleta perintah: `Ctrl+K` membuka kotak pencarian dan aksi di tengah layar; bilah atas hanya ikon kecil | Paling modern dan bersih | Aksi tersembunyi, tidak jelas bagi pemakai baru |

Rekomendasi: **A**, dengan opsi D dipertimbangkan kelak. Form Add dan Edit tampil sebagai halaman
penuh dengan panah kembali (bukan panel di samping), sesuai permintaan 1.

### 6.2 Ikon untuk semua layanan (permintaan 10)

Keadaan sekarang: 90 ikon Simple Icons dan kotak huruf bila tidak cocok. Tidak mungkin ada ikon
"untuk semua layanan" tanpa mengambil dari internet (dilarang) atau mengemas ribuan ikon (ukuran).
Solusi berlapis, semuanya tanpa jaringan:

1. **Tambah cakupan:** sekitar 100-150 ikon lagi yang umum dipakai, ditambah tabel alias (mis.
   `Twitter` menjadi `x`, `Google Mail` menjadi `gmail`). Perkiraan +100-150 KB.
2. **Cocokkan lewat URL** bila nama layanan tidak cocok: `github.com` di kolom URL dipakai untuk
   mencari ikon `github`. Tanpa perubahan format.
3. **Pemilih ikon manual:** pemakai memilih dari ikon yang ada atau dari ikon umum (surel, bank,
   game, belanja, kerja, kunci, jaringan, globe). Pilihan disimpan di kolom `icon` (CP17).
4. **Kotak huruf yang lebih baik:** warna dasar ditentukan dari nama (stabil, dari palet), bukan
   satu warna untuk semua.
5. Tidak dikerjakan: unggah gambar sendiri. SVG buatan pengguna adalah jalur serangan (skrip dan
   referensi eksternal) dan PNG menambah ukuran vault; ditolak kecuali ada alasan kuat.

Catatan: Simple Icons tidak memuat beberapa merek besar (Microsoft, Amazon, LinkedIn, Slack,
Adobe; lihat `docs/ICONS.md`). Untuk itu pilihan 3 dan 4 adalah jalan keluarnya.

### 6.3 Kunci rahasia 64 karakter (permintaan 14)

Dipakai antara lain untuk kunci cadangan terenkripsi WhatsApp (64 karakter heksadesimal). Kunci
ini **dibuat oleh layanannya**, jadi bukan bagian generator; `cm` hanya menyimpannya.

- Satu kolom opsional `secret_key` pada entri (bersama `password`; entri boleh punya salah satu
  atau keduanya). Entri WhatsApp, misalnya: username = nomor telepon, `secret_key` = kunci 64
  karakter.
- Input: spasi dan tanda hubung dibuang saat menyimpan; batas panjang 256; tidak dipaksa 64 karakter
  (layanan lain bisa berbeda), tetapi ada penghitung dan petunjuk bila bukan 64 karakter heksadesimal.
  Tampilan dikelompokkan per 4 karakter untuk dibaca; yang disalin dan disimpan tanpa spasi.
- Diperlakukan sama seperti password: tertutup secara bawaan, hanya diminta server saat dibuka atau
  disalin, tidak ada di daftar dan tidak ikut pencarian, ditimpa nol di memori (`Zeroizing`), tidak
  masuk log atau argumen perintah, disalin ke clipboard yang dibersihkan otomatis.
- Format: **rekomendasi v3** (bukan kolom opsional di v2 seperti `service` di CP11). Alasan: program
  v2 yang masih ada di flashdisk akan membuang kolom yang tidak dikenalnya saat menyimpan, dan kunci
  yang hilang diam-diam lebih berbahaya daripada program lama yang menolak membuka. Dengan v3 program
  lama menolak membuka (aturan yang sudah ada). Kolom `icon` ikut di v3 supaya perubahan format
  hanya sekali. Biayanya: sekitar +100 baris efektif, fixture vault v2 baru, dan cadangan `.cmb`
  dari v3 tidak bisa dibuka program lama.
- Bila pemilik memilih tetap v2: konsekuensi di atas dicatat tertulis seperti keputusan CP11.

### 6.4 Opsi generator di form entri (permintaan 4, 7, 11)

- Di samping kolom password: ikon "acak" (isi cepat dengan pengaturan terakhir) dan ikon "atur"
  yang membuka panel di tempat (Type, Length, opsi). Tidak ada lagi pindah menu.
- Pilihan kombinasi menjadi chip yang bisa dinyalakan (bukan kotak centang): `a-z`, `A-Z`, `0-9`,
  `!@#`, `ひらがな`, `カタカナ`, `漢字`, dan `Easy to type`. Penjelasan panjang ("no 0 O 1 l I,
  groups of 4", "jōyō, 2136") pindah ke tooltip. Warna aktif memakai token palet. Minimal satu
  chip harus aktif (sama seperti aturan generator sekarang).
- `Kind` menjadi `Type` (Password / PIN).
- [Saran] Bila API sudah mengembalikan entropi, tampilkan "~N bits" kecil di panel. Tanpa logika baru.
- Pintasan `g` tidak lagi membuka menu; ia membuka form Add dengan panel generator terbuka.

## 7. Pemetaan CP

Ukuran = perkiraan baris efektif di luar tes, dokumen, skrip, data (HTML/CSS/JS ikut dihitung,
yang berbentuk data tidak). Diukur ulang dan diumumkan di awal chat masing-masing; di atas sekitar
600 diusulkan dipecah (aturan tambahan ROADMAP-V2 nomor 8).

| CP | Versi | Isi | Selesai bila | Perkiraan |
|---|---|---|---|---|
| CP14 | 2.0.1 | **Dasar: CI dan nama tampilan.** `scripts/check.ps1` (format, lint, tes, versi dibanding `CHANGELOG.md`, cek git bersih) sebagai satu definisi "lulus"; `.github/workflows/ci.yml` (Windows, memanggil `check.ps1`); `rust-toolchain.toml`; nama tampilan "Credential Manager" di judul halaman, logo sidebar, dan ikon jendela/taskbar (favicon SVG tertanam; kini taskbar menampilkan ikon globe); lencana CI di README; penyesuaian tes yang tidak cocok di runner (baru diketahui setelah CI berjalan). Ditambahkan di chat CP14: jendela aplikasi memakai Brave dulu dan Edge sebagai cadangan (permintaan pemilik); `LICENSE` (MIT) dan `SECURITY.md`; langkah manual repo publik (*secret scanning*, *private vulnerability reporting*); tag beranotasi `v2.0.0` (pada commit CP13.2) dan `v2.0.1`; `cargo audit` sekali sebagai langkah opsional. Nama berkas `cm.exe` dan perintah `cm` tidak berubah | `check.ps1` hijau di komputer pemilik dan CI hijau di GitHub (dilaporkan pemilik, bukan diklaim asisten); judul jendela dan ikon taskbar berubah di Brave; satu-satunya perubahan perilaku: Brave dipilih dulu, Edge cadangan; `v2.0.1` bertag beranotasi dan `git push` biasa membawanya | diumumkan sekitar 55 baris kode dan 170 baris skrip/YAML (kenyataannya di bagian 9); kecil karena sifatnya infrastruktur dan sengaja didahulukan agar CP15-CP19 punya CI hijau sebagai dasar |
| CP14.1 | 2.0.2 | **Koreksi dari audit dependensi CP14.** `Cargo.lock` diperbarui untuk `serde_json` (tiga advisory) dan `serde`, `serde_core`, `serde_derive` (yanked); `.github/workflows/audit.yml` terpisah (mingguan dan manual); `scripts/verify-cp14-1.ps1`; pelacak dan catatan verifikasi CP14. Tidak ada crate baru dan kode program tidak berubah | `cargo audit` bersih (kode keluar 0, juga dengan `--deny warnings`); `check.ps1` hijau; `git diff Cargo.toml` hanya baris `version`; `git diff Cargo.lock` hanya empat paket dan `cm`; CI hijau; `audit.yml` berhasil dijalankan manual di GitHub (dilaporkan pemilik) | diumumkan sekitar 10 baris Cargo (lock dan versi), 40 baris YAML, 60 baris skrip; sisanya dokumen |
| CP15 | 2.1.0 | **Tata letak dan navigasi.** Token desain baru (skala jarak 4 px, sudut, bayangan halus, skala huruf) dan kerapatan compact; tiap menu halaman penuh (Entries, Change master password, Backup and restore, Install to a drive, form Add/Edit); search dan Add hanya di Entries sesuai opsi terpilih (6.1); sidebar bisa diciutkan ke rel ikon; keadaan kosong yang ramah; hapus tombol dan kode "Large text" (HTML, JS, CSS, tes terkait) | tidak ada halaman yang berbagi layar dengan daftar entri kecuali Entries; layar 1366x768 menampilkan lebih banyak baris dari v2.0.0; opsi Large text hilang beserta kodenya; kontras teks lolos; pemilik membuka tiap menu di terang dan gelap | sekitar 450 |
| CP16 | 2.2.0 | **Generator di form entri.** Menu Generator dihapus; panel generator di form Add/Edit (6.4); chip opsi bernama singkat dan konsisten; `Kind` menjadi `Type`; pintasan `g` diubah; (opsional) opsi terakhir disimpan di berkas pengaturan; (Saran) entropi | menu Generator tidak ada; membuat password, PIN, dan kana/kanji dari form entri berjalan; minimal satu chip tetap aktif; warna chip dari token palet | sekitar 400 |
| CP17 | 2.3.0 | **Kunci rahasia dan kolom ikon.** Kolom `secret_key` dan `icon` pada entri, format v3 dengan migrasi dari v2 (salinan `vault.cmv.v2`), fixture vault v2 baru, API dan form (kolom kunci tertutup, tampil per 4, salin), CLI `add` membaca kunci lewat prompt tersembunyi, cadangan `.cmb` dari v2 tetap bisa dipulihkan | vault v2 uji terbuka dan bermigrasi, v3 tidak terbuka di program lama (ditolak), satu byte diubah ditolak, kunci tidak muncul di daftar, pencarian, log, atau argumen; semua tes lulus | sekitar 400 (kode Rust sekitar 250). Dikerjakan lewat pull request dengan CI hijau sebagai syarat (PROJECT-GUIDELINES 5.4, tingkat Ketat) bila pemilik setuju |
| CP18 | 2.4.0 | **Ikon.** Set ikon antarmuka (SVG ter-embed, dicatat di `ICONS.md`) menggantikan tombol teks (aturan 3); ikon layanan ditambah dan tabel alias; pencocokan lewat URL; pemilih ikon manual; kotak huruf berwarna dari palet | semua tombol aksi berikon punya nama dan tooltip; tombol penting (Save, Cancel, Restore, Install) tetap berteks atau ikon+teks; `ICONS.md` memuat sumber, versi, lisensi, dan cara membuat ulang; ukuran `cm.exe` bertambah sesuai angka yang dilaporkan | sekitar 350 + data |
| CP18.1 | 2.4.1 | **Koreksi CI dari CP18.** `.gitattributes`: semua berkas teks LF, `.ps1` tetap CRLF; satu tes akhir baris aset | CI hijau di GitHub | sekitar 20 |
| CP19 | 3.0.0 | **Animasi, teks, dan penutup.** Transisi antar halaman, dialog, notifikasi, sidebar, dan tombol (aturan 4); indikator saat membuka vault; teks antarmuka diringkas (tabel sebelum/sesudah dalam APPLY.md); pintasan dan catatan di sidebar dipindah ke tooltip atau dialog bantuan; dokumen akhir fase (README, panduan, CHANGELOG, ICONS) dan rilis `v3.0.0` | semua halaman berpindah dengan transisi dan hormat pada `prefers-reduced-motion`; tidak ada paragraf penjelasan lebih dari dua kalimat di menu; rilis `v3.0.0` bertag beranotasi | sekitar 400 |

Versi mayor 3.0.0 menandai selesainya perombakan antarmuka (PROJECT-GUIDELINES 3.5, "fase besar"),
bukan perubahan format (format v3 ada di CP17, versi program 2.3.0).

### CP-W (ditunda, tanpa nomor) - jendela WebView

Isi dan kriteria tetap seperti "CP14" di `ROADMAP-V2.md` bagian 6; nomor dan versinya baru
ditetapkan bila dikerjakan setelah CP19.

## 8. Pelacak status

| CP | Status | Tag git | Tanggal |
|---|---|---|---|
| CP14 | Selesai (diverifikasi pemilik di Windows 11 dengan Brave) | cp14 (ringan), v2.0.1 dan v2.0.0 (beranotasi) | 2026-12-13 (commit `7b9adbb`) |
| CP14.1 | Selesai (diverifikasi pemilik di Windows 11 dan GitHub) | cp14.1 (ringan) dan v2.0.2 (beranotasi) | 2026-12-13 (commit `a678fd4`) |
| CP15 | Selesai (diverifikasi pemilik di Windows 11 dan GitHub) | cp15 (ringan) dan v2.1.0 (beranotasi) | 2026-12-13 (commit `4041c99`) |
| CP16 | Selesai (diverifikasi pemilik: T1-T9 dan G1 sesuai) | cp16 (ringan) dan v2.2.0 (beranotasi) | 2026-12-14 (commit `8ad76eb`) |
| CP17 | Selesai (diverifikasi pemilik: verifikasi otomatis semua `[OK]`, T1-T8 sesuai, CI hijau; di-commit langsung ke `main`, tanpa pull request) | cp17 (ringan) dan v2.3.0 (beranotasi) | 2026-12-15 (commit `c2fbdc5`) |
| CP18 | Selesai (diverifikasi pemilik: otomatis semua `[OK]`, T1-T9 sesuai; CI merah, dikoreksi di CP18.1) | cp18 (ringan) dan v2.4.0 (beranotasi) | 2026-12-16 (commit `8b269c0`) |
| CP18.1 | Selesai (diverifikasi pemilik: `check.ps1` [OK], CI hijau) | cp18.1 (ringan) dan v2.4.1 (beranotasi) | 2026-12-17 (commit `6565057`) |
| CP19 | Selesai (diverifikasi pemilik: audit dependensi dan CI hijau, otomatis `[OK]`, H1-H5 sesuai) | cp19 (ringan) dan v3.0.0 (beranotasi) | 2026-12-17 (commit `b0fc0fc`) |
| CP-W | Ditunda | - | - |

### Usulan tambahan dan backlog [Saran]

| Hal | Keadaan | Saran |
|---|---|---|
| Pengaturan repo GitHub | Publik, disengaja (awalnya privat, diubah pemilik saat proyek berjalan) | Dikerjakan di CP14: `LICENSE` MIT, `SECURITY.md`, dan langkah manual pemilik untuk *secret scanning* dan *private vulnerability reporting* |
| Identitas dan tag | Git config pemilik sudah sesuai (email `noreply`, `push.followTags=true`); tag lama ringan | Dikerjakan di CP14: `v2.0.0` (pada commit CP13.2) dan `v2.0.1` beranotasi, `cp14` ringan |
| Audit dependensi | Dijalankan di CP14: tiga advisory `serde_json` dan tiga paket yanked; dikoreksi di CP14.1 (`Cargo.lock` saja). `audit.yml` mingguan dan manual sejak CP14.1 | Tetap wajib dijalankan lagi sebelum `v3.0.0` (CP19). Tidak masuk `check.ps1`: hasilnya berubah menurut waktu dan butuh jaringan |
| "Lock and quit" dengan `--clean-profile` meninggalkan folder profil | Ditemukan di verifikasi CP14: tombol itu menghentikan program selagi jendela masih terbuka, jadi profil sementara tidak bisa dihapus (jendela ditutup dengan X: terhapus). Tidak berisi rahasia; sudah dicatat di panduan | Kandidat perbaikan kecil: hentikan hanya setelah jendela ditutup, atau tutup jendela dari halaman. Pemilik memutuskan; tidak di CP14 |
| Laporan password ganda/lemah (lokal) | Sudah di backlog V2 | Kandidat fase berikutnya |
| Penyortiran daftar, riwayat password, tempat sampah, TOTP, impor CSV | Backlog V2 | Tidak di fase ini |
| Unggah ikon sendiri | Ditolak (6.2) | Tidak dikerjakan |
| `/api/copy` dengan kolom `text` | Dipakai tombol Copy halaman Generator lama; sejak CP16 halaman tidak memakainya. Masih dipakai probe token di `verify-cp6.ps1` dan punya tes sendiri | Pilih satu, di CP tersendiri: hapus (kontrak API berubah, `verify-cp6` ikut disesuaikan) atau pakai (mis. tombol Copy di samping kolom Password form) |

Tentang beberapa hal yang bisa tampak sebagai usulan tetapi **sudah ada**: kotak huruf untuk layanan
tanpa ikon (CP11), dan menyimpan tanpa menjalankan Argon2id (CP8, kunci data acak). Jadi jeda saat
menyimpan bukan dari Argon2id; jeda 1 detik hanya saat membuka vault.

## 9. Catatan perubahan

- 2026-12-12, dokumen dibuat: rencana fase setelah v2.0.0 disusun dari 15 permintaan pemilik dan
  keputusan bahwa CP14 lama (WebView) ditunda. Keputusan penyusunan: (1) enam CP, CP14-CP19,
  masing-masing satu chat, perkiraan 40-450 baris; (2) CI di depan agar CP berikutnya punya dasar
  hijau; (3) generator dipindah ke form entri sebelum ikon diganti, karena ikon menyentuh semua
  halaman termasuk panel baru; (4) perubahan format vault dijadikan satu kali di CP17 dan
  direkomendasikan v3; (5) tidak ada unggah ikon sendiri (6.2). Tidak ada perubahan dependensi,
  format data, atau profil release dalam commit dokumen ini (commit dokumen, tidak diberi tag).
  Yang belum diuji: seluruh isi rencana (belum ada kode); perkiraan ukuran diukur ulang di awal
  tiap CP.
- 2026-12-12, CP14 (versi 2.0.1; cakupan diperluas atas keputusan pemilik): (1) Keputusan awal
  chat: toolchain dikunci ke Rust 1.100.0 (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, clippy 0.1.100,
  sama dengan komputer pemilik); lisensi MIT mengikuti rekomendasi; repo publik (awalnya privat),
  jadi runner Windows di CI gratis; git config pemilik sudah sesuai (email `noreply`,
  `push.followTags=true`); tag beranotasi `v2.0.0` pada commit CP13.2 (`af5460a`, belum bertag),
  lalu `cp14` ringan dan `v2.0.1` beranotasi. (2) Perubahan aturan keamanan, disetujui eksplisit
  pemilik: CSP bertambah `img-src 'self'`. Alasan: `default-src 'none'` tanpa `img-src` dapat
  membuat browser menolak ikon halaman dan logo. Risiko: halaman hanya boleh memuat gambar dari
  server lokal ini, yang hanya melayani aset tertanam; tidak ada `data:`, alamat luar, atau `*`,
  dijaga tes `the_csp_names_only_this_server_for_every_kind_of_content`. (3) Atas permintaan
  pemilik, jendela aplikasi memilih Brave dulu dan Edge sebagai cadangan (opsi A). Opsi B (Brave
  saja) ditolak karena komputer tanpa Brave kehilangan jendela aplikasi dan `--clean-profile`.
  Ini perubahan perilaku pertama fase ini, jadi kalimat "tidak ada perubahan perilaku" di bagian
  7 diubah. (4) `check.ps1`: "cek git bersih" diartikan sebagai "pemeriksaan tidak mengubah
  berkas apa pun" (status git sebelum dan sesudah sama), karena pohon kerja pasti belum bersih
  sebelum commit; `--locked` memastikan `Cargo.lock` sesuai. Versi dibandingkan di tiga tempat:
  `Cargo.toml`, `CHANGELOG.md`, `cm --version`. (5) CI memakai `rustup show active-toolchain ||
  rustup toolchain install`, karena rustup baru tidak lagi memasang toolchain dari berkas secara
  otomatis. Pemilik perlu menjalankan `rustup toolchain install` sekali di komputernya bila
  memakai kanal `stable`. Tidak ada perubahan dependensi (`Cargo.lock` hanya menaikkan versi
  `cm`), format data, atau profil release; `Cargo.toml` mendapat `license = "MIT"`.
  Ukuran: sekitar 30 baris kode efektif (diumumkan 45, lalu 55 dengan Brave; lebih kecil karena
  perubahannya memang kecil dan tidak ditambah-tambah), 216 baris skrip dan YAML (diumumkan 170;
  `verify-cp14.ps1` 127 baris karena langkah manual jendela), 2 tes baru dan 1 tes diganti nama.
  Diuji di sandbox Linux dengan Rust 1.100.0 yang sama persis dengan milik pemilik: `fmt` bersih,
  `clippy --all-targets -D warnings` bersih, 179 tes unit dan 31 tes integrasi lulus (sebelumnya
  177 dan 31), server diuji dari luar (`/favicon.svg` 200 `image/svg+xml`, CSP memuat
  `img-src 'self'`, Host asing 403), `check.ps1` dijalankan di PowerShell 7 (Linux).
  BELUM diuji: Brave sebagai jendela (judul, ikon taskbar dari SVG, logo, `--clean-profile`),
  PowerShell 5.1 untuk `check.ps1` dan `verify-cp14.ps1`, cabang `cfg(windows)`, CI di GitHub
  (workflow belum pernah berjalan; tes yang menyentuh clipboard atau jendela mungkin perlu
  penyesuaian di runner), dan tag serta pengaturan repo; itulah yang diverifikasi pemilik.
- 2026-12-13, verifikasi CP14 (sebagian, sebelum commit): `verify-cp14.ps1` di Windows: bagian 1
  dan 2 semua [OK] (178 tes unit dan 30 tes integrasi lulus; di sandbox Linux 179 dan 31, selisih
  satu tes unit dan satu tes integrasi yang hanya berlaku di non-Windows); jendela terbuka di
  Brave; T1-T5 sesuai. Temuan: (1) T6, Brave menampilkan pemberitahuan analitiknya (P3A) di profil
  baru; itu dari Brave, bukan dari `cm`, dan bukan halaman sambutan, ajakan masuk, atau
  sinkronisasi. Sakelar baris perintah untuk menyembunyikannya tidak ditemukan di dokumentasi
  Brave, jadi tidak ditebak; dicatat di panduan. (2) Satu [GAGAL]: folder profil sementara
  tertinggal. Penyebab paling mungkin (dari kode dan instruksi T6; dipastikan oleh jalan ulang T6):
  T6 meminta "Lock and quit", yang menghentikan program selagi jendela masih terbuka, sehingga
  profil tidak bisa dihapus (`src/shell.rs` mencoba sekitar 1 detik, lalu menyerah). Perbaikan: T6 kini meminta
  menutup jendela dengan X dan skrip menunggu sampai 15 detik; perilaku "Lock and quit" dicatat di
  panduan dan di backlog bagian 8. Tidak ada perubahan kode. Belum dijalankan pemilik: S1-S2 dan G1-G5; paket belum di-commit.
- 2026-12-13, verifikasi CP14 (selesai): pemilik menjalankan di Windows 11 dengan Brave: T1-T6,
  S1-S2, dan G1-G5 sesuai, CI hijau, lencana README `passing`. Commit `7b9adbb` ("CP14: dasar CI,
  nama tampilan, jendela Brave") di-push 2026-12-13 00:18 UTC; tag `cp14` (ringan), `v2.0.1` dan
  `v2.0.0` (beranotasi, `v2.0.0` pada `af5460a`) ada di GitHub. Langkah opsional A1 (`cargo audit`
  pada `Cargo.lock` dengan 94 dependensi) melaporkan: `serde_json` 1.0.154 terkena RUSTSEC-2026-0649
  (`RawValue` dari map melewati validasi JSON), -0650 (`Value` dari input tak tepercaya bisa
  meluapkan tumpukan; perbaikan di >=1.0.157), dan -0659 (`bool` sebagai kunci map; perbaikan di
  >=1.0.156); serta `serde`, `serde_core`, `serde_derive` 1.0.229 berstatus yanked. Tanggal entri
  `CHANGELOG` 2.0.1 sudah `2026-12-13` di commit itu, jadi tidak ada yang dikoreksi di sana.
- 2026-12-13, CP14.1 (versi 2.0.2; koreksi dari audit CP14, cakupan CP14 tidak berubah): (1) Keputusan
  pemilik: hanya `Cargo.lock` diperbarui (`cargo update -p serde_json -p serde -p serde_core -p
  serde_derive`), tanpa crate baru dan tanpa mengubah bagian dependensi `Cargo.toml`. Hasilnya
  empat paket naik: `serde_json` 1.0.154 ke 1.0.157, `serde`, `serde_core`, `serde_derive` 1.0.229 ke
  1.0.230; jumlah dependensi tetap 94. Satu penjelasan: versi program naik ke 2.0.2, jadi baris
  `version` di `[package]` dan entri `cm` di `Cargo.lock` ikut berubah (tanpanya `check.ps1` gagal
  karena versi dibandingkan dengan `CHANGELOG.md`, dan `--locked` menolak lock yang tidak cocok).
  (2) Risiko praktis rendah, dan itu diperiksa ulang dari kode: tidak ada `RawValue`,
  `serde_json::Value`, atau map berkunci `bool` di `src` dan `tests` (JSON dibaca ke struktur
  bertipe di `src/web/api.rs`), dan server hanya di `127.0.0.1` dengan token. Perbaikan tetap
  dibuat karena murah dan menghapus peringatan. (3) `.github/workflows/audit.yml` terpisah dari
  `ci.yml` dan `check.ps1`: terjadwal tiap Senin 03:00 UTC dan bisa dijalankan manual, izin
  `contents: read`, Ubuntu (audit hanya membaca `Cargo.lock`, tidak perlu Windows), memasang
  `cargo install cargo-audit --locked` dari folder sementara lalu menjalankan `cargo-audit audit
  --deny warnings`. Dua alasan teknis: dipanggil langsung sebagai `cargo-audit`, bukan `cargo
  audit`, dan dipasang di luar folder proyek, supaya `rustup` tidak mencoba memasang Rust 1.100.0
  dari `rust-toolchain.toml` hanya untuk audit; `--deny warnings` membuat paket yanked atau tidak
  terawat ikut menggagalkan job. (4) Pelacak CP14 diisi Selesai dan baris CP14.1 ditambahkan;
  `README` dan `CHANGELOG` disesuaikan; `scripts/verify-cp14-1.ps1` ditambahkan.
  Tidak ada perubahan kode program, format data, aturan keamanan, atau profil release.
  Diuji di sandbox Linux dengan Rust 1.97.1 (bukan 1.100.0 milik pemilik; sandbox tidak bisa
  mengunduh toolchain itu): `cargo audit` pada lock lama menemukan tepat temuan di atas, pada lock
  baru bersih (kode keluar 0, juga dengan `--deny warnings`), `cargo test --locked` 179 tes unit dan 31 tes
  integrasi lulus, `git diff` hanya `Cargo.lock`, `Cargo.toml` (satu baris), dan dokumen, sintaks YAML
  `audit.yml` valid. BELUM diuji: `fmt` dan `clippy` dengan 1.100.0, `check.ps1` dan
  `verify-cp14-1.ps1` di PowerShell 5.1 Windows, cabang `cfg(windows)`, dan `audit.yml` di GitHub
  (belum pernah berjalan; butuh jalan manual sekali, termasuk waktu `cargo install` di runner);
  itulah yang diverifikasi pemilik.
- 2026-12-13, verifikasi CP14.1: pemilik menjalankan `verify-cp14-1.ps1` di Windows 11 (semua `[OK]`)
  dan langkah G1-G3 di GitHub (sesuai); commit `a678fd4` ("CP14.1: koreksi audit dependensi") di-push
  2026-12-13 13:33 UTC, tag `cp14.1` dan `v2.0.2` ada di GitHub. Temuan yang terlambat dilaporkan: log
  CI memuat peringatan "Node.js 20 is deprecated" untuk `actions/checkout@v4` (GitHub sudah memaksanya
  berjalan di Node 24, jadi CI tetap hijau). Keputusan pemilik: diperbaiki di paket CP15, bukan CP
  tambahan sendiri, karena dua baris YAML terlalu kecil untuk satu CP.
- 2026-12-13, CP15 (versi 2.1.0; cakupan CP tidak berubah): (1) Keputusan: opsi A untuk Add dan search
  (bagian 6.1) dan sidebar yang bisa diciutkan sudah disetujui pemilik lewat R1-R4; penjelasan di bawah
  memakai keduanya. Detail entri tetap di sebelah daftar di halaman Entries (daftar tampil sendirian
  bila tidak ada entri yang dibuka); halaman lain, termasuk form Add/Edit dengan panah kembali, tampil
  sendirian. Menu Generator masih ada sampai CP16. (2) Ikon antarmuka: rel sidebar butuh ikon, jadi
  sembilan ikon garis ditulis sendiri sekarang (`UI_ICONS`, dicatat di `ICONS.md`), bukan menunggu CP18;
  CP18 melengkapi dan memindahkannya. Pilihan ciut sidebar disimpan di `sessionStorage` (bukan rahasia;
  hanya selama jendela terbuka). (3) Token desain: skala jarak 4 px, sudut, dua bayangan, skala huruf,
  lebar sidebar; palet berkurang dua token (`--digit` dan `--symbol`, hanya dipakai "Large text") beserta
  dua pasangan di tes kontras. Satu arahan CSP tidak berubah. (4) "Large text" dihapus lengkap: tombol,
  tampilan, `renderBig`, CSS, token, dan tes yang menjaganya tetap hilang. (5) Perbaikan kecil yang
  terbawa: markup lama punya `<output id="g-result"></o>` (tag penutup salah) sehingga keterangan dan
  tombol Copy generator ikut berada di dalam `<output>` berhuruf besar; kini `</output>` dan keduanya
  keluar dari `<output>`. Spasi di dalam `<dd>` detail entri tidak lagi dipertahankan (hanya catatan
  yang `pre-wrap`), sehingga tombol Show/Copy/QR berjajar di samping password. Sidebar dan detail entri
  menempel (sticky) saat daftar panjang digulir. (6) Peringatan Node.js 20 diperbaiki: `actions/checkout`
  v4 ke v6 di `ci.yml` dan `audit.yml` (Swatinem/rust-cache tidak disebut peringatan dan tidak diubah).
  Tidak ada perubahan dependensi, format data, atau profil release; `Cargo.lock` hanya versi `cm`.
  Ukuran: sekitar 290 baris HTML/CSS/JS ditambah atau diubah (87+82+119 menurut `git diff`, dan 217
  dihapus; diumumkan sekitar 450 karena perkiraan menghitung markup yang dipindah sebagai baru), 56
  baris tes, dan skrip verifikasi. Diuji di sandbox Linux dengan Rust 1.100.1 (pemilik memakai 1.100.0):
  `fmt` dan `clippy -D warnings` bersih, 182 tes unit dan 31 tes integrasi lulus (sebelumnya 179 dan 31),
  dan Firefox 162 sungguhan (tanpa tampilan) terhadap server yang berjalan dengan vault uji: empat
  halaman menu dan form tampil sendirian, Esc dan panah kembali, pintasan `/` dan `n` dari halaman lain,
  pesan keadaan kosong dan "tidak ada yang cocok", rel sidebar (lebar 56 px, label tersembunyi, nama
  tooltip ada, diingat setelah muat ulang), jendela sempit tanpa gulir samping. Daftar dengan 25 entri
  pada jendela 1366x768 (area tampil 682 px): v2.0.2 menampilkan 15 baris utuh dengan baris setinggi
  36,2 px, v2.1.0 menampilkan 19 baris dengan baris setinggi 30,8 px (sama-sama Firefox, entri sama).
  BELUM diuji: Brave sebagai jendela aplikasi di Windows, tema System dan Light di semua halaman
  (hanya Dark yang dilihat di sandbox), skrip `.ps1` di PowerShell 5.1, workflow dengan `checkout@v6`
  di GitHub (belum pernah berjalan), dan keterbacaan dengan keyboard dan pembaca layar; itulah yang
  diverifikasi pemilik. Langkah manual di skrip verifikasi CP6, CP7.1, dan CP10 yang menyebut tombol
  "Large text" atau letak tombol lama menggambarkan tampilan sebelum CP15 dan tidak diubah (bagian
  otomatisnya tetap berlaku); keputusan itu terbuka untuk dibalik.
- 2026-12-13, verifikasi CP15: pemilik menjalankan di Windows 11: T1-T9 sesuai; T10: jumlah baris daftar yang
  terlihat utuh 18 bila tidak ada pengelompokan, dan lebih sedikit bila ada nama kelompok (contoh GitHub), karena
  baris nama kelompok memakai tempat; G1-G2 hijau, dan peringatan "Node.js 20 is deprecated" sudah tidak muncul.
  Commit `4041c99` ("CP15: tata letak dan navigasi") di-push 2026-12-13, tag `cp15` (ringan) dan `v2.1.0`
  (beranotasi) ada di GitHub. Angka 18 baris dan angka sandbox (19 baris, Firefox) tidak dibandingkan langsung:
  browser dan tinggi layarnya berbeda. Tidak ada temuan yang perlu CP tambahan.
- 2026-12-14, CP16 (versi 2.2.0; cakupan CP tidak berubah): (1) Keputusan awal chat, oleh pemilik: opsi generator
  terakhir dipakai TIDAK disimpan (rekomendasi di bagian 5 adalah menyimpan; keputusan pemilik yang berlaku), jadi
  tidak ada perubahan Rust, berkas pengaturan, atau format; opsi hanya bertahan selama halaman terbuka dan kembali ke
  bawaan saat jendela dibuka lagi. Perkiraan kekuatan ("~N bits" dan label) ditampilkan, sesuai rekomendasi; datanya
  sudah dikembalikan `/api/generate`, jadi tanpa logika baru. (2) Rancangan: tombol dadu mengisi kolom Password dengan
  pengaturan panel; tombol penyetel (ikon baru `sliders`, ikon antarmuka kini sepuluh, dicatat di `ICONS.md`) membuka
  panel Type, Length, dan chip; chip `aria-pressed` dengan nama dan tooltip sesuai 6.4, warna aktif dari token palet
  ditambah tanda centang yang digambar CSS (jadi bukan hanya warna); minimal satu jenis karakter harus aktif (chip
  terakhir tidak bisa dimatikan, ada pemberitahuan; server tetap menolak dengan 400); Type PIN menyembunyikan chip,
  mengisi Length 6 dan batas 32; "Easy to type" menampilkan hasil per 4 karakter di bawah kolom, sedangkan kolom
  berisi password tanpa spasi; `g` membuka form Add dengan panel terbuka (atau membuka panel bila form sudah terbuka);
  Enter di Length membuat password dan tidak menyimpan entri. Pesan "Kind" menjadi "Type". (3) Temuan saat uji di
  browser dan perbaikannya: kolom Length ikut divalidasi form entri, sehingga panjang di luar batas (mis. 2) membuat
  tombol Save diam saja tanpa pesan. Kolom itu dilepas dari form lewat `form="no-form"` (batas `min` dan `max` tetap
  untuk panah naik-turun, pemeriksaan sebenarnya tetap di server); dijaga tes
  `the_generator_lives_in_the_entry_form_with_one_chip_per_option`. (4) `/api/copy` dengan `text` tidak lagi dipakai
  halaman tetapi sengaja dibiarkan: masih dipakai `verify-cp6.ps1` dan punya tes, dan menghapusnya mengubah kontrak
  API (bukan cakupan CP16); masuk backlog bagian 8. (5) Langkah manual di skrip verifikasi lama (CP5, CP7, CP7.1,
  CP10, CP12, CP15) yang menyebut halaman Generator, tombol Generate, atau "Kind" menggambarkan tampilan sebelum CP16
  dan tidak diubah; bagian otomatisnya tetap berlaku (keputusan yang sama dengan CP15, terbuka untuk dibalik).
  Tidak ada perubahan dependensi, format data, aturan keamanan (CSP tidak berubah), atau profil release; `Cargo.lock`
  hanya versi `cm`.
  Ukuran: HTML/CSS/JS +130 dan -73 baris menurut `git diff` (netto +57; diumumkan sekitar 330, jauh lebih kecil
  karena Rust tidak berubah dan `/api/generate` serta generatornya dipakai ulang; tidak ditambah-tambah agar
  mencapai angka), 41 baris tes (1 tes baru, 1 diubah), 141 baris skrip verifikasi.
  Diuji di sandbox Linux dengan Rust 1.100.0 yang sama persis dengan milik pemilik (`rustc 1.100.0 (0ef1bc386
  2026-11-09)`, dari conda-forge): `fmt` dan `clippy --all-targets -D warnings` bersih, 183 tes unit dan 31 tes
  integrasi lulus (sebelumnya 182 dan 31); `scripts/check.ps1` lulus utuh di PowerShell 7; skrip
  `verify-cp16.ps1` lolos pemeriksaan sintaks dan 13 pemeriksaan server di Bagian 2 lulus terhadap server yang
  berjalan; Firefox 162 sungguhan (tanpa tampilan, Selenium) terhadap server dengan vault uji: 37 pemeriksaan lulus
  (menu tanpa Generator, dadu, kekuatan, panel, 8 chip dan namanya, chip terakhir, huruf kecil, kanji, kana,
  Easy to type dengan 4 kelompok dan tanpa 0 O 1 l I, PIN, kembali ke Password, Enter di Length, galat panjang,
  Save dengan Length tidak valid, Edit, pintasan `g` `n` Esc, jendela sempit tanpa gulir samping), dan tangkapan
  layar tema terang, gelap, dan sempit diperiksa.
  BELUM diuji: Brave sebagai jendela aplikasi di Windows, tema System (yang dilihat hanya terang dan gelap),
  tampilan kanji dengan font di jendela asli, `verify-cp16.ps1` di PowerShell 5.1 (Bagian 1 dan 3 hanya diperiksa
  sintaksnya), cincin fokus dengan Tab dan pembaca layar pada chip, workflow CI untuk commit ini; itulah yang
  diverifikasi pemilik.
- 2026-12-14, verifikasi CP16: pemilik melapor seluruh T1-T9 dan G1 dari `APPLY.md` paket `cm-cp16.zip` sesuai;
  commit `8ad76eb`, tag `cp16` dan `v2.2.0`, sudah di-push.
- 2026-12-15, CP17 (versi 2.3.0; cakupan CP tidak berubah): (1) Keputusan format sudah ada (bagian 6.3): v3, bukan
  kolom opsional di v2. Alasannya diuji: program v2.2.0 yang dibangun dari commit CP16 menolak vault v3 dengan
  "vault format version 3 is not supported" dan berkasnya tidak berubah; dengan kolom opsional di v2 program lama
  akan membukanya dan membuang kunci diam-diam saat menyimpan. (2) Tata letak berkas v3 sama dengan v2 (header 134
  byte); yang bertambah ada di dalam JSON terenkripsi (`secret_key`, `icon`, keduanya `#[serde(default)]`). Nomor
  versi ikut AAD pembungkus DEK, jadi v2 tidak bisa sekadar diberi label v3: membuka v2 membungkus DEK baru dengan
  KEK yang sama (seperti jalur v1) dan penyimpanan pertama menulis v3, menyimpan berkas asli sebagai `vault.cmv.v2`
  (`create_new`, tidak pernah ditimpa); satu byte diubah di berkas v2 mana pun ditolak (tes semua 665 posisi).
  (3) Kunci rahasia: spasi dan tanda hubung dibuang saat disimpan, batas 256 karakter, tanpa karakter kontrol;
  tidak dicari, tidak ada di daftar dan rincian (hanya `has_password` dan `has_key`), keluar lewat `/api/secret-key`
  atau `/api/copy` dengan `field`; entri butuh password atau kunci, dan menghapus satu-satunya rahasia ditolak.
  (4) Pilihan saya (belum diminta pemilik, tercatat di sini): kolom `icon` hanya data di CP17 (diterima dan
  dikembalikan API, divalidasi huruf kecil, angka, tanda hubung, maksimal 40); tidak ada kolom di form dan tidak ada
  opsi CLI sampai pemilihnya dibuat di CP18, supaya format hanya berubah sekali. (5) CLI: `add --secret-key
  [--no-password]`, `edit --secret-key` dan `--clear-secret-key`, `show --secret-key` bersama `--reveal`, `--copy`,
  atau `--qr`; kunci hanya lewat prompt tersembunyi (dua kali), tidak pernah argumen; label `print_field` melebar
  satu karakter ("Secret key"). (6) Form: kolom `required` pada Password dihapus (server yang memutuskan: butuh
  password atau kunci); catatan penghitung karakter di bawah kolom kunci.
  Tidak ada perubahan dependensi atau profil release. Satu perubahan kontrak API: `password` di `/api/add` tidak
  lagi wajib (boleh kosong bila ada kunci); pesan galat entri tanpa rahasia kini "an entry needs a password or a
  secret key". Pembersihan: `is_legacy` diganti `older_version`.
  Ukuran: sekitar 355 baris Rust efektif (perkiraan 250; selisih dari CLI `show`/`add`/`edit` sekitar 90 baris dan
  komentar dokumentasi) ditambah sekitar 78 baris halaman (HTML, JS, CSS); perkiraan total 400, sebenarnya sekitar 433
  baris tambahan dan 92 dihapus. Tes bertambah dari 183 menjadi 199 tes unit dan dari 31 menjadi 40 tes integrasi.
  Diuji di sandbox Linux (rustc 1.100.0): `cargo fmt --check` dan `clippy --all-targets -D warnings` bersih,
  seluruh tes lulus, `check.ps1` di PowerShell 7 kecuali baris CHANGELOG sebelum entri ditulis, server sungguhan
  diuji dari luar dengan curl (vault v2 terbuka, penyimpanan pertama menulis v3 dan `.v2` identik dengan fixture,
  kunci 64 karakter dibersihkan, tidak ada di rincian dan pencarian), program v2.2.0 menolak vault v3, dan
  `app.js` lolos `node --check`.
  BELUM diuji: halaman di browser sungguhan (kolom dan baris kunci, penghitung, tampil per 4, Copy), cabang
  Windows, `verify-cp17.ps1` di PowerShell 5.1 (sintaksnya diperiksa di PowerShell 7), prompt tersembunyi CLI
  untuk `--secret-key` (rpassword butuh terminal; hanya penolakan sebelum prompt dan penguraian opsi yang dites),
  workflow CI untuk commit ini; itulah yang diverifikasi pemilik.
- 2026-12-16, verifikasi CP17: pemilik melapor verifikasi otomatis `verify-cp17.ps1` semua `[OK]`, langkah manual T1-T8 sesuai, dan CI hijau. Commit `c2fbdc5` ("CP17: kunci rahasia dan format vault versi 3") masuk ke `main` 2026-12-15, tag `cp17` (ringan) dan `v2.3.0` (beranotasi) ada di GitHub. Keputusan pemilik: dikerjakan langsung di `main`, bukan lewat pull request (di bagian 7 itu hanya "bila pemilik setuju"; PROJECT-GUIDELINES 5.4 untuk tingkat Ketat menyarankan PR bagi CP yang menyentuh format data, jadi ini penyimpangan yang dicatat, bukan masalah). Tidak ada temuan yang perlu CP tambahan.
- 2026-12-16, CP18 (versi 2.4.0; cakupan CP tidak berubah): (1) Keputusan awal chat, oleh pemilik: ikon layanan ditambah sekitar 200 (rekomendasi 100-150; pemilik memilih paling banyak, +170 KB), pemilih ikon manual dibuat **tanpa** ikon umum (surel, bank, game, dan seterusnya; butir 3 di 6.2 sebagian tidak dikerjakan atas keputusan pemilik, jadi layanan yang tidak ada di Simple Icons memakai kotak huruf berwarna atau ikon lain yang dipilih tangan), dan Edit serta Delete di rincian entri berupa ikon saja dengan tooltip (Delete tetap meminta konfirmasi lewat dialog, aturan tambahan 3). (2) Ikon layanan: dari 215 calon yang ada di `simple-icons` 16.38.1 dibuang 15 yang paling besar dan paling jarang dipakai (misalnya `safari`, 11,7 KB sendiri) supaya tambahan tepat 200 ikon dan 178.004 byte (sesuai angka +170 KB yang dipilih pemilik); `icons.json` kini 290 ikon, 252.301 byte (sebelumnya 90 ikon, 74.297 byte); batas di tes naik dari 120 KB ke 280 KB. Merek yang tidak ada di paket itu (Microsoft, Amazon, LinkedIn, Slack, Adobe, OpenAI, Skype, Windows, Xbox, Nintendo) dicek langsung terhadap paket dan tetap memakai kotak huruf. (3) Pencocokan: ikon pilihan tangan, lalu nama layanan, lalu situs di URL; alias 33 baris (`ALIASES`). Dari URL hanya satu kata yang dicoba (nama situs, setelah membuang akhiran seperti `co` dan `com`), bukan setiap bagian alamat: dengan semua bagian, `x.contoh.com` akan diambil sebagai ikon X. Nama entri tidak dipakai mencari ikon (perilaku lama: entri tanpa layanan memakai huruf). Baris grup memakai entri pertama grup untuk ikon pilihan dan URL. (4) Kotak huruf: enam warna (`--accent` dan lima token baru `--tone-1..5` di palet, dicek kontrasnya >= 4,5:1 pada `--surface` di kedua tema oleh tes), dipilih dari nama dengan hash sederhana, jadi nama yang sama selalu berwarna sama. (5) Tombol: enam ikon garis baru (`eye`, `eyeoff`, `copy`, `qr`, `edit`, `trash`) untuk Show/Hide, Copy, QR, Edit, dan Delete di rincian dan Show di form (password dan kunci). Ikon, `aria-label`, dan `title` berganti bersama pada tombol mata (`setReveal`); `setMasked` ikut memperbaruinya, jadi tombol di form selalu cocok dengan keadaan kolom. Save, Cancel, Change, Save backup, Restore, dan Install tetap berteks (kriteria CP18). Tabel `UI_ICONS` sengaja tidak dipindah dari `app.js` (roadmap menyebut "memindahkan"): 16 ikon hanya sekitar 2 KB, dan berkas terpisah menambah pemuatan tak serempak yang bisa membuat tombol kosong; penyimpangan ini dicatat juga di `ICONS.md`. (6) Pemilih: baris Icon di form (pratinjau, **Choose icon...**, **Automatic**) dan catatan "Automatic: ..." atau "Chosen by hand: ..." yang mengikuti ketikan di Name, Service, dan URL; panel berisi kolom cari dan semua ikon (dibuat sekali, saat pertama dibuka); kolom cari berada di luar form entri (`form="no-form"`, seperti kolom Length) supaya Enter tidak menyimpan entri; Esc menutup panel lebih dulu. Kolom `icon` dikirim selalu (kosong = otomatis) lewat API yang sudah ada sejak CP17. (7) Temuan saat uji: tes `assets_load_no_external_sources` menolak komentar di `app.js` yang memuat alamat lengkap; komentarnya ditulis ulang tanpa alamat, dan penguraian URL ditulis dengan ekspresi reguler, bukan `new URL("https://" + ...)`, karena literal itu juga ditolak.
  Tidak ada perubahan dependensi, format data, API server, CSP, atau profil release. Rust produksi tidak berubah selain nomor versi; yang berubah HTML, CSS, JS, data ikon, dan tes. Ukuran: HTML/CSS/JS 227 baris ditambah dan 26 dihapus menurut `git diff` (184 di `app.js`, 24 di `index.html`, 19 di `style.css`; diumumkan sekitar 300, lebih kecil karena API sudah siap dan tidak ada ikon umum), 79 baris tes ditambah, 167 baris skrip verifikasi; data +178.004 byte; seluruh aset yang ikut di `cm.exe` bertambah 187.657 byte (app.js +6.767, index.html +1.686, style.css +1.200, icons.json +178.004), jadi `cm.exe` bertambah kira-kira sebesar itu; ukuran sebenarnya belum diukur (build release tidak dijalankan di sandbox).
  Diuji di sandbox Linux dengan Rust 1.100.1 (bukan 1.100.0 milik pemilik: paket `rust-std` 1.100.0 tidak tersedia di conda-forge saat ini): `cargo fmt --check` dan `clippy --all-targets -D warnings` bersih, 201 tes unit dan 40 tes integrasi lulus (sebelumnya 199 dan 40; dua tes baru dan beberapa batas tes diubah); `node --check app.js`; logika pencocokan dijalankan di Node dengan 16 kasus (nama, alias, URL berbagai bentuk, `constructor`, `localhost`, alamat IP, ikon pilihan yang tidak ada); logika halaman dijalankan di jsdom (Node 22) dengan `fetch` palsu: 23 pemeriksaan (pratinjau mengikuti URL dan layanan, panel dan filter pemilih, ikon terpilih ditandai, `icon` terkirim saat Save, Automatic mengosongkan, Edit memuat ikon entri, tombol mata berganti nama dan tooltip, form dibuka ulang menutup kolom lagi, Esc menutup panel lebih dulu, huruf berwarna, label kosong menjadi `?`); keenam ikon garis baru digambar ke PNG dan dilihat; Bagian 2 `verify-cp18.ps1` dijalankan di PowerShell 7 (Linux) terhadap server sungguhan dengan salinan fixture v2 (semua `[OK]`, dengan pembungkus kecil untuk `Start-Process` karena `-WindowStyle` hanya ada di Windows) dan seluruh skripnya lolos pemeriksaan sintaks. Dari situ ketahuan bahwa server mengirim `/icons.json` dengan `Transfer-Encoding: chunked`, jadi skrip membuang baris ukuran potongan sebelum membaca JSON (pelajaran yang sama dengan bagian 12 PROJECT-GUIDELINES). Alat uji jsdom dan Node tidak ikut di repo.
  BELUM diuji: tampilan di Brave sungguhan (jsdom tidak menggambar: bentuk grid pemilih, tata letak baris Icon, keterbacaan tombol berikon, warna huruf di tema terang dan gelap), cincin fokus saat Tab pada tombol berikon, pembaca layar, `verify-cp18.ps1` di PowerShell 5.1 Windows (Bagian 1 dan 3 belum dijalankan di mana pun), workflow CI untuk commit ini, dan ukuran `cm.exe` yang sebenarnya; itulah yang diverifikasi pemilik.
- 2026-12-17, verifikasi CP18 dan CP18.1 (versi 2.4.1): pemilik melapor otomatis semua `[OK]`, T1-T9 sesuai, G1 (CI) merah. Penyebab: `.gitattributes` tidak menetapkan akhir baris `.js`, jadi runner Windows mengambil `app.js` dengan CRLF dan tes alias, yang mencari `{` diikuti LF, gagal (`tests.rs:414`). Di komputer pemilik berkasnya LF, jadi lolos. Koreksi: `* text=auto eol=lf`, `.ps1` tetap CRLF, satu tes menolak CR pada aset teks. Verifikasi memakai `check.ps1` dan CI, tanpa skrip `verify-cp18-1.ps1` (penyimpangan dari kebiasaan satu skrip per CP, karena perubahannya kecil).
  A1: `cm.exe` 2.220.032 menjadi 2.450.432 byte (+230.400). Build di sandbox Linux: CP16 2.522.016, CP17 2.557.720, CP18 2.744.232 byte, jadi CP18 sendiri +186.512 (sesuai aset +187.657) dan CP16 ke CP18 +222.216. Perkiraan: berkas "sebelum" di komputer pemilik adalah hasil build release CP16 atau lebih lama (belum dipastikan).
- 2026-12-17, CP19 (versi 3.0.0): animasi hanya mengikuti sistem (keputusan pemilik); daftar pintasan dan lisensi font pindah ke dialog Help; indikator pada Unlock, Create, dan Restore; teks menu diringkas. Tanpa dependensi, format, API, atau CSP baru. Ukuran cm.exe: CP17 2.262.016 byte, CP18 2.450.432 byte (+188.416, cocok dengan aset +187.657).
