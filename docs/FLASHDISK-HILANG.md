# Prosedur bila flashdisk hilang

Isi vault terenkripsi, jadi flashdisk yang hilang bukan otomatis berarti credentialmu bocor. Tetapi
orang yang menemukannya bisa menyalin `vault.cmv` dan menebak master password tanpa batas di
komputernya sendiri. Seberapa aman kamu bergantung pada master passwordmu, bukan pada flashdisknya.

## Langkah yang sama untuk semua kasus (hari ini)

1. **Jangan mengganti master password dan menganggap selesai.** Salinan di flashdisk yang hilang
   tetap terbuka dengan master password yang lama. Yang menyelamatkanmu adalah mengganti
   password akun-akun yang tersimpan di dalamnya.
2. Pulihkan ke flashdisk baru dari backup (`BACKUP-PEMULIHAN.md`, bagian 3). Tanpa backup, kamu
   kehilangan datanya: daftar akunmu harus diingat atau dipulihkan lewat "lupa password" masing-masing.
3. Catat tanggal dan perkiraan kapan terakhir kali flashdisk ada padamu.

## Nilai risikonya

**Master password kuat dan unik** (kalimat panjang, tidak dipakai di tempat lain, tidak pernah
diketik di komputer yang meragukan): risiko rendah. Tetap ganti password akun penting secara
bertahap (langkah di bawah) karena kekuatan tebakan terus naik dan kamu tidak bisa memastikan siapa
yang menemukannya.

**Master password lemah, pendek, mirip password lain, atau pernah bocor**: anggap SEMUA credential
di vault sudah bocor. Kerjakan langkah di bawah secepatnya.

## Mengganti credential (urut prioritas)

1. Email utama dan akun pemulihan (dari sini semua akun lain bisa direbut), lalu nomor HP.
2. Perbankan, dompet digital, dan akun berbayar.
3. Penyimpanan awan, akun kerja, dan media sosial.
4. Sisanya.

Untuk tiap akun: ganti password dari komputer yang bersih, aktifkan verifikasi dua langkah bila
ada, dan akhiri sesi login yang lain. Buat password baru dengan `cm gen` atau `cm add ... --generate`,
dan simpan di vault yang sudah dipulihkan.

## Setelah semua diganti

- Pulihkan vault ke flashdisk baru, lalu `cm passwd` untuk master password baru yang tidak
  pernah kamu pakai sebelumnya. Salinan di flashdisk yang hilang tetap memakai password lama,
  tetapi isinya sudah tidak berguna.
- Buat ulang backup dan catat checksum `cm.exe` yang baru (`README.txt`).
- Hapus file cadangan (`.cmb`) dan salinan `vault.cmv.before-restore-...` lama yang ada di flashdisk
  atau tempat lain; ia memuat semua password lama dan sekarang tidak lagi dibutuhkan.

## Bila flashdisk ditemukan kembali

Tetap anggap isinya pernah terbaca. Jangan menyimpulkan "aman" dari kenyataan bahwa filenya masih
utuh: menyalin file tidak meninggalkan jejak. Lakukan prosedur di atas, lalu pakai flashdisk itu
hanya setelah diformat ulang.
