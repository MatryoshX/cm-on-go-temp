# Roadmap V4: tampilan lanjutan, bidang email, dan keamanan

Aturan di ROADMAP, ROADMAP-V2, dan ROADMAP-V3 tetap berlaku. Angka dalam kurung = nomor permintaan pemilik (2026-12-17).

| CP | Versi | Isi | Selesai bila | Status |
|---|---|---|---|---|
| CP20 | 3.1.0 | Daftar entri dan teks (1, 2, 3, 7, 9) | H1-H5 di APPLY.md sesuai | Selesai (2026-12-17) |
| CP21 | 3.2.0 | Sidebar, tema berikon, glitch animasi, ring fokus, zoom bawaan (4, 5, 6, 10, 14) | tanpa glitch di Brave; fokus keyboard tetap terlihat | Selesai (2026-12-18) |
| CP22 | 3.3.0 | Satu pilihan jenis rahasia (Password, PIN, Secret key) dan susunan opsi generator (8, 11) | label mengikuti jenis; opsi berukuran seragam | Menunggu verifikasi |
| CP23 | 3.4.0 | Gaya dropdown, angka, scrollbar, Choose File; letak tombol rincian (12, 13) | sesuai palet di kedua tema; label sejajar dengan nilainya | Belum |
| CP24 | 3.5.0 | Bidang email, format vault v4 (15) | vault v3 terbuka; fixture v3 diuji | Belum |
| CP25 | - | Keamanan: model ancaman diperbarui dan perbandingan dengan 1Password/Bitwarden, dokumen saja (16) | pemilik memilih butir untuk CP26 dan seterusnya | Belum |

## Catatan tentang butir 16

Tidak ada aplikasi yang bisa dijamin "aman dari serangan AI". CP25 menilai ancaman konkret: menebak master password secara offline bila berkas vault dicuri, malware di komputer yang dipakai, situs atau halaman lain yang mencoba menghubungi server lokal, dan dependensi yang disusupi. Kandidat yang akan dinilai: kunci tambahan seperti Secret Key 1Password, aturan kekuatan master password, parameter Argon2id, dan audit pihak luar.

## Catatan perubahan

- 2026-12-17, CP20 (3.1.0): jumlah entri di baris cari; panah grup pindah ke kanan nama agar badge sejajar; opsi generator direset saat form Add maupun Edit dibuka. Penyimpangan: verifikasi memakai `check.ps1` dan langkah manual, tanpa `verify-cp20.ps1`. Tanpa dependensi, format data, atau API baru.
- 2026-12-18, CP21 (3.2.0): (1) Keputusan pemilik: logo menjadi tombol lipat; tampilan setara zoom 90% (`html { font-size: 90% }`). (2) Penyebab glitch (direproduksi di Chromium): lebar sidebar dianimasikan sementara label berubah susunan seketika, sehingga teks melipat. Sekarang label hanya memudar dan ikon tidak bergeser; sidebar dilebarkan dari 13,5rem ke 15rem agar label muat satu baris. (3) Ring fokus memakai warna `--control` (kontras minimal 3:1, sudah diuji), menempel pada kolom isian. (4) Rust 1.100.1 (perbaikan regresi 1.100.0). Penyimpangan atas permintaan pemilik: digabung dalam commit CP21, bukan commit terpisah. Penyimpangan lain: verifikasi memakai `check.ps1` dan langkah manual, tanpa `verify-cp21.ps1`. Tanpa dependensi, format data, atau API baru.
- 2026-12-19, verifikasi CP21: `check.ps1` semua `[OK]`, J1-J6 sesuai, CI hijau; commit `d0de832`, tag `cp21` dan `v3.2.0`. Temuan: pelacak CP19 di ROADMAP-V3 masih "menunggu verifikasi"; diperbaiki di paket CP22 (CP19 diverifikasi 2026-12-17, commit `b0fc0fc`).
- 2026-12-19, CP22 (3.3.0): (1) Keputusan pemilik: satu pilihan Type di form (opsi A): mengganti jenis hanya mengganti kolom yang tampil, isi kolom lain tetap disimpan, dan form menulis catatan bila ada. Format vault tidak berubah, jadi Password dan PIN masih satu tempat (`password`); tempat terpisah untuk PIN dan penyimpanan jenisnya ikut format v4 di CP24, sehingga ketiganya baru bisa ada bersamaan di sana. Rincian entri tetap berlabel Password. (2) Opsi generator: kisi empat kolom dengan sel sama besar (dua kolom di jendela di bawah 30rem), Length di baris sendiri. (3) "Easy to type" dihapus atas permintaan pemilik; bidang `no_ambiguous` dan `group` serta balasan `display` dihapus dari `/api/generate` (tanpa kode mati), sedangkan pustaka `generator` dan opsi CLI `--no-ambiguous` dan `--group` tidak berubah karena CLI masih memakainya. (4) Penyimpangan: `verify-cp16.ps1` disesuaikan (7 chip, bukan 8; langkah manual T6); langkah manual `verify-cp5.ps1` dan `verify-cp7-1.ps1` sudah menyebut halaman Generator yang dihapus di CP16 dan tidak diubah. Tanpa dependensi, format data, atau profil release baru.
  Ukuran: sekitar 97 baris ditambah dan 63 dihapus di HTML, JS, CSS, dan `api.rs` (perkiraan 150 ditambah 50 dihapus; lebih kecil karena panel baru lebih sederhana dari yang lama), ditambah 67 baris tes. Diuji di sandbox Linux dengan Rust 1.100.1: `cargo fmt --check` dan `clippy -D warnings` bersih, seluruh tes lulus (208 tes unit dan tes integrasi), dan Chromium sungguhan terhadap server `cm ui` (28 pemeriksaan: jenis, label, PIN, tata letak chip, kunci, edit, pintasan `g`).
  BELUM diuji: `check.ps1` dan CI di Windows, serta tampilan di Brave (Windows 11); itulah yang diverifikasi pemilik (langkah K1-K7 di APPLY.md).
