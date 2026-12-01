// cm - Credential Manager portabel. Semua logika ada di pustaka (src/lib.rs); file ini hanya
// pintu masuk.

use std::process::ExitCode;

fn main() -> ExitCode {
    cm::run()
}
