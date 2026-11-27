// Pembantu khusus tes untuk modul vault (hanya ikut dikompilasi oleh `cargo test`).

use super::KdfParams;
use std::fs;
use std::path::PathBuf;

/// Parameter Argon2id sekecil mungkin supaya tes cepat; parameter nyata diukur oleh `calibrate`.
pub const FAST: KdfParams = KdfParams {
    memory_kib: 64,
    iterations: 1,
    parallelism: 1,
};

/// Folder sementara yang kosong untuk satu tes. Nama memuat id proses agar tidak bentrok.
pub fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cm-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}
