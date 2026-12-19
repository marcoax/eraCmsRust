use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

mod list;

/// A newsletter subscription. The website creates it, the admin lists and deletes it.
#[model]
pub struct Newsletter {
    pub id: u64,
    pub locale: String,
    pub email: String,
    /// The code of the welcome Discount, which this port does not have yet (#214). As in eraCms PHP, no constraint ties it.
    pub coupon_code: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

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
