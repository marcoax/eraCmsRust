use std::path::Path;

use image::ImageReader;
use laravel::http::UploadedFile;
use laravel::model::{create, model};
use laravel::str::{self, Str};
use laravel::time::Timestamp;
use laravel::{storage, task};

use crate::config::filesystems::MEDIA_DISK;
use crate::config::media::{self as limits, UploadLimits};

mod variant;

pub use variant::render_variant;

/// The collection of every uploaded document, the folder of the media disk it is written to, as eraCms PHP `docs`.
pub const DOCS: &str = "docs";
/// The collection of every uploaded image, as eraCms PHP `images`.
pub const IMAGES: &str = "images";

/// The length of the media table's string columns.
const COLUMN_LENGTH: usize = 255;
/// The `12345-` a taken name gets in front.
const PREFIX_LENGTH: usize = 6;

/// An uploaded file, as ADR 0001 keeps every upload: a content refers to it by id and owns it as Attached Media.
#[model(table = "media")]
pub struct Media {
    pub id: u64,
    pub collection_name: String,
    pub disk: String,
    /// The path on the disk, such as `docs/articles/brochure.pdf`.
    pub file_name: String,
    pub file_ext: String,
    pub size: u64,
    pub mime_type: Option<String>,
    /// The name of the file on the Admin User's computer.
    pub original_name: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A field of an Admin Section that takes an upload: the collection it fills, its folder and its limits.
#[derive(Debug, Clone, Copy)]
pub struct UploadField {
    pub collection: &'static str,
    /// The model's folder within the collection, as eraCms PHP `getMediaFolder`.
    pub folder: &'static str,
    pub limits: UploadLimits,
}

impl UploadField {
    pub const fn document(folder: &'static str) -> Self {
        Self {
            collection: DOCS,
            folder,
            limits: limits::DOCUMENTS,
        }
    }

    pub const fn image(folder: &'static str) -> Self {
        Self {
            collection: IMAGES,
            folder,
            limits: limits::IMAGES,
        }
    }
}

impl Media {
    /// Writes an upload already validated against the field's limits to the media disk and records it.
    pub async fn upload(file: &UploadedFile, field: UploadField) -> laravel::Result<Media> {
        let extension = file.extension().unwrap_or_default().to_owned();
        let directory = format!("{}/{}", field.collection, field.folder);
        let name = free_name(&directory, file.client_name(), &extension).await?;
        let dimensions = match field.limits.max_dimension {
            Some(_) => image_dimensions(file).await?,
            None => None,
        };
        let file_name = file.store_as(directory, name).disk(MEDIA_DISK).await?;

        create!(Media {
            collection_name: field.collection,
            disk: MEDIA_DISK,
            file_name: file_name,
            file_ext: extension,
            size: file.size(),
            mime_type: file
                .content_type()
                .map(|mime_type| shortened(mime_type, COLUMN_LENGTH).to_owned()),
            original_name: shortened(file.client_name(), COLUMN_LENGTH),
            width: dimensions.map(|(width, _)| width),
            height: dimensions.map(|(_, height)| height),
        })
        .await
    }

    /// The name the file is shown with: its own, without the folders.
    pub fn name(&self) -> &str {
        self.file_name.rsplit('/').next().unwrap_or(&self.file_name)
    }

    pub async fn url(&self) -> laravel::Result<String> {
        storage::disk(&self.disk)?.url(&self.file_name).await
    }

    /// Removes the file and its cached variants from the disk: the listener of `Deleted<Media>` calls it once the row
    /// is gone.
    pub async fn delete_file(&self) -> laravel::Result<()> {
        self.delete_variants().await?;
        storage::disk(&self.disk)?.delete(&self.file_name).await
    }
}

/// The width and height an image file declares, read from its header alone; `None` for a file that is no image.
pub async fn image_dimensions(file: &UploadedFile) -> laravel::Result<Option<(u32, u32)>> {
    let path = file.path().to_owned();

    task::spawn_blocking(move || -> laravel::Result<_> {
        let reader = ImageReader::open(path)?.with_guessed_format()?;
        Ok(reader.into_dimensions().ok())
    })
    .await?
}

/// eraCms PHP `MediaFileUpload::fileName`: the slug of the posted name with the extension of the content, behind a
/// random five-digit prefix while a file on the disk already has that name; the slug is cut so that the whole path,
/// prefix included, fits its column.
async fn free_name(directory: &str, client_name: &str, extension: &str) -> laravel::Result<String> {
    let disk = storage::disk(MEDIA_DISK)?;
    let stem = Path::new(client_name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default()
        .ascii()
        .slug();
    let room = COLUMN_LENGTH.saturating_sub(directory.len() + extension.len() + PREFIX_LENGTH + 2);
    let stem = shortened(&stem, room).trim_end_matches('-');
    let stem = if stem.is_empty() { "file" } else { stem };

    let mut name = format!("{stem}.{extension}");
    while disk.exists(&format!("{directory}/{name}")).await? {
        name = format!("{}-{stem}.{extension}", random_prefix());
    }

    Ok(name)
}

fn shortened(text: &str, max_chars: usize) -> &str {
    let end = text
        .char_indices()
        .nth(max_chars)
        .map_or(text.len(), |(index, _)| index);

    &text[..end]
}

fn random_prefix() -> u128 {
    10_000 + str::uuid().as_u128() % 90_000
}
