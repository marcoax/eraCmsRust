//! The order of one list of a record's Media tab, as eraCms PHP `AjaxMediaListController::updateMediaSortList`.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::ValidRequest;

use super::gallery_media::tab_section;
use crate::admin_form::{AdminForm, Galleries, galleries};
use crate::models::{AdminUser, DOCS, IMAGES, Media, gallery_of};

const STEP: i32 = 10;

/// Every media of the list, in its new order.
#[laravel::input]
#[validate(anyone)]
pub struct GalleryOrder {
    #[validate(required, max_items(1000))]
    media: Vec<u64>,
}

/// A media that is not the record's own in that list makes the whole order not found, and nothing moves.
pub async fn update<S: AdminForm>(
    Authenticated(user): Authenticated<AdminUser>,
    Bound(record): Bound<S>,
    order: ValidRequest<GalleryOrder>,
) -> laravel::Result<Json<Galleries>> {
    let (order, request) = order.into_parts();
    let section = tab_section(&user, &record).await?;
    let tab = section.actions.media_tab;
    let collection = match request.route("collection") {
        Some(IMAGES) if tab.images => IMAGES,
        Some(DOCS) if tab.documents => DOCS,
        _ => laravel::abort!(404),
    };

    db::transaction(async |_| {
        let mut media = gallery_of(section.routes.key, record.id())
            .filter(Media::collection_name.eq(collection))
            .get()
            .await?
            .into_iter()
            .collect::<Vec<_>>();
        let mut position = 0;
        for id in &order.media {
            let index = media.iter().position(|media| media.id == *id).or_abort(404)?;
            let mut media = media.swap_remove(index);
            position += STEP;
            update!(media { sort: position }).await?;
        }

        Ok(())
    })
    .await?;

    Ok(Json(galleries(section, record.id()).await?))
}
