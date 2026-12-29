# Ikon layanan yang ter-embed

Ikon layanan (daftar entri, rincian, dan pemilih ikon) ikut di dalam `cm.exe` sebagai satu berkas,
`src/gui/assets/icons.json`. Tidak ada ikon yang diambil dari internet. Jendela menggambarnya sebagai
SVG dengan warna teks, jadi ikut berganti bersama tema terang/gelap.

## Asal dan lisensi

Ikon berasal dari paket npm `simple-icons` 16.38.1 (terbit 22 November 2026, lebih dari dua minggu
sebelum diambil), lisensi CC0 1.0. Lisensi CC0 berlaku untuk berkas gambarnya; **merek dagang tetap
milik pemiliknya masing-masing** dan ikon dipakai hanya untuk mengenali layanan milik pemakai di
daftarnya sendiri. Simple Icons tidak memuat semua merek (misalnya Microsoft, Amazon, LinkedIn, Slack, Adobe, OpenAI,
Skype, Windows, Xbox, dan Nintendo tidak ada di versi ini); layanan itu memakai kotak huruf.

Isi berkas: satu objek JSON `{"nama": "data path SVG"}`. Setiap ikon Simple Icons adalah satu
`<path>` pada kanvas 24 x 24, jadi hanya atribut `d` yang disimpan. Ada 290 ikon, sekitar 246 KB.
CP18 menambah 200 (sekitar 174 KB) ke 90 dari CP11. Yang ditambah dipilih dari layanan yang lazim
punya akun pribadi (surel, belanja, bank dan dompet digital, permainan, hiburan, pengiriman,
penyimpanan awan, produktivitas, VPN, pekerjaan, dan sebagainya); kerangka kerja dan bahasa
pemrograman tidak dimasukkan, karena bukan layanan yang punya kata sandi.

1password, airbnb, airtable, alibabacloud, aliexpress, alipay, amd, americanexpress, android, anthropic, apple, applemusic, appstore, archlinux, asana, atlassian, audible, auth0, bandcamp, battledotnet, behance, bilibili, binance, bitbucket, bitly, bitwarden, blibli, blogger, bluesky, box, brave, brevo, bukalapak, carrd, cashapp, clickup, cloudflare, codeberg, codecademy, coinbase, coinmarketcap, confluence, coursera, crunchyroll, dailymotion, dashlane, debian, deezer, deliveroo, devdotto, deviantart, dhl, digitalocean, discord, discover, docker, doordash, dribbble, dropbox, duckduckgo, duolingo, ea, ebay, element, enpass, epicgames, etsy, evernote, expedia, expressvpn, facebook, fedex, fedora, figma, firebase, firefox, firefoxbrowser, fitbit, fiverr, flickr, foodpanda, framer, freelancer, garmin, ghost, gitbook, gitea, github, githubactions, gitlab, glassdoor, gmail, godaddy, gojek, goodreads, google, googleads, googleanalytics, googlecalendar, googlechat, googlechrome, googlecloud, googledocs, googledrive, googlehome, googlemaps, googlemeet, googlenews, googlepay, googlephotos, googleplay, googlescholar, googlesheets, googleslides, googletranslate, grab, gumroad, hashnode, hbo, hetzner, hubspot, huggingface, humblebundle, icloud, ifttt, ikea, imdb, imgur, indeed, instacart, instagram, intel, intercom, ios, itchdotio, jetbrains, jira, justeat, kakaotalk, keepassxc, keeper, khanacademy, kick, klarna, kofi, kucoin, lastpass, letterboxd, liberapay, line, linktree, linux, logseq, lucid, lyft, macos, mailchimp, mailgun, mastercard, mastodon, matrix, medium, mega, messenger, miro, mistralai, mongodb, monzo, mozilla, mullvad, n26, namecheap, naver, netflix, netlify, newrelic, nextcloud, nordvpn, notion, npm, nvidia, obsidian, okta, okx, opencollective, openvpn, opera, origin, ovh, pagerduty, paramountplus, patreon, payoneer, paypal, peloton, perplexity, pexels, pinterest, pixabay, pixiv, playstation, plex, porkbun, producthunt, proton, protonmail, protonvpn, pypi, quora, rakuten, reddit, redis, replit, revolut, riotgames, robinhood, roblox, rottentomatoes, samsung, sentry, shopee, shopify, signal, sketch, skillshare, snapchat, sony, soundcloud, sourceforge, spotify, squarespace, stackblitz, stackoverflow, steam, strava, stripe, substack, supabase, surfshark, swiggy, tailscale, target, telegram, tesla, threads, tidal, tiktok, tinder, todoist, toptal, trello, tripadvisor, trivago, tumblr, twitch, uber, ubereats, ubisoft, ubuntu, udemy, unsplash, ups, upwork, usps, venmo, vercel, viber, vimeo, visa, vivaldi, webflow, wechat, westernunion, whatsapp, wikipedia, wise, wix, wordpress, x, ycombinator, youtube, youtubemusic, youtubestudio, zalando, zapier, zelle, zendesk, zoho, zomato, zoom.

## Cara ikon dipilih

Urutannya, berhenti di yang pertama cocok (`resolve` di `src/gui/icons.rs`):

1. **Ikon yang dipilih tangan** di form Add/Edit (kolom `icon` pada entri; `Automatic` mengosongkannya).
2. **Nama layanan**: diubah menjadi huruf kecil tanpa spasi dan tanda baca, lalu dicari di berkas itu.
   `GitHub`, `git hub`, dan `GITHUB` semuanya menjadi `github`; `Google Drive` menjadi `googledrive`.
3. **Alamat di kolom URL**: hanya nama situsnya (`accounts.google.com` menjadi `google`,
   `mail.proton.me` menjadi `proton`, `shopee.co.id` menjadi `shopee`; skema, jalur, port, dan nama
   pengguna diabaikan, begitu juga akhiran umum seperti `co`, `com`, `org`). Hanya satu kata yang
   dicoba, bukan setiap bagian alamat, supaya `x.contoh.com` tidak diambil sebagai ikon X.

Pada langkah 2 dan 3, nama dicari lebih dulu di tabel alias `ALIASES` (`src/gui/icons.rs`: `twitter`
menjadi `x`, `googlemail` menjadi `gmail`, `psn` menjadi `playstation`, dan seterusnya), lalu di berkas
ikon. Nama entri tidak dipakai untuk mencari ikon. Tanpa kecocokan, yang tampil adalah huruf pertama.

Tes di `src/gui/icons/tests.rs` memastikan berkas itu JSON yang sah, nama kuncinya hanya huruf kecil
dan angka, isi tiap path hanya karakter data path SVG (jadi tidak bisa memuat markup), ukurannya di
bawah 280 KB, dan setiap alias menunjuk ikon yang ada dan bukan ikon itu sendiri.

## Membuat ulang atau menambah ikon

```bash
npm pack simple-icons@16.38.1
tar xzf simple-icons-16.38.1.tgz        # ikon ada di package/icons/<nama>.svg
python3 - <<'PY'
import re, json
daftar = "google github gitlab".split()    # ganti dengan nama yang diinginkan (ikon yang sudah ada ikut ditulis ulang)
hasil = {}
for nama in daftar:
    svg = open(f"package/icons/{nama}.svg", encoding="utf-8").read()
    hasil[nama] = re.search(r'<path d="([^"]+)"', svg).group(1)
open("icons.json", "w").write(json.dumps(hasil, separators=(",", ":"), sort_keys=True))
PY
```

Daftar lengkap yang dipakai ada di berkas `icons.json` sendiri. Setelah mengganti berkas itu,
jalankan `cargo test`; ukuran berkas dibatasi 280 KB oleh tes. Nama ikon yang dipilih di form disimpan
apa adanya di kolom `icon` entri; ikon yang kelak dihapus dari berkas membuat entri itu kembali
ke pencocokan otomatis, tanpa galat.

## Logo dan ikon antarmuka

`src/gui/assets/favicon.svg` adalah logo (gembok putih di kotak hijau-teal), dibuat sendiri untuk proyek
ini dan berlisensi MIT seperti kodenya. Tanpa skrip, gaya, atau tautan (diuji
`the_logo_is_a_drawing_that_loads_nothing`). Ikon garis pada tombol juga buatan sendiri (`Glyph` di
`src/gui/icons.rs`).
