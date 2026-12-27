use serde_json::{Map, Value};

use laravel::model::{Fill, create, update};

use super::{Metric, MetricInput};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{AdminForm, AdminFormProcessor, AdminSection, FormField, FormTexts};
use crate::models::AdminUser;

impl AdminForm for Metric {
    type Input = MetricInput;

    async fn fields(_: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec().form_fields())
    }

    async fn extra_values(metric: Option<&Metric>) -> laravel::Result<Map<String, Value>> {
        Metric::text_form_values(metric).await
    }
}

#[derive(Fill)]
#[fills(Metric)]
pub struct MetricValues {
    value: i32,
    unit: Option<String>,
    sort: Option<i32>,
    is_active: bool,
}

impl AdminFormProcessor for Metric {
    type Prepared = MetricValues;

    const TEXTS: Option<FormTexts<Self>> = Some(FormTexts::FORM);

    async fn prepare(record: Option<&Self>, mut input: MetricInput, _: &AdminUser) -> laravel::Result<MetricValues> {
        Ok(MetricValues {
            value: input.take_value()?,
            unit: resolve_optional(input.unit, record.and_then(|metric| metric.unit.clone())),
            sort: resolve_optional(input.sort, record.and_then(|metric| metric.sort)),
            is_active: input.is_active,
        })
    }

    async fn insert(values: &MetricValues) -> laravel::Result<Self> {
        create!(Metric { ..values }).await
    }

    async fn change(&mut self, values: &MetricValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }
}
