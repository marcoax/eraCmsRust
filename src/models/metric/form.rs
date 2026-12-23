use serde_json::{Map, Value};

use laravel::model::{Fill, create, update};

use super::{Metric, MetricInput, MetricTextInput};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{AdminForm, AdminFormProcessor, AdminSection, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;
use crate::models::translated_text::Texts;

impl AdminForm for Metric {
    type Input = MetricInput;

    async fn fields(_: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec().form_fields())
    }

    async fn extra_values(metric: Option<&Metric>) -> laravel::Result<Map<String, Value>> {
        Metric::text_form_values(metric).await
    }

    async fn create_record(input: MetricInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: MetricInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

#[derive(Fill)]
#[fills(Metric)]
pub struct MetricValues {
    value: i32,
    unit: Option<String>,
    sort: Option<i32>,
    is_active: bool,
    #[fill(skip)]
    texts: Texts<MetricTextInput>,
}

impl AdminFormProcessor for Metric {
    type Prepared = MetricValues;

    async fn prepare(record: Option<&Self>, mut input: MetricInput, _: &AdminUser) -> laravel::Result<MetricValues> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;

        Ok(MetricValues {
            value: input.take_value()?,
            unit: resolve_optional(input.unit, record.and_then(|metric| metric.unit.clone())),
            sort: resolve_optional(input.sort, record.and_then(|metric| metric.sort)),
            is_active: input.is_active,
            texts,
        })
    }

    async fn insert(values: &MetricValues) -> laravel::Result<Self> {
        create!(Metric { ..values }).await
    }

    async fn change(&mut self, values: &MetricValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }

    async fn write_dependents(&self, values: &MetricValues) -> laravel::Result<()> {
        self.save_texts(&values.texts).await
    }
}
