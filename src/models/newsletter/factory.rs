use laravel::model::{Faker, IntoCreate, create, factory};

use super::Newsletter;

#[factory(Newsletter)]
pub struct NewsletterFactory;

impl NewsletterFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Newsletter> {
        create!(Newsletter {
            locale: "it",
            email: fake.unique().email()
        })
    }
}
