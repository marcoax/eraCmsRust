//! Gallery Media: the images and documents owned by one record, uploaded from its Media tab and deleted with it.

use laravel::db::{self, AssertSqlSafe, Builder};
use laravel::model::create;
use laravel::validation::InvalidInput;

use super::{Media, MediaTranslation};
use crate::config::website_locales::WebsiteLocales;
use crate::models::{Domain, DomainBuilder, TranslationBuilder};

/// The Domain whose values are the categories of a Gallery Media, as eraCms PHP.
pub const IMAGE_CATEGORY_DOMAIN: &str = "imagetype";
/// The `imagetype` value of the images the website shows in a grid.
pub const MEDIA_GALLERY_CATEGORY: &str = "media gallery";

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

/// Every `imagetype` value with its title and whether it is active: a media keeps the name of a hidden category.
pub async fn image_categories() -> laravel::Result<Vec<(u64, String, bool)>> {
    Domain::query()
        .filter(Domain::domain.eq(IMAGE_CATEGORY_DOMAIN))
        .titles_with(Domain::is_active)
        .await
}

/// Refuses, on the form's `field`, a category that is not an active `imagetype` value.
pub async fn check_image_category(field: &'static str, category: u64) -> laravel::Result<()> {
    let known = Domain::query()
        .by_domain(IMAGE_CATEGORY_DOMAIN)
        .filter(Domain::id.eq(category))
        .exists()
        .await?;
    if !known {
        return Err(InvalidInput::new().with(field, "media.unknownCategory").into());
    }

    Ok(())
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
