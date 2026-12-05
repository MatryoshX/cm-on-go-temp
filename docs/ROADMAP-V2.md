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
| Cadangan | Memakai master password saat cadangan dibuat. Dibuat dan dipulihkan dari aplikasi (CP13), menggantikan `export`/`import`. Cadangan lama tetap memakai password lama setelah `passwd`, dan ini dijelaskan di panduan |
| `unsafe` dan `async` | `async` tidak dipakai. `unsafe` tidak dipakai secara bawaan: kode kita memakai `#![forbid(unsafe_code)]` (compiler menolak `unsafe`); pengecualian hanya lewat aturan tambahan 1 di bagian 4. Dependensi baru butuh alasan tertulis dan persetujuan pemilik |
| Dependensi | Tidak ada crate baru yang direncanakan di CP8-CP13. Aset font dan ikon ter-embed lewat `include_bytes!`/`include_str!` |
| Bahasa | Penamaan dan komentar kode berbahasa Inggris; teks yang tampil dari program (CLI dan UI web) berbahasa Inggris dengan opsi bahasa Indonesia dipertimbangkan kelak; dokumen `.md`/`.txt` dan pesan skrip `.ps1` berbahasa Indonesia. Rincian di aturan tambahan 10 |
| Vault selama pengembangan | Hanya vault uji (folder TEMP, password uji). Belum ada vault asli yang dipakai; migrasi dibuktikan dengan fixture, bukan dengan vault asli |

## 3. Perubahan terhadap kontrak ROADMAP.md

Dicatat sesuai ROADMAP.md bagian 9 butir 2 (CP tambahan, bukan penyisipan):

- Bagian 3, Antarmuka: dari "CLI lalu UI web lokal" menjadi aplikasi berjendela (UI web lokal dalam jendela mode aplikasi) plus CLI.
- Bagian 3, Format vault: versi 2 (DEK/KEK) dengan migrasi dari versi 1.
- Bagian 3 dan 6, Lokasi data dan isi USB: satu `cm.exe` di akar drive dengan folder `vault\` di sebelahnya (sudah didukung `location.rs`); `bin\` tidak lagi wajib.
- Bagian 7 (CP6 dan CP7): `export`/`import` diganti `backup`/`restore` di CP13.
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
| CP10 | 1.3.0 | Polish: token teal, terang/gelap/sistem, font Noto ter-embed, sidebar navigasi, dialog dan notifikasi, pintasan keyboard, warna angka/simbol | tampilan konsisten di terang dan gelap, kontras teks minimal 4,5:1 (diuji), teks Jepang tampil benar | sekitar 600 |
| CP11 | 1.4.0 | Layanan dan ikon: field `service`, pengelompokan per layanan, ikon ter-embed, avatar huruf, `add --service` dan `list --service` | entri terkelompok per layanan, ikon muncul tanpa jaringan, vault lama tetap terbuka | sekitar 400 |
| CP12 | 1.5.0 | Generator hiragana, katakana, kanji jōyō (opt-in), di CLI dan UI; daftar kanji sebagai berkas data ter-embed | jumlah kanji 2136 (diuji), entropi benar, tampil benar di UI | sekitar 250 + data |
| CP13 | 2.0.0 | `backup` dan `restore` dari aplikasi dan CLI (menggantikan `export`/`import`), pasang ke flashdisk dari aplikasi, dokumen diperbarui | cadangan terverifikasi dapat dipulihkan, pemasangan ke drive lain berjalan dan terverifikasi | sekitar 500 |

### CP14 (opsional, versi 2.1.0 bila dikerjakan) - jendela WebView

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

Setelah CP13 (dan CP14 bila dikerjakan): backlog bagian 7 dan gerbang kesiapan rilis publik
(bagian 1).

## 7. Pelacak status

| CP | Status | Tag git | Tanggal |
|---|---|---|---|
| CP7.1 | Selesai (diverifikasi pemilik di Windows 11) | cp7.1 | 2026-12-04 |
| CP7.2 | Paket dikirim (menunggu verifikasi pemilik di Windows 11) | - | - |
| CP8 | Direncanakan | - | - |
| CP9 | Direncanakan | - | - |
| CP10 | Direncanakan | - | - |
| CP11 | Direncanakan | - | - |
| CP12 | Direncanakan | - | - |
| CP13 | Direncanakan | - | - |
| CP14 | Opsional (menunggu keputusan setelah CP13) | - | - |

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
