// QR code untuk memindahkan password ke HP (kamera). Isinya password saja, tanpa awalan
// atau format lain, jadi hasil pindaian bisa langsung ditempel ke kolom password.
//
// Seluruh gambar dibuat di komputer ini oleh pustaka `qrcode` (tanpa jaringan, tanpa layanan
// luar). Pustaka itu tidak menimpa nol salinan data di memori kerjanya; hanya teks hasil
// gambar di sini yang dibungkus `Zeroizing`.

use qrcode::render::unicode::Dense1x2;
use qrcode::{Color, QrCode};
use zeroize::Zeroizing;

fn encode(text: &str) -> Result<QrCode, String> {
    QrCode::new(text.as_bytes()).map_err(|e| format!("gagal membuat QR code: {e}"))
}

/// Sisi QR (jumlah modul, tanpa zona tenang) dan isinya baris demi baris: "1" gelap, "0" terang.
/// Dipakai halaman web, yang menggambarnya di kanvas.
pub fn modules(text: &str) -> Result<(usize, String), String> {
    let code = encode(text)?;
    let cells = code
        .to_colors()
        .into_iter()
        .map(|color| if color == Color::Dark { '1' } else { '0' })
        .collect();
    Ok((code.width(), cells))
}

/// Gambar QR dari karakter blok untuk terminal GELAP (bawaan Windows Terminal dan PowerShell):
/// modul terang digambar sebagai blok penuh, jadi pemindai melihat modul gelap di atas latar terang.
pub fn terminal(text: &str) -> Result<Zeroizing<String>, String> {
    let image = encode(text)?
        .render::<Dense1x2>()
        .dark_color(Dense1x2::Light)
        .light_color(Dense1x2::Dark)
        .build();
    Ok(Zeroizing::new(image))
}

#[cfg(test)]
mod tests;
