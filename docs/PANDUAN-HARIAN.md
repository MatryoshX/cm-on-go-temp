# Panduan pemakaian harian

Panduan singkat memakai `cm` sehari-hari. Untuk cadangan dan pemulihan lihat
`BACKUP-PEMULIHAN.md`; bila flashdisk hilang lihat `FLASHDISK-HILANG.md`.

Catatan bahasa: panduan ini berbahasa Indonesia, tetapi teks yang ditampilkan program (pesan,
teks bantuan `--help`, dan halaman web aplikasi) berbahasa Inggris. Kutipan pesan di bawah
ditulis sebagaimana tampil di layar.

Letak program: pada flashdisk yang dipasang lewat aplikasi (lihat "Memasang ke flashdisk lain"),
`cm.exe` ada di akar flashdisk dan perintah di panduan ini ditulis `.\cm.exe`. Pada flashdisk
susunan lama (isi `dist\USB\`), `cm.exe` ada di folder `bin\`: tulis `.\bin\cm.exe`. Keduanya
memakai folder `vault\` yang sama di akar flashdisk.

## Dua cara memakai `cm`

**1. Aplikasi (cara biasa).** Klik dua kali `cm.exe` di flashdisk. Jendela hitam boleh
berkedip sebentar, lalu jendela aplikasi terbuka (Brave, atau Edge bila Brave tidak ada, dalam mode aplikasi, tanpa tab
dan bilah alamat; bila keduanya tidak ada, halaman terbuka sebagai tab di browser bawaan).

- Pertama kali, halaman menawarkan membuat vault: pilih master password (minimal 12 karakter,
  tidak dipakai di tempat lain, jangan ditulis di flashdisk yang sama) dan ketik dua kali.
  Paling aman tombol **Suggest a passphrase** (5 kata acak): catat di kertas, lalu ketik di kotak
  ulangi. Pola yang mudah ditebak ditolak (lihat "Master password yang ditolak"). Membuat vault butuh beberapa detik karena komputer diukur
  dulu untuk menentukan kekuatan Argon2id.
- Selanjutnya halaman meminta master password untuk membuka vault.
- Selesai? Klik **Lock and quit**. Menutup jendela dengan tombol X juga menghentikan program
  sekitar 5 detik kemudian, dan program mengunci sendiri setelah 5 menit tanpa aktivitas
  (membaca entri tanpa mengklik apa pun juga dihitung tidak aktif; atur dengan
  `.\cm.exe ui --idle-minutes N`, 1 sampai 120).
- Tampilan: klik logo untuk melipat atau membuka sidebar. Tiga ikon di bagian bawahnya memilih
  tema System (mengikuti Windows), Light, atau Dark; pilihan
  disimpan di `vault\vault.cmv.settings` (berkas kecil yang tidak rahasia, boleh ikut disalin).
  Pintasan keyboard di luar kolom ketik: `/` cari, `n` tambah, `g` tambah dengan panel generator terbuka, `c` salin password
  entri yang terbuka, `Esc` tutup panel. Notifikasi muncul di pojok kanan bawah dan hilang
  sendiri (klik untuk menutup).
- Klik dua kali lagi saat aplikasi sudah terbuka tidak membuka yang kedua: sebuah jendela hitam
  muncul sekitar 3 detik dengan pesan "the vault is already open in another cm window or
  command". Satu vault hanya boleh dipakai satu program pada satu waktu, supaya dua program
  tidak saling menimpa perubahan.

**2. Terminal (perintah).** Di File Explorer buka folder flashdisk, klik bilah alamat, ketik
`powershell`, lalu Enter. Semua perintah di bawah dijalankan dari folder itu .
`.\cm.exe --help` menampilkan semua perintah; `cm.exe` tanpa argumen membuka aplikasi.

Vault juga bisa dibuat dari terminal dengan `cm.exe` yang ada di flashdisk (bukan build percobaan):

```powershell
.\cm.exe init
```

## Memasang ke flashdisk lain

Di aplikasi: **Install to a drive** di sidebar, ketik huruf drive tujuan (misalnya `E:`), klik
**Install...** lalu **Install**. Dari terminal: `.\cm.exe install E:`.

- Yang disalin hanya `cm.exe` dan `README.txt`, ke akar flashdisk. Vault TIDAK ikut dan folder
  `vault\` di tujuan tidak disentuh. Untuk membawa isinya, buat cadangan lalu pulihkan di
  flashdisk baru (`BACKUP-PEMULIHAN.md`, bagian 4).
- Setelah disalin, berkas dibaca ulang dari flashdisk dan dibandingkan byte demi byte dengan
  program yang memasangnya. Penyalinan lewat berkas sementara, jadi flashdisk yang penuh atau
  tercabut tidak meninggalkan `cm.exe` setengah jadi, dan `cm.exe` lama tetap utuh sampai yang
  baru terbukti benar.
- Flashdisk yang sudah berisi `cm.exe` diperbarui (diganti). Itu gagal bila `cm.exe` di sana
  sedang berjalan: tutup dulu.
- Drive yang berisi Windows (biasanya `C:`) ditolak. Tidak ada pemeriksaan ruang kosong di
  depan, karena Rust standar tidak menyediakannya tanpa `unsafe` atau dependensi baru; flashdisk
  penuh ketahuan saat menulis, dan tidak merusak apa pun.
- Bila tujuan adalah folder (bukan akar drive), `cm.exe` di sana mencari vault di folder
  induknya. Laporan pemasangan menyebut vault yang akan dipakai; periksa itu sebelum membuka.
- Berkas `bin\cm.exe` dari susunan lama dibiarkan; hapus sendiri bila sudah tidak dipakai.
- Tidak ada `SHA256.txt` di flashdisk hasil pemasangan. Catat checksum yang dicetak `build.ps1`
  di tempat terpisah (cara mencocokkannya ada di `README.txt` flashdisk).

## Pekerjaan sehari-hari lewat terminal

| Keperluan | Perintah |
|---|---|
| Tambah entri dengan password acak | `.\cm.exe add bank --username budi --url https://bank.contoh --generate` |
| Tambah entri dengan password yang kamu ketik | `.\cm.exe add email --username budi@contoh.com` |
| Tambah entri untuk sebuah layanan | `.\cm.exe add kerja --service GitHub --generate` |
| Lihat daftar (tanpa password) | `.\cm.exe list` |
| Lihat entri satu layanan | `.\cm.exe list --service GitHub` |
| Ubah atau hapus layanan sebuah entri | `.\cm.exe edit kerja --service Gmail` (`--service=` tanpa nilai menghapusnya; jangan tulis `--service ""`, PowerShell membuang argumen kosong) |
| Tambah entri yang hanya punya kunci rahasia (mis. kunci cadangan WhatsApp) | `.\cm.exe add whatsapp --username +62... --secret-key --no-password` (kunci diketik di prompt tersembunyi, dua kali) |
| Salin atau lihat kunci rahasia | `.\cm.exe show whatsapp --secret-key --copy` atau `--reveal` (dikelompokkan per 4 karakter) |
| Ganti atau hapus kunci rahasia | `.\cm.exe edit whatsapp --secret-key` atau `--clear-secret-key` |
| Cari | `.\cm.exe search bank` |
| Salin password ke clipboard (dibersihkan 20 detik) | `.\cm.exe show bank --copy` |
| Lihat password 15 detik | `.\cm.exe show bank --reveal` |
| Pindah ke HP lewat kamera | `.\cm.exe show bank --qr` |
| Ketik manual di HP | `.\cm.exe show bank --reveal --group 4` |
| Password baru yang mudah diketik | `.\cm.exe gen --length 16 --group 4 --no-ambiguous` |
| Password dengan kanji dan kana | `.\cm.exe gen --length 12 --no-lower --no-upper --no-digits --no-symbols --kanji` |
| Aplikasi dari terminal | `.\cm.exe ui` |
| Aplikasi dengan profil browser harianmu (dengan ekstensi) | `.\cm.exe ui --browser-profile` |
| Ganti master password | `.\cm.exe passwd` |
| Saran master password (5 kata acak) | `.\cm.exe passphrase` |

Isian **layanan** bersifat opsional. Entri yang layanannya sama (huruf besar/kecil diabaikan) muncul
dalam satu baris grup di aplikasi, yang bisa dibuka dan ditutup dengan satu klik; grup terbuka
kembali dengan sendirinya saat kamu mencari. Penutupan grup tidak diingat setelah halaman dimuat
ulang.

**Ikon.** Ikon layanan (290 buah) ikut dengan program, tanpa unduhan. Entri memakai ikon yang kamu
pilih sendiri; bila tidak ada, ikon yang cocok dengan nama layanan (huruf besar/kecil, spasi, dan
tanda baca diabaikan; `Twitter` menjadi ikon X); bila tidak cocok juga, ikon yang cocok dengan situs
di kolom URL (`mail.proton.me` menjadi Proton). Tanpa kecocokan, entri memakai kotak berisi huruf
pertamanya dengan warna yang tetap untuk nama itu. Beberapa merek besar (Microsoft, Amazon,
LinkedIn, Slack, Adobe) tidak ada di paket ikon yang dipakai, jadi layanan itu memakai kotak huruf.
Untuk memilih ikon sendiri, klik **Choose icon...** di form Add/Edit, cari namanya, lalu klik ikonnya;
**Automatic** mengembalikan ke pencocokan otomatis. Tidak ada unggah gambar sendiri.

**Tombol berikon.** Di rincian entri: mata = tampilkan atau sembunyikan (mata dicoret berarti sedang
tampil), dua lembar = salin, kotak berpola = QR, pensil = ubah, tempat sampah = hapus (selalu
bertanya dulu). Arahkan mouse ke tombolnya untuk melihat namanya; tombol juga bisa dicapai dengan Tab.

**Kunci rahasia.** Beberapa layanan membuat sendiri sebuah kunci panjang (WhatsApp: 64 karakter heksadesimal untuk cadangan terenkripsi). Kunci itu bukan password dan bukan hasil generator; di form Add/Edit pilih **Type: Secret key** lalu isi kolomnya. Spasi dan tanda hubung dibuang saat disimpan, jadi kunci yang kamu salin dalam kelompok empat tetap utuh. Di bawah kolom tertulis jumlah karakternya; bila bukan 64 karakter heksadesimal, itu hanya catatan (layanan lain bisa berbeda). Kunci tertutup secara bawaan, tidak ada di daftar dan pencarian, dan **Copy** membersihkan clipboard otomatis seperti password. Sebuah entri boleh hanya punya kunci tanpa password. Untuk menghapus kunci dari sebuah entri, centang **Remove the secret key** saat Edit; entri harus tetap punya password, PIN, atau kunci.

**Email dan PIN.** Email punya kolom sendiri, ikut dicari, dan tampil di rincian (tidak di daftar). PIN disimpan terpisah dari password, jadi satu entri bisa punya Password, PIN, dan Secret key sekaligus. PIN yang dulu disimpan sebagai password tidak pindah sendiri. Untuk memindahkannya: **Edit**, pilih **Type: PIN** dan isi PIN-nya, lalu pilih **Type: Password**, centang **Remove the password**, dan **Save**.

**Format vault.** Vault sekarang berformat versi 4, dan program `cm` versi lama menolak membukanya (disengaja). Saat penyimpanan pertama, berkas lama disimpan sebagai `vault.cmv.v3` (atau `.v2`, `.v1`) di sebelah vault; salinan itu masih memakai master password lama dan memuat semua password lama, jadi hapus bila sudah yakin tidak membutuhkannya.

**Generator password.** Generator ada di form Add/Edit: tombol dadu di samping kolom Password mengisinya
dengan password acak, dan tombol penyetel di sebelahnya membuka panel berisi Length dan chip jenis karakter
(`a-z`, `A-Z`, `0-9`, `!@#`, dan tiga chip Jepang). Minimal satu jenis karakter harus aktif.
Length diubah dengan tombol **−** dan **+** di kiri dan kanan kolomnya, atau dengan mengetik angkanya.
Pilihan **Type** di atas kolom menentukan isinya: **Password**, **PIN** (label berubah, panel hanya berisi Length
dan hasilnya angka), atau **Secret key** (kolom kunci, tanpa generator). Mengganti Type hanya mengganti kolom yang
tampil; apa yang sudah kamu ketik di kolom lain tetap ikut tersimpan, dan form memberi tahu bila ada.
Pilihanmu hanya diingat selama jendela terbuka. Password yang dihasilkan baru tersimpan setelah **Save**.

**Generator di jendela native (`cm gui`).** Di form tambah atau ubah entri, tekan ikon panah
melingkar di samping kolom Password atau PIN: kolom terisi dan opsinya terbuka. Mengubah opsi
langsung membuat nilai baru. Nilai baru tersimpan hanya setelah **Save**.

**Jumlah kanji.** Bila Kanji dicentang bersama jenis lain, jumlahnya pasti: bawaannya Length dibagi
jumlah jenis, bisa diubah di "Kanji characters" atau dengan `--kanji-count`.

**Karakter Jepang di generator.** Tiga chip Jepang di panel itu mati secara bawaan:
hiragana (71 karakter), katakana (71), dan kanji jōyō (2136). Di terminal opsinya `--hiragana`,
`--katakana`, `--kanji`; opsi itu menambah karakter ke yang sudah dipilih, jadi untuk password
yang hanya berisi karakter Jepang matikan jenis lain (`--no-lower --no-upper --no-digits
--no-symbols`). Satu kanji bernilai sekitar 11 bit, jauh lebih besar daripada satu huruf (sekitar
4,7 bit), sehingga 10 kanji setara sekitar 23 huruf kecil. Pertimbangkan sebelum memakainya:

- Password ini sulit diketik tangan. Pindahkan lewat **Copy** atau QR (`show --qr`), bukan
  diketik; di HP kamu butuh papan ketik Jepang untuk mengetiknya manual.
- Sebagian situs menolak karakter non-ASCII atau menghitung panjangnya dengan cara lain. Untuk
  situs semacam itu pakai password biasa.
- Bila password sebuah layanan pernah dimasukkan lewat papan ketik atau sistem yang menormalkan
  teks (misalnya menggabungkan karakter), hasilnya bisa berbeda dari yang tersimpan. Setelah
  membuat password kanji, coba masuk sekali sebelum menutup halaman pendaftarannya.
- Terminal Windows klasik bisa menampilkan kotak kosong untuk kanji karena fontnya; Windows
  Terminal dan jendela aplikasi `cm` menampilkannya dengan benar.

Perintah yang mengubah vault (`add`, `edit`, `delete`, `restore`, `passwd`) ditolak selama aplikasi
terbuka; tutup aplikasinya dulu. Perintah yang hanya membaca (`list`, `show`, `search`, `check`)
tetap bisa dipakai.

## Kebiasaan yang disarankan

- Salin folder `vault\` ke tempat lain setiap selesai menambah atau mengubah entri penting
  (lihat `BACKUP-PEMULIHAN.md`).
- Cabut flashdisk lewat "Safely Remove" setelah aplikasi ditutup dan semua jendela `cm` selesai.
- Setelah memakai `--copy`, biarkan jendela terbuka sampai muncul "Clipboard cleared".
- Perhatikan pesan error: "wrong master password, or the vault file is corrupt/modified" sengaja
  sama untuk kedua kemungkinan, karena secara kriptografis keduanya tidak bisa dibedakan.
- Pertanyaan konfirmasi (misalnya saat `delete`) dijawab dengan mengetik `yes`, lalu Enter.
- File `vault.cmv.lock` di folder `vault\` hanya ada selama `cm` berjalan dan hilang sendiri.
  Jangan dihapus saat aplikasi terbuka. Bila `cm` mati mendadak, Windows melepas kuncinya
  sendiri; berkasnya boleh dihapus tetapi tidak perlu.

## Yang TIDAK dilindungi (batasan yang harus dipahami)

- **Komputer yang terinfeksi keylogger atau malware.** Master password dan password yang tampil
  bisa dicuri sebelum `cm` sempat melindunginya. Pakai komputer yang kamu percaya.
- **Orang yang mengintip layar** saat password ditampilkan, termasuk kamera di belakangmu.
- **Master password yang lemah.** Orang yang memegang salinan file vault bisa menebaknya tanpa
  batas di komputernya sendiri; hanya Argon2id dan master password yang kuat yang menghalangi.
- **Jendela aplikasi adalah jendela browser.** Data halaman ada di proses browser, dan string
  JavaScript di sana tidak bisa ditimpa nol. Karena itu jendela memakai profil browser
  sementara yang kosong (tanpa ekstensimu); itu bawaannya sejak 3.6.0. Profil itu dihapus bila
  jendela ditutup dengan tombol X. Tombol "Lock and quit" menghentikan program selagi jendela
  masih terbuka, jadi folder `cm-profile-*` di `%TEMP%` tertinggal; folder itu tidak berisi
  rahasia, dan dihapus otomatis saat jendela berikutnya dibuka. Bila Brave dan Edge tidak ada,
  halaman terbuka sebagai tab di browser bawaan, dengan ekstensinya, dan program mencetak
  peringatan. Untuk sengaja memakai profil harianmu: `.\cm.exe ui --browser-profile`. Brave bisa menampilkan sekali pemberitahuan analitiknya di profil
  baru ini; itu dari Brave, bukan dari `cm` (klik "Got it" atau "Disable").
- **Browser yang dimatikan paksa.** Menutup jendela dengan X memberi tahu program, yang berhenti
  sekitar 5 detik kemudian. Bila browser dimatikan paksa (End task di Task Manager) atau mogok,
  pemberitahuan itu tidak terkirim: vault tetap terbuka di memori sampai batas tidak aktif
  (5 menit bawaan), lalu program mengunci diri dan berhenti. Jendela yang hanya diminimalkan tidak
  menghentikan program, tetapi tetap terkena batas tidak aktif yang sama bila tidak dipakai.
  Memuat ulang jendela (F5) tidak menghentikan program; halaman kembali ke layar buka vault,
  ketik master password lagi.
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
- **File cadangan (`.cmb`) memuat SEMUA password**, dilindungi master password saat cadangan dibuat.
  Simpan terpisah dari vault, dan hapus bila tidak lagi dibutuhkan. Cara membuat dan memulihkannya
  ada di `BACKUP-PEMULIHAN.md`.
- **Master password yang terlupa berarti data hilang.** Tidak ada pemulihan, tidak ada pintu
  belakang.
- **Salinan lama tetap memakai password lamanya.** Setelah `cm passwd`, hanya `vault.cmv` dan
  `vault.cmv.bak` yang memakai password baru; salinan yang kamu simpan di tempat lain sebelumnya
  tetap terbuka dengan password lama. Setelah ganti password, aplikasi dan `cm passwd` menyebut
  salinan `.vN` dan `before-restore-*` di samping vault dan menawarkan menghapusnya. Penghapusan
  tidak bisa dibatalkan (salinan itu mungkin memuat entri yang sudah kamu hapus), dan di flashdisk
  isinya mungkin masih bisa dipulihkan dengan alat khusus. Cadangan `.cmb` tidak disentuh.
- **Master password yang ditolak.** Saat membuat vault atau ganti password, `cm` menolak: kurang
  dari 12 karakter atau 6 karakter berbeda, angka saja, potongan yang diulang, sebagian besar kata
  umum atau urutan papan ketik/abjad, dan satu kata diikuti angka/simbol (di bawah 20 karakter).
  Lolos pemeriksaan **tidak berarti kuat**: nama atau kalimat lagu bisa lolos. Vault lama tetap
  terbuka dengan password lamanya.
- **`cm passwd` mengukur ulang komputer.** Parameter Argon2id diukur lagi di komputer yang dipakai
  (beberapa detik), dan tidak pernah dibuat lebih lemah dari yang sudah ada.
- **Huruf beraksen dan Unicode.** `cm` tidak menormalkan teks. "é" yang diketik sebagai satu
  karakter dan "e" + aksen terpisah tampak sama tetapi dianggap master password yang berbeda.
  Bila master passwordmu memuat karakter seperti itu dan suatu saat gagal dibuka di komputer atau
  papan ketik lain, itu penyebab yang mungkin. Paling aman: master password dari huruf, angka,
  dan simbol biasa (ASCII).
- **PIN hanya aman bila aplikasi yang memakainya membatasi percobaan salah.**
- `cm.exe` tidak ditandatangani digital; Windows SmartScreen bisa memperingatkan. Cocokkan
  checksum (lihat `README.txt` di flashdisk) sebelum memilih "Run anyway".

Tombol **Help** di sidebar menampilkan daftar pintasan keyboard dan lisensi font.
