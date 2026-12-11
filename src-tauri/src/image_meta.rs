use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::imageops::FilterType;
use image::{ImageFormat, ImageReader};
use sha2::{Digest, Sha256};

use crate::models::Orientation;

#[derive(Debug, Clone)]
pub struct ImageMeta {
    pub sha256: String,
    pub width: u32,
    pub height: u32,
    pub file_size: u64,
    pub format: String,
    pub ext: String,
    pub orientation: Orientation,
    pub bytes: Vec<u8>,
}

pub fn format_to_ext(fmt: ImageFormat) -> (&'static str, &'static str) {
    match fmt {
        ImageFormat::Jpeg => ("JPG", "jpg"),
        ImageFormat::Png => ("PNG", "png"),
        ImageFormat::WebP => ("WEBP", "webp"),
        ImageFormat::Bmp => ("BMP", "bmp"),
        _ => ("IMG", "jpg"),
    }
}

pub fn classify_orientation(width: u32, height: u32) -> Orientation {
    if width > height {
        Orientation::Landscape
    } else if height > width {
        Orientation::Portrait
    } else {
        Orientation::Square
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

/// Reads an image file (including extensionless Windows cache files) and inspects
/// format, dimensions, orientation, and SHA-256 hash without full pixel decode.
pub fn inspect_image(path: &Path) -> Result<ImageMeta, String> {
    let meta = fs::metadata(path).map_err(|e| format!("Failed to stat {}: {e}", path.display()))?;
    if !meta.is_file() {
        return Err(format!("Not a file: {}", path.display()));
    }
    let file_size = meta.len();
    // Skip tiny placeholder files (< 4 KB) early before reading/decoding.
    if file_size < 4096 {
        return Err("File too small to be a wallpaper".to_string());
    }

    let bytes = fs::read(path).map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
    inspect_image_bytes(bytes)
}

pub fn inspect_image_bytes(bytes: Vec<u8>) -> Result<ImageMeta, String> {
    let file_size = bytes.len() as u64;
    if file_size < 4096 {
        return Err("Image buffer too small".to_string());
    }

    let fmt = image::guess_format(&bytes).map_err(|e| format!("Unsupported image format: {e}"))?;
    match fmt {
        ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP | ImageFormat::Bmp => {}
        _ => return Err("Unsupported image format".to_string()),
    }

    let reader = ImageReader::with_format(Cursor::new(&bytes), fmt);
    let (width, height) = reader
        .into_dimensions()
        .map_err(|e| format!("Failed to read image dimensions: {e}"))?;

    let sha256 = sha256_hex(&bytes);
    let (format_name, ext) = format_to_ext(fmt);

    Ok(ImageMeta {
        sha256,
        width,
        height,
        file_size,
        format: format_name.to_string(),
        ext: ext.to_string(),
        orientation: classify_orientation(width, height),
        bytes,
    })
}

pub fn expected_thumb_path(thumbs_dir: &Path, sha256: &str) -> PathBuf {
    thumbs_dir.join(format!("{sha256}.jpg"))
}

pub fn get_or_create_thumbnail_bytes(
    source_path: &Path,
    sha256: &str,
    thumbs_dir: &Path,
) -> Result<Vec<u8>, String> {
    let is_valid_sha = sha256.len() == 64 && sha256.chars().all(|c| c.is_ascii_hexdigit());
    if !is_valid_sha {
        return Err("Invalid sha256 thumbnail key".to_string());
    }

    let thumb_path = expected_thumb_path(thumbs_dir, sha256);
    if let Ok(cached) = fs::read(&thumb_path) {
        return Ok(cached);
    }

    let raw = fs::read(source_path)
        .map_err(|e| format!("Failed to read {}: {e}", source_path.display()))?;
    let fmt = image::guess_format(&raw).map_err(|e| format!("Guess format failed: {e}"))?;
    let img = ImageReader::with_format(Cursor::new(&raw), fmt)
        .decode()
        .map_err(|e| format!("Decode failed: {e}"))?;

    let resized = if img.width() > 560 || img.height() > 560 {
        img.resize(560, 560, FilterType::Triangle)
    } else {
        img
    };

    let mut jpeg_buf = Vec::new();
    resized
        .to_rgb8()
        .write_to(&mut Cursor::new(&mut jpeg_buf), ImageFormat::Jpeg)
        .map_err(|e| format!("Encode thumbnail failed: {e}"))?;

    let _ = fs::create_dir_all(thumbs_dir);
    let tmp_path = thumbs_dir.join(format!("{sha256}.{}.tmp.jpg", std::process::id()));
    if fs::write(&tmp_path, &jpeg_buf).is_ok() {
        let _ = fs::rename(&tmp_path, &thumb_path);
    }

    Ok(jpeg_buf)
}

pub fn sniff_mime_type(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg"
    } else if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
        "image/png"
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else if bytes.starts_with(b"BM") {
        "image/bmp"
    } else {
        "application/octet-stream"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, RgbImage};

    #[test]
    fn test_orientation_and_mime() {
        assert_eq!(classify_orientation(3840, 2160), Orientation::Landscape);
        assert_eq!(classify_orientation(1080, 1920), Orientation::Portrait);
        assert_eq!(classify_orientation(1024, 1024), Orientation::Square);
        assert_eq!(sniff_mime_type(&[0xFF, 0xD8, 0xFF, 0xE0]), "image/jpeg");
        assert_eq!(
            sniff_mime_type(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]),
            "image/png"
        );
    }

    #[test]
    fn test_inspect_and_thumbnail_roundtrip() {
        let mut big = RgbImage::new(1200, 800);
        for (x, y, p) in big.enumerate_pixels_mut() {
            *p = image::Rgb([(x % 255) as u8, (y % 255) as u8, ((x + y) % 255) as u8]);
        }
        let mut buf = Vec::new();
        DynamicImage::ImageRgb8(big)
            .write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)
            .expect("encode textured png");

        let meta = inspect_image_bytes(buf.clone()).expect("inspect png");
        assert_eq!(meta.width, 1200);
        assert_eq!(meta.height, 800);
        assert_eq!(meta.format, "PNG");
        assert_eq!(meta.orientation, Orientation::Landscape);

        let tmp = std::env::temp_dir().join("wallpick_test_thumbs");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        let src_file = tmp.join("source.png");
        fs::write(&src_file, &buf).unwrap();

        let thumb_bytes =
            get_or_create_thumbnail_bytes(&src_file, &meta.sha256, &tmp).expect("create thumb");
        assert_eq!(sniff_mime_type(&thumb_bytes), "image/jpeg");
        assert!(expected_thumb_path(&tmp, &meta.sha256).exists());
        let _ = fs::remove_dir_all(&tmp);
    }
}
