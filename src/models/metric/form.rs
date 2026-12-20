use serde_json::{Map, Value};

use laravel::db;
use laravel::model::{create, update};

use super::{Metric, MetricInput, UNIT, VALUE};
use crate::admin_fields::SORT;
use crate::admin_form::{AdminForm, AdminSection, FieldKind, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;

/// The width eraCms PHP `NumberObject` gives `value` on the page.
const VALUE_WIDTH: &str = "col-span-12 md:col-span-2";

/// eraCms PHP `Metric::getFieldSpec()`. It opens as a page until the modal of #59.
impl AdminForm for Metric {
    type Input = MetricInput;

    async fn fields(_: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(vec![
            Self::field_spec().form_field("title"),
            FormField::integer("value", "field.value", &VALUE).width(VALUE_WIDTH),
            FormField::text("unit", "field.unit", FieldKind::Input, &UNIT),
            FormField::integer("sort", "field.sort", &SORT),
            FormField::new("is_active", "field.isActive", FieldKind::Checkbox),
        ])
    }

    async fn extra_values(metric: Option<&Metric>) -> laravel::Result<Map<String, Value>> {
        Metric::text_form_values(metric).await
    }

    async fn create_record(mut input: MetricInput, _: &AdminUser) -> laravel::Result<Self> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let value = input.take_value()?;

        db::transaction(async |_| {
            let metric = create!(Metric { value: value, ..input }).await?;
            metric.save_texts(&texts).await?;

            Ok(metric)
        })
        .await
    }

    async fn update_record(mut self, mut input: MetricInput, _: &AdminUser) -> laravel::Result<()> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let value = input.take_value()?;

        db::transaction(async |_| {
            update!(self { value: value, ..input }).await?;
            self.save_texts(&texts).await
        })
        .await
    }
}
