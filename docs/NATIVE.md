# GUI native: uji coba toolkit (CP28)

Status: **selesai, `egui` dipilih (2026-12-25).**

Dua prototipe dibuat dengan layar yang sama (buka vault, daftar 100+ entri, rincian mengambang,
pilihan tema, dialog pilih berkas), memakai kode vault `cm` yang asli. Prototipe tidak masuk `main`.

Versi yang diuji: `eframe`/`egui` 0.38.0, `slint` 1.19.1, Rust 1.100.1.

## 1. Hasil ukur

| Hal | `cm` sekarang | `egui` | Slint |
|---|---|---|---|
| Ukuran exe, lintas-build GNU di Linux (byte) | 2741248 | 6815232 | 11730432 |
| Jumlah paket di pohon dependensi Windows | 67 | 193 | 301 |
| Ukuran exe, MSVC di Windows 11 (byte) | 2608640 | 6529024 | 11399168 |
| Waktu build dari nol di Windows 11 (detik) | 170 | 783 | 1222 |

Angka Windows 11 berasal dari komputer pemilik. Paket dihitung dari dependensi normal; angka prototipe sudah mencakup paket milik `cm`.

## 2. Temuan

| Hal | `egui` | Slint |
|---|---|---|
| `forbid(unsafe_code)` | Tetap bisa, satu crate | Bentrok dengan kode hasil Slint. Tampilan harus di crate sendiri (sudah dicoba, berhasil); `cm` tetap `forbid` |
| Lisensi | MIT / Apache 2.0 | GPLv3, berbayar, atau Royalty-free 2.0: wajib `AboutSlint` di About atau lencana di halaman unduh |
| Palet Glacier | Diatur dari kode, berlaku ke widget bawaan | Warna widget bawaan tidak bisa diganti (hanya terang/gelap); perlu widget buatan sendiri |
| Spin box (CP34) | Tidak ada; `DragValue` tanpa panah, perlu dibuat | Ada `SpinBox`, tetapi warnanya mengikuti gaya bawaan |
| Ikon SVG | Perlu `egui_extras` | Bawaan |
| Teks Jepang (TTF) | Tampil di Linux | Tampil di Linux |
| Dialog berkas | `rfd` | `rfd` |

**Font.** WOFF2 sekarang (subset Jepang) 724236 byte. TTF statis satu bobot dengan karakter yang sama
722740 byte; TTF variabel 1212468 byte. Setiap bobot statis tambahan menambah sekitar 720 KB.
Sumber prototipe: Noto Sans JP dari `google/fonts`, berkas variabel SHA-256
`c2f3b4d463500a2ddcd3849cded1fceeb9fd6d1c32e6cbecd568453ba50fc68f`, lisensi OFL 1.1, di-subset
dengan `pyftsubset` lalu dibekukan di `wght=400` dengan `fonttools varLib.instancer`.

**`cargo audit`** (2026-12-25, basis data advisory terbaru saat itu). Tidak ada kerentanan di ketiganya.
Peringatan "tidak lagi dipelihara": di Windows hanya Slint yang membawanya (`chrono`, `pin-utils`).
Sisanya di berkas kunci hanya dipakai di OS lain.

**Salinan rahasia di kolom password.** Keduanya menyimpan riwayat undo berisi ketikan.
Prototipe membuangnya setelah dipakai, tetapi **tidak menimpanya dengan nol**. `String` egui
dapat di-`zeroize`; `SharedString` Slint tidak bisa. Untuk CP30: egui memberi kendali lebih, namun
tidak ada yang menjamin memori bersih.

## 3. Verifikasi di Windows 11 (2026-12-25)

`measure.ps1` berhasil untuk ketiganya. Pemilik mencoba kedua prototipe pada skala layar 100%:
V1-V8 sesuai (password salah dan benar, huruf Jepang dan ikon, gulir, jendela rincian, tema,
dialog berkas, keyboard, Narrator).

Belum diuji: skala layar selain 100%, mesin virtual atau Remote Desktop (OpenGL terbatas).

## 4. Keputusan

**Toolkit: `egui`** (dipilih pemilik, 2026-12-25). Ia juga lebih disukai tampilannya (V9).
Dibanding Slint: exe lebih kecil, paket lebih sedikit, lisensi tanpa syarat tambahan,
`forbid(unsafe_code)` tanpa crate terpisah, dan palet Glacier langsung berlaku.

Dependensi yang disetujui untuk CP30: `eframe`, `egui`, `egui_extras` (SVG), `rfd`.
(`zeroize` sudah dipakai `cm`.)

Harga yang diterima: exe naik dari 2,6 MB menjadi sekitar 6,5 MB sebelum fitur GUI ditulis.

## 5. Catatan untuk checkpoint berikutnya

- Membuka vault memakan sekitar 1 detik: kerjakan di thread terpisah agar jendela tidak membeku.
- Kolom password: `zeroize` isinya dan buang riwayat undo setelah dipakai.
- Tampilan bercampur dengan kode Rust: pisahkan per layar, logika tetap di luar modul GUI.
- Spin box (CP34) dibuat sendiri.
- Font: TTF statis, sekitar 720 KB per bobot.
