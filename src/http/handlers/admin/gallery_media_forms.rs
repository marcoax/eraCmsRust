//! The edit form of one Gallery Media, opened in a modal from the Media tab, as eraCms PHP
//! `AdminAttachedMediaController`. Whoever can edit the record saves every field, the publication included.

use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::ValidRequest;

use super::gallery_media::{own_media, tab_section};
use super::website_locales;
use crate::admin_form::{AdminForm, Galleries, ModalForm, galleries};
use crate::models::{AdminUser, MediaInput};

pub async fn edit<S: AdminForm>(
    Authenticated(user): Authenticated<AdminUser>,
    Bound(record): Bound<S>,
    request: Request,
) -> laravel::Result<Json<ModalForm>> {
    let section = tab_section(&user, &record).await?;
    let media = own_media(section, record.id(), &request).await?;

    Ok(Json(ModalForm {
        fields: media.form_fields().await?,
        values: media.form_values().await?,
        locales: website_locales(),
    }))
}

/// Answers the tab's two lists as they now are.
pub async fn update<S: AdminForm>(
    Authenticated(user): Authenticated<AdminUser>,
    Bound(record): Bound<S>,
    input: ValidRequest<MediaInput>,
) -> laravel::Result<Json<Galleries>> {
    let (input, request) = input.into_parts();
    let section = tab_section(&user, &record).await?;
    let media = own_media(section, record.id(), &request).await?;
    media.update_metadata(input).await?;

    Ok(Json(galleries(section, record.id()).await?))
}
