# Panduan backup dan pemulihan

Flashdisk bisa rusak, hilang, atau terhapus. Tanpa salinan, datamu hilang. Backup adalah
kebiasaan wajib, bukan tambahan.

## Apa yang dicadangkan

Folder `vault\` di flashdisk:

| File | Isi | Dicadangkan? |
|---|---|---|
| `vault.cmv` | vault terenkripsi (data utama) | ya |
| `vault.cmv.bak` | vault satu penyimpanan sebelumnya | ya (ikut disalin) |
| `vault.cmv.v1`, `vault.cmv.v2` | berkas asli sebelum peningkatan format (satu kali, tidak pernah ditimpa); masih memakai master password lama | tidak perlu; hapus bila yakin tidak dibutuhkan, karena memuat semua password lama |
| `vault.cmv.tmp` | sisa penulisan yang terputus | tidak; aman dihapus |
| `vault.cmv.fail` | catatan master password salah | tidak; aman dihapus |

`cm.exe` tidak perlu dicadangkan: bangun ulang dengan `scripts\build.ps1` dan cocokkan checksum
dengan catatanmu.

## Cara membuat backup

**A. Salin folder `vault\`** (paling mudah). Salin ke minimal dua tempat yang berbeda (misalnya
komputer di rumah dan satu penyimpanan lain), dan beri tanggal pada nama foldernya. File ini
terenkripsi dengan master password yang berlaku **saat salinan dibuat**.

**B. Cadangan dari aplikasi** (`.cmb`). Di aplikasi: klik **Backup and restore** di sidebar, lalu
**Save backup...** dan pilih sendiri tempat menyimpannya (misalnya drive lain). Dari terminal:

```powershell
.\cm.exe backup D:\cadangan\2026-12-01.cmb
```

Cadangan dibuka dengan master password yang berlaku **saat cadangan dibuat**; mengganti
password sesudahnya (`cm passwd`) tidak mengubah cadangan yang sudah ada. Terminal membaca
ulang file hasilnya untuk memastikan isinya benar; di aplikasi, buktikan dengan latihan
pemulihan di bawah. Cadangan memuat semua password, jadi simpan terpisah dari flashdisk.
Pemulihan hanya menerima cadangan buatan `cm` (berkas `.cmb`), bukan salinan biasa `vault.cmv`;
salinan biasa dipulihkan dengan langkah 1 atau 3.

Rutinitas yang disarankan: salinan A setiap selesai mengubah entri penting, dan setiap bulan
periksa bahwa salinanmu masih bisa dibuka:

```powershell
.\cm.exe --vault D:\cadangan\vault\vault.cmv check
```

## Pemulihan

Berhenti dulu: tutup semua jendela `cm`, dan jangan menimpa apa pun sebelum membuat salinan dari
kondisi sekarang (`Copy-Item vault.cmv vault.cmv.rusak`).

### 1. Vault tidak bisa dibuka (rusak atau terpotong), tetapi `vault.cmv.bak` ada

`cm` menjawab "wrong master password, or the vault file is corrupt/modified" (pesan program
berbahasa Inggris). Bila yakin password benar:

```powershell
cd E:\vault
Copy-Item vault.cmv vault.cmv.rusak
Copy-Item vault.cmv.bak vault.cmv -Force
Remove-Item vault.cmv.fail -ErrorAction SilentlyContinue
cd ..
.\cm.exe check
```

Catatan:
- `.bak` adalah keadaan **satu penyimpanan sebelum** yang terakhir, jadi perubahan terakhir
  mungkin hilang. Periksa dengan `list`.
- Bila `.bak` dibuat sebelum kamu mengganti master password, ia memakai password lama.
  Setelah `cm passwd`, `.bak` ikut diperbarui dan memakai password baru.
- `vault.cmv.fail` dihapus karena percobaan di file rusak tadi dihitung sebagai salah; bila
  tidak dihapus, kamu harus menunggu paling lama 60 detik sebelum password yang benar diterima.

### 2. Penulisan terputus (cabut paksa, listrik mati)

Penulisan memakai file sementara lalu rename, jadi `vault.cmv` tidak pernah setengah tertulis.
Sisa `vault.cmv.tmp` boleh diabaikan atau dihapus; penyimpanan berikutnya menimpanya sendiri.

### 3. Flashdisk rusak atau hilang

1. Siapkan flashdisk baru dari `cm.exe` yang kamu percaya (build yang checksumnya cocok dengan
   catatanmu): buka **Install to a drive** dan ketik huruf flashdisk baru, atau jalankan
   `.\cm.exe install E:` (lihat `PANDUAN-HARIAN.md`). Cara lama tetap bisa: salin isi `dist\USB\`
   (`bin\cm.exe`, `README.txt`, `SHA256.txt`).
2. Salin folder `vault\` dari backup terbaru ke flashdisk baru.
3. `.\cm.exe check` (susunan lama: `.\bin\cm.exe check`), lalu `list` untuk memastikan datanya.

Untuk flashdisk yang **hilang** (bukan sekadar rusak), baca juga `FLASHDISK-HILANG.md`.

### 4. Dari cadangan (`.cmb`)

Pemulihan **mengganti seluruh vault** dengan isi cadangan, dan master password vault menjadi
master password yang berlaku saat cadangan dibuat (itu yang diminta aplikasi).

- **Flashdisk baru, belum ada vault:** buka `cm.exe`, di layar awal klik **Restore from a backup
  instead**, pilih berkas `.cmb`, isi master password cadangan, klik **Restore vault**.
- **Vault yang sudah ada:** buka vault, klik **Backup and restore**, pilih berkas `.cmb` dan isi
  passwordnya, klik **Restore...** lalu **Replace vault**.
- **Dari terminal:** `.\cm.exe restore D:\cadangan\2026-12-01.cmb` (menanyakan password
  cadangan dan konfirmasi `yes`).

Cadangan buatan versi program yang lama (vault versi 2) tetap bisa dipulihkan; hasilnya menjadi vault versi 3. Cadangan yang dibuat sekarang berformat versi 3 dan tidak bisa dibuka oleh `cm` versi lama.

Vault yang digantikan tidak dibuang: ia disimpan di sebelahnya sebagai
`vault.cmv.before-restore-ANGKA` (ANGKA = waktu pembuatan salinan itu, dalam detik sejak 1970;
semakin besar semakin baru) dan tetap memakai password lamanya. Salinan ini tidak ditimpa dan
tidak dihapus otomatis; hapus sendiri bila sudah yakin tidak membutuhkannya, karena ia memuat
semua password lama.

### 5. Master password terlupa

Tidak bisa dipulihkan. Bila backup lama memakai password yang kamu ingat, pakai backup itu dan
tambahkan ulang perubahan yang hilang.

## Latihan pemulihan

Latih sekali sekarang, bukan saat darurat: salin vault uji ke folder lain, rusak salinannya
(potong setengah isinya), pulihkan dengan langkah 1, dan periksa hasilnya. `scripts\verify-cp7.ps1`
melakukan latihan ini pada vault uji di folder TEMP.
