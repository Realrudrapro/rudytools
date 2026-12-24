//! Qraft local QR generation and image decoding.

mod ui;

pub use ui::QraftWorkspace;

use qrcode::{Color, QrCode};
use std::path::Path;

/// Generates a boolean matrix where `true` cells are dark QR modules.
pub fn generate_matrix(text: &str) -> Result<Vec<Vec<bool>>, String> {
    if text.trim().is_empty() {
        return Err("Enter text or a URL to encode.".to_owned());
    }
    let code = QrCode::new(text.as_bytes()).map_err(|error| error.to_string())?;
    let width = code.width();
    Ok((0..width)
        .map(|y| (0..width).map(|x| code[(x, y)] == Color::Dark).collect())
        .collect())
}

/// Decodes QR payloads from a local PNG or JPEG file.
pub fn decode_image(path: &Path) -> Result<Vec<String>, String> {
    let reader = image::ImageReader::open(path)
        .map_err(|error| format!("Could not open image: {error}"))?
        .with_guessed_format()
        .map_err(|error| format!("Could not identify image format: {error}"))?;
    let (width, height) = reader
        .into_dimensions()
        .map_err(|error| format!("Could not read image dimensions: {error}"))?;
    if width > 10_000 || height > 10_000 || u64::from(width) * u64::from(height) > 40_000_000 {
        return Err("Image exceeds the 40-megapixel QR decoding limit.".to_owned());
    }
    let image = image::open(path)
        .map_err(|error| format!("Could not open image: {error}"))?
        .to_luma8();
    let mut prepared = rqrr::PreparedImage::prepare(image);
    let grids = prepared.detect_grids();
    let mut decoded = Vec::new();
    for grid in grids {
        let (_, text) = grid
            .decode()
            .map_err(|error| format!("Could not decode QR code: {error}"))?;
        decoded.push(text);
    }
    if decoded.is_empty() {
        return Err("No QR code was found in the selected image.".to_owned());
    }
    Ok(decoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_square_qr_matrix_and_rejects_empty_payload() {
        let matrix = generate_matrix("https://example.test").unwrap();
        assert!(!matrix.is_empty());
        assert!(matrix.iter().all(|row| row.len() == matrix.len()));
        assert!(generate_matrix(" ").is_err());
    }

    #[test]
    fn decodes_a_generated_local_png() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("generated.png");
        qrcode::QrCode::new("RudyTools local QR")
            .unwrap()
            .render::<image::Luma<u8>>()
            .min_dimensions(240, 240)
            .build()
            .save(&path)
            .unwrap();

        assert_eq!(
            decode_image(&path).unwrap(),
            ["RudyTools local QR".to_owned()]
        );
    }
}
