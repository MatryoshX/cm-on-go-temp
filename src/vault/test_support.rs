// Test-only helpers for the vault module (only compiled by `cargo test`).

use super::KdfParams;
use std::fs;
use std::path::PathBuf;

/// The smallest possible Argon2id parameters so tests stay fast; real parameters are measured
/// by `calibrate`.
pub const FAST: KdfParams = KdfParams {
    memory_kib: 64,
    iterations: 1,
    parallelism: 1,
};

/// An empty temporary folder for one test. The name includes the process id to avoid clashes.
pub fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cm-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}
