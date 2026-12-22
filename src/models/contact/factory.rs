use laravel::model::{Faker, IntoCreate, create, factory};

use super::Contact;

#[factory(Contact)]
pub struct ContactFactory;

impl ContactFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Contact> {
        create!(Contact {
            name: Some(fake.first_name()),
            surname: Some(fake.last_name()),
            email: Some(fake.unique().email()),
            phone: Some("+39 02 1234567".to_owned()),
            subject: fake.sentence(),
            message: fake.paragraph()
        })
    }
}
