use laravel::model::{create, update};

use super::{NAME, Role, RoleInput};
use crate::admin_form::{AdminForm, AdminSection, FormField};

impl AdminForm for Role {
    type Input = RoleInput;

    async fn fields(_record: Option<&Self>, _: &crate::models::AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec().form_fields())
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
