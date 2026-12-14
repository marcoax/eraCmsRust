use serde_json::{Value, json};

use laravel::model::{create, update};

use super::{Setting, SettingInput};
use crate::admin_form::{AdminForm, FieldKind, FormField};

impl AdminForm for Setting {
    type Input = SettingInput;
    async fn form_fields(_setting: Option<&Setting>) -> laravel::Result<Vec<FormField>> {
        Ok(vec![
            FormField::new("id", "field.id", FieldKind::ReadOnly).saved_record_only(),
            FormField::new("domain", "field.domain", FieldKind::Input).required(),
            FormField::new("key", "field.key", FieldKind::Input).required(),
            FormField::new("value", "field.value", FieldKind::Input),
            FormField::new("description", "field.description", FieldKind::Textarea),
        ])
    }

    async fn form_values(setting: Option<&Setting>) -> laravel::Result<Value> {
        Ok(match setting {
            Some(setting) => json!({
                "id": setting.id,
                "domain": setting.domain,
                "key": setting.key,
                "value": setting.value,
                "description": setting.description,
            }),
            None => json!({ "domain": "", "key": "", "value": "", "description": "" }),
        })
    }

    async fn create_from_form(input: SettingInput) -> laravel::Result<Self> {
        create!(Setting { ..input }).await
    }

    async fn update_from_form(mut self, input: SettingInput) -> laravel::Result<()> {
        update!(self { ..input }).await?;
        Ok(())
    }
}
