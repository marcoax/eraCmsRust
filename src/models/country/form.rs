use laravel::model::{create, update};

use super::{Country, CountryInput, ISO_CODE, NAME, VAT};
use crate::admin_form::{AdminForm, FieldKind, FormField};

impl AdminForm for Country {
    type Input = CountryInput;

    async fn fields(_record: Option<&Self>, _: &crate::models::AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(vec![
            FormField::text("name", "field.name", FieldKind::Input, &NAME),
            FormField::text("iso_code", "field.isoCode", FieldKind::Input, &ISO_CODE),
            FormField::decimal("vat", "field.vat", &VAT),
            FormField::new("eu", "field.eu", FieldKind::Checkbox),
            FormField::new("is_active", "field.isActive", FieldKind::Checkbox),
        ])
    }

    async fn create_record(mut input: CountryInput, _: &crate::models::AdminUser) -> laravel::Result<Self> {
        let name = NAME.require("name", input.name.take())?;
        let iso_code = ISO_CODE.require("iso_code", input.iso_code.take())?;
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
        let iso_code = ISO_CODE.require("iso_code", input.iso_code.take())?;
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
