# Font yang ter-embed

Halaman `cm` memakai dua font keluarga Noto, ter-embed di `cm.exe` (tanpa unduhan dan tanpa
koneksi keluar). Lisensi keduanya SIL Open Font License 1.1; teks lisensi ikut dilayani program di
`/fonts/OFL.txt` dan ditautkan di sidebar ("Font licenses").

| Font | Dipakai untuk | Isi yang ter-embed |
|---|---|---|
| Noto Sans JP | teks halaman | Latin, Latin-ext, kana, tanda baca Jepang |
| Noto Sans Mono | password dan hasil generator | Latin |

Kanji tidak ter-embed: huruf kanji ditampilkan oleh font sistem (Yu Gothic UI atau Meiryo UI di
Windows), jadi tampil benar tetapi bentuk hurufnya berbeda dari kana di sekitarnya. Seluruh irisan
kanji Noto Sans JP berukuran sekitar 5,4 MB; keputusan untuk memasukkan sebagian (misalnya kanji
jōyō, CP12) dibuat dengan angka ukuran di CP itu.

## Asal berkas

Berkas di `src/web/assets/fonts/` berasal dari paket npm `@fontsource-variable/noto-sans-jp` 5.3.2
dan `@fontsource-variable/noto-sans-mono` 5.3.1 (font variabel, bobot 100 sampai 900), diambil dari
irisan woff2 yang sudah dipotong per rentang Unicode:

| Berkas | Irisan sumber |
|---|---|
| `jp-latin.woff2`, `jp-latin-ext.woff2` | `latin`, `latin-ext` |
| `jp-kana-a.woff2`, `jp-kana-b.woff2` | irisan 119 dan 54 (hampir semua kana) |
| `jp-punctuation.woff2` | irisan 117 (hanya rentang tanda baca yang dipakai CSS) |
| `jp-kana-mu`, `-wi`, `-mo`, `-ka`, `-ke` | kana yang jarang (む, ゐ ヱ, モ, ヵ, ヶ) yang terletak di irisan 115, 61, 116, 79, 106; masing-masing dipotong dengan `pyftsubset --unicodes=... --layout-features=` |
| `mono-latin.woff2` | Noto Sans Mono, irisan `latin` |

`unicode-range` di `style.css` menentukan berkas mana yang dimuat browser untuk tiap karakter.

## Membuat ulang

```bash
npm pack @fontsource-variable/noto-sans-jp@5.3.2 @fontsource-variable/noto-sans-mono@5.3.1
pip install fonttools brotli
pyftsubset noto-sans-jp-115-wght-normal.woff2 --unicodes=U+3080 --flavor=woff2 \
  --layout-features= --output-file=jp-kana-mu.woff2     # contoh; irisan lain serupa
```

Rentang di `unicode-range` mengikuti `wght.css` dari paket yang sama. Tes `web::tests` memastikan
setiap berkas yang diminta CSS ada di dalam program dan berformat woff2.
