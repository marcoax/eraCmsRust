use laravel::prelude::Request;
use laravel::validation::{InvalidInput, Rules, Sometimes, ValidatesRequest};
use serde::Serialize;

use super::{Metric, MetricTextInput, VALUE};
use crate::admin_fields::{RequiredTextField, serialize_optional};
use crate::admin_form::AdminSection;

#[laravel::input(fills = Metric)]
#[derive(Serialize)]
pub struct MetricInput {
    #[fill(skip)]
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    #[fill(skip)]
    pub value: Option<i32>,
    #[serde(serialize_with = "serialize_optional")]
    pub unit: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub sort: Sometimes<Option<i32>>,
    pub is_active: bool,
    /// Shown by the form through `extra_values`, never from the record alone.
    #[fill(skip)]
    #[serde(skip_serializing)]
    pub secondary: Option<MetricTextInput>,
}

/// What Create shows.
impl Default for MetricInput {
    fn default() -> Self {
        Self {
            title: None,
            value: None,
            unit: Sometimes::default(),
            sort: Sometimes::default(),
            is_active: Metric::field_spec().checkbox_default("is_active"),
            secondary: None,
        }
    }
}

impl From<&Metric> for MetricInput {
    /// The Primary Locale title is read from `translation`, which `find_with_title` loads.
    fn from(metric: &Metric) -> Self {
        Self {
            title: Some(metric.translation.title.clone()),
            value: Some(metric.value),
            unit: Sometimes::Present(metric.unit.clone()),
            sort: Sometimes::Present(metric.sort),
            is_active: metric.is_active,
            secondary: None,
        }
    }
}

impl MetricInput {
    pub(super) fn take_value(&mut self) -> laravel::Result<i32> {
        self.value
            .take()
            .ok_or_else(|| InvalidInput::new().with("value", VALUE.invalid_message).into())
    }
}

impl ValidatesRequest for MetricInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(Metric::field_spec().rules(rules, None))
    }
}
