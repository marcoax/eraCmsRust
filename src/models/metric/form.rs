use serde_json::{Map, Value};

use laravel::db;
use laravel::model::{create, update};

use super::{Metric, MetricInput, MetricTranslation, TITLE, UNIT, VALUE};
use crate::admin_fields::SORT;
use crate::admin_form::{AdminForm, FieldKind, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;
use crate::models::translated_title::{SecondaryTitle, translated_title};

/// The width eraCms PHP `NumberObject` gives `value` on the page.
const VALUE_WIDTH: &str = "col-span-12 md:col-span-2";

/// eraCms PHP `Metric::getFieldSpec()`. It opens as a page until the modal of #59.
impl AdminForm for Metric {
    type Input = MetricInput;

    async fn fields(_: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(vec![
            FormField::text("title", "field.title", FieldKind::Input, &TITLE).per_locale(),
            FormField::integer("value", "field.value", &VALUE).width(VALUE_WIDTH),
            FormField::text("unit", "field.unit", FieldKind::Input, &UNIT),
            FormField::integer("sort", "field.sort", &SORT),
            FormField::new("is_active", "field.isActive", FieldKind::Checkbox),
        ])
    }

    async fn extra_values(metric: Option<&Metric>) -> laravel::Result<Map<String, Value>> {
        Metric::title_form_values(metric).await
    }

    async fn create_record(mut input: MetricInput, _: &AdminUser) -> laravel::Result<Self> {
        let config = laravel::config();
        let texts = input.take_texts(config.section::<WebsiteLocales>())?;
        let value = input.take_value()?;

        db::transaction(async |_| {
            let metric = create!(Metric { value: value, ..input }).await?;
            metric.save_titles(&texts).await?;

            Ok(metric)
        })
        .await
    }

    async fn update_record(mut self, mut input: MetricInput, _: &AdminUser) -> laravel::Result<()> {
        let config = laravel::config();
        let texts = input.take_texts(config.section::<WebsiteLocales>())?;
        let value = input.take_value()?;

        db::transaction(async |_| {
            update!(self { value: value, ..input }).await?;
            self.save_titles(&texts).await
        })
        .await
    }
}

translated_title! {
    record: Metric,
    translation: MetricTranslation,
    secondary_title: SecondaryTitle::Optional,
}
