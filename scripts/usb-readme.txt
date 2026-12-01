cm - Credential Manager portabel
================================

Tool mirip password manager dan generator password/PIN. Tidak perlu instalasi,
tidak ada koneksi internet, tidak ada cloud. Data disimpan di vault terenkripsi.

ISI FOLDER INI
  bin\cm.exe    program
  vault\        tempat vault; dibuat otomatis oleh "cm init". Jangan dihapus.
  README.txt    berkas ini
  SHA256.txt    checksum cm.exe (lihat bagian CHECKSUM)

CARA MEMAKAI
cm.exe adalah program baris perintah. Jangan diklik dua kali (jendelanya langsung
menutup). Buka PowerShell di folder ini: di File Explorer klik bilah alamat,
ketik "powershell", lalu Enter. Setelah itu:

  .\bin\cm.exe init                 buat vault (sekali saja; master password minimal 12 karakter)
  .\bin\cm.exe add bank --generate  tambah entri dengan password acak
  .\bin\cm.exe list                 daftar entri (tanpa password)
  .\bin\cm.exe show bank --reveal   tampilkan password 15 detik, lalu layar dibersihkan
  .\bin\cm.exe show bank --copy     salin ke clipboard; dikosongkan setelah 20 detik
  .\bin\cm.exe show bank --qr       QR code password untuk kamera HP; hilang setelah 30 detik
  .\bin\cm.exe gen --length 16 --group 4   password mudah diketik di HP
  .\bin\cm.exe ui                   antarmuka web lokal; dikunci otomatis setelah 5 menit tanpa aktivitas
  .\bin\cm.exe export cadangan.cmx  salinan terenkripsi (dengan password export tersendiri)
  .\bin\cm.exe import cadangan.cmx  gabungkan entri dari file export
  .\bin\cm.exe --help               semua perintah

Vault selalu dicari di folder "vault" di sebelah folder "bin", di drive mana pun
flashdisk ini dipasang. Untuk memakai vault di lokasi lain: --vault PATH.

PENTING
- Jika master password terlupa, isi vault TIDAK bisa dipulihkan.
- Jika flashdisk rusak atau hilang tanpa salinan, data hilang. Salin folder vault\
  (vault.cmv dan vault.cmv.bak) ke tempat aman secara berkala.
- Program tidak melindungi dari komputer yang terinfeksi keylogger atau malware.
- "show --reveal" dan "--qr" membersihkan layar dengan cls, jadi SELURUH isi jendela terminal
  ikut hilang. Ctrl+C membatalkan pembersihan layar dan clipboard; setelah Ctrl+C, bersihkan sendiri.
- Jangan menutup jendela PowerShell saat "show --copy" menunggu: clipboard baru dibersihkan
  setelah waktunya habis. Program lain yang sudah membaca clipboard tetap menyimpan salinannya.
- Setelah beberapa kali salah memasukkan master password ada jeda beberapa detik. Itu hanya
  mencegah salah ketik berulang; ia tidak melindungi dari orang yang menyalin file vault.
- File export (*.cmx) memuat SEMUA password. Simpan terpisah dari vault dan jangan dibagikan.
- Panduan lengkap ada di folder docs\ proyek (bukan di flashdisk): PANDUAN-HARIAN.md,
  BACKUP-PEMULIHAN.md, dan FLASHDISK-HILANG.md. Baca sebelum flashdisk ini berisi data penting.

PERINGATAN WINDOWS (SmartScreen)
cm.exe tidak ditandatangani digital, jadi Windows bisa menampilkan "Windows
protected your PC". Jika checksum cocok (lihat di bawah), klik "More info" lalu
"Run anyway". Jika checksum tidak cocok, jangan jalankan.

CHECKSUM
Di PowerShell, di folder ini:

  Get-FileHash .\bin\cm.exe -Algorithm SHA256

Bandingkan hasilnya dengan isi SHA256.txt. Keduanya harus sama persis (huruf besar/kecil
tidak berpengaruh). SHA256.txt di flashdisk yang sama hanya mendeteksi file rusak. Untuk
mendeteksi file yang diganti orang lain, bandingkan dengan checksum yang kamu catat
di tempat terpisah saat program dibangun.
