use laravel::model::{create, update};

use super::{COUNTRY, State, StateInput, TITLE};
use crate::admin_form::{AdminForm, FieldKind, FormField, RelationOption};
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
        Ok(vec![
            FormField::new(COUNTRY.name, "field.country", FieldKind::Select { options }).required(),
            FormField::text("title", "field.name", FieldKind::Input, &TITLE),
            FormField::new("is_active", "field.isActive", FieldKind::Checkbox),
        ])
    }

    async fn create_record(input: StateInput, _: &AdminUser) -> laravel::Result<Self> {
        let country_id = COUNTRY.require(input.country_id)?;
        let title = TITLE.require("title", input.title)?;
        create!(State {
            country_id: country_id,
            title: title,
            is_active: input.is_active
        })
        .await
    }

    async fn update_record(mut self, input: StateInput, _: &AdminUser) -> laravel::Result<()> {
        let country_id = COUNTRY.require(input.country_id)?;
        let title = TITLE.require("title", input.title)?;
        update!(self {
            country_id: country_id,
            title: title,
            is_active: input.is_active
        })
        .await?;
        Ok(())
    }
}
