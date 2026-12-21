use laravel::model::{create, update};

use super::{ICON, LINK, Social, SocialInput, TITLE};
use crate::admin_form::{AdminForm, AdminSection, FormField};
use crate::models::AdminUser;

/// eraCms PHP `Social::getFieldSpec()`. The image upload waits for both #158 and the shared media ownership and
/// cleanup (no issue yet); `description` is never drawn there.
impl AdminForm for Social {
    type Input = SocialInput;

    async fn fields(_: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec().form_fields())
    }

    async fn create_record(mut input: SocialInput, _: &AdminUser) -> laravel::Result<Self> {
        let title = TITLE.require("title", input.title.take())?;
        let icon = ICON.require("icon", input.icon.take())?;
        let link = LINK.require("link", input.link.take())?;
        create!(Social {
            title: title,
            icon: Some(icon),
            link: Some(link),
            ..input
        })
        .await
    }

    async fn update_record(mut self, mut input: SocialInput, _: &AdminUser) -> laravel::Result<()> {
        let title = TITLE.require("title", input.title.take())?;
        let icon = ICON.require("icon", input.icon.take())?;
        let link = LINK.require("link", input.link.take())?;
        update!(self {
            title: title,
            icon: Some(icon),
            link: Some(link),
            ..input
        })
        .await?;
        Ok(())
    }
}
