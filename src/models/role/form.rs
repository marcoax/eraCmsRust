use laravel::model::{create, update};

use super::{DISPLAY_NAME, LEVEL, NAME, Role, RoleInput};
use crate::admin_form::{AdminForm, FieldKind, FormField};

impl AdminForm for Role {
    type Input = RoleInput;

    async fn fields(_record: Option<&Self>, _: &crate::models::AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(vec![
            FormField::text("name", "field.name", FieldKind::Input, &NAME).start_row(),
            FormField::text("display_name", "field.displayName", FieldKind::Input, &DISPLAY_NAME).stop_row(),
            FormField::new("description", "field.description", FieldKind::Textarea),
            FormField::integer("level", "field.level", &LEVEL),
        ])
    }

    async fn create_record(mut input: RoleInput, _: &crate::models::AdminUser) -> laravel::Result<Self> {
        let name = NAME.require("name", input.name.take())?;
        create!(Role { name: name, ..input }).await
    }

    async fn update_record(mut self, mut input: RoleInput, _: &crate::models::AdminUser) -> laravel::Result<()> {
        let name = NAME.require("name", input.name.take())?;
        update!(self { name: name, ..input }).await?;
        Ok(())
    }
}
