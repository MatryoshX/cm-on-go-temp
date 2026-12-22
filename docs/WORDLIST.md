# Daftar kata untuk saran master password

| Hal | Keterangan |
|---|---|
| Berkas | `src/master_password/eff_large_wordlist.txt` (7.776 kata, sekitar 61 KB, ikut di `cm.exe`) |
| Sumber | EFF Large Wordlist, Electronic Frontier Foundation (2016) |
| Lisensi | Creative Commons Attribution 3.0 US (CC BY 3.0 US); atribusi ditampilkan di dialog Help |
| Diambil dari | paket npm `eff-diceware-passphrase` 3.0.0, berkas `eff_large_wordlist.txt` (SHA-256 `addd35536511597a02fa0a9ff1e5284677b8883b83e986e43f15a3db996b903e`) |
| Perubahan | nomor dadu dibuang, satu kata per baris |

Asisten tidak bisa mengakses eff.org dari lingkungannya, jadi isinya **belum dibandingkan** dengan
berkas asli EFF. Yang diperiksa: 7.776 kata, unik, terurut, dari `abacus` sampai `zoom`.

Membuat ulang (Linux atau Git Bash):

```sh
npm pack eff-diceware-passphrase@3.0.0
tar xzf eff-diceware-passphrase-3.0.0.tgz
awk '{print $2}' package/eff_large_wordlist.txt > src/master_password/eff_large_wordlist.txt
```

Lima kata acak = sekitar 64 bit (12,9 bit per kata).
