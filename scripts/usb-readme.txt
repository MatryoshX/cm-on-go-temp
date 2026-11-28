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
  .\bin\cm.exe show bank --reveal   tampilkan password
  .\bin\cm.exe gen --length 16 --group 4   password mudah diketik di HP
  .\bin\cm.exe --help               semua perintah

Vault selalu dicari di folder "vault" di sebelah folder "bin", di drive mana pun
flashdisk ini dipasang. Untuk memakai vault di lokasi lain: --vault PATH.

PENTING
- Jika master password terlupa, isi vault TIDAK bisa dipulihkan.
- Jika flashdisk rusak atau hilang tanpa salinan, data hilang. Salin folder vault\
  (vault.cmv dan vault.cmv.bak) ke tempat aman secara berkala.
- Program tidak melindungi dari komputer yang terinfeksi keylogger atau malware.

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
