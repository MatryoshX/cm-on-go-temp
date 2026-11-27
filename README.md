# cm - Credential Manager portabel

Tool mirip password manager sekaligus generator password/PIN, ditulis dengan Rust.
Dirancang untuk berjalan dari USB flashdisk di Windows tanpa instalasi.
Vault dienkripsi, tidak ada koneksi internet, tidak ada sinkronisasi cloud.

**Status saat ini: CP3** (generator password/PIN, vault terenkripsi, dan pengelolaan credential lewat CLI: tambah, lihat, cari, ubah, hapus, ganti master password). Build portabel untuk USB menyusul di CP4.

## Dokumen penting

| File | Isi |
|---|---|
| `docs/ROADMAP.md` | Roadmap lengkap CP0-CP7, keputusan terkunci, aturan keamanan dan aturan kerja |
| `docs/SETUP-WINDOWS.md` | Cara memasang Rust, Git, dan VSCode di Windows 11 |
| `scripts/verify-cp0.ps1` | Skrip pengecekan lingkungan dan build |
| `scripts/verify-cp1.ps1` | Skrip pengecekan generator (tes + uji perintah) |
| `scripts/verify-cp2.ps1` | Skrip pengecekan vault (tes + uji `init`/`check` pada vault uji) |
| `scripts/verify-cp3.ps1` | Skrip pengecekan pengelolaan credential (siklus tambah/cari/ubah/hapus + `passwd` pada vault uji) |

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

## Pemakaian (CP2)

```powershell
cargo run -- init                  # buat vault di vault\vault.cmv (minta master password 2 kali)
cargo run -- check                 # uji membuka vault; menampilkan parameter dan lama membuka
cargo run -- init --target-ms 1500 # ukur ulang untuk target 1,5 detik (hanya untuk vault baru)
cargo run -- --vault D:\x\v.cmv check   # pakai file vault lain
```

Master password selalu diminta lewat prompt tersembunyi, tidak pernah lewat argumen perintah.
`init` tidak pernah menimpa vault yang sudah ada.

## Pemakaian (CP3)

Setiap perintah di bawah meminta master password lewat prompt tersembunyi.

```powershell
cargo run -- add bank --username budi --url https://bank.contoh --generate   # password acak 20 karakter
cargo run -- add email --username budi@contoh.com                            # password diketik (2 kali)
cargo run -- list                                                            # daftar entri, tanpa password
cargo run -- search budi                                                     # cari di nama/username/URL/catatan
cargo run -- show bank                                                       # password disembunyikan
cargo run -- show bank --reveal                                              # password ditampilkan
cargo run -- edit bank --username budi2 --generate --length 30               # ubah username dan password
cargo run -- edit bank --rename bank-utama --password                        # ganti nama, ketik password baru
cargo run -- delete bank                                                     # minta konfirmasi (ketik "ya")
cargo run -- passwd                                                          # ganti master password
```

Entri dirujuk lewat namanya (huruf besar/kecil diabaikan, nama harus unik). Password entri tidak pernah
lewat argumen perintah: diketik di prompt tersembunyi atau dibuat dengan `--generate`.
Opsi `--notes` memang lewat argumen dan tersimpan di riwayat shell, jadi jangan isi rahasia.

## Struktur tes

Tes unit ada di file terpisah di samping modulnya: `src/<modul>/tests.rs` (untuk `src/vault/mod.rs`
tesnya di `src/vault/tests.rs`). Pembantu tes vault ada di `src/vault/test_support.rs`.

## Perintah dasar

```powershell
cargo run          # jalankan program
cargo build        # build mode debug
cargo test         # jalankan tes otomatis
```

## Aturan penting

- Jangan pernah memasukkan file vault ke git (sudah dicegah oleh `.gitignore`).
- Setiap perubahan datang sebagai paket checkpoint (CP). Lihat `docs/ROADMAP.md`.
