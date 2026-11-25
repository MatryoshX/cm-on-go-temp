// CP0: program placeholder untuk memastikan toolchain Rust berfungsi.
// Fitur sebenarnya dimulai dari CP1 (generator password/PIN).
//
// Konsep Rust yang muncul di sini:
// - `fn main()` adalah titik awal program.
// - `println!` mencetak teks ke layar (tanda `!` berarti ini "macro").
// - `env!("CARGO_PKG_VERSION")` mengambil nomor versi dari Cargo.toml saat build.

fn main() {
    println!(
        "cm {} - Credential Manager (CP0: toolchain OK)",
        env!("CARGO_PKG_VERSION")
    );
}
