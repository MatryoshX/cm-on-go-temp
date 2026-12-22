cm - Credential Manager portabel
================================

Tool mirip password manager dan generator password/PIN. Tidak perlu instalasi,
tidak ada koneksi internet, tidak ada cloud. Data disimpan di vault terenkripsi.

ISI FOLDER INI
  cm.exe        program (pada susunan lama dist\USB, ada di folder bin\; perintahnya sama,
                tulis .\bin\cm.exe)
  vault\        tempat vault; dibuat otomatis saat vault pertama dibuat. Jangan dihapus.
  README.txt    berkas ini
  SHA256.txt    checksum cm.exe; hanya ada pada susunan lama dist\USB (lihat bagian CHECKSUM)

CARA MEMAKAI: APLIKASI (tanpa terminal)
Klik dua kali cm.exe. Sebuah jendela hitam boleh berkedip sebentar, lalu jendela
aplikasi terbuka (memakai Brave, atau Edge bila Brave tidak ada, tanpa tab dan bilah alamat).
- Pertama kali: halaman menawarkan membuat vault. Pilih master password (minimal 12
  karakter; pola mudah ditebak ditolak) dan ketik dua kali.
- Selanjutnya: ketik master password untuk membuka vault.
- Selesai: klik "Lock and quit". Menutup jendela dengan tombol X juga menghentikan
  program (sekitar 5 detik kemudian), dan program mengunci sendiri setelah 5 menit
  tanpa aktivitas. Bila browser dimatikan paksa, berlaku batas 5 menit itu.
- Klik dua kali lagi saat aplikasi sudah terbuka tidak membuka yang kedua; sebuah jendela
  hitam muncul sebentar dengan pesan "already open". Satu vault hanya boleh dipakai
  satu program pada satu waktu.
- File vault\vault.cmv.lock muncul selama program berjalan dan hilang sendiri. Tidak
  perlu dihapus.

CARA MEMAKAI: TERMINAL (perintah)
Buka PowerShell di folder ini: di File Explorer klik bilah alamat, ketik "powershell",
lalu Enter. Setelah itu:

  .\cm.exe init                 buat vault lewat terminal (master password minimal 12 karakter)
  .\cm.exe add bank --generate  tambah entri dengan password acak
  .\cm.exe list                 daftar entri (tanpa password)
  .\cm.exe show bank --reveal   tampilkan password 15 detik, lalu layar dibersihkan
  .\cm.exe show bank --copy     salin ke clipboard; dikosongkan setelah 20 detik
  .\cm.exe show bank --qr       QR code password untuk kamera HP; hilang setelah 30 detik
  .\cm.exe show bank --pin --copy  salin PIN (bila entrinya punya PIN)
  .\cm.exe gen --length 16 --group 4   password mudah diketik di HP
  .\cm.exe ui                   aplikasi dari terminal (sama seperti klik dua kali)
  .\cm.exe ui --browser-profile  jendela dengan profil browsermu (termasuk ekstensi)
  .\cm.exe backup cadangan.cmb  cadangan terenkripsi (master password saat dibuat)
  .\cm.exe restore cadangan.cmb  ganti seluruh vault dengan cadangan (yang lama disimpan)
  .\cm.exe install E:              pasang program ini ke flashdisk lain (vault tidak ikut)
  .\cm.exe --help               semua perintah

Perintah yang mengubah vault (add, edit, delete, restore, passwd) ditolak selama jendela
aplikasi terbuka; tutup aplikasinya dulu.

Vault dicari di folder "vault" di akar flashdisk, di drive mana pun flashdisk ini dipasang
(cm.exe di akar, atau di folder bin). Bila cm.exe ada di subfolder lain, vault dicari di
folder induknya. Untuk memakai vault di lokasi lain: --vault PATH.

MEMASANG KE FLASHDISK LAIN
Di aplikasi, buka "Install to a drive" lalu ketik huruf drive tujuan (misalnya E:), atau
jalankan "cm.exe install E:". Yang disalin hanya cm.exe dan README.txt, dan hasilnya dibaca
ulang dan dibandingkan byte demi byte. Vault TIDAK ikut. Untuk membawa isinya: buat cadangan
di halaman "Backup and restore", lalu di flashdisk baru buka cm.exe dan pilih "Restore from a
backup instead" di layar awal. Drive yang berisi Windows ditolak.

PENTING
- Jika master password terlupa, isi vault TIDAK bisa dipulihkan.
- Jika flashdisk rusak atau hilang tanpa salinan, data hilang. Salin folder vault\
  (vault.cmv dan vault.cmv.bak) ke tempat aman secara berkala.
- Program tidak melindungi dari komputer yang terinfeksi keylogger atau malware.
- Jendela aplikasi adalah jendela browser (Brave atau Edge). Jendela memakai profil
  browser sementara yang kosong, jadi ekstensimu tidak ikut berjalan (kecuali dengan
  --browser-profile). Folder cm-profile-* yang tertinggal di %TEMP% dihapus saat jendela
  berikutnya dibuka; aman juga dihapus sendiri.
- "show --reveal" dan "--qr" membersihkan layar dengan cls, jadi SELURUH isi jendela terminal
  ikut hilang. Ctrl+C membatalkan pembersihan layar dan clipboard; setelah Ctrl+C, bersihkan sendiri.
- Jangan menutup jendela PowerShell saat "show --copy" menunggu: clipboard baru dibersihkan
  setelah waktunya habis. Program lain yang sudah membaca clipboard tetap menyimpan salinannya.
- Setelah beberapa kali salah memasukkan master password ada jeda beberapa detik. Itu hanya
  mencegah salah ketik berulang; ia tidak melindungi dari orang yang menyalin file vault.
- File cadangan (*.cmb) memuat SEMUA password. Simpan terpisah dari vault dan jangan dibagikan.
- Panduan lengkap ada di folder docs\ proyek (bukan di flashdisk): PANDUAN-HARIAN.md,
  BACKUP-PEMULIHAN.md, dan FLASHDISK-HILANG.md. Baca sebelum flashdisk ini berisi data penting.

PERINGATAN WINDOWS (SmartScreen)
cm.exe tidak ditandatangani digital, jadi Windows bisa menampilkan "Windows
protected your PC". Jika checksum cocok (lihat di bawah), klik "More info" lalu
"Run anyway". Jika checksum tidak cocok, jangan jalankan.

CHECKSUM
Di PowerShell, di folder ini:

  Get-FileHash .\cm.exe -Algorithm SHA256

Bandingkan hasilnya dengan checksum yang kamu catat di tempat terpisah saat program dibangun
(scripts\build.ps1 mencetaknya). Berkas SHA256.txt (hanya pada susunan lama dist\USB, di mana
perintahnya .\bin\cm.exe) di flashdisk yang sama hanya mendeteksi berkas rusak, bukan berkas
yang diganti orang lain. Flashdisk yang dibuat lewat "Install to a drive" tidak punya SHA256.txt;
salinannya diperiksa byte demi byte saat dipasang, jadi sama persis dengan program yang
memasangnya.
