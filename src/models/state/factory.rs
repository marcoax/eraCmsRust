use laravel::model::{Faker, IntoCreate, create, factory};

use super::State;
use crate::models::Country;

#[factory(State)]
pub struct StateFactory;

impl StateFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<State> {
        create!(State {
            country: Country::factory(),
            title: fake.word()
        })
    }
}
