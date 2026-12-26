# Font yang ter-embed

Halaman `cm` memakai dua font keluarga Noto, ter-embed di `cm.exe` (tanpa unduhan dan tanpa
koneksi keluar). Lisensi keduanya SIL Open Font License 1.1; teks lisensi ikut dilayani program di
`/fonts/OFL.txt` dan ditautkan di sidebar ("Font licenses").

| Font | Dipakai untuk | Isi yang ter-embed |
|---|---|---|
| Noto Sans JP | teks halaman | Latin, Latin-ext, kana, tanda baca Jepang, dan 2136 kanji jōyō (CP12) |
| Noto Sans Mono | password dan hasil generator | Latin |

Sejak CP12 kanji jōyō (2136 huruf, daftar resmi 2010) ikut ter-embed sebagai satu berkas font
variabel (bobot 100 sampai 900) berukuran 561 KB, supaya kanji tampil seragam dengan kana di sekitarnya
dan password kanji dari generator terbaca jelas. Kanji di luar daftar itu tetap ditampilkan oleh font
sistem (Yu Gothic UI atau Meiryo UI di Windows). Seluruh irisan kanji Noto Sans JP berukuran sekitar
5,4 MB, jadi hanya jōyō yang diambil. Pengukuran di awal CP12: irisan Fontsource yang sudah dipotong
per rentang Unicode memberi 810 KB untuk bobot penuh; memotong langsung dari berkas variabel utuh
memberi 561 KB dalam satu berkas, sehingga itu yang dipakai.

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
| `jp-kanji.woff2` | 2136 kanji jōyō, dipotong dari berkas font variabel utuh Noto Sans JP versi 2.004 (`ofl/notosansjp/NotoSansJP[wght].ttf` di repositori `google/fonts`, SHA-256 diawali `c2f3b4d463500a2d`), bukan dari irisan Fontsource |

`unicode-range` di `style.css` menentukan berkas mana yang dimuat browser untuk tiap karakter.

## Membuat ulang

```bash
npm pack @fontsource-variable/noto-sans-jp@5.3.2 @fontsource-variable/noto-sans-mono@5.3.1
pip install fonttools brotli
pyftsubset noto-sans-jp-115-wght-normal.woff2 --unicodes=U+3080 --flavor=woff2 \
  --layout-features= --output-file=jp-kana-mu.woff2     # contoh; irisan lain serupa
```

Font kanji (CP12). `joyo-unicodes.txt` berisi 2136 titik kode `U+XXXX` dipisah koma, diturunkan dari
`src/generator/joyo_kanji.txt` (satu karakter per titik kode):

```bash
python3 -c "print(','.join('U+%04X' % ord(c) for c in open('src/generator/joyo_kanji.txt', encoding='utf-8').read()))" > joyo-unicodes.txt
curl -LO 'https://raw.githubusercontent.com/google/fonts/main/ofl/notosansjp/NotoSansJP%5Bwght%5D.ttf'
pyftsubset 'NotoSansJP[wght].ttf' --unicodes-file=joyo-unicodes.txt --flavor=woff2 \
  --layout-features= --no-hinting --desubroutinize --output-file=jp-kanji.woff2
```

Font jendela native (CP30), `src/gui/assets/NotoSansJP-Regular.ttf`, berasal dari berkas variabel yang
sama (SHA-256 diawali `c2f3b4d463500a2d`, OFL 1.1): karakter yang sama dengan semua irisan `jp-*.woff2`,
bobot 400, tanpa hinting. Simpan sebagai `gui-font.py` di folder proyek dan jalankan di sebelah unduhan di atas:

```python
import glob
from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

codepoints = set()
for name in glob.glob("src/web/assets/fonts/jp-*.woff2"):
    codepoints |= set(TTFont(name).getBestCmap())
font = TTFont("NotoSansJP[wght].ttf")
options = subset.Options()
options.layout_features = []
options.hinting = False
subsetter = subset.Subsetter(options)
subsetter.populate(unicodes=codepoints)
subsetter.subset(font)
instantiateVariableFont(font, {"wght": 400}).save("src/gui/assets/NotoSansJP-Regular.ttf")
```

Daftar jōyō berasal dari KANJIDIC2 (paket PyPI `jamdict-data` 1.5; kelas 1 sampai 6 dan 8 =
1026 + 1110 = 2136 kanji). Ia diperiksa tes `kanji_list_is_the_2136_distinct_joyo_kanji`
(jumlah, tanpa duplikat, rentang U+4E00 sampai U+9FFF, 熊 鬱 亜 ada, 匁 tidak).

Rentang di `unicode-range` mengikuti `wght.css` dari paket yang sama. Tes `web::tests` memastikan
setiap berkas yang diminta CSS ada di dalam program dan berformat woff2.
