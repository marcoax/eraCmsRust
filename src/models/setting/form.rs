use laravel::model::{Fill, create, update};
use laravel::validation::Sometimes;

use super::{Setting, SettingInput};
use crate::admin_form::{AdminForm, AdminFormProcessor, AdminSection, FormField};
use crate::models::AdminUser;

impl AdminForm for Setting {
    type Input = SettingInput;

    async fn fields(_record: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec().form_fields())
    }

    async fn create_record(input: SettingInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: SettingInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

#[derive(Fill)]
#[fills(Setting)]
pub struct SettingValues {
    domain: String,
    key: String,
    value: Sometimes<Option<String>>,
    description: Sometimes<Option<String>>,
}

impl AdminFormProcessor for Setting {
    type Prepared = SettingValues;

    async fn prepare(_: Option<&Self>, input: SettingInput, _: &AdminUser) -> laravel::Result<SettingValues> {
        let spec = Self::field_spec();
        Ok(SettingValues {
            domain: spec.submitted_text("domain", input.domain)?,
            key: spec.submitted_text("key", input.key)?,
            value: input.value,
            description: input.description,
        })
    }

    async fn insert(values: &SettingValues) -> laravel::Result<Self> {
        create!(Setting { ..values }).await
    }

    async fn change(&mut self, values: &SettingValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }
}
