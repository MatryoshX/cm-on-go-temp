# Rilis

Rilis dibuat oleh `.github/workflows/release.yml` saat tag `vX.Y.Z` didorong. Hasilnya **draf**: tidak
terlihat orang lain sampai kamu menekan **Publish**.

## Membuat rilis

1. Pastikan `check.ps1` semua `[OK]` dan CI hijau di `main`.
2. Uji alurnya dulu tanpa menerbitkan: GitHub > **Actions** > **Release** > **Run workflow** (`main`).
   Job `build` harus hijau dan job `draft` dilewati. Zip-nya bisa diunduh dari bagian *Artifacts*.
3. Buat dan dorong tag beranotasi:

   ```powershell
   git switch main
   git pull
   git tag -a v4.2.0 -m "cm 4.2.0"
   git push origin v4.2.0
   ```

4. Di halaman **Releases**, buka draf. Unduh zip dan `SHA256SUMS.txt`, lalu periksa (langkah di bawah).
5. Coba `cm.exe` hasil unduhan, kemudian tekan **Publish release**.

## Memeriksa unduhan

```powershell
Get-FileHash .\cm-v4.2.0-windows-x64.zip -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

Kedua angka harus sama (huruf besar dan kecil tidak berpengaruh). Checksum hanya menunjukkan unduhan
tidak rusak. Bukti bahwa berkas dibangun oleh workflow repo ini diperiksa dengan GitHub CLI (opsional,
perlu `gh auth login`):

```powershell
gh attestation verify .\cm-v4.2.0-windows-x64.zip --repo MatryoshX/cm-on-go-temp
```

Perintah yang sama berlaku untuk `cm.exe`, termasuk salinan di flashdisk.

## Bila gagal

- Gagal sebelum draf terbentuk karena gangguan sesaat: **Re-run failed jobs** di tab Actions.
- Ada yang salah di kode atau workflow: perbaiki, naikkan versi (`4.2.1`), buat tag baru. Tag yang sudah
  didorong tidak dipindahkan, dan rilis yang sudah terbit tidak ditimpa.

## Batasan

- `cm.exe` tidak bertanda tangan kode, jadi SmartScreen atau antivirus bisa memperingatkan.
- "Install to a drive" menyalin `cm.exe` dan `README.txt` saja. Bila kamu membagikan program ke orang
  lain, berikan zip rilisnya, karena teks lisensi ada di sana.
