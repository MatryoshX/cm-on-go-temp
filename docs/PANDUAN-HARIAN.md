# Panduan pemakaian harian

Panduan singkat memakai `cm` sehari-hari. Untuk cadangan dan pemulihan lihat
`BACKUP-PEMULIHAN.md`; bila flashdisk hilang lihat `FLASHDISK-HILANG.md`.

Catatan bahasa: panduan ini berbahasa Indonesia, tetapi teks yang ditampilkan program (pesan,
teks bantuan `--help`, dan halaman web `cm ui`) berbahasa Inggris. Kutipan pesan di bawah
ditulis sebagaimana tampil di layar.

## Membuka program

`cm.exe` adalah program baris perintah; jangan diklik dua kali. Di File Explorer buka folder
flashdisk, klik bilah alamat, ketik `powershell`, lalu Enter. Semua perintah di bawah dijalankan
dari folder itu (awalan `.\bin\`).

Pertama kali saja, buat vault dengan `cm.exe` yang ada di flashdisk (bukan build percobaan):

```powershell
.\bin\cm.exe init
```

Master password minimal 12 karakter. Pilih kalimat panjang yang kamu ingat, jangan dipakai di
tempat lain, dan jangan ditulis di flashdisk yang sama.

## Pekerjaan sehari-hari

| Keperluan | Perintah |
|---|---|
| Tambah entri dengan password acak | `.\bin\cm.exe add bank --username budi --url https://bank.contoh --generate` |
| Tambah entri dengan password yang kamu ketik | `.\bin\cm.exe add email --username budi@contoh.com` |
| Lihat daftar (tanpa password) | `.\bin\cm.exe list` |
| Cari | `.\bin\cm.exe search bank` |
| Salin password ke clipboard (dibersihkan 20 detik) | `.\bin\cm.exe show bank --copy` |
| Lihat password 15 detik | `.\bin\cm.exe show bank --reveal` |
| Pindah ke HP lewat kamera | `.\bin\cm.exe show bank --qr` |
| Ketik manual di HP | `.\bin\cm.exe show bank --reveal --group 4` |
| Password baru yang mudah diketik | `.\bin\cm.exe gen --length 16 --group 4 --no-ambiguous` |
| Antarmuka web lokal | `.\bin\cm.exe ui` |
| Ganti master password | `.\bin\cm.exe passwd` |

Antarmuka web (`cm ui`) hanya terbuka dari komputer ini, dikunci otomatis setelah 5 menit tanpa
aktivitas, dan berhenti sendiri. Selesai? Klik **Lock and quit**.

## Kebiasaan yang disarankan

- Salin folder `vault\` ke tempat lain setiap selesai menambah atau mengubah entri penting
  (lihat `BACKUP-PEMULIHAN.md`).
- Cabut flashdisk lewat "Safely Remove" setelah semua jendela `cm` ditutup.
- Setelah memakai `--copy`, biarkan jendela terbuka sampai muncul "Clipboard cleared".
- Perhatikan pesan error: "wrong master password, or the vault file is corrupt/modified" sengaja
  sama untuk kedua kemungkinan, karena secara kriptografis keduanya tidak bisa dibedakan.
- Pertanyaan konfirmasi (misalnya saat `delete`) dijawab dengan mengetik `yes`, lalu Enter.

## Yang TIDAK dilindungi (batasan yang harus dipahami)

- **Komputer yang terinfeksi keylogger atau malware.** Master password dan password yang tampil
  bisa dicuri sebelum `cm` sempat melindunginya. Pakai komputer yang kamu percaya.
- **Orang yang mengintip layar** saat password ditampilkan, termasuk kamera di belakangmu.
- **Master password yang lemah.** Orang yang memegang salinan file vault bisa menebaknya tanpa
  batas di komputernya sendiri; hanya Argon2id dan master password yang kuat yang menghalangi.
- **Jeda setelah password salah** (2 sampai 60 detik mulai kesalahan ketiga) hanya mencegah salah
  ketik berulang di program ini. Ia tidak menghalangi penyalinan file vault, dan catatannya
  (`vault.cmv.fail`) bisa dihapus siapa pun yang bisa menulis di flashdisk.
- **`--reveal` dan `--qr` membersihkan layar dengan `cls`.** Seluruh isi jendela terminal itu ikut
  hilang, bukan hanya password. Bila keluaran dialihkan (pipe atau file), tidak ada yang
  dibersihkan dan password tertulis apa adanya.
- **Ctrl+C menghentikan program seketika.** Layar tidak dibersihkan, clipboard tidak dikosongkan,
  dan memori rahasia tidak ditimpa nol (program tidak menangani sinyal). Setelah Ctrl+C, bersihkan
  sendiri: `cls`, dan salin sesuatu yang lain ke clipboard. Hal yang sama berlaku bila jendela
  ditutup paksa atau komputer mati.
- **Clipboard** dikecualikan dari riwayat Windows (Win+V) dan clipboard cloud sebagai permintaan
  kepada Windows, bukan jaminan. Program lain yang sudah membaca clipboard tetap memegang salinannya.
- **File export (`.cmx`) memuat SEMUA password**, hanya dilindungi password export. Simpan terpisah
  dari vault, dan hapus bila tidak lagi dibutuhkan.
- **Master password yang terlupa berarti data hilang.** Tidak ada pemulihan, tidak ada pintu
  belakang.
- **Salinan lama tetap memakai password lamanya.** Setelah `cm passwd`, hanya `vault.cmv` dan
  `vault.cmv.bak` yang memakai password baru; salinan yang kamu simpan di tempat lain sebelumnya
  tetap terbuka dengan password lama.
- **Huruf beraksen dan Unicode.** `cm` tidak menormalkan teks. "é" yang diketik sebagai satu
  karakter dan "e" + aksen terpisah tampak sama tetapi dianggap master password yang berbeda.
  Bila master passwordmu memuat karakter seperti itu dan suatu saat gagal dibuka di komputer atau
  papan ketik lain, itu penyebab yang mungkin. Paling aman: master password dari huruf, angka,
  dan simbol biasa (ASCII).
- **PIN hanya aman bila aplikasi yang memakainya membatasi percobaan salah.**
- `cm.exe` tidak ditandatangani digital; Windows SmartScreen bisa memperingatkan. Cocokkan
  checksum (lihat `README.txt` di flashdisk) sebelum memilih "Run anyway".
