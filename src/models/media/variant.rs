//! The cached variants of a stored image the admin shows, after eraCms PHP `era_image_url` with the presets of
//! `config/eraCms/image.php`.

use std::io::Cursor;

use fast_image_resize::images::Image;
use fast_image_resize::{PixelType, ResizeOptions, Resizer};
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ExtendedColorType, ImageDecoder, ImageEncoder, ImageReader, RgbImage};
use laravel::{storage, task};

use super::{IMAGES, Media};
use crate::config::media::{IMAGE_PRESETS, ImagePreset};

const WHITE: u16 = 255;

impl Media {
    /// The URL of the image's `preset` variant, made from the original on first use and reused afterwards; `None`, with
    /// a log entry, when it can be neither made nor cached, so that a broken image or a full disk never blocks the form.
    pub async fn variant_url(&self, preset: ImagePreset) -> Option<String> {
        match self.cached_variant_url(preset).await {
            Ok(url) => Some(url),
            Err(error) => {
                tracing::error!(media = self.id, preset = preset.name, %error, "Cannot make the image variant");
                None
            }
        }
    }

    async fn cached_variant_url(&self, preset: ImagePreset) -> laravel::Result<String> {
        let disk = storage::disk(&self.disk)?;
        let path = self.variant_path(preset);
        if disk.missing(&path).await? {
            disk.put(&path, self.render(preset).await?).await?;
        }

        disk.url(&path).await
    }

    /// `images/cache/<folder>/<name>-<id>-<preset>.jpg`: the name keeps its extension so that `foto.png` and `foto.jpg`
    /// never share a variant, and the id stops a later upload reusing the name from showing a leftover variant.
    pub fn variant_path(&self, preset: ImagePreset) -> String {
        let collection = &self.collection_name;
        let within = self
            .file_name
            .strip_prefix(&format!("{collection}/"))
            .unwrap_or(&self.file_name);

        format!("{collection}/cache/{within}-{}-{}.jpg", self.id, preset.name)
    }

    pub(super) async fn delete_variants(&self) -> laravel::Result<()> {
        if self.collection_name != IMAGES {
            return Ok(());
        }
        let disk = storage::disk(&self.disk)?;
        for preset in IMAGE_PRESETS {
            disk.delete(&self.variant_path(preset)).await?;
        }

        Ok(())
    }

    async fn render(&self, preset: ImagePreset) -> laravel::Result<Vec<u8>> {
        let original = storage::disk(&self.disk)?.get(&self.file_name).await?;

        task::spawn_blocking(move || render_variant(&original, preset)).await?
    }
}

/// The `preset` variant of an image file as a JPEG: turned as its EXIF orientation says, its first frame only, on a
/// white matte, never enlarged.
pub fn render_variant(original: &[u8], preset: ImagePreset) -> laravel::Result<Vec<u8>> {
    let mut decoder = ImageReader::new(Cursor::new(original))
        .with_guessed_format()?
        .into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);

    let image = DynamicImage::ImageRgb8(on_white(image));
    let (width, height) = variant_size(image.width(), image.height(), preset);
    let mut variant = Image::new(width, height, PixelType::U8x3);
    Resizer::new().resize(&image, &mut variant, &ResizeOptions::new().fit_into_destination(None))?;

    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, preset.quality).write_image(
        variant.buffer(),
        width,
        height,
        ExtendedColorType::Rgb8,
    )?;

    Ok(jpeg)
}

/// Flattens transparency onto white, as the `matte` of eraCms PHP: a JPEG has no alpha and would turn it black.
fn on_white(image: DynamicImage) -> RgbImage {
    let image = image.into_rgba8();

    RgbImage::from_fn(image.width(), image.height(), |x, y| {
        let [red, green, blue, alpha] = image.get_pixel(x, y).0;
        let alpha = u16::from(alpha);
        let blend = |channel: u8| ((u16::from(channel) * alpha + WHITE * (WHITE - alpha)) / WHITE) as u8;

        [blend(red), blend(green), blend(blue)].into()
    })
}

/// The box a preset fills, shrunk to the original where the original is smaller.
fn variant_size(width: u32, height: u32, preset: ImagePreset) -> (u32, u32) {
    let (width, height) = (f64::from(width), f64::from(height));
    let scaled = |side: f64, scale: f64| ((side * scale).round() as u32).max(1);

    match preset.height {
        Some(box_height) => {
            let scale = (f64::from(preset.width) / width)
                .max(f64::from(box_height) / height)
                .min(1.0);
            (
                preset.width.min(scaled(width, scale)),
                box_height.min(scaled(height, scale)),
            )
        }
        None => {
            let scale = (f64::from(preset.width) / width).min(1.0);
            (scaled(width, scale), scaled(height, scale))
        }
    }
}
