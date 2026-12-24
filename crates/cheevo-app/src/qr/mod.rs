//! A QR code as text: two modules per character cell, for any terminal.

use qrcode::render::unicode::Dense1x2;
use qrcode::{EcLevel, QrCode};

#[cfg(test)]
mod tests;

/// The lines of `address` as a QR code, dark on light; `None` when it is too long for one.
/// Draw them black on white: a scanner needs the contrast and the margin.
pub fn lines(address: &str) -> Option<Vec<String>> {
    let code = QrCode::with_error_correction_level(address, EcLevel::L).ok()?;
    let text = code
        .render::<Dense1x2>()
        .dark_color(Dense1x2::Dark)
        .light_color(Dense1x2::Light)
        .quiet_zone(true)
        .build();
    Some(text.lines().map(str::to_owned).collect())
}
