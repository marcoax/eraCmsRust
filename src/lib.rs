pub mod admin_fields;
pub mod admin_form;
pub mod admin_list;
mod admin_locales;
mod app;
pub mod config;
mod console;
pub mod events;
pub mod field_spec;
pub mod http;
mod languages;
pub mod listeners;
pub mod mail;
pub mod models;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};
pub use console::Installation;
