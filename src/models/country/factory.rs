use laravel::model::{Faker, IntoCreate, create, factory};

use super::Country;

#[factory(Country)]
pub struct CountryFactory;

impl CountryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Country> {
        create!(Country {
            name: fake.word(),
            iso_code: fake.unique().alphanumeric(3),
            vat: fake.decimal(0..=25, 1),
            eu: false,
            is_active: true,
        })
    }
}
