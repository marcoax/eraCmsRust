use laravel::model::{Fill, create, update};

use super::{COUNTRY, State, StateInput};
use crate::admin_form::{AdminForm, AdminFormProcessor, AdminSection, FieldKind, FormField, RelationOption};
use crate::models::{AdminUser, Country};

impl AdminForm for State {
    type Input = StateInput;

    async fn fields(_: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let options = Country::query()
            .order_by(Country::name.asc())
            .get()
            .await?
            .into_iter()
            .map(|country| RelationOption {
                value: country.id,
                label: country.name,
            })
            .collect();
        Ok(Self::field_spec().form_fields_with([(COUNTRY.name, FieldKind::Select { options })]))
    }

    async fn create_record(input: StateInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: StateInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

#[derive(Fill)]
#[fills(State)]
pub struct StateValues {
    country_id: u64,
    title: String,
    is_active: bool,
}

impl AdminFormProcessor for State {
    type Prepared = StateValues;

    async fn prepare(_: Option<&Self>, input: StateInput, _: &AdminUser) -> laravel::Result<StateValues> {
        let spec = Self::field_spec();
        Ok(StateValues {
            country_id: spec.submitted_relation(COUNTRY.name, input.country_id)?,
            title: spec.submitted_text("title", input.title)?,
            is_active: input.is_active,
        })
    }

    async fn insert(values: &StateValues) -> laravel::Result<Self> {
        create!(State { ..values }).await
    }

    async fn change(&mut self, values: &StateValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }
}
