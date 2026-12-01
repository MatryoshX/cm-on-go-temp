// Tes integrasi: file vault yang rusak, terpotong, atau ditinggalkan penulisan yang terputus,
// dan cara memulihkannya (lihat docs/BACKUP-PEMULIHAN.md).

mod common;

use cm::vault::{self, VaultError};
use common::{entry, Scratch, FAST, MASTER};
use std::fs;
use std::path::PathBuf;

/// Vault dengan 20 entri. `.bak` berisi vault kosong (satu penyimpanan lebih lama).
fn vault_with_entries(scratch: &Scratch) -> PathBuf {
    let path = scratch.path("vault.cmv");
    vault::create(&path, MASTER, FAST).unwrap();
    let mut opened = vault::open(&path, MASTER).unwrap();
    for i in 0..20 {
        opened
            .data
            .add(entry(&format!("entri-{i}"), "rahasia"))
            .unwrap();
    }
    vault::save(&path, MASTER, &opened).unwrap();
    path
}

#[test]
fn satu_byte_berubah_di_mana_pun_ditolak() {
    let scratch = Scratch::new("byte");
    let original = fs::read(vault_with_entries(&scratch)).unwrap();
    let bad = scratch.path("rusak.cmv");
    let last = original.len() - 1;
    for i in (0..original.len()).step_by(5).chain([last]) {
        let mut broken = original.clone();
        broken[i] ^= 0x01;
        fs::write(&bad, &broken).unwrap();
        assert!(vault::open(&bad, MASTER).is_err(), "byte ke-{i} lolos");
    }
}

#[test]
fn file_terpotong_kosong_atau_bukan_vault_ditolak() {
    let scratch = Scratch::new("potong");
    let original = fs::read(vault_with_entries(&scratch)).unwrap();
    let bad = scratch.path("rusak.cmv");
    for len in [
        0,
        1,
        8,
        61,
        62,
        77,
        78,
        original.len() / 2,
        original.len() - 1,
    ] {
        fs::write(&bad, &original[..len]).unwrap();
        assert!(vault::open(&bad, MASTER).is_err(), "{len} byte lolos");
    }
    // Di bawah panjang minimum, pesannya "terpotong"/"bukan vault", bukan "password salah".
    fs::write(&bad, &original[..40]).unwrap();
    assert!(matches!(
        vault::open(&bad, MASTER),
        Err(VaultError::InvalidFormat(_))
    ));
    fs::write(&bad, vec![0xAB; original.len()]).unwrap();
    assert!(matches!(
        vault::open(&bad, MASTER),
        Err(VaultError::InvalidFormat(_))
    ));
    let mut extra = original;
    extra.push(0);
    fs::write(&bad, &extra).unwrap();
    assert!(vault::open(&bad, MASTER).is_err());
}

#[test]
fn sisa_tmp_dari_penulisan_terputus_tidak_mengganggu() {
    let scratch = Scratch::new("tmp");
    let path = vault_with_entries(&scratch);
    // Meniru proses yang mati di tengah menulis `.tmp`, sebelum rename.
    let tmp = scratch.path("vault.cmv.tmp");
    let half = fs::read(&path).unwrap();
    fs::write(&tmp, &half[..half.len() / 2]).unwrap();

    let mut opened = vault::open(&path, MASTER).unwrap();
    assert_eq!(opened.data.entries.len(), 20);

    opened.data.add(entry("baru", "x")).unwrap();
    vault::save(&path, MASTER, &opened).unwrap();
    assert!(!tmp.exists());
    assert_eq!(vault::open(&path, MASTER).unwrap().data.entries.len(), 21);
}

#[test]
fn vault_terpotong_dipulihkan_dari_bak_satu_penyimpanan_lebih_lama() {
    let scratch = Scratch::new("pulih");
    let path = vault_with_entries(&scratch);
    let mut opened = vault::open(&path, MASTER).unwrap();
    opened.data.add(entry("terbaru", "x")).unwrap();
    vault::save(&path, MASTER, &opened).unwrap(); // `.bak` = 20 entri, vault = 21

    let size = fs::metadata(&path).unwrap().len();
    fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_len(size / 2)
        .unwrap();
    assert!(vault::open(&path, MASTER).is_err());

    fs::copy(scratch.path("vault.cmv.bak"), &path).unwrap();
    let restored = vault::open(&path, MASTER).unwrap();
    assert_eq!(restored.data.entries.len(), 20);
    assert!(restored.data.position("terbaru").is_err());
}

#[test]
fn bak_dan_salinan_lama_setelah_ganti_master_password() {
    const BARU: &str = "master-baru-67890";
    let scratch = Scratch::new("passwd");
    let path = vault_with_entries(&scratch);
    let old_copy = scratch.path("salinan-lama.cmv");
    fs::copy(&path, &old_copy).unwrap();

    let opened = vault::open(&path, MASTER).unwrap();
    vault::change_password(&path, BARU, &opened).unwrap();

    // `.bak` ikut memakai password baru; salinan yang dibuat sebelum `passwd` tetap yang lama.
    let bak = scratch.path("vault.cmv.bak");
    assert!(vault::open(&bak, MASTER).is_err());
    assert_eq!(vault::open(&bak, BARU).unwrap().data.entries.len(), 20);
    assert_eq!(
        vault::open(&old_copy, MASTER).unwrap().data.entries.len(),
        20
    );
    assert!(vault::open(&old_copy, BARU).is_err());
}

#[test]
fn jeda_dari_file_rusak_tetap_berlaku_setelah_dipulihkan_sampai_fail_dihapus() {
    let scratch = Scratch::new("jeda");
    let path = vault_with_entries(&scratch);
    let good = fs::read(&path).unwrap();
    fs::write(&path, &good[..good.len() / 2]).unwrap();
    for _ in 0..3 {
        assert!(matches!(
            vault::open_throttled(&path, MASTER),
            Err(VaultError::WrongPasswordOrCorrupt)
        ));
    }

    // Vault dipulihkan, tetapi catatan salah (`.fail`) masih ada: password benar pun menunggu.
    fs::write(&path, &good).unwrap();
    assert!(matches!(
        vault::open_throttled(&path, MASTER),
        Err(VaultError::TooManyAttempts(_))
    ));
    fs::remove_file(scratch.path("vault.cmv.fail")).unwrap();
    assert!(vault::open_throttled(&path, MASTER).is_ok());
}
