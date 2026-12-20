use laravel::model::{create, update};

use super::{Country, CountryInput, ISO_CODE, NAME, VAT};
use crate::admin_form::{AdminForm, AdminSection, FormField};
use crate::field_spec::FieldSpec;

pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::new(Country::SECTION)
        .add_required_text("name", NAME)
        .add_transformed_text("iso_code", ISO_CODE)
        .add_decimal("vat", VAT)
        .add_checkbox("eu", false)
        .add_checkbox("is_active", true)
}

impl AdminForm for Country {
    type Input = CountryInput;

    async fn fields(_record: Option<&Self>, _: &crate::models::AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec().form_fields())
    }

    async fn create_record(mut input: CountryInput, _: &crate::models::AdminUser) -> laravel::Result<Self> {
        let name = NAME.require("name", input.name.take())?;
        let iso_code = ISO_CODE.field.require("iso_code", input.iso_code.take())?;
        let vat = VAT.require("vat", input.vat.take())?;
        create!(Country {
            name: name,
            iso_code: iso_code,
            vat: vat,
            ..input
        })
        .await
    }

    async fn update_record(mut self, mut input: CountryInput, _: &crate::models::AdminUser) -> laravel::Result<()> {
        let name = NAME.require("name", input.name.take())?;
        let iso_code = ISO_CODE.field.require("iso_code", input.iso_code.take())?;
        let vat = VAT.require("vat", input.vat.take())?;
        update!(self {
            name: name,
            iso_code: iso_code,
            vat: vat,
            ..input
        })
        .await?;
        Ok(())
    }
}
