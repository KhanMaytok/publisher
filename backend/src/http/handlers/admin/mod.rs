pub mod novels;

use std::io::Cursor;

use image::codecs::webp::WebPEncoder;
use image::imageops::FilterType;
use image::ImageReader;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::{storage, str};

/// Covers display at most at 21rem wide, so 720×1080 is already 2x for high-density screens.
const COVER_WIDTH: u32 = 720;
const COVER_HEIGHT: u32 = 1080;
/// Reject absurd source dimensions before decoding, which would allocate a huge bitmap.
const COVER_MAX_SIDE: u32 = 8000;

#[laravel::auth::page(home)]
pub async fn dashboard() -> Redirect {
    Redirect::to("/admin/novels")
}

pub async fn store_cover(file: UploadedFile) -> laravel::Result<String> {
    let source = file.bytes().await?.to_vec();
    let webp = to_webp(&source).map_err(|message| laravel::abort_with(422, message))?;

    let path = format!("covers/{}.webp", str::random(40));
    storage::disk("public")?.put(&path, webp).await?;

    // shortcut: the public disk is served at /storage; update this if the mount moves.
    Ok(format!("/storage/{path}"))
}

pub fn cover_path(cover: &str) -> Option<&str> {
    cover.strip_prefix("/storage/")
}

fn to_webp(source: &[u8]) -> Result<Vec<u8>, &'static str> {
    const INVALID: &str = "La portada no es una imagen válida.";

    let reader = ImageReader::new(Cursor::new(source))
        .with_guessed_format()
        .map_err(|_| INVALID)?;
    let (width, height) = reader.into_dimensions().map_err(|_| INVALID)?;

    if width > COVER_MAX_SIDE || height > COVER_MAX_SIDE {
        return Err("La portada tiene dimensiones demasiado grandes.");
    }

    let image = image::load_from_memory(source).map_err(|_| INVALID)?;
    let image = if image.width() > COVER_WIDTH || image.height() > COVER_HEIGHT {
        image.resize(COVER_WIDTH, COVER_HEIGHT, FilterType::Lanczos3)
    } else {
        image
    };

    let mut webp = Vec::new();
    WebPEncoder::new_lossless(&mut webp)
        .encode(image.as_bytes(), image.width(), image.height(), image.color().into())
        .map_err(|_| INVALID)?;

    Ok(webp)
}

#[cfg(test)]
mod tests {
    use image::{DynamicImage, RgbImage};

    use super::{COVER_HEIGHT, COVER_WIDTH, to_webp};

    fn jpeg_like(width: u32, height: u32) -> Vec<u8> {
        let image = DynamicImage::ImageRgb8(RgbImage::from_fn(width, height, |x, y| {
            image::Rgb([(x % 255) as u8, (y % 255) as u8, ((x + y) % 255) as u8])
        }));
        let mut png = Vec::new();
        image
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        png
    }

    #[test]
    fn large_covers_are_scaled_down_to_the_display_size() {
        let webp = to_webp(&jpeg_like(1440, 2160)).unwrap();
        let decoded = image::load_from_memory(&webp).unwrap();

        assert_eq!(webp[0..4], *b"RIFF");
        assert_eq!(webp[8..12], *b"WEBP");
        assert!(decoded.width() <= COVER_WIDTH);
        assert!(decoded.height() <= COVER_HEIGHT);
    }

    #[test]
    fn small_covers_keep_their_size() {
        let webp = to_webp(&jpeg_like(320, 480)).unwrap();
        let decoded = image::load_from_memory(&webp).unwrap();

        assert_eq!((decoded.width(), decoded.height()), (320, 480));
    }

    #[test]
    fn non_images_are_rejected() {
        assert!(to_webp(b"definitely not an image").is_err());
    }
}
