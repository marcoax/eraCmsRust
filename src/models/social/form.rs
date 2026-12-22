use laravel::db;
use laravel::model::{create, update};

use super::{ICON, LINK, Social, SocialInput, TITLE};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{self, AdminForm, AdminSection, FormField};
use crate::models::AdminUser;
use crate::models::media::claim_media;

/// eraCms PHP `Social::getFieldSpec()`. `description` is never drawn in the form.
impl AdminForm for Social {
    type Input = SocialInput;

    async fn fields(social: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let spec = Self::field_spec();
        let stored = social.and_then(|social| social.image_media_id);
        let image = admin_form::media_upload(Self::SECTION, "image_media_id", &spec, stored).await?;

        Ok(spec.form_fields_with([("image_media_id", image)]))
    }

    async fn create_record(mut input: SocialInput, _: &AdminUser) -> laravel::Result<Self> {
        let title = TITLE.require("title", input.title.take())?;
        let icon = ICON.require("icon", input.icon.take())?;
        let link = LINK.require("link", input.link.take())?;
        let image = resolve_optional(input.image_media_id, None);

        db::transaction(async |_| {
            claim_media::<Self>(None, &[("image_media_id", image)]).await?;
            create!(Social {
                title: title,
                icon: Some(icon),
                link: Some(link),
                ..input
            })
            .await
        })
        .await
    }

    async fn update_record(mut self, mut input: SocialInput, _: &AdminUser) -> laravel::Result<()> {
        let title = TITLE.require("title", input.title.take())?;
        let icon = ICON.require("icon", input.icon.take())?;
        let link = LINK.require("link", input.link.take())?;
        let image = resolve_optional(input.image_media_id, self.image_media_id);

        db::transaction(async |_| {
            claim_media::<Self>(Some(self.id), &[("image_media_id", image)]).await?;
            update!(self {
                title: title,
                icon: Some(icon),
                link: Some(link),
                ..input
            })
            .await
        })
        .await
    }
}
