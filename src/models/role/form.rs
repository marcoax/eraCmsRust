use laravel::model::{create, update};

use super::{DISPLAY_NAME, LEVEL, Role, RoleInput};
use crate::admin_form::{AdminForm, FieldKind, FormField};

impl AdminForm for Role {
    type Input = RoleInput;

    async fn fields(_record: Option<&Self>, _: &crate::models::AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(vec![
            FormField::new("name", "field.name", FieldKind::Input)
                .required()
                .start_row(),
            FormField::text("display_name", "field.displayName", FieldKind::Input, &DISPLAY_NAME).stop_row(),
            FormField::new("description", "field.description", FieldKind::Textarea),
            FormField::integer("level", "field.level", &LEVEL),
        ])
    }

    async fn create_record(input: RoleInput, _: &crate::models::AdminUser) -> laravel::Result<Self> {
        create!(Role { ..input }).await
    }

    async fn update_record(mut self, input: RoleInput, _: &crate::models::AdminUser) -> laravel::Result<()> {
        update!(self { ..input }).await?;
        Ok(())
    }
}
