// cm - portable credential manager. All logic lives in the library (src/lib.rs); this file is
// only the entry point.

use std::process::ExitCode;

fn main() -> ExitCode {
    cm::run()
}
