// Pustaka cm: seluruh logika program. `main.rs` hanya pintu masuk; pemisahan ini (dijanjikan
// sejak CP2.1) membuat tes di `tests/` bisa memanggil vault secara langsung. Hanya `vault`
// dibuka untuk tes itu; modul lain tetap internal.

mod cli;
mod clipboard;
mod clock;
mod generator;
mod location;
mod qr;
pub mod vault;
mod web;

pub use cli::run;
