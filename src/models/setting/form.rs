use laravel::model::{create, update};

use super::{DESCRIPTION, DOMAIN, KEY, Setting, SettingInput, VALUE};
use crate::admin_form::{AdminForm, AdminSection, FormField};
use crate::field_spec::FieldSpec;

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::new(Setting::SECTION)
        .add_required_text("domain", DOMAIN)
        .add_required_text("key", KEY)
        .add_text("value", VALUE)
        .add_textarea("description", DESCRIPTION)
}

impl AdminForm for Setting {
    type Input = SettingInput;

    async fn fields(_record: Option<&Self>, _: &crate::models::AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec().form_fields())
    }

    async fn create_record(mut input: SettingInput, _: &crate::models::AdminUser) -> laravel::Result<Self> {
        let domain = DOMAIN.require("domain", input.domain.take())?;
        let key = KEY.require("key", input.key.take())?;
        create!(Setting {
            domain: domain,
            key: key,
            ..input
        })
        .await
    }

    async fn update_record(mut self, mut input: SettingInput, _: &crate::models::AdminUser) -> laravel::Result<()> {
        let domain = DOMAIN.require("domain", input.domain.take())?;
        let key = KEY.require("key", input.key.take())?;
        update!(self {
            domain: domain,
            key: key,
            ..input
        })
        .await?;
        Ok(())
    }
}
