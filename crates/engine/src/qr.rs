//! Local QR-code generation for insertion and export.
//!
//! Codes are generated on this device with QR error correction level M. PNG modules are drawn
//! on whole pixels with the standard four-module quiet zone; SVG output uses a single compact
//! path and escapes its optional caption.

use image::ImageEncoder;
use qrcode::{Color, EcLevel, QrCode};

/// Four clear modules around the symbol, as required for reliable scanning.
pub const QUIET_ZONE: usize = 4;
/// Dialog sizes in centimetres.
pub const SIZES_CM: [f32; 3] = [3.0, 4.0, 6.0];
/// Dialog colour choices: black, navy, dark red and dark green.
pub const COLOURS: [[u8; 3]; 4] = [[0, 0, 0], [0x0e, 0x2f, 0x84], [0x7a, 0x1f, 0x1f], [0x1f, 0x5f, 0x3a]];
/// Target PNG width for inserted and saved codes.
pub const PNG_TARGET: u32 = 1000;
/// Long text still encodes, but is hard to scan at ordinary sizes.
pub const LONG_TEXT: usize = 1000;

/// Why the requested code could not be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QrError {
    Empty,
    TooLong,
    ImageEncoding,
}

impl QrError {
    /// A concise user-facing reason.
    pub fn message(self) -> &'static str {
        match self {
            Self::Empty => "Type or paste a link",
            Self::TooLong => "This text is too long for a QR code",
            Self::ImageEncoding => "The QR image could not be encoded",
        }
    }
}

/// The QR modules, in row-major order, without the quiet zone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matrix {
    pub side: usize,
    dark: Vec<bool>,
}

impl Matrix {
    /// Is a module at (x, y) dark? Out-of-bounds coordinates are light.
    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        x < self.side && y < self.side && self.dark[y * self.side + x]
    }

    /// The full width including both sides of the quiet zone.
    pub fn width(&self) -> usize {
        self.side + 2 * QUIET_ZONE
    }
}

/// Whitespace around entered content is ignored.
pub fn clean(text: &str) -> &str {
    text.trim()
}

/// Encode text at QR error-correction level M.
pub fn matrix(text: &str) -> Result<Matrix, QrError> {
    let text = clean(text);
    if text.is_empty() {
        return Err(QrError::Empty);
    }
    let code = QrCode::with_error_correction_level(text.as_bytes(), EcLevel::M).map_err(|_| QrError::TooLong)?;
    let side = code.width();
    let dark = code.to_colors().into_iter().map(|color| color == Color::Dark).collect();
    Ok(Matrix { side, dark })
}

/// Scale in whole pixels per QR module so the output is at least `target` pixels wide.
pub fn scale_for(matrix: &Matrix, target: u32) -> u32 {
    (target / matrix.width() as u32).max(1)
}

/// Render the matrix to RGBA with a white quiet zone and background.
pub fn rgba(matrix: &Matrix, foreground: [u8; 3], scale: u32) -> image::RgbaImage {
    let scale = scale.max(1);
    let side = matrix.width() as u32 * scale;
    image::RgbaImage::from_fn(side, side, |x, y| {
        let (mx, my) = ((x / scale) as usize, (y / scale) as usize);
        let dark = mx >= QUIET_ZONE && my >= QUIET_ZONE && matrix.is_dark(mx - QUIET_ZONE, my - QUIET_ZONE);
        if dark { image::Rgba([foreground[0], foreground[1], foreground[2], 255]) } else { image::Rgba([255, 255, 255, 255]) }
    })
}

/// Encode a code as a crisp PNG.
pub fn png(text: &str, foreground: [u8; 3], target: u32) -> Result<Vec<u8>, QrError> {
    let code = matrix(text)?;
    let image = rgba(&code, foreground, scale_for(&code, target));
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(image.as_raw(), image.width(), image.height(), image::ExtendedColorType::Rgba8)
        .map_err(|_| QrError::ImageEncoding)?;
    Ok(bytes)
}

/// Make a compact SVG with one path for the code and an optional line of text beneath it.
pub fn svg(text: &str, foreground: [u8; 3], caption: Option<&str>) -> Result<String, QrError> {
    let code = matrix(text)?;
    let side = code.width();
    let caption = caption.map(clean).filter(|value| !value.is_empty());
    let height = side + if caption.is_some() { 3 } else { 0 };
    let mut path = String::new();
    for y in 0..code.side {
        let mut x = 0;
        while x < code.side {
            if code.is_dark(x, y) {
                let start = x;
                while x < code.side && code.is_dark(x, y) {
                    x += 1;
                }
                path.push_str(&format!("M{} {}h{}v1h-{}z", start + QUIET_ZONE, y + QUIET_ZONE, x - start, x - start));
            } else {
                x += 1;
            }
        }
    }
    let colour = format!("#{:02X}{:02X}{:02X}", foreground[0], foreground[1], foreground[2]);
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {side} {height}\" width=\"{}\" height=\"{}\" shape-rendering=\"crispEdges\">\n<rect width=\"{side}\" height=\"{height}\" fill=\"#FFFFFF\"/>\n<path fill=\"{colour}\" d=\"{path}\"/>\n",
        side * 10,
        height * 10
    );
    if let Some(caption) = caption {
        let escaped = caption.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
        let caption_width = ((caption.chars().count() as f32 * 1.1).min(side as f32 - 2.0)).max(1.0);
        out.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"2\" fill=\"{colour}\" textLength=\"{caption_width}\" lengthAdjust=\"spacingAndGlyphs\">{escaped}</text>\n",
            side as f32 / 2.0,
            side as f32 - 0.5
        ));
    }
    out.push_str("</svg>\n");
    Ok(out)
}

/// A safe suggested file name for a web URL or e-mail address.
pub fn file_stem(text: &str) -> String {
    let text = clean(text);
    let lower = text.to_ascii_lowercase();
    let host = if let Some(at) = lower.find("://") {
        let rest = &text[at + 3..];
        let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let authority = rest[..end].rsplit('@').next().unwrap_or(&rest[..end]);
        Some(authority.split(':').next().unwrap_or(authority).to_string())
    } else {
        let address = lower.strip_prefix("mailto:").map(|_| &text[7..]).unwrap_or(text);
        address.contains('@').then(|| address.rsplit('@').next().unwrap_or("").split(['?', '/']).next().unwrap_or("").to_string())
    };
    let host: String = host.unwrap_or_default().chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-')).collect();
    let host = host.trim_matches(['.', '-']);
    if host.is_empty() { "qr-code".into() } else { format!("qr-{host}") }
}

/// Convert centimetres to PowerPoint points.
pub fn cm_to_pt(cm: f32) -> f32 {
    cm * 72.0 / 2.54
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::*;

    #[test]
    fn known_text_makes_a_matrix_and_png_with_a_quiet_zone() {
        let code = matrix(" https://example.com ").expect("a short URL fits");
        assert_eq!(code.width(), code.side + 8);
        let png = png("https://example.com", [0, 0, 0], 1000).expect("PNG encoding succeeds");
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    }

    #[test]
    fn empty_content_and_unsafe_svg_text_are_handled() {
        assert_eq!(matrix("  "), Err(QrError::Empty));
        let svg = svg("hello <world>", [0, 0, 0], Some("<hello & goodbye>")).expect("SVG encoding succeeds");
        assert!(svg.contains("&lt;hello &amp; goodbye&gt;"));
    }
}
