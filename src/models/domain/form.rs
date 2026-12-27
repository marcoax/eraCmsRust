use serde_json::{Map, Value};

use laravel::model::{Fill, create, update};

use super::{Domain, DomainInput};
use crate::admin_form::{AdminForm, AdminFormProcessor, AdminSection, FormField, FormTexts};
use crate::models::AdminUser;

impl AdminForm for Domain {
    type Input = DomainInput;

    async fn fields(_record: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec().form_fields())
    }

    async fn extra_values(domain: Option<&Domain>) -> laravel::Result<Map<String, Value>> {
        Domain::text_form_values(domain).await
    }
}

#[derive(Fill)]
#[fills(Domain)]
pub struct DomainValues {
    domain: String,
    value: String,
    sort: i32,
    is_active: bool,
}

impl AdminFormProcessor for Domain {
    type Prepared = DomainValues;

    const TEXTS: Option<FormTexts<Self>> = Some(FormTexts::FORM);

    async fn prepare(record: Option<&Self>, input: DomainInput, _: &AdminUser) -> laravel::Result<DomainValues> {
        let spec = Self::field_spec();

        Ok(DomainValues {
            domain: spec.submitted_text("domain", input.domain)?,
            value: spec.submitted_text("value", input.value)?,
            sort: input.sort.or(record.map(|domain| domain.sort)).unwrap_or_default(),
            is_active: input.is_active,
        })
    }

    async fn insert(values: &DomainValues) -> laravel::Result<Self> {
        create!(Domain { ..values }).await
    }

    async fn change(&mut self, values: &DomainValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }
}
