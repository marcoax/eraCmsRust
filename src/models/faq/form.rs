use laravel::model::{Fill, create, update};
use serde_json::{Map, Value};

use super::{Faq, FaqInput, FaqTextInput};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{self, AdminForm, AdminFormProcessor, AdminSection, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;
use crate::models::translated_text::Texts;

impl AdminForm for Faq {
    type Input = FaqInput;

    async fn fields(faq: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let uploads = admin_form::media_uploads(faq).await?;

        Ok(Self::field_spec().form_fields_with(uploads))
    }

    async fn extra_values(faq: Option<&Faq>) -> laravel::Result<Map<String, Value>> {
        Faq::text_form_values(faq).await
    }

    async fn create_record(input: FaqInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: FaqInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

#[derive(Fill)]
#[fills(Faq)]
pub struct FaqValues {
    image_media_id: Option<u64>,
    sort: Option<i32>,
    is_active: bool,
    #[fill(skip)]
    texts: Texts<FaqTextInput>,
}

impl AdminFormProcessor for Faq {
    type Prepared = FaqValues;

    async fn prepare(record: Option<&Self>, mut input: FaqInput, _: &AdminUser) -> laravel::Result<FaqValues> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;

        Ok(FaqValues {
            image_media_id: resolve_optional(input.image_media_id, record.and_then(|faq| faq.image_media_id)),
            sort: resolve_optional(input.sort, record.and_then(|faq| faq.sort)),
            is_active: input.is_active,
            texts,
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

    async fn write_dependents(&self, values: &FaqValues) -> laravel::Result<()> {
        self.save_texts(&values.texts).await
    }
}
