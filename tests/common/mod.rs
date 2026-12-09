// Helpers shared by the integration tests. Every file in tests/ is compiled separately and only
// uses some of these helpers, so the "unused" warning is switched off here.
#![allow(dead_code)]

use cm::vault::{Entry, KdfParams};
use std::fs;
use std::path::PathBuf;
use zeroize::Zeroizing;

pub const MASTER: &str = "test-master-12345";

/// The smallest possible Argon2id parameters so tests stay fast; real parameters are measured
/// by `calibrate`.
pub const FAST: KdfParams = KdfParams {
    memory_kib: 64,
    iterations: 1,
    parallelism: 1,
};

/// A temporary folder owned by one test; removed when dropped, also if the test fails.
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
        "",
        "budi".to_string(),
        Zeroizing::new(password.to_string()),
        String::new(),
        String::new(),
        1,
    )
}
