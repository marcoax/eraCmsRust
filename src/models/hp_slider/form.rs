use laravel::model::{Fill, create, update};
use serde_json::{Map, Value};

use super::{HpSlider, HpSliderInput};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{self, AdminForm, AdminFormProcessor, AdminSection, FormField, FormTexts};
use crate::models::AdminUser;

impl AdminForm for HpSlider {
    type Input = HpSliderInput;

    async fn fields(slide: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let uploads = admin_form::media_uploads(slide).await?;

        Ok(Self::field_spec().form_fields_with(uploads))
    }

    async fn extra_values(slide: Option<&HpSlider>) -> laravel::Result<Map<String, Value>> {
        HpSlider::text_form_values(slide).await
    }
}

#[derive(Fill)]
#[fills(HpSlider)]
pub struct HpSliderValues {
    image_media_id: Option<u64>,
    sort: Option<i32>,
    is_active: bool,
}

impl AdminFormProcessor for HpSlider {
    type Prepared = HpSliderValues;

    const TEXTS: Option<FormTexts<Self>> = Some(FormTexts::FORM);

    async fn prepare(record: Option<&Self>, input: HpSliderInput, _: &AdminUser) -> laravel::Result<HpSliderValues> {
        Ok(HpSliderValues {
            image_media_id: resolve_optional(input.image_media_id, record.and_then(|slide| slide.image_media_id)),
            sort: resolve_optional(input.sort, record.and_then(|slide| slide.sort)),
            is_active: input.is_active,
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
}
