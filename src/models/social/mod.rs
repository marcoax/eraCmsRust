use laravel::model::model;
use laravel::time::Timestamp;

mod builder;
mod factory;
mod fields;
mod form;
mod input;
mod list;
mod presenter;

pub use factory::SocialFactory;
pub(crate) use fields::{ICON, LINK, TITLE};
pub use input::SocialInput;

#[model]
pub struct Social {
    pub id: u64,
    pub title: String,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub image_media_id: Option<u64>,
    pub link: Option<String>,
    pub sort: Option<i32>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
