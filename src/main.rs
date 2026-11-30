// cm - Credential Manager portabel. Semua perintah ada di cli.rs; file ini hanya pintu masuk.

mod cli;
mod clipboard;
mod clock;
mod generator;
mod location;
mod qr;
mod vault;
mod web;

use std::process::ExitCode;

fn main() -> ExitCode {
    cli::run()
}
