use std::io::{Cursor, Read};
use std::path::Path;

use image::ImageReader;
use laravel::http::UploadedFile;
use laravel::model::{create, model};
use laravel::str::{self, Str};
use laravel::time::Timestamp;
use laravel::{db, storage, task};

use crate::config::filesystems::MEDIA_DISK;
use crate::config::media::{self as limits, UploadLimits};

mod cropped_image;
mod variant;

pub use cropped_image::{CroppedImage, ValidCrop};

pub use variant::render_variant;

/// The collection of every uploaded document, the folder of the media disk it is written to, as eraCms PHP `docs`.
pub const DOCS: &str = "docs";
/// The collection of every uploaded image, as eraCms PHP `images`.
pub const IMAGES: &str = "images";
const CROPPED_IMAGES: &str = "cropped-images";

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
    fn accepts(&self, media: &Media) -> bool {
        self.collection == media.collection_name
            && self.limits.extensions.iter().any(|ext| {
                *ext == media.file_ext || matches!((*ext, media.file_ext.as_str()), ("jpg", "jpeg") | ("jpeg", "jpg"))
            })
            && media.size <= self.limits.max_kilobytes as u64 * 1024
            && self
                .limits
                .max_dimension
                .is_none_or(|max| media.width.zip(media.height).is_some_and(|(w, h)| w.max(h) <= max))
    }

    /// Whether the upload's content is an OLE compound file and the field accepts Word documents.
    pub(crate) fn is_ole_document(&self, file: &UploadedFile) -> bool {
        file.content_type() == Some("application/x-ole-storage") && self.limits.extensions.contains(&"doc")
    }

    // Laravel inspects only the first 8 KiB. A Word file's OLE directory can be farther into the file.
    pub(crate) async fn is_word_document_in_ole(&self, file: &UploadedFile) -> laravel::Result<bool> {
        if !self.is_ole_document(file) || file.size() > self.limits.max_kilobytes as u64 * 1024 {
            return Ok(false);
        }

        let bytes = file.bytes().await?;
        Ok(task::spawn_blocking(move || {
            let Ok(mut compound) = cfb::CompoundFile::open(Cursor::new(bytes)) else {
                return false;
            };
            let Ok(mut stream) = compound.open_stream("WordDocument") else {
                return false;
            };

            // The Word binary file header starts with the FIB identifier 0xA5EC.
            let mut signature = [0; 2];
            stream.read_exact(&mut signature).is_ok() && signature == 0xA5EC_u16.to_le_bytes()
        })
        .await?)
    }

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
    pub(crate) fn is_image(&self) -> bool {
        matches!(self.collection_name.as_str(), IMAGES | CROPPED_IMAGES)
    }

    /// Writes an upload already validated against the field's limits to the media disk and records it.
    pub async fn upload(file: &UploadedFile, field: UploadField) -> laravel::Result<Media> {
        let dimensions = match field.limits.max_dimension {
            Some(_) => image_dimensions(file).await?,
            None => None,
        };
        let (extension, mime_type) = if field.is_word_document_in_ole(file).await? {
            ("doc", Some("application/msword"))
        } else {
            (file.extension().unwrap_or_default(), file.content_type())
        };
        let incoming = Incoming {
            client_name: file.client_name(),
            extension,
            size: file.size(),
            mime_type,
            dimensions,
            content: Content::Upload(file),
        };

        Self::store(incoming, field).await
    }

    /// Writes an image the Admin User cropped, already validated, to the media disk and records it.
    pub async fn store_cropped(image: &CroppedImage, folder: &'static str) -> laravel::Result<Media> {
        let incoming = Incoming {
            client_name: &image.name,
            extension: image.extension,
            size: image.bytes.len() as u64,
            mime_type: Some(image.mime_type),
            dimensions: Some((image.width, image.height)),
            content: Content::Bytes(&image.bytes),
        };

        // A crop is reserved for its form even before the Example has been saved.
        let field = UploadField {
            collection: CROPPED_IMAGES,
            ..UploadField::image(folder)
        };
        Self::store(incoming, field).await
    }

    /// Stores a file the application ships, such as sample content, as an upload to `field` would be.
    pub(crate) async fn store_bytes(
        name: &str,
        bytes: &'static [u8],
        mime_type: &str,
        field: UploadField,
    ) -> laravel::Result<Media> {
        let dimensions = match field.limits.max_dimension {
            Some(_) => Some(
                ImageReader::new(Cursor::new(bytes))
                    .with_guessed_format()?
                    .into_dimensions()?,
            ),
            None => None,
        };
        let incoming = Incoming {
            client_name: name,
            extension: name.rsplit('.').next().unwrap_or_default(),
            size: bytes.len() as u64,
            mime_type: Some(mime_type),
            dimensions,
            content: Content::Bytes(bytes),
        };

        Self::store(incoming, field).await
    }

    async fn store(incoming: Incoming<'_>, field: UploadField) -> laravel::Result<Media> {
        let extension = incoming.extension;
        let directory = format!("{}/{}", field.collection, field.folder);
        let stem = file_stem(&directory, incoming.client_name, extension);
        let disk = storage::disk(MEDIA_DISK)?;
        let mut name = format!("{stem}.{extension}");
        loop {
            let path = format!("{directory}/{name}");
            if disk.missing(&path).await? {
                let result = db::transaction(async |_| {
                    let media = create!(Media {
                        collection_name: field.collection,
                        disk: MEDIA_DISK,
                        file_name: path.as_str(),
                        file_ext: extension,
                        size: incoming.size,
                        mime_type: incoming
                            .mime_type
                            .map(|mime_type| shortened(mime_type, COLUMN_LENGTH).to_owned()),
                        original_name: shortened(incoming.client_name, COLUMN_LENGTH),
                        width: incoming.dimensions.map(|(width, _)| width),
                        height: incoming.dimensions.map(|(_, height)| height),
                    })
                    .await?;
                    match incoming.content {
                        Content::Upload(file) => {
                            file.store_as(directory.as_str(), name.as_str())
                                .disk(MEDIA_DISK)
                                .await?;
                        }
                        Content::Bytes(bytes) => disk.put(&path, bytes).await?,
                    }
                    Ok(media)
                })
                .await;
                match result {
                    Err(error) if db::is_unique_violation(&error) => {}
                    result => return result,
                }
            }
            name = format!("{}-{stem}.{extension}", random_prefix());
        }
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

/// A file about to be stored, from an upload or a crop.
struct Incoming<'a> {
    client_name: &'a str,
    extension: &'a str,
    size: u64,
    mime_type: Option<&'a str>,
    dimensions: Option<(u32, u32)>,
    content: Content<'a>,
}

enum Content<'a> {
    Upload(&'a UploadedFile),
    Bytes(&'a [u8]),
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

fn file_stem(directory: &str, client_name: &str, extension: &str) -> String {
    let stem = Path::new(client_name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default()
        .ascii()
        .slug();
    let room = COLUMN_LENGTH.saturating_sub(directory.len() + extension.len() + PREFIX_LENGTH + 2);
    let stem = shortened(&stem, room).trim_end_matches('-');
    let stem = if stem.is_empty() { "file" } else { stem };

    stem.to_owned()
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

pub(crate) fn attachment_rules(
    request: &laravel::http::Request,
    rules: laravel::validation::Rules,
) -> laravel::Result<laravel::validation::Rules> {
    use crate::models::Article;
    use laravel::validation::{DatabaseRules, Rule};
    let article: Option<u64> = request.route("article").and_then(|id| id.parse().ok());
    let example: Option<u64> = request.route("example").and_then(|id| id.parse().ok());
    Ok(rules
        .field(
            "image_media_id",
            (
                Rule::exists(Media::id)
                    .filter(Media::collection_name.eq(IMAGES))
                    .message("media.missing"),
                Rule::unique(crate::models::Example::image_media_id)
                    .ignore(example)
                    .message("media.taken"),
                Rule::unique(crate::models::Example::image_crop_media_id).message("media.taken"),
                Rule::unique(Article::image_media_id)
                    .ignore(article)
                    .message("media.taken"),
            ),
        )
        .field(
            "doc_media_id",
            (
                Rule::exists(Media::id)
                    .filter(Media::collection_name.eq(DOCS))
                    .message("media.missing"),
                Rule::unique(crate::models::Example::doc_media_id)
                    .ignore(example)
                    .message("media.taken"),
                Rule::unique(Article::doc_media_id)
                    .ignore(article)
                    .message("media.taken"),
            ),
        ))
}
/// A stored media the save replaced or removed loses its row, and its file once the save commits.
pub(crate) async fn delete_unless_kept(stored: Option<u64>, kept: Option<u64>) -> laravel::Result<()> {
    let Some(stored) = stored.filter(|stored| Some(*stored) != kept) else {
        return Ok(());
    };
    if let Some(media) = Media::find(stored).await? {
        media.delete().await?;
    }

    Ok(())
}

/// Only new attachments must meet today's limits. An edit can keep an older file.
pub(crate) async fn validate_attachments<S: crate::admin_form::AdminSection>(
    image: Option<u64>,
    doc: Option<u64>,
    article: Option<u64>,
    example: Option<u64>,
) -> laravel::Result<()> {
    use crate::models::{Article, Example};
    if let Some(id) = image
        && (Media::query()
            .filter(Media::id.eq(id) & Media::collection_name.eq(CROPPED_IMAGES))
            .exists()
            .await?
            || Example::query()
                .filter(Example::image_crop_media_id.eq(id))
                .exists()
                .await?)
    {
        return Err(laravel::validation::InvalidInput::new()
            .with("image_media_id", "media.taken")
            .into());
    }
    for (field, id, article_column, example_column) in [
        (
            "image_media_id",
            image,
            Article::image_media_id,
            Example::image_media_id,
        ),
        ("doc_media_id", doc, Article::doc_media_id, Example::doc_media_id),
    ] {
        let Some(id) = id else { continue };
        let articles = Article::query()
            .filter(article_column.eq(id))
            .pluck(Article::id)
            .await?;
        let examples = Example::query()
            .filter(example_column.eq(id))
            .pluck(Example::id)
            .await?;
        if articles.iter().any(|&owner| Some(owner) != article) || examples.iter().any(|&owner| Some(owner) != example)
        {
            return Err(laravel::validation::InvalidInput::new()
                .with(field, "media.taken")
                .into());
        }
        if articles.is_empty() && examples.is_empty() {
            let upload = S::field_spec().get(field).expect("declared upload field");
            let media = Media::find(id).await?.filter(|media| upload.accepts(media));
            if media.is_none() {
                return Err(laravel::validation::InvalidInput::new()
                    .with(field, "media.incompatible")
                    .into());
            }
        }
    }
    Ok(())
}
