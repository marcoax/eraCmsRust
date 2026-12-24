//! Gallery Media: the images and documents owned by one record, uploaded from its Media tab and deleted with it.

use laravel::db::{self, AssertSqlSafe, Builder};
use laravel::model::{BelongsTo, create, model};
use laravel::time::Timestamp;

use super::Media;
use crate::config::website_locales::WebsiteLocales;
use crate::models::translated_text::translation_model;

/// The Domain whose values are the categories of a Gallery Media, as eraCms PHP.
pub const IMAGE_CATEGORY_DOMAIN: &str = "imagetype";

translation_model! {
    record: Media,
    translation: MediaTranslation(media_id, media),
    text_fields: { alt, description, },
}

/// The record a new Gallery Media belongs to.
#[derive(Debug, Clone, Copy)]
pub struct GalleryUpload {
    pub section: &'static str,
    pub table: &'static str,
    pub record: u64,
    pub category: Option<u64>,
}

impl GalleryUpload {
    /// Holds the record until the transaction ends, so that its deletion cannot miss the new media; 404 once it is gone.
    pub(super) async fn lock_record(&self) -> laravel::Result<()> {
        let (table, record) = (self.table, self.record);
        let locked = db::default_connection()?
            .query(AssertSqlSafe(format!(
                "UPDATE \"{table}\" SET id = id WHERE id = {record}"
            )))
            .update()
            .await?;
        if locked == 0 {
            laravel::abort!(404);
        }

        Ok(())
    }
}

/// The Gallery Media of one record, images and documents together.
pub fn gallery_of(section: &str, record: u64) -> Builder<Media> {
    Media::query().filter(Media::owner_section.eq(section) & Media::owner_id.eq(record))
}

impl Media {
    /// A new Gallery Media takes its file name as its title in the Primary Locale.
    pub(super) async fn title_after_its_file(&self) -> laravel::Result<()> {
        let locales = laravel::config();
        create!(MediaTranslation {
            media_id: self.id,
            locale: locales.section::<WebsiteLocales>().primary.clone(),
            title: self.name().to_owned(),
        })
        .await?;

        Ok(())
    }
}
