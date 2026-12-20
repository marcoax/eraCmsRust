use laravel::model::{create, update};

use super::{DESCRIPTION, DISPLAY_NAME, LEVEL, NAME, Role, RoleInput};
use crate::admin_form::{AdminForm, AdminSection, FormField};
use crate::field_spec::FieldSpec;

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::new(Role::SECTION)
        .add_required_text("name", NAME)
        .add_required_text("display_name", DISPLAY_NAME)
        .add_textarea("description", DESCRIPTION)
        .add_integer("level", LEVEL)
}

impl AdminForm for Role {
    type Input = RoleInput;

    async fn fields(_record: Option<&Self>, _: &crate::models::AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec()
            .form_fields()
            .into_iter()
            .map(|field| match field.key {
                "name" => field.start_row(),
                "display_name" => field.stop_row(),
                _ => field,
            })
            .collect())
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
