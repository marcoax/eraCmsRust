use laravel::model::{Fill, create, update};
use laravel::validation::Sometimes;

use super::{Role, RoleInput};
use crate::admin_form::{AdminForm, AdminFormProcessor, AdminSection, FormField};
use crate::models::AdminUser;

impl AdminForm for Role {
    type Input = RoleInput;

    async fn fields(_record: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec().form_fields())
    }

    async fn create_record(input: RoleInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: RoleInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

#[derive(Fill)]
#[fills(Role)]
pub struct RoleValues {
    name: String,
    display_name: String,
    description: Sometimes<Option<String>>,
    level: Option<i32>,
}

impl AdminFormProcessor for Role {
    type Prepared = RoleValues;

    async fn prepare(_: Option<&Self>, input: RoleInput, _: &AdminUser) -> laravel::Result<RoleValues> {
        let spec = Self::field_spec();
        Ok(RoleValues {
            name: spec.submitted_text("name", input.name)?,
            display_name: spec.submitted_text("display_name", input.display_name)?,
            description: input.description,
            level: input.level,
        })
    }

    async fn insert(values: &RoleValues) -> laravel::Result<Self> {
        create!(Role { ..values }).await
    }

    async fn change(&mut self, values: &RoleValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }
}
