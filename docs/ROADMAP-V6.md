# Roadmap V6: kepatuhan pedoman, lokasi vault, dan tampilan

Status: **disetujui pemilik** (2026-12-31).

Aturan di ROADMAP sampai ROADMAP-V5 tetap berlaku, kecuali disebut diganti di sini. Tingkat
penerapan tetap **Ketat**. Acuan di repo `MatryoshX/mtrshx-project-guidelines`: Coding and Git,
Native Desktop 0.1.0, dan UI/UX Design 0.1.0.

Dasar: audit 2026-12-31 (pembacaan kode v4.2.0 dan pemeriksaan `cm.exe` rilis). Aplikasi belum
dijalankan di Windows dalam audit ini, dan kriptografi vault tidak diaudit ulang.

## 1. Keputusan pemilik

| Hal | Keputusan |
|---|---|
| Lokasi vault | Di sebelah `cm.exe`; bila `cm.exe` ada di folder `bin`, di folder induknya |
| Font antarmuka | Atkinson Hyperlegible Next; rahasia dan kode memakai versi Mono |
| Font Jepang | IBM Plex Sans JP |
| Palet | Glacier lembut (mengganti palet Glacier V5) |
| Tata letak | Rata kiri dengan lebar dibatasi; rincian dan form tetap mengambang |
| Daftar entri | Nama, tanggal diperbarui, tombol Copy. Username dan email **tidak** ditampilkan |

## 2. Daftar checkpoint

Ukuran = perkiraan baris efektif (di luar tes, dokumen, dan skrip verifikasi).

| CP | Versi | Isi | Ukuran | Status |
|---|---|---|---|---|
| CP39 | 4.3.0 | Lokasi vault dan jalurnya tampil | 200 | Selesai (2026-12-31) |
| CP40 | 4.3.1 | Runtime C ditanam, pernyataan platform | 80 | Selesai (2027-01-01) |
| CP41 | 4.4.0 | Font, palet, spacing | 250 | Selesai (2027-01-01) |
| CP42 | 4.5.0 | Tata letak rata kiri dan isian ruang kosong | 350 | Selesai (2027-01-02) |
| CP43 | 4.6.0 | Form, dialog, dan keamanan data di jendela | 450 | Menunggu verifikasi |
| CP44 | 4.7.0 | Menu Settings, Backup dan Restore terpisah | 300 | Belum |
| CP45 | 4.8.0 | Aksesibilitas | 350 | Belum |
| CP46 | 4.9.0 | Identitas `cm.exe` | 150 | Belum |
| CP47 | 4.9.0 | Uji di Windows dan peta kepatuhan (dokumen) | 0 | Belum |

## 3. Rincian dan "Selesai bila"

### CP39: lokasi vault

Isi: aturan lokasi baru untuk jendela dan CLI; jalur lengkap tampil di layar awal, buat vault,
dan buka; `README.txt` paket diperbarui; tanggal CHANGELOG 4.2.0 diisi.

Vault yang hanya ada di lokasi lama (folder induk) tidak dipindahkan otomatis. Aplikasi
menampilkan jalurnya dan bertanya: pakai vault itu atau buat baru. Bila kedua lokasi berisi vault,
lokasi baru dipakai dan lokasi lama disebut.

Selesai bila:
- `Downloads\cm.exe` memakai `Downloads\vault`, dan `dist\release\cm.exe` memakai
  `dist\release\vault`.
- `E:\cm.exe` dan `E:\bin\cm.exe` sama-sama memakai `E:\vault`.
- Vault di lokasi lama ditawarkan, dan isinya tidak berubah atau berpindah.
- Jalur yang tampil sama dengan jalur yang dipakai.

Catatan: `package.ps1` menghapus `dist\release`, sehingga vault percobaan di dalamnya ikut
terhapus. Skrip harus berhenti bila menemukan folder `vault` di sana.

### CP40: runtime dan platform

Isi: CRT statis; `package.ps1` menolak `cm.exe` yang masih mengimpor `VCRUNTIME140.dll`; versi
Windows minimum, arsitektur x64, dan kebutuhan OpenGL ditulis di README dan README paket.

Selesai bila: daftar impor `cm.exe` tanpa `VCRUNTIME140.dll`, dan aplikasi terbuka di Windows
Sandbox yang bersih.

Versi Windows minimum ditetapkan dari yang benar-benar bisa diuji, bukan perkiraan.

### CP41: font, palet, spacing

Font: Atkinson Hyperlegible Next, Atkinson Hyperlegible Mono, IBM Plex Sans JP, dan cadangan kecil
dari BIZ UDPGothic untuk 5 simbol kana yang tidak ada di IBM Plex (U+3099, U+309A, U+309F,
U+30A0, U+30FF). Asal, lisensi, dan cara memangkas dicatat di `docs/FONTS.md`. Noto Sans JP
dihapus.

| Peran | Light | Dark |
|---|---|---|
| Latar | `#E6EAF1` | `#131924` |
| Permukaan | `#F2F4F8` | `#1B2331` |
| Teks | `#1C2433` | `#DDE3EE` |
| Teks redup | `#46526A` | `#A2ADC2` |
| Garis | `#C9D1E0` | `#2C374B` |
| Garis kontrol | `#5F6D87` | `#76859F` |
| Aksen | `#2C4FC4` | `#8FABF5` |
| Teks di aksen | `#FFFFFF` | `#0C1530` |
| Bahaya | `#A8201A` | `#FF9A8C` |

Spacing: jarak antarelemen 8 menjadi 6, padding tombol 14x6 menjadi 12x5, tinggi baris 40 menjadi
34. Target klik minimal 24x24.

Selesai bila: tes mencakup semua kana generator dan 2136 kanji; tes kontras lulus (teks 4,5:1,
garis kontrol 3:1); password tampil dengan font Mono; pemilik menyetujui kedua tema di layarnya.

### CP42: tata letak

| Halaman | Isian |
|---|---|
| Entries | Lebar sampai sekitar 960; Nama, tanggal diperbarui, Copy |
| Change password | Kolom kanan: syarat password dan keterangan salinan lama |
| Backup and restore | Dua kolom: Backup dan Restore |
| Install to a drive | Kolom kanan: berkas yang disalin dan yang tidak ikut |

Selesai bila: isi mulai dari kiri di semua halaman; di lebar minimum kolom tambahan turun ke bawah
tanpa terpotong; daftar tidak menampilkan username atau email; Copy di baris mengikuti aturan
pembersihan clipboard yang sama dengan rincian.

### CP43: form, dialog, dan keamanan data

- Konfirmasi discard dan hapus tampil **di atas** isi sebelumnya.
- Padding jendela mengambang sekitar 20.
- Posisi gulir rincian, form, dan dialog kembali ke atas setiap dibuka.
- **Options** hanya membuka opsi generator; hanya **Generate** yang mengubah isian.
- Menutup jendela aplikasi dengan isian belum disimpan akan bertanya dulu.
- Jendela tidak bisa ditutup saat restore, ganti password, atau install berjalan.
- Delete dan Replace vault tampil sebagai tombol bahaya.
- Crash menampilkan pesan tanpa data rahasia.

Selesai bila: tiap butir di atas lolos uji manual, dan kunci otomatis tetap mengunci walau ada
dialog terbuka.

### CP44: Settings, Backup dan Restore

Isi: halaman Settings berisi Lock on minimize (sakelar, tanpa ikon unduhan), tema, dan About yang
tampil penuh. Tombol tema di layar kunci tetap ada. Backup dan Restore menjadi dua bagian berbingkai.

Selesai bila: sidebar tidak lagi memuat Lock on minimize, tema, dan About; lisensi ketiga font
terbaca di About; tidak ada bagian sidebar yang bertumpuk di ukuran jendela minimum.

### CP45: aksesibilitas

Ring fokus hanya setelah Tab atau Shift+Tab (cara lain memakai latar lembut); panah angka minimal
24x24; label terlihat untuk pencarian; panah lipat sidebar selalu terlihat; padanan Ctrl untuk
pintasan; pesan status dibacakan pembaca layar; sidebar menyempit sendiri di jendela sempit; "..."
di tombol dihapus; tanggal memakai waktu lokal.

Selesai bila: semua fungsi bisa dipakai dengan keyboard saja, fokus selalu terlihat, dan Narrator
membacakan hasil operasi.

Perlu keputusan sebelum mulai: waktu lokal mungkin butuh dependensi baru. Tanpa dependensi,
tanggal diberi label "UTC".

### CP46: identitas `cm.exe`

Isi: ikon, info versi, penerbit, dan manifest. Jendela hitam saat klik dua kali diputuskan di sini.

Selesai bila: Properties di Explorer menampilkan nama, versi, dan penerbit yang benar.

Perlu keputusan sebelum mulai: dependensi build baru atau tidak.

### CP47: uji dan peta kepatuhan

Uji: Windows Sandbox, Narrator, keyboard saja, skala 125-200%, high contrast, Remote Desktop atau
VM. `docs/KEPATUHAN.md` mencatat status tiap butir yang relevan beserta bukti.

Selesai bila: tiap MUST dan MUST NOT yang relevan berstatus terpenuhi, atau tercatat sebagai
ketidakpatuhan beserta alasan, risiko, dan kondisi peninjauan ulang.

## 4. Penyimpangan yang diketahui

| Butir | Alasan |
|---|---|
| Data di folder program (Native 8.1) | Disengaja agar portabel di flashdisk |
| Teks tidak dipisah untuk terjemahan (Native 11.7) | Satu bahasa, pemakaian pribadi |
| Preferensi Windows: kurangi animasi, high contrast, ukuran teks (Native 11.3) | Belum didukung; dinilai di CP47 |
| Kunci saat Win+L (Native 12.7) | Belum didukung; kunci otomatis 5 menit tetap ada |
| Butuh OpenGL tanpa cadangan (Native 10.3) | Diuji di CP47 |

## 5. Di luar cakupan

Panel rincian menetap di samping daftar, username atau email di daftar, terjemahan, updater
otomatis, dan platform selain Windows.

## 6. Catatan perubahan

- 2026-12-31: disusun dari audit v4.2.0 dan keputusan pemilik, lalu disetujui.
- 2026-12-31: verifikasi CP39: `check.ps1` semua [OK], A1-A7 sesuai, CI hijau.
- 2027-01-01, CP40 (4.3.1): (1) `crt-static` dipasang di `.cargo/config.toml` untuk target MSVC.
  (2) `package.ps1` membaca tabel impor `cm.exe` sendiri (tanpa `dumpbin`) dan menolak
  `VCRUNTIME*`, `MSVCP*`, `UCRTBASE`, serta `api-ms-win-crt-*`. (3) Minimum yang dinyatakan adalah
  Windows 11 x64, karena hanya itu yang bisa diuji. Tidak ada dependensi baru.
- 2027-01-01, verifikasi CP40: A1-A3 sesuai. Komputer pemilik: Windows 11 Home Single Language 26H2
  (build 26300.10251).
  **Belum terpenuhi:** "aplikasi terbuka di Windows Sandbox yang bersih", karena edisi Home tidak
  menyediakan Sandbox. Risiko: masalah di komputer bersih baru ketahuan saat dipakai di sana.
  Pengganti: tabel impor `cm.exe` diperiksa `package.ps1` di setiap paket. Keputusan: pemilik.
  Ditinjau lagi bila ada komputer atau mesin virtual Windows yang bersih.
- 2027-01-01, verifikasi CP41: lolos, sudah di-commit.
- 2027-01-02, CP42 (4.5.0): (1) "Semua halaman" diterapkan pada empat halaman sidebar; layar saat
  vault terkunci tidak diubah. (2) Copy di baris menyalin rahasia pertama yang ada (password, lalu
  PIN, lalu secret key), sama dengan pintasan `c`. (3) Kolom kedua turun ke bawah bila lebar halaman
  di bawah 600; baris daftar di bawah 360 menaruh tanggal di bawah nama. (4) Tanggal diberi label
  UTC sampai CP45. (5) Pesan status daftar pindah ke bawah, karena di atas daftar ia mendorong
  baris yang baru diklik. Tidak ada dependensi baru. Format vault tidak berubah.
- 2027-01-02, verifikasi CP42: lolos, sudah di-commit.
- 2027-01-02, CP43 (4.6.0): (1) "Isian belum disimpan" = form Add/Edit, Change password, dan buat
  vault; isian Restore dan Install tidak ditanyakan. (2) Jendela juga ditahan selagi vault dibuka
  atau dibuat, bukan hanya restore, ganti password, dan install. (3) "Delete old copies" ikut memakai
  tombol bahaya. (4) **Options** menjadi tombol sendiri di bawah kolom; ikon di samping kolom hanya
  membuat nilai. Pintasan `g` tetap membuat nilai dan membuka opsi. (5) Pesan crash hanya menyebut
  nama berkas sumber dan baris. Build release memakai `panic = "abort"`, jadi clipboard tidak bisa
  dibersihkan saat crash; pesannya mengatakan itu. Tidak ada dependensi baru. Format vault tidak
  berubah.
