use laravel::model::model;
use laravel::time::Timestamp;

mod factory;
mod fields;
mod form;
mod input;
mod list;

pub use factory::SettingFactory;
pub(crate) use fields::{DESCRIPTION, DOMAIN, KEY, VALUE};
pub use input::SettingInput;

#[model]
pub struct Setting {
    pub id: u64,
    pub domain: String,
    pub key: String,
    pub value: Option<String>,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
