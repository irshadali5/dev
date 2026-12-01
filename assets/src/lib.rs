use image::{DynamicImage, ImageFormat};
use std::path::{Path, PathBuf};
use std::sync::Once;
use thiserror::Error;
use walkdir::WalkDir;

static JXL_HOOK_INIT: Once = Once::new();

fn ensure_jxl_decoder_registered() {
    JXL_HOOK_INIT.call_once(|| {
        jxl_image_rs_integration::register_image_decoding_hook();
    });
}

#[derive(Error, Debug)]
pub enum AssetError {
    #[error("IO Error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Image Error: {0}")]
    Image(#[from] image::ImageError),
    #[error("JPEG XL Decode Error: {0}")]
    JxlDecode(String),
    #[error("WebP Encoding Error")]
    WebPEncode,
    #[error("Task join error: {0}")]
    Join(String),
}

#[derive(Clone, Debug)]
pub struct AssetOptimizer {
    base_dir: PathBuf,
}

impl AssetOptimizer {
    pub fn new(base_dir: PathBuf) -> Self {
        Self { base_dir }
    }

    /// Decodes a JPEG XL (`.jxl`) file using pure-Rust `jxl-rs` (`jxl-image-rs-integration`)
    /// into an 8-bit `Rgb8` or `Rgba8` `DynamicImage` compatible with the WebP pipeline.
    pub fn decode_jxl(path: &Path) -> Result<DynamicImage, AssetError> {
        let bytes = std::fs::read(path)?;
        Self::decode_jxl_bytes(&bytes)
    }

    /// Decodes raw JPEG XL bytes into an 8-bit `Rgb8` or `Rgba8` `DynamicImage`.
    pub fn decode_jxl_bytes(bytes: &[u8]) -> Result<DynamicImage, AssetError> {
        ensure_jxl_decoder_registered();
        if bytes.is_empty() {
            return Err(AssetError::JxlDecode("Empty JXL input".to_string()));
        }

        let reader = image::ImageReader::new(std::io::Cursor::new(bytes))
            .with_guessed_format()
            .map_err(|e| AssetError::JxlDecode(e.to_string()))?;

        // Reject clearly non-JXL payloads when decoding via decode_jxl_bytes
        if let Some(fmt) = reader.format() {
            if matches!(
                fmt,
                ImageFormat::Png
                    | ImageFormat::Jpeg
                    | ImageFormat::Gif
                    | ImageFormat::WebP
                    | ImageFormat::Bmp
            ) {
                return Err(AssetError::JxlDecode(format!(
                    "Expected JPEG XL bitstream, got {:?}",
                    fmt
                )));
            }
        }

        let decoded = reader
            .decode()
            .map_err(|e| AssetError::JxlDecode(e.to_string()))?;

        Ok(Self::normalize_for_webp(decoded))
    }

    fn normalize_for_webp(img: DynamicImage) -> DynamicImage {
        if img.color().has_alpha() {
            DynamicImage::ImageRgba8(img.to_rgba8())
        } else {
            DynamicImage::ImageRgb8(img.to_rgb8())
        }
    }

    /// Recursively processes all supported raster images in the base directory.
    pub async fn process_all(&self) -> Result<(), AssetError> {
        ensure_jxl_decoder_registered();
        let base_dir = self.base_dir.clone();

        tokio::task::spawn_blocking(move || {
            for entry in WalkDir::new(&base_dir).into_iter().filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_file() {
                    if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                        if matches!(
                            ext.to_ascii_lowercase().as_str(),
                            "png" | "jpg" | "jpeg" | "jxl"
                        ) {
                            if let Err(err) = Self::process_image(path) {
                                tracing::warn!(
                                    path = %path.display(),
                                    error = %err,
                                    "Failed to optimize image asset"
                                );
                            }
                        }
                    }
                }
            }
        })
        .await
        .map_err(|e| AssetError::Join(e.to_string()))?;

        Ok(())
    }

    fn process_image(path: &Path) -> Result<(), AssetError> {
        let parent = path.parent().unwrap_or(Path::new(""));
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("image");

        let orig_out = parent.join(format!("{stem}.webp"));
        let thumb_out = parent.join(format!("{stem}-thumb.webp"));
        let mobile_out = parent.join(format!("{stem}-mobile.webp"));
        let desktop_out = parent.join(format!("{stem}-desktop.webp"));

        // Skip expensive image decoding when all WebP derivatives already exist.
        if orig_out.exists() && thumb_out.exists() && mobile_out.exists() && desktop_out.exists() {
            return Ok(());
        }

        let is_jxl = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|e| e.eq_ignore_ascii_case("jxl"))
            .unwrap_or(false);

        let img = if is_jxl {
            Self::decode_jxl(path)?
        } else {
            Self::normalize_for_webp(image::open(path)?)
        };

        Self::save_webp(&img, &orig_out)?;

        if !thumb_out.exists() {
            let thumb = img.resize(256, 256, image::imageops::FilterType::Lanczos3);
            Self::save_webp(&thumb, &thumb_out)?;
        }

        if !mobile_out.exists() {
            let mobile = img.resize(768, 768, image::imageops::FilterType::Lanczos3);
            Self::save_webp(&mobile, &mobile_out)?;
        }

        if !desktop_out.exists() {
            let desktop = img.resize(1920, 1920, image::imageops::FilterType::Lanczos3);
            Self::save_webp(&desktop, &desktop_out)?;
        }

        Ok(())
    }

    fn save_webp(img: &DynamicImage, output_path: &Path) -> Result<(), AssetError> {
        if output_path.exists() {
            return Ok(());
        }

        let encoder = webp::Encoder::from_image(img).map_err(|_| AssetError::WebPEncode)?;
        let webp_memory = encoder.encode(85.0);
        std::fs::write(output_path, &*webp_memory)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_jxl_invalid_bytes_returns_err_without_panicking() {
        assert!(AssetOptimizer::decode_jxl_bytes(&[]).is_err());
        assert!(AssetOptimizer::decode_jxl_bytes(b"not a valid jxl image").is_err());
        // Truncated bare JXL codestream signature
        assert!(AssetOptimizer::decode_jxl_bytes(&[0xFF, 0x0A, 0x00]).is_err());
    }

    #[test]
    fn test_decode_jxl_missing_file_returns_err() {
        let missing = std::env::temp_dir().join("nonexistent_asset_test_image.jxl");
        assert!(AssetOptimizer::decode_jxl(&missing).is_err());
    }

    #[tokio::test]
    async fn test_process_all_generates_webp_and_handles_corrupt_jxl() {
        let dir = std::env::temp_dir().join(format!("assets_jxl_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp test dir");

        // Write a valid 4x4 PNG
        let png_path = dir.join("sample.png");
        let img = image::RgbaImage::from_pixel(4, 4, image::Rgba([40, 120, 220, 255]));
        DynamicImage::ImageRgba8(img)
            .save(&png_path)
            .expect("save sample png");

        // Write a corrupt .jxl file to verify graceful error handling (no panic)
        let bad_jxl = dir.join("corrupt.jxl");
        std::fs::write(&bad_jxl, [0xFF, 0x0A, 0xDE, 0xAD, 0xBE, 0xEF])
            .expect("write corrupt jxl");

        let optimizer = AssetOptimizer::new(dir.clone());
        optimizer.process_all().await.expect("process_all succeeds");

        assert!(dir.join("sample.webp").exists());
        assert!(dir.join("sample-thumb.webp").exists());
        assert!(dir.join("sample-mobile.webp").exists());
        assert!(dir.join("sample-desktop.webp").exists());
        assert!(!dir.join("corrupt.webp").exists());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
