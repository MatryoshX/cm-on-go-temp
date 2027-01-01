# Font yang ter-embed

Semua ikut di dalam `cm.exe`, tanpa unduhan. Lisensi SIL OFL 1.1 (`src/gui/assets/OFL.txt`, terbaca di **About**).

| Berkas di `src/gui/assets/` | Dipakai untuk |
|---|---|
| `AtkinsonHyperlegibleNext-Regular.ttf` | antarmuka |
| `AtkinsonHyperlegibleMono-Regular.ttf` | rahasia dan kode |
| `IBMPlexSansJP-Regular.ttf` | kana, tanda baca Jepang, 2136 kanji joyo |
| `BIZUDPGothic-Kana.ttf` | U+3099, U+309A, U+309F, U+30A0, U+30FF |

Subset IBM Plex diberi nama internal **CM Sans JP**, karena "Plex" adalah nama cadangan (OFL) yang
tidak boleh dipakai versi yang diubah.

## Asal dan membuat ulang

Sumber: repositori `google/fonts`, folder `ofl/`. Atkinson dipangkas dari font variabel pada bobot 400;
semua tanpa hinting dan tanpa fitur OpenType. Skrip di bawah dijalankan dari folder proyek
(`pip install fonttools`). Daftar karakter Jepang dibaca dari subset yang sudah ada.

```python
import urllib.request,hashlib,io
from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
B="https://raw.githubusercontent.com/google/fonts/main/ofl/"
A="src/gui/assets/"
keep=set(TTFont(A+"IBMPlexSansJP-Regular.ttf").getBestCmap())
extra={0x3099,0x309A,0x309F,0x30A0,0x30FF}
lic={}
for out,path,cps,var in [
 ("AtkinsonHyperlegibleNext-Regular","atkinsonhyperlegiblenext/AtkinsonHyperlegibleNext%5Bwght%5D.ttf",None,True),
 ("AtkinsonHyperlegibleMono-Regular","atkinsonhyperlegiblemono/AtkinsonHyperlegibleMono%5Bwght%5D.ttf",None,True),
 ("IBMPlexSansJP-Regular","ibmplexsansjp/IBMPlexSansJP-Regular.ttf",keep,False),
 ("BIZUDPGothic-Kana","bizudpgothic/BIZUDPGothic-Regular.ttf",extra,False)]:
    raw=urllib.request.urlopen(B+path).read()
    f=TTFont(io.BytesIO(raw))
    o=subset.Options(); o.layout_features=[]; o.hinting=False
    s=subset.Subsetter(o); s.populate(unicodes=cps or set(f.getBestCmap())); s.subset(f)
    if var: instantiateVariableFont(f,{"wght":400},inplace=True)
    f.save(A+out+".ttf")
    lic[out]=urllib.request.urlopen(B+path.split('/')[0]+"/OFL.txt").read().decode()
    print(out,hashlib.sha256(raw).hexdigest()[:16],len(open(A+out+".ttf",'rb').read()))
body=lic["IBMPlexSansJP-Regular"]; body=body[body.index("This Font Software is licensed"):]
head="".join(l+"\n" for t in lic.values() for l in t.splitlines() if l.startswith("Copyright") and "Holder" not in l)
open(A+"OFL.txt","w").write(head+"\n"+body)
print(head)

p=A+"IBMPlexSansJP-Regular.ttf"; f=TTFont(p)
for r in f["name"].names:
    v={1:"CM Sans JP",3:"CM Sans JP subset",4:"CM Sans JP Regular",6:"CMSansJP-Regular",16:"CM Sans JP"}.get(r.nameID)
    if v: r.string=v
f.save(p)
```

Daftar joyo berasal dari KANJIDIC2 (paket PyPI `jamdict-data` 1.5; kelas 1 sampai 6 dan 8 = 2136
kanji). Tes `the_embedded_fonts_cover_kana_and_every_joyo_kanji` memastikan semuanya punya glyph.
