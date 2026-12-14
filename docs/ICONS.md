# Ikon layanan yang ter-embed

Ikon layanan di halaman `cm` (baris grup, judul rincian entri) ikut di dalam `cm.exe` sebagai satu
berkas, `src/web/assets/icons.json`, dilayani program di `/icons.json`. Tidak ada ikon yang diambil
dari internet. Halaman menggambarnya lewat DOM (elemen SVG, tanpa `innerHTML`) dengan warna teks
aksen, jadi ikut berganti bersama tema terang/gelap.

## Asal dan lisensi

Ikon berasal dari paket npm `simple-icons` 16.38.1 (terbit 22 November 2026, lebih dari dua minggu
sebelum diambil), lisensi CC0 1.0. Lisensi CC0 berlaku untuk berkas gambarnya; **merek dagang tetap
milik pemiliknya masing-masing** dan ikon dipakai hanya untuk mengenali layanan milik pemakai di
daftarnya sendiri. Simple Icons tidak memuat semua merek (misalnya Microsoft, Amazon, LinkedIn,
Slack, dan Adobe tidak ada di versi ini); layanan itu memakai kotak huruf.

Isi berkas: satu objek JSON `{"nama": "data path SVG"}`. Setiap ikon Simple Icons adalah satu
`<path>` pada kanvas 24 x 24, jadi hanya atribut `d` yang disimpan. Ada 90 ikon, sekitar 75 KB:

1password, airbnb, amd, anthropic, apple, atlassian, bilibili, binance, bitbucket, bitwarden, bluesky, cloudflare, coinbase, coursera, digitalocean, discord, docker, dropbox, duolingo, ebay, epicgames, evernote, facebook, figma, firefox, github, githubactions, gitlab, gmail, google, googledrive, icloud, imgur, instagram, intel, kakaotalk, kofi, lastpass, line, linktree, mastercard, mastodon, medium, mozilla, naver, netflix, netlify, notion, npm, nvidia, patreon, paypal, pinterest, playstation, proton, protonmail, pypi, rakuten, reddit, revolut, samsung, shopify, signal, snapchat, sony, spotify, stackoverflow, steam, stripe, substack, telegram, tesla, threads, tiktok, tinder, trello, tumblr, twitch, uber, udemy, vercel, vimeo, visa, wechat, whatsapp, wise, wordpress, x, youtube, zoom.

## Cara halaman mencocokkan

Nama layanan diubah menjadi huruf kecil tanpa spasi dan tanda baca, lalu dicari di berkas itu:
`GitHub`, `git hub`, dan `GITHUB` semuanya menjadi `github`; `Google Drive` menjadi `googledrive`.
Hanya nama yang ada di berkas yang cocok. Tanpa kecocokan, halaman menampilkan kotak berisi huruf
pertama nama layanan (atau nama entri bila entri tidak punya layanan).

Tes `web::tests` memastikan berkas itu JSON yang sah, nama kuncinya hanya huruf kecil dan angka,
dan isi tiap path hanya karakter data path SVG (jadi tidak bisa memuat markup).

## Membuat ulang atau menambah ikon

```bash
npm pack simple-icons@16.38.1
tar xzf simple-icons-16.38.1.tgz        # ikon ada di package/icons/<nama>.svg
python3 - <<'PY'
import re, json
daftar = "google github gitlab".split()    # ganti dengan nama yang diinginkan
hasil = {}
for nama in daftar:
    svg = open(f"package/icons/{nama}.svg", encoding="utf-8").read()
    hasil[nama] = re.search(r'<path d="([^"]+)"', svg).group(1)
open("icons.json", "w").write(json.dumps(hasil, separators=(",", ":"), sort_keys=True))
PY
```

Daftar lengkap yang dipakai ada di berkas `icons.json` sendiri. Setelah mengganti berkas itu,
jalankan `cargo test`; ukuran berkas dibatasi 120 KB oleh tes.

## Ikon aplikasi

`src/web/assets/favicon.svg` (dilayani di `/favicon.svg`) adalah ikon halaman: gembok putih di
kotak hijau-teal (`#0f766e`, warna aksen tema terang). Gambarnya dibuat sendiri untuk proyek ini
(bukan dari Simple Icons, tidak memakai merek siapa pun) dan berlisensi sama dengan kodenya (MIT).
Dipakai sebagai ikon jendela dan taskbar (`<link rel="icon">`) dan sebagai logo kecil di layar
buka vault dan sidebar.

Berkasnya 413 byte, lima elemen SVG, tanpa skrip, gaya, atau tautan (diuji oleh
`the_page_is_named_and_links_to_an_icon_that_is_plain_svg`). Warnanya tetap dan tidak mengikuti
tema, supaya terbaca di taskbar terang maupun gelap. Cara membuat ulang: ubah berkas itu langsung
di editor teks. Browser hanya mau memuatnya karena CSP punya `img-src 'self'`
(`docs/ROADMAP-V3.md`, bagian 9).

## Ikon antarmuka (CP15)

Tombol di sidebar dan tombol berikon di halaman memakai sepuluh ikon garis 24 x 24 yang ditulis
sendiri untuk proyek ini (bukan dari Simple Icons atau paket lain, tanpa merek) dan berlisensi sama
dengan kodenya (MIT). Datanya ada di tabel `UI_ICONS` di `src/web/assets/app.js`: satu string data
path SVG per ikon (`entries`, `dice`, `key`, `backup`, `drive`, `power`, `plus`, `back`, `chevron`, dan `sliders`,
yang ditambahkan di CP16 untuk tombol penyetel generator di form entri).
Tombol menyebut ikonnya lewat atribut `data-icon`; halaman membuat elemen SVG dengan DOM
(`icon()` di `app.js`), tanpa `innerHTML`, digambar dengan garis berwarna teks tombol sehingga ikut
tema terang/gelap. Cara membuat ulang: ubah string path di tabel itu; tidak ada alat lain.

Aturan yang dijaga tes `every_icon_exists_and_every_button_with_one_has_a_tooltip_and_a_name`:
tiap `data-icon` punya ikon di tabel, tiap tombol berikon punya `title` (tooltip), dan yang tidak
punya label tertulis punya `aria-label`. CP18 melengkapi dan memindahkan set ikon ini
(`docs/ROADMAP-V3.md`).
