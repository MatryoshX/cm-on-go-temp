# Keamanan: model ancaman dan perbandingan (CP25)

Keadaan yang dinilai: `cm` 3.5.0 (commit `4859079`), 2026-12-21. Dasarnya pembacaan kode oleh
asisten AI, **bukan audit keamanan** dan bukan uji penetrasi. Dokumen ini menggantikan ringkasan
di `ROADMAP.md` bagian 4; aturan keamanan di bagian 5 tetap berlaku.

Tidak ada aplikasi yang bisa dijamin aman dari segala serangan, termasuk yang dibantu AI. AI
terutama membuat penipuan dan pencarian celah lebih murah. Ia tidak membuat tebakan terhadap
password acak yang panjang menjadi mungkin.

## 1. Yang dijaga

- Isi vault: password, PIN, kunci rahasia, email, catatan.
- Master password.
- Program `cm.exe` sendiri (program yang diganti orang bisa mencuri semuanya).

## 2. Ancaman

| # | Ancaman | Yang sudah ada | Sisa risiko |
|---|---|---|---|
| A1 | Berkas vault atau cadangan `.cmb` dicuri, lalu master password ditebak di komputer penyerang | Argon2id 64 MiB, iterasi diukur sekitar 1 detik; XChaCha20-Poly1305; perubahan berkas terdeteksi | **Bergantung pada master password.** Lihat bagian 3 |
| A2 | Malware atau keylogger di komputer yang dipakai | Clipboard dibersihkan, rahasia tersembunyi, sebagian rahasia ditimpa nol di memori | **Tidak dilindungi** |
| A3 | Situs web mencoba menghubungi server lokal | Hanya `127.0.0.1`, pemeriksaan Host dan Origin, token acak 256 bit, CSP ketat | Kecil |
| A4 | Ekstensi browser membaca halaman aplikasi | `--clean-profile` (pilihan, bukan bawaan) | **Nyata pada pemakaian bawaan** |
| A5 | Pustaka atau alat build disusupi | `Cargo.lock`, `--locked`, toolchain dikunci, `cargo audit` mingguan, token CI hanya-baca | Sedang |
| A6 | `cm.exe` di flashdisk diganti saat flashdisk dipinjam atau ditinggal | SHA-256 di catatan rilis (atau dicetak `build.ps1`) untuk dicatat terpisah; rilis punya attestation (`docs/RILIS.md`) | Harus diperiksa manual; `cm.exe` tidak bertanda tangan |
| A7 | Orang memakai komputer yang vault-nya masih terbuka | Kunci otomatis 5 menit, kunci saat jendela ditutup | Selama 5 menit itu terbuka |
| A8 | Flashdisk rusak atau hilang | Tulis atomik, `.bak`, backup | Data hilang bila tidak ada salinan di tempat lain |

## 3. A1: menebak master password

Jeda setelah password salah **tidak** berlaku di sini: penyerang menyalin berkasnya dan memakai
programnya sendiri.

Waktu rata-rata menemukan password, dengan **asumsi** (bukan hasil ukur) kecepatan total
penyerang terhadap Argon2id 64 MiB:

| Master password (dipilih acak) | 1.000 tebakan/detik | 1.000.000 tebakan/detik |
|---|---|---|
| 12 huruf kecil | sekitar 1,5 juta tahun | sekitar 1.500 tahun |
| 4 kata dari daftar 7.776 kata | sekitar 58.000 tahun | sekitar 58 tahun |
| 5 kata | sekitar 450 juta tahun | sekitar 450.000 tahun |
| 6 kata | sekitar 3.500 miliar tahun | sekitar 3,5 miliar tahun |

Tabel ini **hanya berlaku bila dipilih acak** (dadu atau generator). Kalimat karangan sendiri,
nama, tanggal, atau password yang pernah dipakai di tempat lain jauh lebih lemah. `cm` hanya
mensyaratkan minimal 12 karakter, jadi `aaaaaaaaaaaa` diterima.

## 4. Temuan dari pembacaan kode

| # | Temuan | Dampak |
|---|---|---|
| T1 | Parameter Argon2id diukur sekali saat vault dibuat; `passwd` memakai parameter lama | Vault tidak pernah menguat walau komputer makin cepat |
| T2 | Master password hanya dicek panjangnya | Password lemah lolos (A1) |
| T3 | Jendela bawaan memakai profil browser harian, termasuk ekstensinya | A4 |
| T4 | Kolom rahasia berjenis teks biasa yang disamarkan dengan CSS (agar browser tidak menawarkan menyimpan) | Ekstensi dan alat aksesibilitas bisa membaca isinya |
| T5 | Kolom Notes tidak memakai `spellcheck="false"` | Bila pemeriksa ejaan daring browser aktif, teks catatan bisa terkirim keluar. Belum diuji di Brave atau Edge |
| T6 | Token sesi ada di alamat `--app=`, jadi terlihat di baris perintah proses browser | Program lain milik pengguna yang sama bisa memakainya selama vault terbuka. Setara A2 |
| T7 | `.vN` dan `before-restore-*` tidak diperbarui oleh `passwd` | Salinan itu tetap terbuka dengan password lama |
| T8 | Penimpaan nol hanya sebagian: halaman web, salinan saat serialisasi, dan berkas swap Windows di luar jangkauan | Sisa rahasia bisa ada di memori atau disk komputer |
| T9 | Vault lama yang dikembalikan ke flashdisk tidak terdeteksi (tanpa anti-rollback) | Entri baru hilang tanpa peringatan |
| T10 | Aplikasi tidak bereaksi saat layar Windows dikunci | Hanya batas waktu diam yang berlaku |
| T11 | GitHub Actions dipatok ke tag (`@v6`, `@v2`), bukan hash commit; tanpa Dependabot | Tag yang dipindahkan penyusup ikut terpakai (A5) |

## 5. Perbandingan dengan 1Password dan Bitwarden

Angka diambil dari sumber resmi masing-masing pada 2026-12-21 dan bisa berubah.

| Hal | `cm` 3.5.0 | 1Password | Bitwarden |
|---|---|---|---|
| Penurunan kunci | Argon2id 64 MiB, iterasi hasil ukur (sekitar 10), 1 jalur | PBKDF2-SHA256 650.000 iterasi | Akun lama: PBKDF2-SHA256 600.000. Akun sejak November 2026: Argon2id 32 MiB, 6 iterasi |
| Rahasia kedua | Tidak ada | Secret Key 128 bit dari perangkat | Tidak ada untuk penurunan kunci |
| Penyimpanan | Berkas lokal | Server (terenkripsi) | Server (terenkripsi), bisa dipasang sendiri |
| Login dua langkah | Tidak relevan (tanpa server) | Ada | Ada |
| Isi otomatis (penangkal phishing) | **Tidak ada** | Ada | Ada |
| Sinkron dan pemulihan akun | Tidak ada | Ada | Ada |
| Audit pihak luar | **Tidak ada** | Ada | Ada |

Sumber:
- 1Password Security Design White Paper: <https://agilebits.github.io/security-design/1Password_Security_Design.pdf>
- Bitwarden Security Whitepaper: <https://bitwarden.com/help/bitwarden-security-white-paper/>
- Bitwarden, algoritma KDF: <https://bitwarden.com/help/kdf-algorithms/>
- OWASP (minimum Argon2id 19 MiB, 2 iterasi): <https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html>

Kesimpulan: **`cm` tidak setara dengan keduanya.** Parameter Argon2id-nya kuat (jauh di atas
minimum OWASP), dan tanpa server berarti tidak ada kebocoran server. Yang tidak dimiliki: rahasia
kedua, isi otomatis yang mengenali alamat situs, dan pemeriksaan oleh ahli. Karena tanpa isi
otomatis, kamu sendiri yang harus memeriksa alamat situs sebelum menempel password.

Pembaruan CP37 (4.1.0): lihat bagian 8. Sejak 4.0.0 tidak ada lagi browser atau server lokal.

## 6. Kandidat perbaikan

Ukuran adalah perkiraan baris efektif.

| Kode | Perbaikan | Menjawab | Ukuran | Saran |
|---|---|---|---|---|
| K1 | `passwd` mengukur ulang Argon2id | T1 | 60 | Selesai di CP26 |
| K2 | Jendela profil bersih menjadi bawaan, dan folder profil tidak tertinggal | T3, A4 | 90 | Selesai di CP26 |
| K3 | `spellcheck="false"` pada kolom isian | T5 | 15 | Selesai di CP26 |
| K4 | Actions dipatok ke hash commit, ditambah Dependabot | T11 | 30 | Selesai di CP26 |
| K5 | Penilaian master password: tolak pola lemah, tawarkan frasa kata acak | T2, A1 | 250 + daftar kata | Selesai di CP27 |
| K6 | Setelah ganti password, tampilkan salinan lama dan tawarkan menghapusnya | T7 | 90 | Selesai di CP27 |
| K7 | Berkas kunci terpisah (mirip Secret Key) | A1 | 500+, format v5 | Tunda |
| K8 | Kunci saat Windows dikunci | T10 | butuh `unsafe` atau dependensi | Tunda |

Tentang K7: ia berguna hanya bila berkas kuncinya **tidak** disimpan di flashdisk yang sama,
sehingga harus ada di tiap komputer yang dipakai. Itu bertentangan dengan tujuan portabel, dan
berkas yang hilang berarti vault tidak bisa dibuka. Lima atau enam kata acak memberi perlindungan
besar tanpa risiko itu.

Usulan pengelompokan: **CP26** = K1, K2, K3, K4 (sekitar 200); **CP27** = K5, K6 (sekitar 340).

Audit pihak luar tidak masuk daftar karena bukan pekerjaan kode. Sampai ada, anggap `cm` sebagai
proyek pribadi yang belum diperiksa ahli.

Pembaruan CP26 (3.6.0): T1, T3, T5, dan T11 ditangani oleh K1 sampai K4. Penilaian A4 di atas
menggambarkan 3.5.0; sejak 3.6.0 jendela memakai profil bersih secara bawaan (kecuali Brave dan
Edge tidak ada). T5 belum diuji di Brave dan Edge sungguhan.

Pembaruan CP27 (3.7.0): K5 menangani T2 sebagian, karena aturan hanya menolak pola yang jelas;
nama atau kalimat terkenal masih bisa lolos, jadi frasa acak tetap cara yang disarankan. K6
menangani T7 untuk salinan di samping vault; salinan di tempat lain dan cadangan `.cmb` tidak.

## 7. Yang bisa kamu lakukan sekarang, tanpa menunggu CP

1. Pakai 5 atau 6 kata acak sebagai master password, yang tidak dipakai di tempat lain.
2. Dengan 3.6.0 ke atas profil bersih sudah bawaan; pada 3.5.0, jalankan `.\cm.exe ui --clean-profile`.
3. Catat SHA-256 `cm.exe` di luar flashdisk, dan periksa bila flashdisk pernah lepas dari tanganmu.
4. Aktifkan 2FA di akun GitHub dan di akun penting yang passwordnya ada di vault.

## 8. Keadaan 4.1.0 (aplikasi native)

Bagian 2 sampai 5 di atas menilai 3.5.0 yang berbasis browser dan disimpan sebagai catatan. Dasar
bagian ini tetap pembacaan kode oleh asisten AI, bukan audit.

| Ancaman | Yang ada sekarang | Sisa risiko |
|---|---|---|
| A1 berkas vault dicuri | Argon2id dan XChaCha20-Poly1305; aturan master password | Bergantung pada master password (bagian 3) |
| A2 malware atau keylogger | Clipboard dibersihkan; rahasia tersembunyi; sebagian ditimpa nol | **Tidak dilindungi** |
| A3, A4 server lokal dan ekstensi browser | Sudah tidak ada: tidak ada port atau browser | - |
| A5 rantai pasok | `Cargo.lock`, toolchain dikunci, `cargo audit`, Actions dipatok ke hash | Sedang; pustaka GUI menambah banyak paket |
| A6 `cm.exe` diganti | SHA-256 dari rilis atau `build.ps1`; attestation | Diperiksa manual; tanpa tanda tangan |
| A7 komputer ditinggal terbuka | Kunci otomatis; pilihan kunci saat diminimalkan | Layar Windows dikunci tidak terdeteksi (T10) |
| A8 flashdisk rusak atau hilang | Tulis atomik, `.bak`, backup | Perlu salinan di tempat lain |
| A9 tangkapan layar atau berbagi layar | Jendela dikecualikan lewat fitur Windows | Tidak menahan kamera, malware, atau jendela pilih berkas |

Batas yang diketahui:

- Penimpaan nol tidak lengkap: egui menyimpan salinan teks yang diketik, ditempel, atau digambar, dan
  riwayat undo yang dilepas tidak ditimpa nol. Windows dapat menulis memori ke berkas swap.
- Dengan "Lock on minimize", password yang sudah disalin tetap di clipboard sampai waktunya habis.
- `vault.cmv.settings` tidak terenkripsi atau disahkan: orang yang bisa menulis ke flashdisk bisa
  mematikan "Lock on minimize".
- Pemblokiran tangkapan layar adalah permintaan ke Windows, bukan jaminan.
