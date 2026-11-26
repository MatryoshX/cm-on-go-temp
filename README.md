# cm - Credential Manager portabel

Tool mirip password manager sekaligus generator password/PIN, ditulis dengan Rust.
Dirancang untuk berjalan dari USB flashdisk di Windows tanpa instalasi.
Vault dienkripsi, tidak ada koneksi internet, tidak ada sinkronisasi cloud.

**Status saat ini: CP1** (generator password/PIN). Vault dan penyimpanan credential menyusul di CP2-CP3.

## Dokumen penting

| File | Isi |
|---|---|
| `docs/ROADMAP.md` | Roadmap lengkap CP0-CP7, keputusan terkunci, aturan keamanan dan aturan kerja |
| `docs/SETUP-WINDOWS.md` | Cara memasang Rust, Git, dan VSCode di Windows 11 |
| `scripts/verify-cp0.ps1` | Skrip pengecekan lingkungan dan build |
| `scripts/verify-cp1.ps1` | Skrip pengecekan generator (tes + uji perintah) |

## Pemakaian (CP1)

```powershell
cargo run -- gen --length 20                  # password 20 karakter
cargo run -- gen --length 16 --no-ambiguous   # tanpa karakter mirip (0 O 1 l I)
cargo run -- gen --length 16 --group 4        # tampil per 4 karakter, mudah diketik
cargo run -- gen --no-symbols --count 5       # 5 password tanpa simbol
cargo run -- pin --length 6                   # PIN 6 digit
cargo run -- gen --help                       # daftar semua opsi
```

Tanda `--` memisahkan opsi `cargo` dari opsi program `cm`. Setelah `cargo build`,
program juga bisa dijalankan langsung: `.\target\debug\cm.exe gen --length 20`.

## Perintah dasar

```powershell
cargo run          # jalankan program
cargo build        # build mode debug
cargo test         # jalankan tes otomatis
```

## Aturan penting

- Jangan pernah memasukkan file vault ke git (sudah dicegah oleh `.gitignore`).
- Setiap perubahan datang sebagai paket checkpoint (CP). Lihat `docs/ROADMAP.md`.
