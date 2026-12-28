use laravel::model::model;
use laravel::time::Timestamp;

mod factory;
mod fields;
mod form;
mod input;
mod list;

pub use factory::SettingFactory;
pub(crate) use fields::{DESCRIPTION, DOMAIN, VALUE};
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

impl Setting {
    /// The Google Maps browser key of the admin picker and the Contacts map, as eraCms PHP `GMAPS_KEY`.
    pub async fn google_maps_key() -> laravel::Result<Option<String>> {
        Ok(Self::filled("GMAPS_KEY").await?.map(|key| key.trim().to_owned()))
    }

    /// The value of the Setting `key`, when it exists and is not blank.
    pub async fn filled(key: &str) -> laravel::Result<Option<String>> {
        let setting = Self::query().filter(Self::key.eq(key)).first().await?;

        Ok(setting
            .and_then(|setting| setting.value)
            .filter(|value| !value.trim().is_empty()))
    }
}
