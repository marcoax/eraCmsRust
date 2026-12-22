use laravel::event::{Event, listener};
use laravel::model::Deleted;

use crate::events::ExampleEvent;
use crate::models::Media;

#[listener]
pub async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}

/// The file goes once its row is gone for good: a rolled back delete keeps both.
#[listener]
pub async fn delete_media_file(event: Event<Deleted<Media>>) -> laravel::Result<()> {
    event.model.delete_file().await
}
