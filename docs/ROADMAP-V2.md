# Credential Manager (`cm`) - Roadmap V2 (setelah v1.0.0)

Dikunci: 3 Desember 2026 (direvisi 3 Desember 2026, lihat bagian 8) | Pelacak status CP7.1 dan seterusnya ada di bagian 7

Dokumen ini melanjutkan `docs/ROADMAP.md` (CP0-CP7, selesai, v1.0.0). Isi ROADMAP.md tidak diubah
kecuali satu baris penunjuk di bagian atasnya. Aturan di ROADMAP.md bagian 5 (keamanan), 9
(konsistensi), 10 (format paket), dan 11 (aturan asisten AI) tetap berlaku, dengan tambahan di
bagian 4 dokumen ini. Pelacak status dan catatan perubahan untuk CP7.1 dan seterusnya dicatat DI SINI,
bukan di ROADMAP.md bagian 12 dan 13 (yang dibekukan untuk CP0-CP7).

## 1. Tujuan

Password manager portabel yang dipakai seperti aplikasi biasa (klik dua kali, tanpa terminal,
tanpa instalasi), dengan pengalaman pemakaian mendekati Bitwarden, tetapi data tetap lokal di
flashdisk, tanpa cloud dan tanpa koneksi keluar. CLI tetap tersedia untuk pemakaian dari terminal.

Tingkat kualitas yang dituju setara aplikasi yang mapan dalam hal keamanan, ketahanan data, dan
kenyamanan pemakaian. Itu berbeda dari kesiapan rilis publik: penandatanganan kode, distribusi
lewat Store, audit keamanan independen, aksesibilitas penuh (pembaca layar), dan pembaruan
otomatis. Kesiapan rilis publik BUKAN bagian rencana ini, dan sebagian bertentangan dengan
keputusan portabel dan tanpa jaringan (pembaruan otomatis butuh koneksi keluar). Belum ada audit
independen atas `cm`. Bila kelak diinginkan, kesiapan rilis publik diputuskan sebagai gerbang
tersendiri setelah v2.0.

## 2. Keputusan final

| Hal | Keputusan |
|---|---|
| Cara menampilkan antarmuka | Server lokal `127.0.0.1` (port acak, token, pemeriksaan Host/Origin) yang sudah ada, ditampilkan di jendela browser mode aplikasi (`--app=`) tanpa tab dan bilah alamat. Browser dicari berurutan: Edge, Brave, lalu tab di browser bawaan |
| Isolasi browser | Profil sementara bersih hanya lewat opsi `--profil-bersih`, bawaan mati |
| Cangkang jendela | Dipisah ke satu modul (`shell`) supaya bisa diganti WebView tanpa menyentuh `api`, `guard`, dan `vault`. Penggantian ke WebView (jendela dengan mesin browser tertanam, tanpa port) adalah CP14 opsional setelah CP13, dengan kriteria di bagian 6 dan persetujuan dependensi baru (`wry`, `tao`) |
| Jumlah program | Satu `cm.exe`. Tanpa argumen: meluncurkan salinan dirinya tanpa jendela konsol lalu keluar, dan salinan itu membuka aplikasi. Dengan argumen: CLI seperti biasa. Bila di Windows pemilik jendela hitam berkedip mengganggu atau antivirus keberatan, kembali ke dua exe (keputusan setelah uji CP9) |
| Font | Keluarga Noto Sans: Noto Sans JP (UI, mencakup Latin, kana, kanji) dan Noto Sans Mono (password). Di-embed sebagai woff2 hasil subset, lisensi OFL disertakan. Ukuran diukur di CP10 |
| Palet | Teal. Seluruh warna sebagai token CSS di satu blok, sehingga ganti palet cukup mengubah blok itu. Ganti palet dikerjakan setelah seluruh batch ini |
| Tema | Sistem / Terang / Gelap. Angka dan simbol pada tampilan besar memakai warna dari palet dan dibedakan juga lewat bentuk, bukan warna saja. Pilihan tema disimpan di berkas pengaturan kecil (bukan rahasia) di sebelah vault; detail di CP10 |
| Pengelompokan | Hanya per layanan: satu field `service` (opsional) di entri. Entri sebuah layanan tampil dalam satu baris yang bisa dibuka-tutup. Tanpa field `group` |
| Ikon | Ikon layanan ter-embed (Simple Icons, CC0; merek dagang tetap milik pemiliknya), diturunkan dari `service`. Tanpa kecocokan: avatar huruf. Tidak pernah mengambil ikon dari internet. Digambar lewat DOM, tanpa `innerHTML` |
| Format vault | Versi 2 dengan kunci data acak (DEK) yang dibungkus kunci turunan master password (KEK, Argon2id), seperti pola password manager umum. Menyimpan tidak lagi menjalankan Argon2id, master password tidak ditahan di memori selama sesi. Tata letak header v2 diputuskan di CP8 |
| Migrasi | Skema standar, lihat bagian 5 |
| Cadangan | Memakai master password saat cadangan dibuat. Dibuat dan dipulihkan dari aplikasi (CP13.1), menggantikan `export`/`import`. Cadangan lama tetap memakai password lama setelah `passwd`, dan ini dijelaskan di panduan |
| `unsafe` dan `async` | `async` tidak dipakai. `unsafe` tidak dipakai secara bawaan: kode kita memakai `#![forbid(unsafe_code)]` (compiler menolak `unsafe`); pengecualian hanya lewat aturan tambahan 1 di bagian 4. Dependensi baru butuh alasan tertulis dan persetujuan pemilik |
| Dependensi | Tidak ada crate baru yang direncanakan di CP8-CP13. Aset font dan ikon ter-embed lewat `include_bytes!`/`include_str!` |
| Bahasa | Penamaan dan komentar kode berbahasa Inggris; teks yang tampil dari program (CLI dan UI web) berbahasa Inggris dengan opsi bahasa Indonesia dipertimbangkan kelak; dokumen `.md`/`.txt` dan pesan skrip `.ps1` berbahasa Indonesia. Rincian di aturan tambahan 10 |
| Vault selama pengembangan | Hanya vault uji (folder TEMP, password uji). Belum ada vault asli yang dipakai; migrasi dibuktikan dengan fixture, bukan dengan vault asli |

## 3. Perubahan terhadap kontrak ROADMAP.md

Dicatat sesuai ROADMAP.md bagian 9 butir 2 (CP tambahan, bukan penyisipan):

- Bagian 3, Antarmuka: dari "CLI lalu UI web lokal" menjadi aplikasi berjendela (UI web lokal dalam jendela mode aplikasi) plus CLI.
- Bagian 3, Format vault: versi 2 (DEK/KEK) dengan migrasi dari versi 1.
- Bagian 3 dan 6, Lokasi data dan isi USB: satu `cm.exe` di akar drive dengan folder `vault\` di sebelahnya (sudah didukung `location.rs`); `bin\` tidak lagi wajib.
- Bagian 7 (CP6 dan CP7): `export`/`import` diganti `backup`/`restore` di CP13.1.
- Bagian 3 dan 6, isi USB (CP13.2): flashdisk hasil `cm install` memuat `cm.exe` dan `README.txt` di akar, tanpa `SHA256.txt` (pemasangan membandingkan byte); susunan `dist\USB\bin\cm.exe` dari `build.ps1` tidak diubah dan tetap berjalan dengan folder `vault\` yang sama.
- Bagian 8: TOTP, impor CSV, dan lainnya tetap di luar cakupan sampai disetujui (lihat bagian 6 di sini).
- Bagian 11, aturan "komentar berbahasa Indonesia": diganti oleh aturan tambahan 10 di sini (komentar kode berbahasa Inggris).

## 4. Aturan tambahan

1. `#![forbid(unsafe_code)]` di `src/lib.rs` dan `src/main.rs` (mulai CP8): compiler menolak
   `unsafe` di kode kita. Ini aturan bawaan, bukan larangan permanen. Bila fitur keamanan Windows
   yang bernilai (misalnya mengunci memori rahasia agar tidak masuk pagefile, atau mengecualikan
   jendela dari tangkapan layar) hanya bisa dicapai lewat `unsafe`, pengecualian diputuskan tertulis
   dan bersama: `forbid` diganti `deny` di akar, `unsafe` hanya boleh ada di SATU modul terisolasi
   (`platform`) dengan `#[allow(unsafe_code)]` di modul itu saja, setiap blok diberi komentar
   `// SAFETY:` yang menjelaskan mengapa aman, dan bagian itu dilaporkan di APPLY.md sebagai area
   risiko yang harus diuji di Windows pemilik. Peninjauan oleh asisten AI membantu tetapi bukan
   audit independen, dan kode `#[cfg(windows)]` tidak bisa dikompilasi di sandbox Linux.
2. Perubahan format vault wajib: versi baru di header, migrasi otomatis, tes dengan fixture format lama.
3. Sisi browser (`app.js`) tetap memakai `textContent` dan DOM saja (tanpa `innerHTML`); CSP tidak dilonggarkan kecuali satu arahan `font-src 'self'` di CP10.
4. Profil release tidak diubah tanpa mengukur ulang Argon2id (lihat ROADMAP.md bagian 13, CP4).
5. Estimasi ukuran dinyatakan DI AWAL setiap chat CP; bila melebihi perkiraan, katakan bagian mana dan kenapa.
6. Satu chat untuk satu CP; dokumen ini diperbarui di CP yang bersangkutan (pelacak bagian 7 dan catatan bagian 8).
7. Rencana fleksibel untuk CP yang BELUM dikerjakan: isi, urutan, pemecahan, penggabungan, atau
   pembatalan boleh berubah atas keputusan pemilik, dicatat di bagian 8 beserta alasannya, dan
   statusnya di bagian 7 diubah (`Diubah` atau `Dibatalkan`). CP yang sudah selesai tidak ditulis
   ulang; koreksinya dicatat sebagai CP tambahan (misalnya `CP9.1`). Aturan keamanan
   (ROADMAP.md bagian 5) boleh diubah hanya dengan alasan dan risiko tertulis serta persetujuan
   eksplisit pemilik, tidak sebagai efek samping sebuah fitur.
8. Bila pengukuran di awal chat sebuah CP menunjukkan perubahan efektif melebihi sekitar 600 baris,
   asisten mengusulkan memecahnya menjadi CP yang masing-masing berukuran wajar (tidak di bawah
   sekitar 250 baris), bukan memaksakan satu paket besar.
9. Logika bisnis tetap di modul yang tidak tahu apa pun tentang HTTP atau JSON (`vault`,
   `generator`, `clipboard`, `qr`, `clock`, `location`). `api.rs` hanya menerjemahkan JSON ke
   fungsi-fungsi itu, dan `app.js` hanya menampilkan. Dengan begitu jendela bisa diganti
   (bagian 9) tanpa menulis ulang logika.
10. Konvensi bahasa (mulai CP7.1):

    | Bagian | Bahasa |
    |---|---|
    | Nama file, folder, fungsi, variabel, nama tes, data uji, dan komentar di semua berkas kode dan konfigurasi (`.rs`, `.js`, `.html`, `.css`, `.toml`, `.ps1`, `.gitignore`) | Inggris, wajar (bukan terjemahan mentah) |
    | Teks yang tampil dari program: pesan CLI, error, teks `--help`, halaman web `cm ui`, jawaban konfirmasi (`yes`) | Inggris; opsi bahasa Indonesia untuk UI bisa dipertimbangkan kelak (tidak dijadwalkan) |
    | Isi dokumen `.md` dan `.txt` (README, `docs/`, `README.txt` USB, APPLY.md) | Indonesia |
    | Pesan dan petunjuk yang dicetak skrip `.ps1`, termasuk skrip pengujian | Indonesia |
    | Nama file di `docs/` | Bebas (Indonesia atau Inggris) |

    Skrip `.ps1` yang memeriksa teks keluaran program harus mencocokkan teks Inggris yang
    tampil dari program, sedangkan pesan miliknya sendiri tetap Indonesia. Dokumen lama
    (ROADMAP.md dan catatan CP0-CP7 di dalamnya) tidak ditulis ulang; nama dan pesan lama yang
    dikutip di sana mengacu ke versi 1.0.0.
11. Selama proyek berjalan, semua uji dan verifikasi memakai vault uji di folder TEMP dengan
    password uji karangan pemilik; vault dan password asli tidak pernah dipakai atau diminta.

## 5. Skema migrasi vault (standar)

- Versi format ada di header; program menolak versi yang lebih baru dari yang dikenalnya.
- Program baru membuka semua versi lama. Penulisan selalu memakai versi terbaru.
- Migrasi terjadi pada penyimpanan pertama (bukan saat hanya membuka), dengan satu pesan pemberitahuan.
- Sebelum penulisan migrasi pertama dibuat salinan terpisah `vault.cmv.v1` (tidak pernah ditimpa). `.bak` biasa tidak cukup karena ditimpa setiap penyimpanan.
- Tidak ada jalan mundur otomatis: program lama tidak bisa membuka vault versi baru. Pulihkan dari `vault.cmv.v1` atau cadangan lama bila perlu.
- Tes: fixture vault versi 1 (password uji, bukan data asli) di `tests/fixtures/`, tes buka-lalu-simpan menghasilkan v2, tes ubah satu byte di mana pun ditolak, tes ganti password.

## 6. Pemetaan CP

Ukuran adalah perkiraan baris efektif di luar tes dan dokumen; diukur ulang di awal chat masing-masing.

| CP | Versi | Isi | Selesai bila | Perkiraan |
|---|---|---|---|---|
| CP7.1 | 1.0.1 | Penyeragaman bahasa pada kode: nama, komentar, tes, dan teks program (CLI dan UI web) menjadi Inggris; dokumen terdampak diperbarui. Tanpa perubahan fitur | `cargo fmt`, `clippy`, dan seluruh tes lulus (95 unit + 16 integrasi), tidak ada kata Indonesia tersisa di kode, UI web dan CLI tampil Inggris | tanpa penambahan fitur; sekitar 5.000 baris berubah (mekanis) |
| CP7.2 | 1.0.2 | Penyeragaman bahasa pada skrip `.ps1`: nama dan komentar Inggris, pesan Indonesia tetap, pencocokan teks keluaran program disesuaikan, nomor versi dan nama berkas diselaraskan | semua skrip `verify-cp*.ps1` dan `build.ps1` lulus sintaks dan berjalan di Windows pemilik | sekitar 1.700 baris berubah (mekanis) |
| CP8 | 1.1.0 | Format v2 (DEK/KEK) dan migrasi dari v1; `Session` tidak menahan master password; `forbid(unsafe_code)`; fixture v1 | fixture vault v1 (vault uji) terbuka dan bermigrasi, menyimpan di UI tidak menunggu Argon2id, `passwd` dan `.bak` benar, semua tes lulus | sekitar 400 |
| CP9 | 1.2.0 | Aplikasi tanpa terminal: `cm.exe` tanpa argumen membuka jendela, modul `shell`, buat vault dari UI, heartbeat (server berhenti sekitar 15 detik setelah jendela ditutup), file kunci agar tidak ada dua penulis, opsi `--profil-bersih` | klik dua kali membuka aplikasi tanpa terminal, menutup jendela menghentikan proses, klik kedua kali tidak menjalankan dua server | sekitar 450 |
| CP9.1 | 1.2.1 | Perbaikan CP9: halaman memberi tahu server saat jendela ditutup (`/api/closed`, tenggang 5 detik, dibatalkan oleh panggilan baru), heartbeat dihapus, batas tidak aktif bawaan `cm ui` menjadi 2 menit | jendela yang diminimalkan 6 menit tetap bekerja, menutup dengan X menghentikan server dalam sekitar 5 detik, F5 tidak menghentikan server, browser dimatikan paksa berakhir lewat batas tidak aktif | sekitar 120 |
| CP10 | 1.3.0 | Polish: token teal, terang/gelap/sistem, font Noto ter-embed, sidebar navigasi, dialog dan notifikasi, pintasan keyboard, warna angka/simbol | tampilan konsisten di terang dan gelap, kontras teks minimal 4,5:1 (diuji), teks Jepang tampil benar | sekitar 600 |
| CP11 | 1.4.0 | Layanan dan ikon: field `service`, pengelompokan per layanan, ikon ter-embed, avatar huruf, `add --service` dan `list --service` | entri terkelompok per layanan, ikon muncul tanpa jaringan, vault lama tetap terbuka | sekitar 400 |
| CP12 | 1.5.0 | Generator hiragana, katakana, kanji jōyō (opt-in), di CLI dan UI; daftar kanji sebagai berkas data ter-embed | jumlah kanji 2136 (diuji), entropi benar, tampil benar di UI | sekitar 250 + data |
| CP13.1 | 1.6.0 | `backup` dan `restore` dari aplikasi dan CLI (menggantikan `export`/`import`) | cadangan dari aplikasi dapat dipulihkan (vault yang ada dan drive baru), vault yang digantikan tersimpan | sekitar 350 |
| CP13.2 | 2.0.0 | Pasang ke flashdisk dari aplikasi, dokumen akhir batch | pemasangan ke drive lain berjalan dan terverifikasi | sekitar 300 |

### CP14 (opsional, versi 2.1.0 bila dikerjakan) - jendela WebView (DITUNDA, lihat ROADMAP-V3 bagian 7)

Menggantikan modul `shell`: halaman dimuat langsung di jendela program dengan mesin browser
tertanam (WebView2 bawaan Windows 11), tanpa server HTTP dan tanpa port, tanpa tab, ekstensi, atau
profil browser pemilik. `api`, `vault`, dan antarmuka dipakai ulang; pemeriksaan Host/Origin/token
ditinjau ulang. Dikerjakan hanya bila pemilik menyetujui dependensi baru (`wry`, `tao`, dan
turunannya) setelah melihat daftar lengkap dan ukuran `cm.exe` hasil ukur. Kriteria putusan:

- ukuran `cm.exe` dan jumlah crate yang bertambah dapat diterima;
- folder data WebView2 dapat diarahkan ke folder sementara atau dimatikan cache-nya (tidak ditulis
  ke flashdisk);
- pengisian otomatis, menu konteks, dan alat pengembang dapat dimatikan;
- cara menangani komputer tanpa runtime WebView2 (Windows 10) sudah diputuskan;
- uji di Windows pemilik lulus (kode jendela tidak bisa diuji di sandbox).

Setelah CP13: fase berikutnya ada di `docs/ROADMAP-V3.md` (CP14-CP19), lalu backlog bagian 7 dan
gerbang kesiapan rilis publik (bagian 1).

## 7. Pelacak status

| CP | Status | Tag git | Tanggal |
|---|---|---|---|
| CP7.1 | Selesai (diverifikasi pemilik di Windows 11) | cp7.1 | 2026-12-04 |
| CP7.2 | Selesai (diverifikasi pemilik di Windows 11) | cp7.2 | 2026-12-05 |
| CP8 | Selesai (diverifikasi pemilik di Windows 11) | cp8 | 2026-12-06 |
| CP9 | Selesai (diverifikasi pemilik di Windows 11; langkah K6 menemukan masalah heartbeat, diperbaiki di CP9.1) | cp9 | 2026-12-07 |
| CP9.1 | Selesai (diverifikasi pemilik di Windows 11) | cp9.1 | 2026-12-08 |
| CP10 | Selesai (diverifikasi pemilik di Windows 11) | cp10 | 2026-12-08 |
| CP11 | Selesai (diverifikasi pemilik di Windows 11) | cp11 | 2026-12-09 |
| CP12 | Selesai (diverifikasi pemilik di Windows 11) | cp12 | 2026-12-09 |
| CP13.1 | Selesai (diverifikasi pemilik di Windows 11) | cp13.1 | 2026-12-10 |
| CP13.2 | Selesai (diverifikasi pemilik di Windows 11) | cp13.2 | 2026-12-12 |
| CP14 (WebView) | Ditunda; nomor CP14 dipakai ROADMAP-V3 untuk hal lain, WebView menjadi "CP-W" tanpa nomor | - | - |

Backlog setelah v2.0 (usulan, belum disetujui): riwayat password per entri, tempat sampah
(penghapusan bisa dibatalkan), TOTP, impor CSV dari ekspor password browser, catatan aman dan
bidang kustom, laporan password lemah/ganda yang berjalan lokal (tanpa pemeriksaan kebocoran
lewat internet karena melanggar aturan 4), opsi bahasa Indonesia untuk UI web dan CLI.

## 8. Catatan perubahan

- 2026-12-03, dokumen dibuat: keputusan perencanaan pasca-v1.0 (rencana pemilik poin 1-5 dan
  keputusan lanjutan). Commit dokumen ini bukan CP dan tidak diberi tag. Penyimpangan dari kontrak
  awal tercatat di bagian 3.
- 2026-12-03, revisi dokumen (sebelum CP8 dimulai): ditambah tingkat kualitas dan gerbang kesiapan
  rilis publik (bagian 1), CP14 opsional untuk WebView beserta kriterianya (bagian 6), kebijakan
  pengecualian `unsafe` (bagian 4, aturan 1), aturan fleksibilitas rencana dan pemecahan CP
  (bagian 4, aturan 7 dan 8). Tidak ada perubahan pada CP8-CP14.
- 2026-12-03, penambahan bagian 9 (pertimbangan masa depan WebView vs native, tidak dijadwalkan) dan
  aturan tambahan 9 (logika bisnis terpisah dari HTTP/JSON). Tidak ada perubahan pada CP8-CP14.
- 2026-12-03, perubahan rencana atas keputusan pemilik di awal chat CP8 (aturan 7): (1) selama
  proyek berjalan hanya vault uji yang dipakai (aturan 11); belum ada vault asli, jadi kriteria
  "selesai bila" CP8 berubah dari "vault v1 asli" menjadi "fixture vault v1 (vault uji)", dan
  APPLY.md CP8 tidak memuat langkah migrasi vault asli. (2) Konvensi bahasa (aturan 10): nama,
  komentar, dan teks program menjadi Inggris. Karena menyentuh hampir semua berkas (jauh di atas
  600 baris, aturan 8), pekerjaannya dipecah menjadi CP7.1 (kode, tes, UI web, dokumen terdampak)
  dan CP7.2 (skrip `.ps1`) dan dikerjakan SEBELUM CP8 supaya kode CP8 langsung ditulis dengan
  konvensi baru. Nomor memakai akhiran seperti koreksi CP yang sudah selesai (aturan 7);
  CP8-CP14 tidak berubah. Versi: CP7.1 = 1.0.1, CP7.2 = 1.0.2.
- 2026-12-03, CP7.1 (versi 1.0.1, tanpa perubahan fitur): seluruh nama, komentar, nama tes, dan
  data uji di `src/` dan `tests/` menjadi Inggris; `tests/vault_integritas.rs` menjadi
  `tests/vault_integrity.rs`; teks CLI (pesan, error, `--help`) dan halaman web (`lang="en"`)
  menjadi Inggris; pertanyaan konfirmasi dijawab `yes` (sebelumnya `ya`); label kekuatan password
  menjadi weak/fair/strong/very strong; hitungan entri memakai bentuk tunggal ("1 entry").
  Jumlah tes: 95 unit (satu tes baru untuk label hitungan entri) dan 16 integrasi. Tidak ada
  perubahan dependensi, format vault, atau profil release. Dampak yang diketahui dan SENGAJA
  ditunda ke CP7.2: skrip `verify-cp0` sampai `verify-cp7` masih mencocokkan teks program versi
  1.0.0 yang berbahasa Indonesia (misalnya "Waktu membuka", "entri", "Tidak ada aktivitas",
  jawaban "ya") dan nomor versi 1.0.0, sehingga sebagian pemeriksaannya akan melapor GAGAL sampai
  CP7.2. Skrip baru `scripts/verify-cp7-1.ps1` memverifikasi CP7.1. Dokumen yang menyebut teks
  program (PANDUAN-HARIAN, BACKUP-PEMULIHAN) dan README diperbarui; ROADMAP.md dan catatan
  CP0-CP7 tidak ditulis ulang.
- 2026-12-04, verifikasi CP7.1: `verify-cp7-1.ps1` semua `[OK]` dan B1-B6 sesuai di Windows 11
  pemilik; tag `cp7.1` (commit f9911cb) sudah di-push. Catatan dari verifikasi: konfirmasi
  interaktif `delete` bekerja normal di terminal PowerShell VSCode di luar skrip, tetapi di dalam
  `verify-cp7-1.ps1` sempat macet. Penyebabnya belum diketahui; jalan keluarnya, skrip mengirim
  jawaban `no`/`yes` lewat pipa (seperti `verify-cp3.ps1`), dan prompt master password tetap
  dibaca dari konsol. Pelacak di bagian 7 diperbarui di paket CP7.2 supaya tidak ada commit
  tambahan di antaranya.
- 2026-12-05, CP7.2 (versi 1.0.2, tanpa perubahan fitur program): semua skrip `.ps1` mengikuti
  aturan 10: nama fungsi, variabel, berkas uji, dan komentar menjadi Inggris, termasuk data uji
  (`sample-one`, `sample-two`, `example.test`, `wrong-on-purpose-123`, dan seterusnya); pesan
  yang dicetak tetap Indonesia dan kini menyebut tombol di halaman web persis seperti tampil
  (Add, Show, Copy, Lock and quit, dan seterusnya). Pencocokan teks keluaran program mengikuti
  teks Inggris versi 1.0.1 ("Unlock time", "N entries", "No activity", "Import finished",
  "try again in ... seconds", `yes`). Penyeragaman versi: skrip tidak lagi menuliskan nomor versi;
  `Cargo.toml` dan `cm --version` dibandingkan satu sama lain, dengan batas bawah per skrip
  (misalnya `verify-cp7-2.ps1` meminta 1.0.2 atau lebih baru), dan tes `tests/cli.rs` memakai
  `CARGO_PKG_VERSION`; jadi versi berikutnya tidak lagi memecahkan skrip dan tes lama. Klarifikasi
  yang tidak mengubah cakupan: (1) fungsi yang sama di banyak skrip (`Report`, `Step`, permintaan
  HTTP mentah, menjalankan server uji, membaca versi) dipindah ke `scripts/common.ps1` yang
  di-dot-source; (2) petunjuk "karang password uji" yang sebelumnya hanya ada di komentar kepala
  skrip kini dicetak di layar saat skrip mulai, karena komentar menjadi Inggris; (3) jawaban `yes`
  pada konfirmasi `import` di `verify-cp6.ps1` kini dikirim lewat pipa, karena alasan macet di
  catatan 2026-12-04; (4) `verify-cp0.ps1` menjalankan `cm --version` (bukan `cargo run` tanpa
  argumen, yang kini mencetak bantuan). Skrip baru `scripts/verify-cp7-2.ps1` (tanpa mengetik):
  fmt, clippy, tes, versi, lalu setiap skrip diperiksa sintaks, ASCII saja (Windows PowerShell
  5.1 membaca berkas tanpa BOM sebagai ANSI), komentar Inggris, tanpa nama dan teks program lama;
  `verify-cp0` dan `verify-cp1` dijalankan sungguhan. Tidak ada perubahan dependensi, format vault,
  atau profil release. Ukuran: sekitar 1.420 baris skrip (termasuk `common.ps1` 116 baris dan
  `verify-cp7-2.ps1` 90 baris) menggantikan sekitar 1.500 baris, di bawah perkiraan 1.700 karena
  fungsi bersama; di luar skrip, perubahan hanya `Cargo.toml`, `tests/cli.rs`, README, dan dokumen
  ini. Belum diuji: skrip diperiksa sintaksnya dan fungsi bersamanya dicoba di PowerShell 7.4 di
  Linux, tetapi tidak dijalankan di Windows; itulah yang diverifikasi pemilik.
- 2026-12-05, verifikasi CP7.2: diverifikasi pemilik di Windows 11; tag `cp7.2` (commit 8f806fb)
  sudah di-push. Pelacak bagian 7 diperbarui di paket CP8.
- 2026-12-06, CP8 (versi 1.1.0; cakupan CP tidak berubah): format vault versi 2. Tata letak header
  134 byte: marker, versi, parameter Argon2id, salt KEK, nonce pembungkus, DEK terbungkus (32 byte +
  16 byte tag), nonce data; lalu JSON terenkripsi. 62 byte pertama sama letaknya dengan v1. DEK
  acak 256 bit dibungkus dengan KEK (Argon2id dari master password) memakai XChaCha20-Poly1305
  yang sama; tidak ada algoritma atau pustaka baru. AAD pembungkus = byte header sebelum DEK
  terbungkus; AAD data = seluruh header, jadi mengubah satu byte di mana pun ditolak. Menyimpan
  hanya membuat nonce data baru dan mengenkripsi dengan DEK: tanpa master password dan tanpa
  Argon2id. API vault berubah: `save(path, &Vault)` dan `change_password(path, password_baru,
  &mut Vault)` (keduanya mengembalikan `Option<PathBuf>`, lihat bawah), `Vault` menyimpan DEK
  sebagai bidang privat dan punya `file_version()`. Keputusan desain: (1) `passwd` membuat DEK
  BARU. Bila DEK dipertahankan, orang yang memegang salinan lama beserta password lama bisa
  membuka DEK dan membaca berkas yang baru tanpa password baru. (2) `export` membuat DEK sendiri,
  jadi berkas export tidak berbagi kunci dengan vault. (3) Migrasi: membuka berkas v1 membuat DEK
  acak yang dibungkus dengan kunci hasil turunan v1 (salt dan parameter yang sama, tanpa Argon2id
  tambahan); berkas tidak disentuh sampai simpan pertama. Saat simpan, bila berkas yang diganti
  adalah v1, isinya disalin ke `vault.cmv.v1` (dibuat dengan `create_new`, tidak pernah ditimpa;
  bila sudah ada, dibiarkan), lalu berkas v2 ditulis atomik seperti biasa (`.bak` ikut berisi v1).
  Pemanggil mendapat jalur salinan itu dan mencetak satu pesan ("Vault upgraded ..."): CLI di
  stderr, server `cm ui` di terminalnya. Salinan `.v1` dan `.bak` lama tetap memakai password lama
  setelah `passwd`; pesan menyebutnya. `*.v1` masuk `.gitignore`, dengan satu pengecualian untuk
  fixture. (4) `Session` tidak menyimpan master password. `/api/passwd` memeriksa password saat
  ini dengan membuka berkas lewat `open_throttled` (kena jeda yang sama dengan unlock); ini satu
  putaran Argon2id per penggantian password, dan validasi panjang serta "sama dengan yang lama"
  kini dikerjakan sebelumnya supaya permintaan yang salah tidak memakai Argon2id. Perilaku di UI
  yang berubah: simpan (Add, Edit, Delete) tidak lagi menunggu sekitar 1 detik. (5) `#![forbid(
  unsafe_code)]` di `lib.rs` dan `main.rs`. Tes: 102 unit (7 baru: bungkus/buka DEK, DEK acak,
  header v2 dan v1, AAD pembungkus, `write_once`, kunci tidak berubah saat simpan, DEK baru saat
  `passwd`) dan 25 integrasi (9 baru di `tests/vault_migration.rs`). Fixture `tests/fixtures/
  v1-vault.cmv` dibuat terpisah dari kode Rust (Argon2id dan XChaCha20-Poly1305 dari pustaka
  Python), 3 entri termasuk Unicode, password uji `test-master-12345`, parameter minimum; jadi tes
  juga membuktikan bahwa format v1 di berkas sungguhan terbaca, bukan hanya buatan kode yang
  sama. `.gitattributes` menandai `*.cmv` dan `*.cmx` sebagai biner. Tidak ada perubahan dependensi
  atau profil release. Skrip baru `scripts/verify-cp8.ps1`. Dokumen pengguna (BACKUP-PEMULIHAN,
  PANDUAN-HARIAN) belum menyebut `vault.cmv.v1` karena belum ada vault asli berformat v1; mereka
  diperbarui bila itu relevan atau bersama CP13. `docs/SETUP-WINDOWS.md` bagian 5 dirapikan
  (`cargo run` tanpa argumen kini mencetak bantuan). Ukuran: sekitar 370 baris efektif di luar tes
  dan dokumen (perkiraan 400), ditambah sekitar 330 baris tes baru dan 218 baris skrip. Diuji
  di sandbox Linux (Rust 1.85): modul `vault` beserta seluruh tes unit dan integrasinya, dan
  pemeriksaan tipe, `rustfmt`, dan `clippy -D warnings` untuk `cli.rs` dan `api.rs` terhadap
  modul pengganti (clipboard, QR, generator, server HTTP). BELUM diuji: tes unit `cli` dan `api`
  yang tidak berubah, seluruh proyek sekaligus, dan `verify-cp8.ps1` di Windows; itulah yang
  diverifikasi pemilik.
- 2026-12-06, verifikasi CP8: diverifikasi pemilik di Windows 11; commit af1eead, tag `cp8`, sudah
  di-push. Mulai CP9, tanggal verifikasi di pelacak = tanggal commit ke GitHub.
- 2026-12-06, CP9 (versi 1.2.0; cakupan CP tidak berubah): (1) Opsi `--profil-bersih` di bagian 6
  bernama `--clean-profile` mengikuti aturan 10. (2) File kunci memakai kunci eksklusif Windows
  (`share_mode(0)` lewat `std`, tanpa `unsafe`), bukan nomor proses: Windows melepasnya sendiri
  bila `cm` mati, jadi tidak ada kunci basi dan tidak perlu menunggu. `forbid(unsafe_code)` tidak
  berubah; pilihan yang lebih akurat dipertimbangkan setelah CP13. Di Linux (tes) berkas yang
  tertinggal dianggap kunci; Windows satu-satunya target. (3) Heartbeat `/api/ping` dijawab
  sebelum sesi dan tidak menunda auto-lock; server berhenti 15 detik setelah ping terakhir, dan
  baru berlaku setelah ping pertama (jadi `--no-open` hanya terkena batas idle). Risiko yang
  diuji di Windows: browser memperlambat timer jendela yang diminimalkan lama (langkah K6 di
  `verify-cp9.ps1`); bila terjadi, diperbaiki sebagai CP9.1. (4) `cm` tanpa argumen kini membuka
  aplikasi (bantuan lewat `--help`); `cm ui` menerima vault yang belum ada. (5) Jendela memakai
  profil browser pemilik secara bawaan (ekstensi bisa ikut berjalan); `--clean-profile` untuk
  profil sementara. (6) Perubahan kecil: pesan halaman "Close this tab" menjadi "Close this
  window"; teks catatan di skrip verifikasi lama (misalnya W8) menyebut "No activity", padahal
  menutup jendela kini menghasilkan "The window was closed" setelah sekitar 15 detik.
  Tidak ada perubahan dependensi, format vault, atau profil release. Ukuran: sekitar 440 baris
  efektif di luar tes dan dokumen (perkiraan 480). Diuji di sandbox Linux (Rust 1.85): seluruh
  kode CP9 dikompilasi bersama modul lain, `clippy -D warnings` bersih untuk berkas CP9 (satu
  peringatan `format_collect` di `guard.rs` yang tidak diubah muncul di clippy 1.85 sandbox),
  50 tes unit yang relevan (modul baru, `web/api`, `web/tests`) dan 6 tes integrasi `tests/cli.rs`
  lulus, dan server sungguhan diuji dari luar: buat vault lewat API, kunci menolak server kedua dan
  `cm add`, heartbeat menghentikan server (15 detik) dengan pesan dan kunci dihapus. BELUM diuji:
  seluruh suite proyek sekaligus (hanya modul yang berubah; tes `vault`, `clipboard`, `generator`,
  `qr`, `clock`, `location`, `guard`, `throttle`, `cli` lain tidak dijalankan di sandbox), cabang
  `cfg(windows)` (`share_mode`, `CREATE_NO_WINDOW`, pencarian Edge/Brave, jendela `--app=`,
  `--clean-profile`), dan `verify-cp9.ps1`; itulah yang diverifikasi pemilik. Setelah verifikasi pertama (2026-12-06): satu tes diperbaiki (tes menghapus folder selagi kunci
  dipegang; Windows menolak), pesan "already open" kini dicetak sebelum jeda 3 detik, K6 dirancang
  ulang (batas tidak aktif 15 menit, karena bawaan 5 menit lebih pendek dari waktu minimalkan), dan
  `--clean-profile` menambahkan `--disable-sync` dan `--disable-extensions` setelah Edge menawarkan
  masuk otomatis dengan akun Windows di profil sementara (efeknya diuji ulang di K7).
- 2026-12-07, verifikasi CP9: diverifikasi pemilik di Windows 11; commit d496d7d, tag `cp9`, sudah
  di-push. Temuan K6 (jendela yang diminimalkan lama membuat heartbeat berhenti sehingga server
  berhenti sebelum 6 menit) diperbaiki di CP9.1.
- 2026-12-07, CP9.1 (versi 1.2.1, koreksi CP9 sesuai aturan 7; cakupan CP lain tidak berubah):
  (1) Heartbeat `/api/ping` dihapus. Browser memperlambat atau membekukan timer jendela yang
  tersembunyi, jadi batas sependek 15 detik tidak bisa diandalkan. (2) Pengganti: saat halaman
  akan dibongkar (`pagehide`), ia mengirim `POST /api/closed` lewat `fetch` dengan `keepalive` dan
  token yang sama seperti panggilan API lain. `pagehide`, bukan perubahan visibilitas, karena
  jendela yang diminimalkan tidak memicunya. Server menjawab sebelum sesi (tidak dihitung sebagai
  aktivitas, tidak menunda auto-lock) dan baru berhenti setelah tenggang 5 detik; panggilan API
  bertoken apa pun dalam tenggang itu membatalkannya (muat ulang dengan F5 memanggil
  `/api/status` seketika), sedangkan permintaan tanpa token tidak. Pemberitahuan kedua tidak
  memperpanjang tenggang. (3) Keputusan pemilik: batas tidak aktif bawaan `cm ui` menjadi 2 menit
  (dari 5) sebagai satu-satunya pengaman bila pemberitahuan tidak terkirim (browser dimatikan paksa
  lewat Task Manager atau mogok); sebelumnya 15 detik, sekarang paling lama 2 menit. Konsekuensinya
  juga berlaku bagi pemakaian biasa: membaca entri tanpa mengklik lebih dari 2 menit mengunci
  vault; `--idle-minutes` (1 sampai 120) tetap bisa diubah. (4) Skrip lama: `verify-cp9.ps1`
  diperbarui (pemeriksaan ping diganti pemeriksaan `/api/closed`); skrip CP5 sampai CP8 yang
  memakai `cm ui` tanpa `--idle-minutes` dan langkah manualnya lebih dari 2 menit bisa terkunci
  otomatis di tengah langkah; tambahkan `--idle-minutes 10` bila itu terjadi. Skrip baru
  `scripts/verify-cp9-1.ps1`. Tidak ada perubahan dependensi, format vault, atau profil release.
  Tes: 124 unit dan 26 integrasi lulus di sandbox Linux; server sungguhan diuji dari luar (tutup
  berhenti sekitar 5 detik, panggilan bertoken dalam tenggang membatalkan, tanpa token tidak,
  `--idle-minutes 1` berhenti sekitar 60 detik). BELUM diuji: perilaku `pagehide` + `keepalive`
  di jendela Edge mode aplikasi dan skrip `.ps1` di Windows; itulah yang diverifikasi pemilik.

- 2026-12-08, verifikasi CP9.1: diverifikasi pemilik di Windows 11; commit 98a7ece, tag `cp9.1`,
  sudah di-push.
- 2026-12-08, CP10 (versi 1.3.0; cakupan CP tidak berubah, dua penyesuaian di bawah dicatat sesuai
  aturan 7): (1) Keputusan pemilik: batas tidak aktif bawaan `cm ui` dinaikkan dari 2 menit
  (CP9.1) menjadi 5 menit, karena 2 menit terasa pendek saat password dibaca dari layar dan diketik
  di HP; `--idle-minutes` (1 sampai 120) tetap bisa diubah. `verify-cp9-1.ps1` disesuaikan (bawaan 5).
  (2) Penyesuaian font: Noto Sans JP yang ter-embed hanya berisi Latin (termasuk Latin-ext), kana,
  dan tanda baca Jepang (sekitar 195 KB untuk semua berkas font, dengan Noto Sans Mono Latin);
  kanji TIDAK ter-embed dan dirender oleh font sistem (Yu Gothic UI, Meiryo UI di Windows).
  Alasannya ukuran: seluruh irisan kanji Noto Sans JP berukuran sekitar 5,4 MB (diukur dari paket
  `@fontsource-variable/noto-sans-jp` 5.3.2), puluhan kali ukuran semua font lain yang ter-embed. Efek
  samping: glyph kanji berbeda dari glyph kana di sekitarnya (font berbeda); teks tetap terbaca
  benar. Bila CP12 (generator kanji) atau pemilik menghendaki tampilan seragam, keputusan ukuran
  dibuat di sana dengan angka (opsi: hanya kanji jōyō). Enam kana yang jarang (む, ゐ, ヱ, モ, ヵ, ヶ)
  ada di irisan Google yang berbeda-beda; masing-masing diambil dengan `pyftsubset` menjadi berkas
  kecil (1 sampai 2 KB). Asal, versi, dan cara membuat ulang: `docs/FONTS.md`; lisensi OFL dilayani
  di `/fonts/OFL.txt` dan ditautkan di sidebar. Isi CP10: (a) token warna di satu blok CSS
  memakai `light-dark(terang, gelap)`, jadi tidak ada blok gelap kedua dan tidak ada JavaScript
  untuk membaca tema sistem; ini membutuhkan browser jendela yang cukup baru (Edge atau Brave
  terkini; Chromium 123 ke atas). Tema System/Light/Dark diatur lewat `data-theme` pada elemen
  akar (`color-scheme`). (b) Pilihan tema disimpan di `<vault>.settings` (JSON kecil, bukan
  rahasia, modul baru `settings`), dilayani lewat `/api/settings` dan `/api/theme` yang tidak
  membutuhkan vault terbuka; gagal menyimpan (flashdisk hanya-baca) hanya menampilkan pesan.
  (c) Font ikut di-embed lewat `include_bytes!`; tabel aset kini berisi byte, dan CSP mendapat satu
  arahan baru `font-src 'self'` (aturan 3). (d) Sidebar (Entries, Generator, Change master password,
  tema, Lock and quit); `confirm()` diganti dialog `<dialog>`; baris status diganti notifikasi yang
  hilang sendiri (5 detik, kesalahan 10 detik, klik untuk menutup); pintasan `/`, `n`, `g`, `c`,
  `Esc` hanya di luar kolom ketik. Nama tombol tidak berubah, jadi langkah manual di skrip lama
  tetap cocok. (e) Tampilan besar: angka biru bergaris bawah, simbol merah berbingkai (dibedakan
  juga dari bentuk, bukan hanya warna). (f) Kontras: tes `web::tests` membaca token dari
  `style.css` dan memastikan teks minimal 4,5:1 dan garis tepi kontrol minimal 3:1 di kedua tema,
  serta bahwa tidak ada warna di luar blok palet. Tidak ada perubahan dependensi, format vault,
  atau profil release. Ukuran: sekitar 365 baris efektif di luar tes, dokumen, dan skrip
  (perkiraan 600), ditambah sekitar 220 baris tes dan font 195 KB; di bawah perkiraan karena CSS
  ringkas dan palet satu blok. Diuji di sandbox Linux (Rust 1.85): 133 tes unit dan 26 integrasi
  lulus, `rustfmt` bersih, `clippy -D warnings` bersih kecuali peringatan `format_collect` di
  `guard.rs` yang sudah ada sebelum CP10 dan tidak diubah, `node --check` untuk `app.js`, dan
  server sungguhan diuji dari luar (font dilayani dengan `font/woff2`, CSP memuat `font-src`, tema
  tersimpan di `.settings`, bawaan `--idle-minutes` 5). BELUM diuji: tampilan sebenarnya di
  Edge/Brave (terang/gelap, font, dialog, notifikasi, pintasan, tata letak sempit) dan
  `verify-cp10.ps1` di Windows; itulah yang diverifikasi pemilik.
- 2026-12-08, verifikasi CP10: T1 sampai T10 sesuai; tema System mengikuti Windows; hanya
  permintaan ke 127.0.0.1; kanji tampil seragam dengan font lain di perangkat pemilik (jadi catatan
  "kanji boleh terlihat berbeda" di atas tidak terlihat di Windows 11-nya; font sistem Windows
  cukup mirip). Satu bug ditemukan pemilik dan diperbaiki sebelum commit: halaman vault tampil di
  bawah form buka vault karena `display: grid` pada `#app-view` menimpa atribut `hidden`; kini ada
  aturan `[hidden] { display: none !important; }` dan satu tes. Perubahan UI/UX lanjutan
  dikerjakan setelah CP13 atau CP14.
- 2026-12-09, CP11 (versi 1.4.0; cakupan CP tidak berubah): (1) Field `service` (teks, opsional,
  paling banyak 100 karakter, dipangkas spasinya) ditambahkan ke `Entry` dengan `#[serde(default)]`,
  seperti penambahan `entries` di CP3: **versi format vault TIDAK dinaikkan** dan tidak ada migrasi,
  karena vault dan export lama terbaca apa adanya (tes: entri JSON tanpa field, serta fixture
  `v1-vault.cmv` yang tetap lulus). Konsekuensinya diketahui: `cm` versi lama yang membuka vault
  berisi layanan tidak menampilkannya dan menghapusnya saat menyimpan; tidak ada program lama yang
  dipakai (aturan 11), jadi risikonya diterima; bila ingin menolak vault baru di program lama,
  kenaikan versi format dikerjakan sebagai CP tambahan. (2) Urutan daftar: entri satu layanan
  berdampingan; kunci urut = nama layanan (atau nama entri bila tanpa layanan), lalu nama entri
  (huruf besar/kecil diabaikan). Ini juga mengubah urutan `list` dan `search` di terminal, hanya
  untuk entri berlayanan. Pencarian kini mencakup layanan. (3) UI: satu baris grup yang bisa
  dibuka-tutup per layanan (hitungan anggota, panah dari CSS, `aria-expanded`); layanan dikenali tanpa
  memperhatikan huruf besar/kecil dan nama grup ditulis seperti entri pertamanya; status tutup tidak
  disimpan dan diabaikan saat mencari. Ikon ter-embed 90 buah dari Simple Icons 16.38.1 (CC0, hanya
  data path, satu warna aksen mengikuti tema), asal dan cara membuat ulang di `docs/ICONS.md`;
  tanpa kecocokan atau tanpa layanan: kotak huruf (dari nama entri bila tanpa layanan). Pencarian
  ikon memakai `Object.hasOwn` (agar nama seperti `constructor` tidak cocok dengan prototipe). (4)
  Terminal: `add --service`, `edit --service` (`--service=` menghapus; PowerShell 5.1 membuang argumen kosong `""`, ditemukan saat verifikasi), `list --service`, baris
  `Service` di `show`; kolom SERVICE di `list` dan `search` hanya muncul bila ada entri berlayanan,
  jadi keluaran vault lama tidak berubah. (5) Satu tes lama dilonggarkan dengan alasan tertulis:
  `assets_load_no_external_sources` mengabaikan nama ruang XML SVG (`http://www.w3.org/2000/svg`),
  yang dibutuhkan `createElementNS` dan bukan alamat yang dimuat browser; CSP tidak berubah. Tidak
  ada perubahan dependensi, format vault, CSP, atau profil release. Ukuran: sekitar 270 baris
  berubah di luar tes, dokumen, skrip, dan data (perkiraan 400), ditambah sekitar 190 baris tes,
  168 baris skrip, dan 75 KB data ikon. Diuji di sandbox Linux (Rust 1.85): 145 tes unit dan 26
  integrasi lulus, `rustfmt` bersih, `clippy -D warnings` bersih kecuali peringatan `format_collect`
  di `guard.rs` yang sudah ada sebelum CP10, `node --check app.js`, server sungguhan lewat API
  (ikon dilayani sebagai JSON, entri berlayanan tersimpan dan terurut), dan tampilan daftar di jsdom
  (grup, ikon SVG, kotak huruf, lipat/buka, nama berbahaya `constructor`). BELUM diuji: tampilan
  sebenarnya di Edge/Brave (terang/gelap), perintah terminal yang meminta password, dan
  `verify-cp11.ps1` di Windows; itulah yang diverifikasi pemilik. Layar buka vault yang harus tampil
  sendirian (perbaikan CP10) menjadi langkah S1 skrip.
  Temuan setelah verifikasi: (a) PowerShell 5.1 membuang argumen kosong, jadi layanan dihapus dengan
  `--service=` (lihat butir 4); (b) ikon diunduh paralel dengan daftar entri dan daftar tidak digambar
  ulang bila ikon tiba belakangan, sehingga ikon bisa tampil sebagai huruf; `loadIcons` kini
  menggambar ulang daftar setelah ikon tiba (diuji di jsdom dengan ikon yang sengaja ditunda).
- 2026-12-09, CP12 (versi 1.5.0; cakupan CP tidak berubah, dua keputusan pemilik dan satu
  penyesuaian di bawah dicatat sesuai aturan 7): (1) Keputusan pemilik: tiga kotak terpisah di
  generator (hiragana, katakana, kanji), semuanya mati secara bawaan; di terminal `gen --hiragana`,
  `--katakana`, `--kanji`. Opsi itu MENAMBAH ke jenis yang sudah aktif (bukan mode tersendiri), jadi
  password hanya-Jepang dibuat dengan mematikan jenis Latin; `Config` mendapat tiga field baru dan
  `impl Default` (20 karakter Latin), yang juga merapikan `choose_password`. Aturan "minimal satu
  karakter dari tiap jenis aktif" dan penghitungan entropi tidak berubah: kolam = jumlah isi jenis
  aktif (hiragana 71, katakana 71, kanji 2136; satu kanji sekitar 11,06 bit). Filter `--no-ambiguous`
  hanya berlaku untuk 0 O 1 l I dan tidak menyentuh karakter Jepang (pasangan mirip seperti ソ/ン
  atau シ/ツ sengaja tidak disaring). Kana dibatasi ke 46 dasar ditambah 25 bertanda dakuten atau
  handakuten, tanpa kana kecil, ゐ, ゑ, ヴ. Tidak ada normalisasi teks: karakter bertanda dakuten
  memakai satu titik kode (misalnya が = U+304C), dan password tersimpan apa adanya di vault. Panjang
  dihitung dalam karakter (bukan byte), batas 256 tetap. (2) Keputusan pemilik: font kanji ikut
  ter-embed dengan semua bobot, menggantikan catatan CP10 bahwa kanji dirender font sistem. Angka
  yang diukur di awal CP: irisan Fontsource yang dipotong ke 2136 kanji berjumlah 810 KB (94 berkas);
  memotong langsung dari berkas variabel utuh (`NotoSansJP[wght].ttf` versi 2.004, repositori
  `google/fonts`) memberi satu berkas `jp-kanji.woff2` 561 KB dengan bobot 100 sampai 900 utuh dan
  semua 2136 kanji tercakup, sehingga itu yang dipakai (lebih kecil dan satu berkas, bukan 94). Satu
  `@font-face` baru (`unicode-range: U+4E00-9FFF`), tabel aset 16 menjadi 17, tanpa perubahan CSP.
  Tumpukan `--mono` mendapat "Noto Sans JP" di belakang Noto Sans Mono agar kana dan kanji di
  hasil generator dan di password entri memakai font ter-embed, bukan font sistem. Asal dan cara
  membuat ulang ada di `docs/FONTS.md`. (3) Daftar kanji: `src/generator/joyo_kanji.txt`
  (2136 karakter, 6408 byte, di-embed lewat `include_str!`), diturunkan dari KANJIDIC2 (kelas 1-6
  dan 8 = 1026 + 1110); tes memeriksa jumlah 2136, tanpa duplikat, semua dalam U+4E00-U+9FFF,
  熊 鬱 亜 ada dan 匁 (dihapus 2010) tidak ada. Tidak ada perubahan dependensi, format vault, CSP
  (di luar font-src yang sudah ada), atau profil release. Ukuran: sekitar 70 baris berubah di luar
  tes, dokumen, skrip, dan data (perkiraan 250); lebih kecil karena tidak ada modul, format, atau
  dependensi baru, dan jumlah itu diumumkan di akhir CP, bukan ditambah-tambah agar mencapai
  perkiraan. Ditambah sekitar 130 baris tes, 150 baris skrip, 6 KB data, dan 561 KB font. Diuji di
  sandbox Linux (Rust 1.85): 152 tes unit dan 27 integrasi lulus (CP11: 145 dan 26), `cargo fmt
  --check` bersih, `clippy -D warnings` bersih kecuali peringatan `format_collect` di `guard.rs`
  yang sudah ada sebelum CP10, `node --check app.js`. BELUM diuji: tampilan sebenarnya kanji di
  Edge/Brave (terang/gelap), simpan-dan-baca-ulang password kanji lewat jendela, dan
  `verify-cp12.ps1` di Windows (termasuk pembacaan keluaran UTF-8 dari `cm gen` di PowerShell 5.1);
  itulah yang diverifikasi pemilik.
  Temuan verifikasi (sebelum commit): (a) pemeriksaan skrip atas `Content-Length` font kanji gagal
  karena server (tiny-http) mengirim berkas sebesar 561 KB dengan `Transfer-Encoding: chunked`
  tanpa `Content-Length`; servernya benar (200, `font/woff2`, 560924 byte lewat curl), pemeriksaan
  diganti dengan penanda `wOF2`. (b) Pemilik tidak melihat permintaan `/fonts/jp-kanji.woff2` di
  tab Network pada G7 walau G3 sampai G6 dan G8 sesuai. Di Chromium sandbox (Playwright, vault
  uji) permintaan itu muncul tepat setelah kanji pertama dibuat dan `document.fonts` memuat
  `U+4E00-9FFF`; langkah G7 diperjelas (hapus daftar, muat ulang, buka vault, buat kanji) dan
  diberi cara cadangan lewat Console. Hasil di Windows pemilik menunggu laporan.
- 2026-12-09, verifikasi CP12: `verify-cp12.ps1` semua `[OK]` dua kali dan G1 sampai G9 serta C1
  sampai C3 sesuai di Windows 11 pemilik; commit 23cdca1, tag `cp12`, sudah di-push. Pada G7
  permintaan `/fonts/jp-kanji.woff2` tidak tampil di tab Network, tetapi `document.fonts` di
  Console memuat `Noto Sans JP U+4E00-9FFF` berstatus `loaded` dan tidak ada permintaan ke domain
  lain; font kanji dilayani dari `cm.exe`, jadi G7 diterima (permintaan tidak tampil kemungkinan
  karena font sudah ada di cache jendela).
- 2026-12-10, CP13 dipecah atas keputusan pemilik (aturan 7 dan 8): pengukuran di awal chat
  memberi sekitar 650 baris efektif (cadangan dan pemulihan sekitar 350, pemasangan ke flashdisk
  sekitar 300, sebagian besar kode Windows yang tidak bisa diuji di sandbox), di atas batas 600.
  CP13.1 (1.6.0) mengerjakan `backup` dan `restore`; CP13.2 (2.0.0) mengerjakan pasang ke flashdisk
  dan dokumen akhir. CP14 (opsional) tidak berubah. Keputusan pemilik untuk CP13.1: file cadangan
  dipilih lewat jendela Save/Open bawaan browser, dan pemulihan mengganti seluruh vault dengan
  vault lama disimpan dulu.
- 2026-12-10, CP13.1 (versi 1.6.0): (1) `export`/`import` dan `VaultData::merge` dihapus;
  `backup` dan `restore` menggantikannya di terminal, dan halaman mendapat "Backup and restore"
  di sidebar. Cadangan (`.cmb`) adalah file vault versi 2 yang di-seal dari memori (kunci data dan
  pembungkus kunci yang sama dengan vault yang terbuka, nonce data baru) di belakang penanda
  `CMBACKUP`; jadi tanpa kriptografi atau format baru, tanpa Argon2id saat membuat, dan dibuka
  dengan master password yang berlaku saat dibuat (`passwd` sesudahnya tidak mengubah cadangan
  lama, dan karena `passwd` membuat kunci data baru, cadangan lama tidak berbagi kunci dengan
  vault baru). Penanda itu yang membedakan cadangan buatan `cm` dari salinan biasa `vault.cmv`;
  `restore` menolak file tanpa penanda sebelum meminta password. Keputusan di luar pilihan
  pemilik: (a) pemulihan di aplikasi hanya untuk sesi yang terbuka, atau bila vault belum ada
  (drive baru; layar awal menawarkannya), supaya halaman yang kebetulan terbuka dan terkunci tidak
  bisa menimpa vault; (b) master password vault menjadi milik cadangan, dan ini dijelaskan di
  dialog dan panduan; (c) vault yang digantikan disimpan sebagai
  `vault.cmv.before-restore-<detik sejak 1970>` (tidak pernah ditimpa; angka dipilih karena jam
  di `clock` hanya berhasil sampai menit, dan dua pemulihan dalam satu menit tidak boleh
  bertabrakan); (d) file lewat JSON sebagai base64 (modul `base64` kecil dengan tes, tanpa
  dependensi baru), dan batas badan permintaan hanya untuk `/api/restore` dinaikkan dari 64 KiB
  menjadi 8 MiB; (e) di terminal, `backup` membaca ulang file yang ditulis; di aplikasi, file
  disimpan oleh browser dan tidak bisa dibaca ulang server, jadi pembuktiannya adalah latihan
  pemulihan. Skrip lama: langkah export/import di `verify-cp6.ps1` dihapus (digantikan
  `verify-cp13-1.ps1`). Tidak ada perubahan dependensi, format vault, CSP, atau profil release.
  Ukuran: sekitar 300 baris efektif di luar tes, dokumen, dan skrip (perkiraan 350). Diuji di
  sandbox Linux (Rust 1.85): 162 tes unit dan 28 integrasi lulus, `cargo fmt --check` bersih,
  `clippy -D warnings` bersih kecuali peringatan `format_collect` di `guard.rs` yang sudah ada
  sebelum CP10, `node --check app.js`, dan Chromium sungguhan (Playwright) terhadap `cm ui`:
  buat vault, cadangan lewat jalur unduhan dan lewat jendela Save palsu, password salah, file
  bukan cadangan, pemulihan di dalam aplikasi, dan pemulihan di layar awal tanpa vault. BELUM
  diuji: jendela Save/Open asli di Edge/Brave Windows, jalur Windows lain, dan `verify-cp13-1.ps1`
  di Windows; itulah yang diverifikasi pemilik.
- 2026-12-11, verifikasi CP13.1: hasil verifikasi pemilik di Windows 11 sesuai; commit 679ec04,
  tag `cp13.1`, sudah di-push (tanggal pelacak mengikuti tanggal commit di git, 2026-12-10).
- 2026-12-12, CP13.2 (versi 2.0.0; cakupan CP tidak berubah): keputusan pemilik di awal chat:
  (a) tata letak flashdisk hasil pemasangan: `cm.exe` di akar drive dengan `vault\` di
  sebelahnya (`location.rs` sudah mendukungnya, jadi tidak ada perubahan format atau lokasi);
  (b) tujuan dipilih dengan mengetik huruf drive atau folder, bukan daftar otomatis drive lepasan,
  karena daftar itu butuh `unsafe` (aturan tambahan 1) atau dependensi baru; (c) dokumen akhir
  batch: status README diringkas, `CHANGELOG.md` ditambahkan, panduan disesuaikan.
  Yang dikerjakan: (1) modul `install` baru (logika murni, tanpa HTTP, aturan tambahan 9):
  menyalin program yang sedang berjalan ke `<tujuan>\cm.exe` dan menulis `README.txt`
  (`scripts/usb-readme.txt` di-embed lewat `include_str!`); tiap berkas ditulis ke berkas
  sementara, dipaksa ke disk, dibaca ulang dan dibandingkan byte demi byte, baru di-rename ke
  tempat tujuan, sehingga `cm.exe` lama tetap utuh bila penulisan gagal. Hasilnya melaporkan
  apakah salinan lama diganti, vault yang akan dipakai salinan itu (dihitung dengan
  `location::vault_path_beside`, yang kini publik; tujuan berupa subfolder memakai vault di folder
  induknya) dan ada tidaknya vault di sana, serta `bin\cm.exe` dari susunan lama (dibiarkan).
  (2) `cm install TARGET [--yes]` dan `/api/install` (hanya untuk sesi yang terbuka) dan halaman
  "Install to a drive" (DOM dan `textContent`, tanpa `innerHTML`). (3) Penjagaan: drive Windows
  (`%SystemDrive%`) ditolak, diperiksa sebelum dan sesudah jalur diselesaikan; folder tempat
  program berjalan ditolak; vault tidak pernah dibaca, disalin, atau diubah.
  Dua keterbatasan yang disengaja dan dicatat: (i) TIDAK ADA pemeriksaan ruang kosong di depan,
  walau pemilik memilih "ruang dicek": Rust standar tidak menyediakannya, dan satu-satunya jalan
  (API Windows lewat `unsafe`, atau dependensi baru) tidak disetujui; penggantinya, flashdisk
  penuh ketahuan saat menulis dan berkas sementara dihapus tanpa menyentuh `cm.exe` lama. (ii)
  Pembuktian adalah perbandingan byte, bukan SHA-256: SHA-256 butuh dependensi baru dan algoritma
  kripto tidak ditulis sendiri; `SHA256.txt` karena itu tidak ikut dipasang. Pembacaan ulang
  setelah `sync_all` masih bisa dilayani cache sistem operasi, jadi ia membuktikan penulisan yang
  utuh, bukan keutuhan media; langkah I7 (menjalankan salinan dari flashdisk) menambah bukti
  praktisnya.
  Temuan saat mengerjakan: program yang berada di subfolder mencari vault di folder induknya
  (`location.rs`), jadi pemasangan ke `E:\uji` memakai `E:\vault`, yang bisa jadi vault asli. Itu
  dilaporkan di hasil pemasangan, dan `verify-cp13-2.ps1` tidak pernah menjalankan salinan itu
  tanpa `--vault`. Skrip lama tidak diubah (`build.ps1`, `verify-cp4`, `verify-cp7` tetap memakai
  `dist\USB\bin\cm.exe`); `usb-readme.txt` kini berlaku untuk kedua susunan dan tetap memuat
  catatan SmartScreen dan `Get-FileHash` yang diperiksa `verify-cp4.ps1`.
  Tidak ada perubahan dependensi, format vault, CSP, atau profil release. Ukuran: sekitar 271
  baris efektif di luar tes, dokumen, dan skrip (perkiraan 280; di luar baris kosong dan komentar).
  Diuji di sandbox Linux (Rust 1.85.1): 177 tes unit dan 31 integrasi lulus (CP13.1: 162 dan 28),
  `cargo fmt --check` bersih, `clippy -D warnings` bersih kecuali peringatan `format_collect` di
  `guard.rs` yang sudah ada sebelum CP10 (dengan lint itu dikecualikan, kode baru bersih),
  `node --check app.js`, pemeriksaan id halaman terhadap `app.js`, `verify-cp13-2.ps1` lolos
  parser PowerShell 7 (0 kesalahan sintaks), dan server `cm ui` sungguhan dipanggil dengan curl:
  401 tanpa sesi dan tanpa token, 400 untuk folder yang tidak ada dan target kosong, pemasangan
  berhasil dan pemasangan ulang menggantikan, hasilnya identik byte demi byte dengan biner.
  BELUM diuji: semua jalur Windows (jalur drive `E:\`, `%SystemDrive%`, rename di atas `cm.exe`
  yang sedang berjalan, penulisan ke flashdisk sungguhan, antivirus dan SmartScreen terhadap
  salinan di flashdisk), halaman "Install to a drive" di Edge/Brave (tidak ada browser di sandbox),
  dan seluruh `verify-cp13-2.ps1` (hanya diparse, belum dijalankan); itulah yang diverifikasi
  pemilik.
- 2026-12-12, verifikasi CP13.2: hasil verifikasi pemilik di Windows 11 sesuai (verifikasi otomatis
  semua `[OK]`, I1-I7 sesuai, tanpa peringatan antivirus/SmartScreen/Defender; pemasangan ke akar
  flashdisk dicoba dan berhasil); commit `af5460a`, tag `cp13.2`. Pemilik menunda CP14 (WebView);
  rencana berikutnya ada di `docs/ROADMAP-V3.md`. Commit dokumen ini bukan CP dan tidak diberi tag.

## 9. Pertimbangan masa depan: WebView vs native (tidak dijadwalkan)

Hanya catatan untuk keputusan kelak, bukan bagian batch CP8-CP14. "Native" di sini berarti jendela
yang digambar program sendiri tanpa mesin browser (misalnya pustaka GUI Rust seperti `egui`, `iced`,
atau `slint`). Angka dan kemampuan di bawah adalah kisaran dan BELUM diukur; ukur dan uji prototipe
sebelum memutuskan.

| Aspek | Browser mode aplikasi (CP9) | WebView (CP14) | Native Rust |
|---|---|---|---|
| Antarmuka sekarang dipakai ulang | ya | ya | tidak, ditulis ulang di Rust |
| Dependensi baru | tidak ada | `wry`, `tao` dan turunannya | pustaka GUI dan turunannya (banyak) |
| Port 127.0.0.1 dan token | ada | tidak ada | tidak ada |
| Bergantung pada program lain | browser terpasang | runtime WebView2 | tidak; hanya driver grafis |
| Rahasia di memori | di proses browser; string JavaScript tidak bisa ditimpa nol | sama (di proses WebView) | di proses `cm`, bisa ditimpa nol (`zeroize`) |
| Mengetik teks Jepang (IME) | penuh | penuh | bergantung pustaka; sering titik lemah, wajib diuji |
| Pembaca layar (aksesibilitas) | baik | baik | terbatas dan bergantung pustaka |
| Tes otomatis | Node + jsdom | sama; jendela hanya diuji di Windows | logika bisa dites; tampilan umumnya manual |
| Ukuran `cm.exe` | tetap kecil | bertambah beberapa MB | bertambah beberapa MB, ditambah font Jepang |
| Usaha | kecil | sedang | besar (seluruh antarmuka) |

**Tetap portabel?** Ya. Portabel berarti satu exe tanpa instalasi, tanpa registry, dan tanpa menulis
di luar folder program kecuali yang kita izinkan. Native paling mandiri karena tidak butuh browser
atau runtime, tetapi butuh driver grafis yang bekerja (OpenGL, DX12, atau Vulkan; PC tua dan mesin
virtual kadang bermasalah dan pustaka biasanya punya jalur perangkat lunak yang lebih lambat).
WebView2 ada di Windows 11 tetapi tidak dijamin di Windows 10, dan menulis folder data yang harus
diarahkan keluar dari flashdisk.

**Alasan native layak dipertimbangkan:** rahasia bisa ditimpa nol sepenuhnya di proses sendiri,
tidak ada mesin browser maupun port, ukuran dan waktu mulai bisa lebih kecil. **Yang menahan:**
penulisan ulang seluruh antarmuka, IME Jepang, aksesibilitas, dan beban pemeliharaan.

**Opsi lain, sekadar dicatat:** Tauri (kerangka WebView + Rust yang mapan; dependensi lebih banyak
daripada memakai `wry` langsung), Flutter/Dart (inti vault Rust dipanggil lewat FFI; batas FFI
memakai `unsafe` hasil alat), dan C#/WPF (butuh .NET dan kripto harus ditulis ulang atau dipanggil
lewat FFI).

**Agar peralihan murah:** patuhi aturan tambahan 9 (bagian 4) dan pertahankan `shell` sebagai
modul terisolasi.

**Sikap sekarang:** jalur CP9, lalu CP14 opsional. Native hanya dipertimbangkan bila kebersihan
rahasia di memori menjadi prioritas utama atau WebView ternyata bermasalah. Syarat sebelum memutuskan:
prototipe kecil (layar buka vault dan input teks Jepang di satu pustaka) yang diuji di Windows
pemilik untuk IME, ukuran exe, dan jalan tidaknya di mesin tanpa GPU khusus.
