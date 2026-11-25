# cm - Credential Manager portabel

Tool mirip password manager sekaligus generator password/PIN, ditulis dengan Rust.
Dirancang untuk berjalan dari USB flashdisk di Windows tanpa instalasi.
Vault dienkripsi, tidak ada koneksi internet, tidak ada sinkronisasi cloud.

**Status saat ini: CP0** (persiapan). Belum ada fitur; baru kerangka proyek dan panduan.

## Dokumen penting

| File | Isi |
|---|---|
| `docs/ROADMAP.md` | Roadmap lengkap CP0-CP7, keputusan terkunci, aturan keamanan dan aturan kerja |
| `docs/SETUP-WINDOWS.md` | Cara memasang Rust, Git, dan VSCode di Windows 11 |
| `scripts/verify-cp0.ps1` | Skrip pengecekan lingkungan dan build |

## Perintah dasar

```powershell
cargo run          # jalankan program
cargo build        # build mode debug
cargo test         # jalankan tes (mulai ada di CP1)
```

## Aturan penting

- Jangan pernah memasukkan file vault ke git (sudah dicegah oleh `.gitignore`).
- Setiap perubahan datang sebagai paket checkpoint (CP). Lihat `docs/ROADMAP.md`.
