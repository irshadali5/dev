use image::DynamicImage;
use std::path::{Path, PathBuf};
use thiserror::Error;
use walkdir::WalkDir;

#[derive(Error, Debug)]
pub enum AssetError {
    #[error("IO Error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Image Error: {0}")]
    Image(#[from] image::ImageError),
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

    /// Recursively processes all images in the base directory.
    pub async fn process_all(&self) -> Result<(), AssetError> {
        let base_dir = self.base_dir.clone();

        tokio::task::spawn_blocking(move || {
            for entry in WalkDir::new(&base_dir).into_iter().filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_file() {
                    if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                        if matches!(ext.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg") {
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

        let img = image::open(path)?;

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
