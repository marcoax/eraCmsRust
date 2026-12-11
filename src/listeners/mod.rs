use laravel::event::{Event, listener};
use laravel::model::Deleted;

use crate::admin_form::AdminSection;
use crate::events::ExampleEvent;
use crate::models::Media;

#[listener]
pub async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}

/// A record's Attached Media goes with it, in every Admin Section: `app.rs` registers it for each.
pub async fn delete_attached_media<S: AdminSection>(event: Event<Deleted<S>>) -> laravel::Result<()> {
    let ids = event.model.attached_media();

    for media in Media::query().filter(Media::id.is_in(&ids)).get().await? {
        media.delete().await?;
    }

    Ok(())
}

/// The file goes once its row is gone for good: a rolled back delete keeps both.
#[listener]
pub async fn delete_media_file(event: Event<Deleted<Media>>) -> laravel::Result<()> {
    event.model.delete_file().await
}
