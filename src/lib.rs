// The cm library: all of the program's logic. `main.rs` is only the entry point; the split
// (promised since CP2.1) lets the tests in `tests/` call the vault directly. Only `vault` is
// public for those tests; the other modules stay internal.

mod cli;
mod clipboard;
mod clock;
mod generator;
mod location;
mod qr;
pub mod vault;
mod web;

pub use cli::run;
