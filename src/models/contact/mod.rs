use laravel::model::model;
use laravel::time::Timestamp;

mod factory;
mod list;

pub use factory::ContactFactory;

/// An information request. The website creates it, the admin lists it and marks it as read.
///
/// eraCms PHP also links the requested Product, which this port does not have yet (#207).
#[model]
pub struct Contact {
    pub id: u64,
    pub subject: String,
    pub message: String,
    pub name: Option<String>,
    pub surname: Option<String>,
    pub company: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    /// Whether the request has been read.
    #[default]
    pub status: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
