// QR codes for moving a password to a phone (camera). The content is the password only, with
// no prefix or other format, so the scan result can be pasted straight into a password field.
//
// The whole image is made on this computer by the `qrcode` library (no network, no outside
// service). That library does not zero its working copies of the data; only the rendered text
// here is wrapped in `Zeroizing`.

use qrcode::render::unicode::Dense1x2;
use qrcode::{Color, QrCode};
use zeroize::Zeroizing;

fn encode(text: &str) -> Result<QrCode, String> {
    QrCode::new(text.as_bytes()).map_err(|e| format!("could not create the QR code: {e}"))
}

/// The QR side length (module count, without the quiet zone) and its contents row by row:
/// "1" dark, "0" light. Used by the web page, which draws it on a canvas.
pub fn modules(text: &str) -> Result<(usize, String), String> {
    let code = encode(text)?;
    let cells = code
        .to_colors()
        .into_iter()
        .map(|color| if color == Color::Dark { '1' } else { '0' })
        .collect();
    Ok((code.width(), cells))
}

/// A QR drawn with block characters for a DARK terminal (the Windows Terminal and PowerShell
/// default): light modules are drawn as full blocks, so a scanner sees dark modules on a light
/// background.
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
