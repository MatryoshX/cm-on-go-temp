# Kebijakan keamanan

`cm` menyimpan password, jadi laporan kerentanan sangat dihargai. Proyek ini dikerjakan satu
orang tanpa jaminan waktu tanggapan; laporan dibaca dan ditangani sebaik mungkin.

## Versi yang ditangani

Hanya versi terbaru di cabang `main`. Perbaikan datang sebagai versi baru (lihat `CHANGELOG.md`),
bukan sebagai tambalan untuk versi lama.

## Cara melapor

1. Buka tab **Security** repositori ini, pilih **Report a vulnerability**. Laporan itu pribadi:
   hanya pemilik repositori yang bisa membacanya.
2. Bila tombol itu tidak ada, buka issue dengan judul "Permintaan kontak keamanan" **tanpa**
   rincian kerentanan; pemilik akan menghubungi lewat issue itu.
3. Jangan menaruh rincian kerentanan di issue, pull request, atau komentar publik.

Sertakan: versi `cm` (`cm --version`), langkah untuk mengulang, apa yang terjadi, dan apa yang
seharusnya terjadi. **Jangan melampirkan vault, cadangan `.cmb`, atau password yang asli.** Buat
vault uji dengan password karangan untuk mengulang masalahnya.

## Yang dilindungi dan yang tidak

Ringkasan dari model ancaman (lengkapnya di `docs/KEAMANAN.md`):

- Dilindungi: flashdisk hilang, dicuri, atau dibaca orang lain (isi vault terenkripsi), dan
  password yang tertinggal di clipboard (dibersihkan otomatis).
- Tidak dilindungi: komputer yang sudah terinfeksi keylogger atau malware, orang yang mengintip
  layar, master password yang lemah, dan flashdisk rusak atau hilang tanpa cadangan.

Laporan tentang hal yang tidak dilindungi adalah batasan yang sudah diketahui, bukan kerentanan;
batasan itu dijelaskan di `docs/PANDUAN-HARIAN.md`. Laporan bahwa sesuatu yang **dilindungi** bisa
ditembus, atau bahwa aturan keamanan proyek dilanggar (misalnya program menghubungi internet atau
menulis rahasia ke berkas), adalah yang dicari.
