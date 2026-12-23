use serde_json::{Map, Value};

use laravel::model::{Fill, create, update};

use super::{Domain, DomainInput, DomainTextInput};
use crate::admin_form::{AdminForm, AdminFormProcessor, AdminSection, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;
use crate::models::translated_text::Texts;

impl AdminForm for Domain {
    type Input = DomainInput;

    async fn fields(_record: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec().form_fields())
    }

    async fn extra_values(domain: Option<&Domain>) -> laravel::Result<Map<String, Value>> {
        Domain::text_form_values(domain).await
    }

    async fn create_record(input: DomainInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: DomainInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

#[derive(Fill)]
#[fills(Domain)]
pub struct DomainValues {
    domain: String,
    value: String,
    sort: i32,
    is_active: bool,
    #[fill(skip)]
    texts: Texts<DomainTextInput>,
}

impl AdminFormProcessor for Domain {
    type Prepared = DomainValues;

    async fn prepare(record: Option<&Self>, mut input: DomainInput, _: &AdminUser) -> laravel::Result<DomainValues> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let spec = Self::field_spec();

        Ok(DomainValues {
            domain: spec.submitted_text("domain", input.domain)?,
            value: spec.submitted_text("value", input.value)?,
            sort: input.sort.or(record.map(|domain| domain.sort)).unwrap_or_default(),
            is_active: input.is_active,
            texts,
        })
    }

    async fn insert(values: &DomainValues) -> laravel::Result<Self> {
        create!(Domain { ..values }).await
    }

    async fn change(&mut self, values: &DomainValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }

    async fn write_dependents(&self, values: &DomainValues) -> laravel::Result<()> {
        self.save_texts(&values.texts).await
    }
}
