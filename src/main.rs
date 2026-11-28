// cm - Credential Manager portabel. Semua perintah ada di cli.rs; file ini hanya pintu masuk.

mod cli;
mod clock;
mod generator;
mod location;
mod vault;

use std::process::ExitCode;

fn main() -> ExitCode {
    cli::run()
}
