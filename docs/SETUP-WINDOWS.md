# Panduan Setup Windows 11 (CP0)

Panduan ini memasang semua alat yang dibutuhkan untuk mengerjakan proyek `cm`.
Tidak perlu pengalaman coding. Ikuti urutannya, dan jalankan perintah di **PowerShell**
(klik kanan tombol Start, pilih *Terminal* atau *Windows PowerShell*).

Perkiraan kebutuhan: koneksi internet dan beberapa GB ruang disk
(sebagian besar untuk Microsoft C++ Build Tools).

## Ringkasan urutan

1. Siapkan folder kerja
2. Pasang Git
3. Pasang VSCode dan ekstensinya
4. Pasang Rust (termasuk Microsoft C++ Build Tools)
5. Cek semuanya, lalu jalankan proyek

## 1. Siapkan folder kerja

Pakai folder: `C:\dev\credential-manager`

```powershell
New-Item -ItemType Directory -Force C:\dev\credential-manager
```

Kenapa di sini, bukan di Documents atau Desktop?

- Di Windows 11, Documents dan Desktop sering disinkronkan OneDrive. Proses build Rust
  menghasilkan ribuan file kecil di folder `target`, dan sinkronisasi bisa membuat build
  lambat atau file terkunci.
- Jangan mengerjakan proyek langsung di flashdisk. Flashdisk hanya untuk hasil akhir (CP4).

## 2. Pasang Git

Git dipakai untuk menandai setiap checkpoint supaya kamu bisa kembali ke kondisi sebelumnya.

```powershell
winget install --id Git.Git -e --source winget
```

Atau unduh dari https://git-scm.com. Pakai pengaturan bawaan installer.

## 3. Pasang VSCode dan ekstensi

Jika VSCode belum ada: https://code.visualstudio.com (atau `winget install --id Microsoft.VisualStudioCode -e`).

Pasang ekstensi (setelah VSCode terpasang, buka terminal baru):

```powershell
code --install-extension rust-lang.rust-analyzer
code --install-extension tamasfe.even-better-toml
```

- `rust-analyzer`: pelengkapan kode, penanda error, dan tombol Run/Test.
- `Even Better TOML`: pewarnaan file `Cargo.toml` (opsional tapi membantu).

## 4. Pasang Rust

Rust di Windows memakai "MSVC toolchain", yang membutuhkan **Microsoft C++ Build Tools**
(untuk linker, yaitu program yang menyatukan hasil kompilasi menjadi `.exe`).

### Jalur A (disarankan): lewat rustup

1. Buka https://www.rust-lang.org/tools/install dan unduh `rustup-init.exe` (64-bit).
2. Jalankan. Jika Build Tools belum ada, installer menawarkan untuk memasangnya otomatis.
   Setujui tawaran itu dan ikuti prosesnya sampai selesai.
3. Saat muncul menu rustup, pilih **1) Proceed with standard installation** (tekan `1`, lalu Enter).

### Jalur B: Build Tools manual (jika jalur A gagal mengenali Build Tools)

Lewat winget:

```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools --source winget --force --override "--passive --wait --add Microsoft.VisualStudio.Component.VC.Tools.x86.x64 --add Microsoft.VisualStudio.Component.Windows11SDK.22621"
```

Atau manual: unduh *Build Tools for Visual Studio* dari situs Microsoft, centang workload
**Desktop development with C++** (pastikan ada komponen *MSVC x64/x86 build tools* dan
*Windows 11 SDK*), lalu pasang. Setelah itu jalankan lagi `rustup-init.exe`.

### Setelah selesai

**Tutup semua jendela PowerShell dan VSCode, lalu buka lagi.** Ini penting agar Windows
memuat perubahan PATH. Banyak error "tidak dikenali" hanya karena langkah ini terlewat.

## 5. Cek lingkungan

```powershell
rustc --version
cargo --version
git --version
```

Ketiganya harus menampilkan nomor versi. Lalu, di folder proyek (setelah file proyek
disalin; lihat `APPLY.md` di paket):

```powershell
cd C:\dev\credential-manager
cargo run -- --version
```

Hasil yang benar (build pertama butuh beberapa detik; nomor versi mengikuti `Cargo.toml`):

```
cm 1.4.0
```

Tanda `--` memisahkan opsi `cargo` dari opsi program `cm`. `cargo run` tanpa tambahan apa pun
juga berjalan, tetapi hanya mencetak teks bantuan (daftar perintah `cm`); itu normal.

Atau jalankan pemeriksaan otomatis:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\verify-cp0.ps1
```

Semua baris wajib berstatus `[OK]`.

## 6. Tandai CP0 di git

```powershell
git init
git add -A
git commit -m "CP0: kerangka proyek dan panduan setup"
git tag cp0
```

Jika git meminta identitas, jalankan sekali (ganti dengan datamu):

```powershell
git config --global user.name "Nama Kamu"
git config --global user.email "emailmu@contoh.com"
```

## Masalah umum

| Gejala | Penyebab | Solusi |
|---|---|---|
| `cargo is not recognized...` | Terminal dibuka sebelum Rust terpasang, atau PATH belum dimuat | Tutup semua terminal/VSCode lalu buka lagi. Cek bahwa `%USERPROFILE%\.cargo\bin` ada di PATH. |
| `linker 'link.exe' not found` | C++ Build Tools belum terpasang | Ikuti Jalur B, pastikan workload *Desktop development with C++* terpasang, lalu buka terminal baru. |
| `cannot open input file 'kernel32.lib'` atau sejenisnya | Windows SDK belum terpasang | Buka Visual Studio Installer, ubah Build Tools, centang *Windows 11 SDK*. |
| Build sangat lambat atau file terkunci | Folder proyek di OneDrive, atau antivirus memindai folder `target` | Pindahkan proyek ke `C:\dev`. Opsional: kecualikan folder `target` dari pemindaian antivirus. |
| rust-analyzer tidak menampilkan apa-apa | VSCode membuka folder yang salah | Pakai *File > Open Folder* dan pilih folder yang berisi `Cargo.toml`. Tunggu proses *indexing* selesai. |
| Skrip `.ps1` ditolak ("running scripts is disabled") | Kebijakan eksekusi PowerShell | Jalankan dengan `powershell -ExecutionPolicy Bypass -File ...` seperti contoh di atas. |
| SmartScreen memperingatkan saat membuka `cm.exe` (nanti, mulai CP4) | File `.exe` buatanmu sendiri belum ditandatangani | Untuk file hasil build-mu sendiri: *More info* lalu *Run anyway*. Cocokkan checksum dulu bila ragu. |

## Konsep Rust yang muncul di CP0

- **Cargo**: pengelola proyek Rust. `cargo run` membangun lalu menjalankan program.
- **Cargo.toml**: file pengaturan proyek (nama, versi, dependensi).
- **`fn main()`**: titik awal program. **`println!`**: mencetak teks ke layar.
