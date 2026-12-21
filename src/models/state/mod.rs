use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Country;

mod factory;
mod fields;
mod form;
mod input;
mod list;

pub use factory::StateFactory;
use fields::COUNTRY;
pub(crate) use fields::TITLE;
pub use input::StateInput;

#[model]
pub struct State {
    pub id: u64,
    pub country_id: u64,
    pub title: String,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub country: BelongsTo<Country>,
}
