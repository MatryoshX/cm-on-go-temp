// The cm library: all of the program's logic. `main.rs` is only the entry point; the split
// (promised since CP2.1) lets the tests in `tests/` call the vault directly. Only `vault` is
// public for those tests; the other modules stay internal.
//
// `forbid(unsafe_code)`: the compiler rejects `unsafe` in our own code (dependencies are not
// affected). Any exception needs a written decision first (see docs/ROADMAP-V2.md, section 4).

#![forbid(unsafe_code)]

mod app;
mod base64;
mod cli;
mod clipboard;
mod clock;
mod generator;
mod gui;
mod install;
mod instance_lock;
mod location;
mod master_password;
mod qr;
mod settings;
mod shell;
pub mod vault;
mod web;

pub use cli::run;
