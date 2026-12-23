use laravel::prelude::route;
use serde::Serialize;

use super::AdminSection;
use super::fields::FieldKind;
use crate::config::media as presets;
use crate::field_spec::FieldSpec;
use crate::http::handlers::admin::media;
use crate::models::{IMAGES, Media};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageCrop {
    /// The key the new crop is posted under.
    pub cropped: &'static str,
    /// What the dropzone lets through, by MIME type.
    pub accept: Vec<&'static str>,
    pub extensions: &'static [&'static str],
    pub cropper: Cropper,
    /// The crop the record holds now.
    pub stored: Option<StoredFile>,
}

/// The crop box and the image it gives, as eraCms PHP `DataCropper::clientConfig`.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cropper {
    pub aspect_ratio: f32,
    pub width: u32,
    pub height: u32,
    /// What fills the part of the box the image leaves empty.
    pub fill_color: &'static str,
}

/// eraCms PHP `DataCropper`'s defaults: a white 400 px square.
pub const SQUARE_CROPPER: Cropper = Cropper {
    aspect_ratio: 1.0,
    width: 400,
    height: 400,
    fill_color: "#ffffff",
};

/// What an upload field sends and to where, and the file its record holds.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaUpload {
    pub upload_url: String,
    /// What the dropzone lets through, by MIME type; the server checks the content against `extensions`.
    pub accept: Vec<&'static str>,
    pub extensions: &'static [&'static str],
    pub max_kilobytes: usize,
    /// The longest side an image may have, in pixels.
    pub max_dimension: Option<u32>,
    /// The file the record holds now.
    pub stored: Option<StoredFile>,
}

/// A file a record holds, as eraCms PHP `saved-file.blade.php` shows it.
#[derive(Debug, Clone, Serialize)]
pub struct StoredFile {
    pub name: String,
    /// What View opens: the `medium` variant of an image, in the preview dialog, or the file itself, in a new tab.
    pub url: Option<String>,
    /// The `admin` variant of an image, which opens the preview dialog too.
    pub thumbnail: Option<String>,
}

/// The upload field `key` of `section`, its stored file read from `media_id`: an image field when its limits take
/// images, a document field otherwise.
pub async fn media_upload(
    section: &str,
    key: &str,
    spec: &FieldSpec,
    media_id: Option<u64>,
) -> laravel::Result<FieldKind> {
    let upload = spec
        .get(key)
        .ok_or_else(|| laravel::Error::msg(format!("Missing {section}.{key} field")))?;

    let stored = stored(media_id).await?;

    let field = MediaUpload {
        upload_url: route!(media::store, section, key)?,
        accept: upload.limits.accept(),
        extensions: upload.limits.extensions,
        max_kilobytes: upload.limits.max_kilobytes,
        max_dimension: upload.limits.max_dimension,
        stored,
    };

    Ok(match upload.collection {
        IMAGES => FieldKind::ImageUpload(field),
        _ => FieldKind::DocumentUpload(field),
    })
}

/// The upload controls of the saved `record`, or of a new one, for `FieldSpec::form_fields_with`: one for every column
/// of `ATTACHED_MEDIA` the field spec declares an upload for, each showing the file of its own column.
pub async fn media_uploads<S: AdminSection>(record: Option<&S>) -> laravel::Result<Vec<(&'static str, FieldKind)>> {
    let spec = S::field_spec();
    let mut uploads = Vec::new();
    for column in S::ATTACHED_MEDIA {
        let key = column.name();
        if spec.get(key).is_some() {
            let stored = record.and_then(|record| *column.get(record));
            uploads.push((key, media_upload(S::SECTION, key, &spec, stored).await?));
        }
    }

    Ok(uploads)
}

/// The image crop field whose new crop is posted as `cropped`, its stored crop read from `media_id`.
pub async fn image_crop(cropped: &'static str, cropper: Cropper, media_id: Option<u64>) -> laravel::Result<FieldKind> {
    let stored = stored(media_id).await?;

    Ok(FieldKind::ImageCrop(ImageCrop {
        cropped,
        accept: presets::IMAGES.accept(),
        extensions: presets::IMAGES.extensions,
        cropper,
        stored,
    }))
}

async fn stored(media_id: Option<u64>) -> laravel::Result<Option<StoredFile>> {
    let media = match media_id {
        Some(id) => Media::find(id).await?,
        None => None,
    };

    match media {
        Some(media) => Ok(Some(stored_file(&media).await?)),
        None => Ok(None),
    }
}

async fn stored_file(media: &Media) -> laravel::Result<StoredFile> {
    let variants = if media.is_image() {
        match media.variant_url(presets::ADMIN).await {
            Some(thumbnail) => media
                .variant_url(presets::MEDIUM)
                .await
                .map(|preview| (thumbnail, preview)),
            None => None,
        }
    } else {
        None
    };
    let (thumbnail, url) = match variants {
        Some((thumbnail, preview)) => (Some(thumbnail), Some(preview)),
        None if media.is_image() => (None, None),
        None => (None, Some(media.url().await?)),
    };

    Ok(StoredFile {
        name: media.name().to_owned(),
        url,
        thumbnail,
    })
}
