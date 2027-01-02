# Changelog

Satu sampai tiga baris per CP (termasuk CP dokumen), terbaru di atas. Tanggal = tanggal commit masuk ke
GitHub. Entri teratas ditulis "menunggu verifikasi"; tanggalnya diisi di paket CP berikutnya.
Rincian keputusan, alasan, dan angka hasil ukur ada di `docs/ROADMAP.md` (CP0-CP7) dan
`docs/ROADMAP-V2.md` (CP7.1 dan seterusnya). Versi di `Cargo.toml` dan entri teratas harus sama.

Catatan: CP31 sampai CP35.1 di-rebase pada 2026-12-29, sehingga GitHub menampilkan tanggal commit itu.
Tanggal entri di bawah tetap tanggal asli commit masuk ke GitHub.

## 4.6.0 - CP43 - menunggu verifikasi
- Konfirmasi tampil di atas isi; menutup jendela dengan isian belum disimpan bertanya dulu, dan jendela tidak menutup selagi pekerjaan berjalan.
- Opsi generator tidak lagi mengubah isian; Delete dan Replace vault berwarna bahaya; crash menampilkan pesan tanpa data rahasia.

## 4.5.0 - CP42 - 2027-01-02
- Halaman mulai dari kiri; daftar entri menampilkan nama, tanggal diperbarui (UTC), dan tombol Copy.
- Change password dan Install punya kolom keterangan; Backup dan Restore berdampingan. Di jendela sempit kolom kedua turun ke bawah.

## 4.4.0 - CP41 - 2027-01-01
- Font Atkinson Hyperlegible Next/Mono dan IBM Plex Sans JP (Noto Sans JP dihapus), palet Glacier lembut, spacing lebih rapat.

## 4.3.1 - CP40 - 2027-01-01
- Runtime C ditanam di `cm.exe`, jadi `VCRUNTIME140.dll` tidak diperlukan lagi; `package.ps1` menolak `cm.exe` yang masih mengimpornya.
- Persyaratan sistem (Windows 11 x64, OpenGL 2.0) ditulis di README dan README paket.

## 4.3.0 - CP39 - 2026-12-31
- Vault bawaan ada di folder `vault` di sebelah `cm.exe` (atau di sebelah folder `bin`); layar awal, buat, dan buka menampilkan jalur lengkapnya.
- Vault di lokasi lama ditawarkan jendela dan ditolak diam-diam oleh CLI, tanpa dipindahkan. `package.ps1` berhenti bila ada vault di `dist\release`.

## 4.2.0 - CP38 - 2026-12-30
- Workflow rilis: tag `vX.Y.Z` menghasilkan draf rilis berisi zip (program dan lisensi), `SHA256SUMS.txt`, dan attestation (`docs/RILIS.md`).
- Perilaku program dan format vault tidak berubah; hanya teks checksum di `README.txt`. Tidak ada dependensi baru.

## 4.1.0 - CP37 - 2026-12-29
- Jendela tidak ikut tangkapan layar, rekaman, atau berbagi layar; pilihan baru "Lock on minimize" (bawaan mati); isian form dan rincian entri ditimpa nol saat ditutup.
- `docs/KEAMANAN.md` diperbarui untuk aplikasi native. Tidak ada dependensi baru. Format vault tidak berubah.

## 4.0.0 - CP36 - 2026-12-29
- Klik dua kali membuka jendela native. UI web, server lokal, opsi browser, dan perintah `cm ui` dihapus; `tiny_http` keluar. Format vault tidak berubah.
- Mulai versi ini hanya tag versi `vX.Y.Z` yang dibuat (tanpa tag `cpN`).

## 3.14.1 - CP35.1 - 2026-12-28
- Audit dependensi: `zbus` dan `zbus_macros` 5.19.0 ke 5.19.1 (RUSTSEC-2026-0724); tiga peringatan "unmaintained" diabaikan dengan alasan di `.cargo/audit.toml`.
- Hanya dipakai di Linux/BSD. Perilaku program dan format vault tidak berubah.

## 3.14.0 - CP35 - 2026-12-28
- Jendela native: halaman Change master password, Backup and restore, dan Install to a drive lewat sidebar; dialog About dan Help; pintasan `/`, `n`, `g`, `c`, `Esc`.
- `vault.cmv.settings` (hanya pilihan tema) dikeluarkan dari git. Tidak ada dependensi baru. Format vault tidak berubah.

## 3.13.0 - CP34 - 2026-12-28
- Jendela native: generator di form tambah/ubah untuk password dan PIN, dengan spin box Length (bisa diketik, panah, tombol panah, roda mouse) dan jumlah kanji yang bisa diatur.
- Jumlah kanji kini pasti (bawaan: Length dibagi jumlah jenis), juga di `gen --kanji` (baru: `--kanji-count`) dan halaman web. Tidak ada dependensi baru. Format vault tidak berubah.

## 3.12.0 - CP33 - 2026-12-27
- Jendela native: tambah entri ("+ Add") dan ubah entri (ikon pensil di rincian) lewat form mengambang berisi semua bidang, termasuk pemilih ikon. Isian yang belum disimpan ditanyakan dulu sebelum dibuang. Generator belum ada di form.
- Tidak ada dependensi baru. Format vault tidak berubah.

## 3.11.0 - CP32 - 2026-12-27
- Jendela native: klik entri membuka rincian mengambang untuk melihat, menampilkan, menyalin, QR, dan menghapus. `Esc` atau klik di luar menutup; rahasia tersembunyi lagi sendiri. Tambah/ubah entri masih lewat `cm ui`.
- Tidak ada dependensi baru. Format vault tidak berubah.

## 3.10.0 - CP31 - 2026-12-26
- Jendela native (`cm gui`): sidebar (logo sebagai tombol lipat, satu tombol tema) dan daftar entri berikon dengan pengelompokan layanan dan pencarian. Rincian dan form entri belum ada.
- Dependensi baru: `egui_extras` (ikon SVG). Format vault tidak berubah.

## 3.9.0 - CP30 - 2026-12-26
- Jendela native pertama (`cm gui`, masih dikembangkan): buat, buka, dan pulihkan vault, Install sebelum vault ada, kunci otomatis, tema Glacier. Daftar entri belum ada; `cm ui` tetap tampilan utama.
- Dependensi baru: `eframe`/`egui` dan `rfd`. Format vault tidak berubah.

## 3.8.0 - CP29 - 2026-12-25
- Persiapan GUI native: logika aplikasi dipindah dari API web ke lapisan `src/app/` dengan pemanggilan bertipe; halaman web hanya menerjemahkan JSON. Tampilan, perilaku, dan format vault tidak berubah.

## 3.7.0 - CP28 - 2026-12-25
- Dokumen saja: uji coba `egui` dan Slint (`docs/NATIVE.md`); `egui` dipilih.

## 3.7.0 - CP27 - 2026-12-22
- Master password baru yang mudah ditebak ditolak (buat vault dan ganti password); tombol "Suggest a passphrase" dan `cm passphrase` memberi 5 kata acak. Vault lama tidak terpengaruh.
- Setelah ganti password, salinan `.vN` dan `before-restore-*` di samping vault disebutkan dan bisa dihapus.

## 3.6.0 - CP26 - 2026-12-22
- Jendela aplikasi memakai profil browser sementara yang kosong (tanpa ekstensimu) secara bawaan; `--browser-profile` memakai profil harianmu. Folder profil yang tertinggal dihapus saat jendela berikutnya dibuka.
- `passwd` (CLI dan halaman) mengukur ulang Argon2id di komputer yang dipakai, tidak pernah lebih lemah dari sebelumnya. Pemeriksa ejaan browser dimatikan di seluruh halaman. Actions dipatok ke hash commit, ditambah Dependabot.

## 3.5.0 - CP25 - 2026-12-21
- Dokumen saja: model ancaman diperbarui dan perbandingan dengan 1Password/Bitwarden (`docs/KEAMANAN.md`).

## 3.5.0 - CP24 - 2026-12-21
- Entri punya bidang Email, dan PIN punya tempat sendiri di samping Password dan Secret key; tiap rahasia bisa dihapus (juga lewat CLI: `--email`, `--pin`, `--clear-password`, `--clear-pin`).
- Format vault versi 4. Vault versi 1-3 tetap terbuka; salinan `.v3` disimpan saat penyimpanan pertama. Program 3.4.0 ke bawah tidak bisa membuka vault versi 4.

## 3.4.0 - CP23 - 2026-12-20
- Dropdown Type, scrollbar, tombol Choose File, dan kolom angka mengikuti palet di kedua tema; Length memakai tombol − dan + sendiri.
- Panel rincian: Edit dan Hapus di sebelah nama; mata, salin, dan QR sejajar di baris Password (juga kunci rahasia), dengan label yang sejajar nilainya.

## 3.3.0 - CP22 - 2026-12-20
- Form Add/Edit: satu pilihan Type (Password, PIN, Secret key) menentukan kolom yang tampil; label dan nama tombol mengikuti PIN. Opsi generator berukuran seragam, empat per baris, dengan Length di barisnya sendiri.
- "Easy to type" dihapus dari aplikasi web (perintah CLI `--no-ambiguous` dan `--group` tetap ada). Format vault tidak berubah: PIN disimpan sebagai password sampai CP24.

## 3.2.0 - CP21 - 2026-12-18
- Sidebar dilipat lewat logo; animasinya tidak lagi melipat teks. Tema dipilih dengan tiga ikon (sistem, terang, gelap), juga saat sidebar ciut. Ring fokus lebih halus; tampilan setara zoom 90%.
- Rust dikunci ke 1.100.1.

## 3.1.0 - CP20 - 2026-12-17
- Daftar entri: kolom URL hilang, jumlah entri pindah ke samping kotak cari, entri dengan dan tanpa grup sejajar.
- Tombol tanpa "..."; opsi generator kembali ke bawaan setiap form dibuka.

## 3.0.0 - CP19 - 2026-12-17
- Animasi singkat saat halaman, panel, dialog, dan notifikasi muncul (mati bila sistem meminta animasi dikurangi); indikator saat vault dibuka.
- Teks menu diringkas; pintasan dan lisensi font pindah ke dialog Help. Fase tampilan baru (CP14-CP19) selesai.

## 2.4.1 - CP18.1 - 2026-12-17
- Perbaikan CI: semua berkas teks kini selalu diambil dengan akhir baris LF (`.ps1` tetap CRLF), sehingga isi yang ikut di `cm.exe` sama di komputer mana pun; satu tes menjaganya. Tidak ada perubahan fitur.

## 2.4.0 - CP18 - 2026-12-16
- Tombol Show/Hide, Copy, QR, Edit, dan Delete (juga Show di form) kini berupa ikon dengan nama dan tooltip; ikon mata berganti saat password atau kunci ditampilkan. Save, Cancel, Change, Restore, dan Install tetap berteks.
- Ikon layanan: 290 (tambah 200, +174 KB) dengan tabel alias (mis. `Twitter` ke `x`); bila nama layanan tidak cocok, ikon dicari dari alamat di kolom URL; pemilih ikon manual di form Add/Edit (kolom cari, "Automatic" mengembalikan ke otomatis); tanpa ikon, kotak huruf berwarna dari palet.

## 2.3.0 - CP17 - 2026-12-15
- Kunci rahasia: kolom `secret_key` pada entri (untuk kunci yang dibuat layanannya, misalnya 64 karakter heksadesimal; spasi dan tanda hubung dibuang), tertutup seperti password, tidak masuk daftar atau pencarian; entri boleh punya password, kunci, atau keduanya. Di terminal: `add --secret-key [--no-password]`, `edit --secret-key` / `--clear-secret-key`, `show --secret-key --reveal|--copy|--qr`.
- Format vault versi 3 (tata letak berkas sama, isi bertambah `secret_key` dan `icon`): vault versi 2 terbuka dan baru berubah saat penyimpanan pertama, dengan salinan `vault.cmv.v2`; cadangan `.cmb` versi 2 tetap bisa dipulihkan; program lama menolak vault versi 3. Kolom `icon` disimpan dan diterima API, pemilihnya menyusul di CP18.

## 2.2.0 - CP16 - 2026-12-14
- Generator pindah ke form Add/Edit: tombol dadu di samping kolom password mengisinya, tombol penyetel membuka panel (Type, Length, chip `a-z`, `A-Z`, `0-9`, `!@#`, `ひらがな`, `カタカナ`, `漢字`, `Easy to type`); `Kind` menjadi `Type`; perkiraan kekuatan tampil di bawah kolom; menu Generator dihapus dan `g` membuka form Add dengan panel terbuka. Opsi tidak disimpan.

## 2.1.0 - CP15 - 2026-12-13
- Tata letak baru: tiap menu (Entries, Generator, Change master password, Backup and restore, Install to a drive, form Add/Edit) adalah halaman penuh; kolom cari dan tombol `+` hanya di Entries; sidebar bisa diciutkan ke rel ikon; tampilan lebih padat dengan skala jarak, sudut, dan huruf; keadaan kosong yang ramah. Opsi "Large text" dihapus.
- `actions/checkout` di `ci.yml` dan `audit.yml` naik ke v6 (runtime Node 24; menghilangkan peringatan deprecation Node.js 20).

## 2.0.2 - CP14.1 - 2026-12-13
- Koreksi dari `cargo audit` (CP14): `Cargo.lock` memperbarui `serde_json` 1.0.154 ke 1.0.157 (tiga advisory RUSTSEC-2026-0649, -0650, -0659) dan `serde`, `serde_core`, `serde_derive` 1.0.229 (ditarik/yanked) ke 1.0.230; tidak ada crate baru dan `Cargo.toml` tidak berubah selain versi.
- `.github/workflows/audit.yml`: `cargo audit` terjadwal mingguan dan manual, terpisah dari `check.ps1`.

## 2.0.1 - CP14 - 2026-12-13
- Nama tampilan "Credential Manager" di judul jendela dan sidebar, dengan ikon gembok tertanam (`/favicon.svg`) untuk jendela, taskbar, dan logo; CSP bertambah satu arahan, `img-src 'self'`. Jendela aplikasi kini memakai Brave lebih dulu dan Edge sebagai cadangan.
- Dasar CI: `scripts/check.ps1` (format, lint, tes, versi, pohon bersih), `.github/workflows/ci.yml` (Windows), `rust-toolchain.toml` (Rust 1.100.0), `LICENSE` (MIT), dan `SECURITY.md`.

## 2.0.0 - CP13.2 - 2026-12-12
- Pasang ke flashdisk dari aplikasi ("Install to a drive") atau `cm install E:`: menyalin `cm.exe` ke akar drive dan menulis `README.txt`, dibaca ulang dan dibandingkan byte demi byte; vault tidak ikut disalin; drive Windows ditolak.
- Penutup batch CP8-CP13: README diringkas, `CHANGELOG.md` ditambahkan, panduan disesuaikan dengan tata letak `cm.exe` di akar flashdisk.

## 1.6.0 - CP13.1 - 2026-12-10
- `backup` dan `restore` (terminal dan halaman "Backup and restore") menggantikan `export` dan `import`; cadangan `.cmb` memakai master password saat dibuat, pemulihan mengganti seluruh vault dan menyimpan yang lama.

## 1.5.0 - CP12 - 2026-12-09
- Generator hiragana, katakana, dan 2136 kanji jōyō (pilihan, tidak ikut bawaan), dengan font kanji ter-embed.

## 1.4.0 - CP11 - 2026-12-09
- Field `service` pada entri, pengelompokan per layanan, dan ikon layanan ter-embed (tanpa jaringan).

## 1.3.0 - CP10 - 2026-12-08
- Tampilan: palet teal, tema Sistem/Terang/Gelap, font Noto ter-embed, sidebar, dialog, notifikasi, pintasan keyboard; batas tidak aktif bawaan 5 menit.

## 1.2.1 - CP9.1 - 2026-12-08
- Jendela yang ditutup diberitahukan ke server (bukan lagi heartbeat), jadi jendela yang diminimalkan tidak menghentikan program.

## 1.2.0 - CP9 - 2026-12-07
- Aplikasi tanpa terminal: klik dua kali `cm.exe` membuka jendela; satu vault hanya dipakai satu program (kunci instans).

## 1.1.0 - CP8 - 2026-12-06
- Format vault versi 2 (kunci data acak dibungkus kunci turunan master password); vault versi 1 dibuka dan di-upgrade otomatis dengan salinan `vault.cmv.v1`.

## 1.0.2 - CP7.2 - 2026-12-05
- Penyeragaman bahasa skrip `.ps1` (nama dan komentar Inggris, pesan Indonesia).

## 1.0.1 - CP7.1 - 2026-12-04
- Penyeragaman bahasa kode (nama, komentar, tes, dan teks program menjadi Inggris).

## 1.0.0 - CP7 - 2026-12-01
- Rilis pertama: tes integrasi, panduan harian, cadangan dan pemulihan, prosedur flashdisk hilang.

## 0.6.0 - CP6 - 2026-12-01
- Pengerasan: auto-lock, clipboard dibersihkan otomatis, password tampil sementara, QR code, jeda setelah password salah.

## 0.5.0 - CP5 - 2026-11-29
- UI web lokal (`cm ui`) dengan pemeriksaan Host, Origin, dan token sesi.

## 0.4.0 - CP4 - 2026-11-28
- Build portabel untuk flashdisk (`scripts/build.ps1`); lokasi vault mengikuti lokasi `cm.exe`.

## 0.3.0 - CP3 - 2026-11-27
- Kelola kredensial lewat terminal: `add`, `list`, `show`, `search`, `edit`, `delete`, `passwd`.

## 0.2.1 - CP2.1 - 2026-11-27
- Kode CP2 dirapikan; tes dipisah ke `tests.rs`.

## 0.2.0 - CP2 - 2026-11-26
- Vault terenkripsi (Argon2id + XChaCha20-Poly1305), parameter Argon2id diukur di komputer pemilik.

## 0.1.0 - CP1 - 2026-11-26
- Generator password dan PIN.

## 0.0.0 - CP0 - 2026-11-25
- Kerangka proyek, ROADMAP, dan panduan setup Windows.
