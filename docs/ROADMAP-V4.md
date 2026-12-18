# Roadmap V4: tampilan lanjutan, bidang email, dan keamanan

Aturan di ROADMAP, ROADMAP-V2, dan ROADMAP-V3 tetap berlaku. Angka dalam kurung = nomor permintaan pemilik (2026-12-17).

| CP | Versi | Isi | Selesai bila | Status |
|---|---|---|---|---|
| CP20 | 3.1.0 | Daftar entri dan teks (1, 2, 3, 7, 9) | H1-H5 di APPLY.md sesuai | Selesai (2026-12-17) |
| CP21 | 3.2.0 | Sidebar, tema berikon, glitch animasi, ring fokus, zoom bawaan (4, 5, 6, 10, 14) | tanpa glitch di Brave; fokus keyboard tetap terlihat | Menunggu verifikasi |
| CP22 | 3.3.0 | Satu pilihan jenis rahasia (Password, PIN, Secret key) dan susunan opsi generator (8, 11) | label mengikuti jenis; opsi berukuran seragam | Belum |
| CP23 | 3.4.0 | Gaya dropdown, angka, scrollbar, Choose File; letak tombol rincian (12, 13) | sesuai palet di kedua tema; label sejajar dengan nilainya | Belum |
| CP24 | 3.5.0 | Bidang email, format vault v4 (15) | vault v3 terbuka; fixture v3 diuji | Belum |
| CP25 | - | Keamanan: model ancaman diperbarui dan perbandingan dengan 1Password/Bitwarden, dokumen saja (16) | pemilik memilih butir untuk CP26 dan seterusnya | Belum |

## Catatan tentang butir 16

Tidak ada aplikasi yang bisa dijamin "aman dari serangan AI". CP25 menilai ancaman konkret: menebak master password secara offline bila berkas vault dicuri, malware di komputer yang dipakai, situs atau halaman lain yang mencoba menghubungi server lokal, dan dependensi yang disusupi. Kandidat yang akan dinilai: kunci tambahan seperti Secret Key 1Password, aturan kekuatan master password, parameter Argon2id, dan audit pihak luar.

## Catatan perubahan

- 2026-12-17, CP20 (3.1.0): jumlah entri di baris cari; panah grup pindah ke kanan nama agar badge sejajar; opsi generator direset saat form Add maupun Edit dibuka. Penyimpangan: verifikasi memakai `check.ps1` dan langkah manual, tanpa `verify-cp20.ps1`. Tanpa dependensi, format data, atau API baru.
- 2026-12-18, CP21 (3.2.0): (1) Keputusan pemilik: logo menjadi tombol lipat; tampilan setara zoom 90% (`html { font-size: 90% }`). (2) Penyebab glitch (direproduksi di Chromium): lebar sidebar dianimasikan sementara label berubah susunan seketika, sehingga teks melipat. Sekarang label hanya memudar dan ikon tidak bergeser; sidebar dilebarkan dari 13,5rem ke 15rem agar label muat satu baris. (3) Ring fokus memakai warna `--control` (kontras minimal 3:1, sudah diuji), menempel pada kolom isian. (4) Rust 1.100.1 (perbaikan regresi 1.100.0). Penyimpangan atas permintaan pemilik: digabung dalam commit CP21, bukan commit terpisah. Penyimpangan lain: verifikasi memakai `check.ps1` dan langkah manual, tanpa `verify-cp21.ps1`. Tanpa dependensi, format data, atau API baru.
