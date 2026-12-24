//! The Gallery Media of a record's Media tab, each action saved at once, as eraCms PHP
//! `AjaxUploadifiveMediaController`, `AjaxMediaListController::updateImagePublication` and `AdminAttachedMediaController`.
//! Every answer is the tab's two lists as they now are.

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::model::update;
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{InvalidInput, Rules, ValidRequest, ValidatesRequest};

use super::media::file_rules;
use crate::admin_form::{AdminForm, Galleries, PUBLISHERS, galleries};
use crate::admin_list::{ListSection, Sections};
use crate::models::{
    AdminUser, Domain, DomainBuilder, GalleryUpload, IMAGE_CATEGORY_DOMAIN, IMAGES, Media, UploadField, gallery_of,
};

#[laravel::input]
pub struct GalleryFile {
    file: UploadedFile,
    /// The category the upload is given, in a section whose media have one.
    category: Option<u64>,
}

/// The route's `access` middleware has already asked whether the Admin User can edit the record.
impl ValidatesRequest for GalleryFile {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let section = request_section(request).await?;
        let field = gallery_field(section, &self.file);

        Ok(rules.field("file", file_rules(&self.file, field).await?))
    }
}

/// The limits the file is held to: the documents' for anything that is no image, in a tab that lists documents.
fn gallery_field(section: &ListSection, file: &UploadedFile) -> UploadField {
    let tab = section.actions.media_tab;
    let is_image = file.content_type().is_some_and(|mime| mime.starts_with("image/"));
    if tab.images && (is_image || !tab.documents) {
        UploadField::image(section.routes.key)
    } else {
        UploadField::document(section.routes.key)
    }
}

async fn request_section(request: &Request) -> laravel::Result<&'static ListSection> {
    let registry = laravel::resolve::<Sections>().await?;
    let key = request.uri().path().split('/').nth(3).or_abort(404)?;

    registry.find(key).or_abort(404)
}

pub(super) async fn tab_section<S: AdminForm>(user: &AdminUser, record: &S) -> laravel::Result<&'static ListSection> {
    let registry = laravel::resolve::<Sections>().await?;
    let section = registry.find(S::SECTION).or_abort(404)?;
    if !section.actions.media_tab.is_shown() {
        laravel::abort!(404);
    }
    S::authorize_targets(user, &[record.id()]).await?;

    Ok(section)
}

pub async fn store<S: AdminForm>(
    Authenticated(user): Authenticated<AdminUser>,
    Bound(record): Bound<S>,
    upload: ValidRequest<GalleryFile>,
) -> laravel::Result<Json<Galleries>> {
    let (upload, _) = upload.into_parts();
    let section = tab_section(&user, &record).await?;
    let category = upload.category.filter(|_| section.actions.media_tab.categories);
    if let Some(category) = category {
        let known = Domain::query()
            .by_domain(IMAGE_CATEGORY_DOMAIN)
            .filter(Domain::id.eq(category))
            .exists()
            .await?;
        if !known {
            return Err(InvalidInput::new().with("category", "media.unknownCategory").into());
        }
    }
    let gallery = GalleryUpload {
        section: section.routes.key,
        table: section.routes.table,
        record: record.id(),
        category,
    };
    Media::upload_to_gallery(&upload.file, gallery_field(section, &upload.file), gallery).await?;

    Ok(Json(galleries(section, record.id()).await?))
}

#[laravel::input]
#[validate(anyone)]
pub struct Publication {
    is_active: bool,
}

/// Publishes or hides an image.
pub async fn update<S: AdminForm>(
    Authenticated(user): Authenticated<AdminUser>,
    Bound(record): Bound<S>,
    publication: ValidRequest<Publication>,
) -> laravel::Result<Json<Galleries>> {
    let (publication, request) = publication.into_parts();
    let section = tab_section(&user, &record).await?;
    if !PUBLISHERS.allows(&user) {
        laravel::abort!(403);
    }
    let mut media = own_media(section, record.id(), &request).await?;
    if media.collection_name != IMAGES {
        laravel::abort!(404);
    }
    update!(media {
        is_active: publication.is_active
    })
    .await?;

    Ok(Json(galleries(section, record.id()).await?))
}

pub async fn destroy<S: AdminForm>(
    Authenticated(user): Authenticated<AdminUser>,
    Bound(record): Bound<S>,
    request: Request,
) -> laravel::Result<Json<Galleries>> {
    let section = tab_section(&user, &record).await?;
    own_media(section, record.id(), &request).await?.delete().await?;

    Ok(Json(galleries(section, record.id()).await?))
}

/// The media the path names, only if it is the record's own.
async fn own_media(section: &ListSection, record: u64, request: &Request) -> laravel::Result<Media> {
    let id: u64 = request.route("media").and_then(|id| id.parse().ok()).or_abort(404)?;

    gallery_of(section.routes.key, record)
        .filter(Media::id.eq(id))
        .first_or_fail()
        .await
}
