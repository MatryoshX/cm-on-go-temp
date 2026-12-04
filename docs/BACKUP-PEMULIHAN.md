# Panduan backup dan pemulihan

Flashdisk bisa rusak, hilang, atau terhapus. Tanpa salinan, datamu hilang. Backup adalah
kebiasaan wajib, bukan tambahan.

## Apa yang dicadangkan

Folder `vault\` di flashdisk:

| File | Isi | Dicadangkan? |
|---|---|---|
| `vault.cmv` | vault terenkripsi (data utama) | ya |
| `vault.cmv.bak` | vault satu penyimpanan sebelumnya | ya (ikut disalin) |
| `vault.cmv.tmp` | sisa penulisan yang terputus | tidak; aman dihapus |
| `vault.cmv.fail` | catatan master password salah | tidak; aman dihapus |

`cm.exe` tidak perlu dicadangkan: bangun ulang dengan `scripts\build.ps1` dan cocokkan checksum
dengan catatanmu.

## Cara membuat backup

**A. Salin folder `vault\`** (paling mudah). Salin ke minimal dua tempat yang berbeda (misalnya
komputer di rumah dan satu penyimpanan lain), dan beri tanggal pada nama foldernya. File ini
terenkripsi dengan master password yang berlaku **saat salinan dibuat**.

**B. Export terenkripsi** (`.cmx`), dengan password export tersendiri:

```powershell
.\bin\cm.exe export D:\cadangan\2026-12-01.cmx
```

`cm` membaca ulang file hasilnya untuk memastikan jumlah entrinya sama. File export memuat
semua password dan dibuka dengan password export, bukan master password; simpan keduanya
terpisah dari flashdisk.

Rutinitas yang disarankan: salinan A setiap selesai mengubah entri penting, dan setiap bulan
periksa bahwa salinanmu masih bisa dibuka:

```powershell
.\bin\cm.exe --vault D:\cadangan\vault\vault.cmv check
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
.\bin\cm.exe check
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

1. Siapkan flashdisk baru dengan isi `dist\USB\` (`bin\cm.exe`, `README.txt`, `SHA256.txt`),
   dari build yang checksumnya cocok dengan catatanmu.
2. Salin folder `vault\` dari backup terbaru ke flashdisk baru.
3. `.\bin\cm.exe check`, lalu `list` untuk memastikan datanya.

Untuk flashdisk yang **hilang** (bukan sekadar rusak), baca juga `FLASHDISK-HILANG.md`.

### 4. Dari file export (`.cmx`)

File export bisa dibuka seperti vault dengan `--vault`, atau digabungkan ke vault baru:

```powershell
.\bin\cm.exe init
.\bin\cm.exe import D:\cadangan\2026-12-01.cmx
```

Masukkan master password vault baru, lalu password export. Entri dengan nama yang sudah ada
dilewati (atau diganti dengan `--replace`).

### 5. Master password terlupa

Tidak bisa dipulihkan. Bila backup lama memakai password yang kamu ingat, pakai backup itu dan
tambahkan ulang perubahan yang hilang.

## Latihan pemulihan

Latih sekali sekarang, bukan saat darurat: salin vault uji ke folder lain, rusak salinannya
(potong setengah isinya), pulihkan dengan langkah 1, dan periksa hasilnya. `scripts\verify-cp7.ps1`
melakukan latihan ini pada vault uji di folder TEMP.
