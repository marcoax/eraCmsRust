use laravel::model::{Fill, create, update};

use super::{Social, SocialInput};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{self, AdminForm, AdminFormProcessor, AdminSection, FormField};
use crate::models::AdminUser;

/// eraCms PHP `Social::getFieldSpec()`. `description` is never drawn in the form.
impl AdminForm for Social {
    type Input = SocialInput;

    async fn fields(social: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let uploads = admin_form::media_uploads(social).await?;

        Ok(Self::field_spec().form_fields_with(uploads))
    }

    async fn create_record(input: SocialInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: SocialInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

#[derive(Fill)]
#[fills(Social)]
pub struct SocialValues {
    title: String,
    icon: Option<String>,
    link: Option<String>,
    image_media_id: Option<u64>,
    sort: Option<i32>,
    is_active: bool,
}

impl AdminFormProcessor for Social {
    type Prepared = SocialValues;

    async fn prepare(record: Option<&Self>, input: SocialInput, _: &AdminUser) -> laravel::Result<SocialValues> {
        let spec = Self::field_spec();
        Ok(SocialValues {
            title: spec.submitted_text("title", input.title)?,
            icon: Some(spec.submitted_text("icon", input.icon)?),
            link: Some(spec.submitted_text("link", input.link)?),
            image_media_id: resolve_optional(input.image_media_id, record.and_then(|social| social.image_media_id)),
            sort: resolve_optional(input.sort, record.and_then(|social| social.sort)),
            is_active: input.is_active,
        })
    }

    fn media_claims(values: &SocialValues) -> Vec<(&'static str, Option<u64>)> {
        vec![("image_media_id", values.image_media_id)]
    }

    async fn insert(values: &SocialValues) -> laravel::Result<Self> {
        create!(Social { ..values }).await
    }

    async fn change(&mut self, values: &SocialValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }
}
