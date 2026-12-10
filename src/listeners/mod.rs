use laravel::event::{Event, listener};
use laravel::model::Deleted;

use crate::events::ExampleEvent;
use crate::models::{Article, Example, Media};

#[listener]
pub async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}

/// An Article's Attached Media goes with it.
#[listener]
pub async fn delete_article_media(event: Event<Deleted<Article>>) -> laravel::Result<()> {
    delete_attachments(event.model.image_media_id, event.model.doc_media_id).await
}

#[listener]
pub async fn delete_example_media(event: Event<Deleted<Example>>) -> laravel::Result<()> {
    delete_attachments(event.model.image_media_id, event.model.doc_media_id).await
}

async fn delete_attachments(image: Option<u64>, doc: Option<u64>) -> laravel::Result<()> {
    let ids: Vec<u64> = [image, doc].into_iter().flatten().collect();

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
