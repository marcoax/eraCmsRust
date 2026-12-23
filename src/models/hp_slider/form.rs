use laravel::model::{Fill, create, update};
use serde_json::{Map, Value};

use super::{HpSlider, HpSliderInput, HpSliderTextInput};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{self, AdminForm, AdminFormProcessor, AdminSection, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;
use crate::models::translated_text::Texts;

impl AdminForm for HpSlider {
    type Input = HpSliderInput;

    async fn fields(slide: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let uploads = admin_form::media_uploads(slide).await?;

        Ok(Self::field_spec().form_fields_with(uploads))
    }

    async fn extra_values(slide: Option<&HpSlider>) -> laravel::Result<Map<String, Value>> {
        HpSlider::text_form_values(slide).await
    }

    async fn create_record(input: HpSliderInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: HpSliderInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

#[derive(Fill)]
#[fills(HpSlider)]
pub struct HpSliderValues {
    image_media_id: Option<u64>,
    sort: Option<i32>,
    is_active: bool,
    #[fill(skip)]
    texts: Texts<HpSliderTextInput>,
}

impl AdminFormProcessor for HpSlider {
    type Prepared = HpSliderValues;

    async fn prepare(
        record: Option<&Self>,
        mut input: HpSliderInput,
        _: &AdminUser,
    ) -> laravel::Result<HpSliderValues> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;

        Ok(HpSliderValues {
            image_media_id: resolve_optional(input.image_media_id, record.and_then(|slide| slide.image_media_id)),
            sort: resolve_optional(input.sort, record.and_then(|slide| slide.sort)),
            is_active: input.is_active,
            texts,
        })
    }

    fn media_claims(values: &HpSliderValues) -> Vec<(&'static str, Option<u64>)> {
        vec![("image_media_id", values.image_media_id)]
    }

    async fn insert(values: &HpSliderValues) -> laravel::Result<Self> {
        create!(HpSlider { ..values }).await
    }

    async fn change(&mut self, values: &HpSliderValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }

    async fn write_dependents(&self, values: &HpSliderValues) -> laravel::Result<()> {
        self.save_texts(&values.texts).await
    }
}
