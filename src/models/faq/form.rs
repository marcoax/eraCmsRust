use laravel::model::{Fill, create, update};
use serde_json::{Map, Value};

use super::{Faq, FaqInput};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{self, AdminForm, AdminFormProcessor, AdminSection, FormField, FormTexts};
use crate::models::AdminUser;

impl AdminForm for Faq {
    type Input = FaqInput;

    async fn fields(faq: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let uploads = admin_form::media_uploads(faq).await?;

        Ok(Self::field_spec().form_fields_with(uploads))
    }

    async fn extra_values(faq: Option<&Faq>) -> laravel::Result<Map<String, Value>> {
        Faq::text_form_values(faq).await
    }
}

#[derive(Fill)]
#[fills(Faq)]
pub struct FaqValues {
    image_media_id: Option<u64>,
    sort: Option<i32>,
    is_active: bool,
}

impl AdminFormProcessor for Faq {
    type Prepared = FaqValues;

    const TEXTS: Option<FormTexts<Self>> = Some(FormTexts::FORM);

    async fn prepare(record: Option<&Self>, input: FaqInput, _: &AdminUser) -> laravel::Result<FaqValues> {
        Ok(FaqValues {
            image_media_id: resolve_optional(input.image_media_id, record.and_then(|faq| faq.image_media_id)),
            sort: resolve_optional(input.sort, record.and_then(|faq| faq.sort)),
            is_active: input.is_active,
        })
    }

    fn media_claims(values: &FaqValues) -> Vec<(&'static str, Option<u64>)> {
        vec![("image_media_id", values.image_media_id)]
    }

    async fn insert(values: &FaqValues) -> laravel::Result<Self> {
        create!(Faq { ..values }).await
    }

    async fn change(&mut self, values: &FaqValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }
}
