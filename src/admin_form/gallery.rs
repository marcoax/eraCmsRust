//! The Media tab of a saved record, after eraCms PHP `form_media_upload`, `media_images` and `media_docs`: what the
//! page draws, and the deletion of a record with its Gallery Media.

use std::collections::HashMap;

use laravel::db;
use laravel::prelude::*;
use serde::Serialize;

use super::AdminSection;
use crate::admin_list::{ActionAvailability, ListSection, MediaTab};
use crate::config::media::{self as limits, UploadLimits};
use crate::models::{AdminUser, DOCS, Domain, IMAGE_CATEGORY_DOMAIN, IMAGES, Media, TranslationBuilder, gallery_of};

/// Who, among those who can edit the record, may publish or hide its images.
pub const PUBLISHERS: ActionAvailability = ActionAvailability::WithRoles(&["su", "admin"]);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GalleryTab {
    pub upload_url: String,
    pub images_order_url: Option<String>,
    pub documents_order_url: Option<String>,
    pub accept: Vec<&'static str>,
    pub extensions: Vec<&'static str>,
    pub max_kilobytes: usize,
    pub max_dimension: Option<u32>,
    /// `None` when the section's media have no category.
    pub categories: Option<Vec<Category>>,
    pub can_publish: bool,
    pub lists: Galleries,
}

#[derive(Serialize)]
pub struct Category {
    id: u64,
    title: String,
}

/// The two lists of a tab, each empty when the section does not show it.
#[derive(Serialize)]
pub struct Galleries {
    images: Vec<GalleryItem>,
    documents: Vec<GalleryItem>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GalleryItem {
    id: u64,
    title: String,
    file_name: String,
    extension: String,
    size: u64,
    category_id: Option<u64>,
    category: Option<String>,
    published: bool,
    /// What View opens, as `StoredFile::url`.
    url: Option<String>,
    thumbnail: Option<String>,
    /// Where the publication is saved and the media deleted.
    action_url: String,
}

/// The upload limits of a tab that shows these lists: a kind with no list is refused.
pub fn upload_limits(tab: MediaTab) -> (Vec<&'static str>, Vec<&'static str>, UploadLimits) {
    let kinds: Vec<UploadLimits> = [(tab.images, limits::IMAGES), (tab.documents, limits::DOCUMENTS)]
        .into_iter()
        .filter_map(|(shown, kind)| shown.then_some(kind))
        .collect();
    let extensions = kinds.iter().flat_map(|kind| kind.extensions).copied().collect();
    let accept = kinds.iter().flat_map(UploadLimits::accept).collect();
    let widest = if tab.images { limits::IMAGES } else { limits::DOCUMENTS };

    (accept, extensions, widest)
}

pub async fn gallery_tab(section: &ListSection, record: u64, actor: &AdminUser) -> laravel::Result<Option<GalleryTab>> {
    let tab = section.actions.media_tab;
    if !tab.is_shown() {
        return Ok(None);
    }
    let (accept, extensions, limits) = upload_limits(tab);
    let categories = match tab.categories {
        true => Some(
            image_categories()
                .await?
                .into_iter()
                .filter(|(_, _, active)| *active)
                .map(|(id, title, _)| Category { id, title })
                .collect(),
        ),
        false => None,
    };
    let url = gallery_url(section, record)?;

    Ok(Some(GalleryTab {
        images_order_url: tab.images.then(|| format!("{url}/order/{IMAGES}")),
        documents_order_url: tab.documents.then(|| format!("{url}/order/{DOCS}")),
        upload_url: url,
        accept,
        extensions,
        max_kilobytes: limits.max_kilobytes,
        max_dimension: limits.max_dimension,
        categories,
        can_publish: PUBLISHERS.allows(actor),
        lists: galleries(section, record).await?,
    }))
}

/// Every `imagetype` value, the hidden ones too: a media keeps the name of its category.
async fn image_categories() -> laravel::Result<Vec<(u64, String, bool)>> {
    Domain::query()
        .filter(Domain::domain.eq(IMAGE_CATEGORY_DOMAIN))
        .titles_with(Domain::is_active)
        .await
}

/// The address of the record's galleries, below its edit page, as `register_gallery_routes` declares it.
fn gallery_url(section: &ListSection, record: u64) -> laravel::Result<String> {
    let form = section.routes.form.as_ref().or_abort(404)?;

    Ok(format!("{}/gallery", (form.edit)(record)?))
}

/// The lists in their order: media without a position first, as PHP's database sorts them.
pub async fn galleries(section: &ListSection, record: u64) -> laravel::Result<Galleries> {
    let tab = section.actions.media_tab;
    let mut media = gallery_of(section.routes.key, record)
        .with(Media::translation)
        .get()
        .await?;
    media.sort_by_key(|media| (media.sort, media.id));

    let mut lists = Galleries {
        images: Vec::new(),
        documents: Vec::new(),
    };
    let url = gallery_url(section, record)?;
    let categories: HashMap<u64, String> = image_categories()
        .await?
        .into_iter()
        .map(|(id, title, _)| (id, title))
        .collect();
    for media in &media {
        let list = match media.collection_name.as_str() {
            IMAGES if tab.images => &mut lists.images,
            DOCS if tab.documents => &mut lists.documents,
            _ => continue,
        };
        list.push(item(&url, &categories, media).await?);
    }

    Ok(lists)
}

async fn item(url: &str, categories: &HashMap<u64, String>, media: &Media) -> laravel::Result<GalleryItem> {
    let title = (*media.translation)
        .as_ref()
        .map_or_else(|| media.name(), |text| &text.title);
    let (thumbnail, view) = if media.is_image() {
        (
            media.variant_url(limits::ADMIN).await,
            media.variant_url(limits::MEDIUM).await,
        )
    } else {
        (None, Some(media.url().await?))
    };

    Ok(GalleryItem {
        id: media.id,
        title: title.to_owned(),
        file_name: media.name().to_owned(),
        extension: media.file_ext.clone(),
        size: media.size,
        category_id: media.media_category_id,
        category: media.media_category_id.and_then(|id| categories.get(&id).cloned()),
        published: media.is_active,
        url: view,
        thumbnail,
        action_url: format!("{url}/{}", media.id),
    })
}

/// Deletes the record under its section's rules and, in the same transaction, its Gallery Media: their files go only
/// once it commits.
pub async fn delete_with_gallery<S: AdminSection>(record: S) -> laravel::Result<()> {
    let id = record.id();
    db::transaction(async move |_| {
        record.delete_record().await?;
        for media in gallery_of(S::SECTION, id).get().await? {
            media.delete().await?;
        }

        Ok(())
    })
    .await
}
