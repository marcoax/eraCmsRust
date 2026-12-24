use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use super::Product;

mod factory;
mod input;
mod list;
mod presenter;

pub use input::ContactRequest;

/// An information request. The website creates it, the admin lists it and marks it as read.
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
    /// The Product the request is about.
    pub request_product_id: Option<u64>,
    /// Whether the request has been read.
    #[default]
    pub status: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to(foreign_key = "request_product_id")]
    pub product: BelongsTo<Option<Product>>,
}
