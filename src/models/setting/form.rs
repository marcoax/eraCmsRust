use laravel::model::{create, update};

use super::{DESCRIPTION, DOMAIN, Setting, SettingInput, VALUE};
use crate::admin_form::{AdminForm, FieldKind, FormField};

impl AdminForm for Setting {
    type Input = SettingInput;

    async fn fields(_record: Option<&Self>, _: &crate::models::AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(vec![
            FormField::text("domain", "field.domain", FieldKind::Input, &DOMAIN),
            FormField::new("key", "field.key", FieldKind::Input).required(),
            FormField::text("value", "field.value", FieldKind::Input, &VALUE),
            FormField::text("description", "field.description", FieldKind::Textarea, &DESCRIPTION),
        ])
    }

    async fn create_record(mut input: SettingInput, _: &crate::models::AdminUser) -> laravel::Result<Self> {
        let domain = DOMAIN.require("domain", input.domain.take())?;
        create!(Setting {
            domain: domain,
            ..input
        })
        .await
    }

    async fn update_record(mut self, mut input: SettingInput, _: &crate::models::AdminUser) -> laravel::Result<()> {
        let domain = DOMAIN.require("domain", input.domain.take())?;
        update!(self {
            domain: domain,
            ..input
        })
        .await?;
        Ok(())
    }
}
