# Font yang ter-embed

Jendela aplikasi memakai satu font, Noto Sans JP (`src/gui/assets/NotoSansJP-Regular.ttf`, bobot 400,
tanpa hinting): Latin, kana, tanda baca Jepang, dan 2136 kanji jōyō. Font ikut di dalam `cm.exe`,
tanpa unduhan. Lisensinya SIL Open Font License 1.1 (`src/gui/assets/OFL.txt`), dan bisa dibaca di
halaman **About**. Font halaman web (woff2) dihapus di CP36.

## Asal dan membuat ulang

Diturunkan dari font variabel Noto Sans JP versi 2.004 (`ofl/notosansjp/NotoSansJP[wght].ttf` di
repositori `google/fonts`, SHA-256 diawali `c2f3b4d463500a2d`). Kumpulan karakternya dipertahankan
dengan membacanya dari berkas yang sudah ada:

```bash
pip install fonttools
curl -LO 'https://raw.githubusercontent.com/google/fonts/main/ofl/notosansjp/NotoSansJP%5Bwght%5D.ttf'
```

```python
from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

target = "src/gui/assets/NotoSansJP-Regular.ttf"
codepoints = set(TTFont(target).getBestCmap())
font = TTFont("NotoSansJP[wght].ttf")
options = subset.Options()
options.layout_features = []
options.hinting = False
subsetter = subset.Subsetter(options)
subsetter.populate(unicodes=codepoints)
subsetter.subset(font)
instantiateVariableFont(font, {"wght": 400}).save(target)
```

Daftar jōyō berasal dari KANJIDIC2 (paket PyPI `jamdict-data` 1.5; kelas 1 sampai 6 dan 8 =
1026 + 1110 = 2136 kanji). Ia diperiksa tes `kanji_list_is_the_2136_distinct_joyo_kanji`
(jumlah, tanpa duplikat, rentang U+4E00 sampai U+9FFF, 熊 鬱 亜 ada, 匁 tidak).

Tes `the_embedded_font_covers_kana_and_every_joyo_kanji` memastikan semuanya punya glyph.
