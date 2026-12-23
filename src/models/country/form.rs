use laravel::model::{Fill, create, update};
use laravel::numeric::Decimal;

use super::{Country, CountryInput, ISO_CODE, NAME, VAT};
use crate::admin_form::{AdminForm, AdminFormProcessor, AdminSection, FormField};
use crate::models::AdminUser;

impl AdminForm for Country {
    type Input = CountryInput;

    async fn fields(_record: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec().form_fields())
    }

    async fn create_record(input: CountryInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: CountryInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

#[derive(Fill)]
#[fills(Country)]
pub struct CountryValues {
    name: String,
    iso_code: String,
    vat: Decimal,
    eu: bool,
    is_active: bool,
}

impl AdminFormProcessor for Country {
    type Prepared = CountryValues;

    async fn prepare(_: Option<&Self>, input: CountryInput, _: &AdminUser) -> laravel::Result<CountryValues> {
        Ok(CountryValues {
            name: NAME.require("name", input.name)?,
            iso_code: ISO_CODE.field.require("iso_code", input.iso_code)?,
            vat: VAT.require("vat", input.vat)?,
            eu: input.eu,
            is_active: input.is_active,
        })
    }

    async fn insert(values: &CountryValues) -> laravel::Result<Self> {
        create!(Country { ..values }).await
    }

    async fn change(&mut self, values: &CountryValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }
}
