use laravel::model::{Fill, create, update};
use laravel::validation::Sometimes;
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
    image_media_id: Sometimes<Option<u64>>,
    sort: Option<i32>,
    is_active: bool,
}

impl AdminFormProcessor for HpSlider {
    type Prepared = HpSliderValues;

    const TEXTS: Option<FormTexts<Self>> = Some(FormTexts::FORM);

    async fn prepare(record: Option<&Self>, input: HpSliderInput, _: &AdminUser) -> laravel::Result<HpSliderValues> {
        Ok(HpSliderValues {
            image_media_id: input.image_media_id,
            sort: resolve_optional(input.sort, record.and_then(|slide| slide.sort)),
            is_active: input.is_active,
        })
    }

    async fn insert(values: &HpSliderValues) -> laravel::Result<Self> {
        create!(HpSlider { ..values }).await
    }

    async fn change(&mut self, values: &HpSliderValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }
}
