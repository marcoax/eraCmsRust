use serde_json::{Value, json};

use laravel::model::{create, update};

use super::{Role, RoleInput};
use crate::admin_form::{AdminForm, FieldKind, FormField};

impl AdminForm for Role {
    type Input = RoleInput;

    async fn form_fields(_role: Option<&Role>) -> laravel::Result<Vec<FormField>> {
        Ok(vec![
            FormField::new("name", "field.name", FieldKind::Input)
                .required()
                .start_row(),
            FormField::new("display_name", "field.displayName", FieldKind::Input)
                .required()
                .stop_row(),
            FormField::new("description", "field.description", FieldKind::Textarea),
            FormField::new("level", "field.level", FieldKind::Sort).required(),
        ])
    }

    async fn form_values(role: Option<&Role>) -> laravel::Result<Value> {
        Ok(match role {
            Some(role) => json!({
                "name": role.name,
                "display_name": role.display_name,
                "description": role.description,
                "level": role.level,
            }),
            None => json!({ "name": "", "display_name": "", "description": "", "level": null }),
        })
    }

    async fn create_from_form(input: RoleInput) -> laravel::Result<Self> {
        create!(Role { ..input }).await
    }

    async fn update_from_form(mut self, input: RoleInput) -> laravel::Result<()> {
        update!(self { ..input }).await?;
        Ok(())
    }
}
