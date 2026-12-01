// Pembantu bersama tes integrasi. Tiap berkas di tests/ dikompilasi terpisah dan hanya memakai
// sebagian pembantu ini, jadi peringatan "tidak terpakai" dimatikan di sini.
#![allow(dead_code)]

use cm::vault::{Entry, KdfParams};
use std::fs;
use std::path::PathBuf;
use zeroize::Zeroizing;

pub const MASTER: &str = "master-uji-12345";

/// Parameter Argon2id sekecil mungkin supaya tes cepat; parameter nyata diukur oleh `calibrate`.
pub const FAST: KdfParams = KdfParams {
    memory_kib: 64,
    iterations: 1,
    parallelism: 1,
};

/// Folder sementara milik satu tes; dihapus saat dibuang, juga bila tesnya gagal.
pub struct Scratch(PathBuf);

impl Scratch {
    pub fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("cm-it-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    pub fn path(&self, file: &str) -> PathBuf {
        self.0.join(file)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn entry(name: &str, password: &str) -> Entry {
    Entry::new(
        name.to_string(),
        "budi".to_string(),
        Zeroizing::new(password.to_string()),
        String::new(),
        String::new(),
        1,
    )
}
