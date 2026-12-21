use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

mod factory;
mod fields;
mod form;
mod input;
mod list;

pub(crate) use fields::{ISO_CODE, NAME, VAT};
pub use input::CountryInput;

#[model]
pub struct Country {
    pub id: u64,
    pub name: String,
    pub iso_code: String,
    #[default]
    pub eu: bool,
    pub vat: Decimal,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
