//! `AdminFormProcessor` with dependent writes, which Country and State do not have: their own suites cover the save
//! over HTTP.

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};

use app::admin_form::{AdminForm, AdminFormProcessor, AdminSection, FormField};
use app::models::AdminUser;
use app::testing::on_committed_database;
use laravel::db;
use laravel::model::{Fill, create, model, update};
use laravel::testing::prelude::*;
use laravel::validation::ValidatesRequest;
use serde::Serialize;

#[model]
pub struct Album {
    pub id: u64,
    pub name: String,
}

#[model]
pub struct Track {
    pub id: u64,
    pub album_id: u64,
    pub title: String,
}

impl AdminSection for Album {
    const SECTION: &'static str = "albums";
    const PAGE_TITLE: &'static str = "Albums";

    fn id(&self) -> u64 {
        self.id
    }

    fn title(&self) -> &str {
        &self.name
    }
}

#[laravel::input]
#[derive(Default, Serialize)]
pub struct AlbumInput {
    name: String,
    track: String,
}

impl From<&Album> for AlbumInput {
    fn from(album: &Album) -> Self {
        album_input(&album.name, "")
    }
}

impl ValidatesRequest for AlbumInput {
    async fn authorize(_: &laravel::http::Request) -> laravel::Result<bool> {
        Ok(true)
    }
}

impl AdminForm for Album {
    type Input = AlbumInput;

    async fn fields(_: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        unreachable!("the tests only save")
    }

    async fn create_record(input: AlbumInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: AlbumInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

#[derive(Fill)]
#[fills(Album)]
pub struct AlbumValues {
    name: String,
    #[fill(skip)]
    track: String,
}

impl AdminFormProcessor for Album {
    type Prepared = AlbumValues;

    async fn prepare(_: Option<&Self>, input: AlbumInput, _: &AdminUser) -> laravel::Result<AlbumValues> {
        Ok(AlbumValues {
            name: input.name,
            track: input.track,
        })
    }

    async fn insert(values: &AlbumValues) -> laravel::Result<Self> {
        create!(Album { ..values }).await
    }

    async fn change(&mut self, values: &AlbumValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }

    async fn write_dependents(&self, values: &AlbumValues) -> laravel::Result<()> {
        create!(Track {
            album_id: self.id,
            title: values.track.clone()
        })
        .await
        .map(drop)
    }
}

fn album_input(name: &str, track: &str) -> AlbumInput {
    AlbumInput {
        name: name.into(),
        track: track.into(),
    }
}

/// The tables, where the track `refused` cannot be saved, and who saves.
async fn album_actor() -> laravel::Result<AdminUser> {
    db::query!("CREATE TABLE albums (id BIGSERIAL PRIMARY KEY, name TEXT NOT NULL)")
        .statement()
        .await?;
    db::query!(
        "CREATE TABLE tracks (id BIGSERIAL PRIMARY KEY, album_id BIGINT NOT NULL, title TEXT CHECK (title <> 'refused'))"
    )
    .statement()
    .await?;
    AdminUser::factory().su().create().await
}

async fn stored() -> laravel::Result<(Vec<String>, Vec<(u64, String)>)> {
    let albums = Album::query().order_by(Album::id).pluck(Album::name).await?;
    let tracks = Track::query().order_by(Track::id).get().await?;
    Ok((
        albums,
        tracks.into_iter().map(|track| (track.album_id, track.title)).collect(),
    ))
}

#[laravel::test]
async fn a_failed_dependent_write_leaves_the_record_as_it_was(_app: Application) -> laravel::Result<()> {
    let actor = album_actor().await?;
    let album = Album::create_record(album_input("Blue", "All I want"), &actor).await?;
    let id = album.id;
    let before = (vec!["Blue".to_owned()], vec![(id, "All I want".to_owned())]);
    assert_eq!(stored().await?, before);

    assert!(
        Album::create_record(album_input("Hejira", "refused"), &actor)
            .await
            .is_err()
    );
    assert!(
        album
            .update_record(album_input("Changed", "refused"), &actor)
            .await
            .is_err()
    );
    assert_eq!(stored().await?, before);

    let album = Album::find_or_fail(id).await?;
    album.update_record(album_input("Court", "Carey"), &actor).await?;
    assert_eq!(
        stored().await?,
        (
            vec!["Court".to_owned()],
            vec![(id, "All I want".to_owned()), (id, "Carey".to_owned())]
        )
    );
    Ok(())
}

static COMMITTED_DATABASE: LazyLock<String> = LazyLock::new(common::database_name);

fn with_committed_albums() -> Application {
    on_committed_database(&COMMITTED_DATABASE).create()
}

/// What PostgreSQL answers to a transaction it cancels for another one.
async fn cancel_transaction() -> laravel::Result<()> {
    db::query!("DO $$ BEGIN RAISE EXCEPTION 'cancelled' USING ERRCODE = '40001'; END $$")
        .statement()
        .await?;
    Ok(())
}

#[laravel::test(app = with_committed_albums)]
async fn a_retried_operation_writes_the_values_prepared_once_without_nesting(app: Application) -> laravel::Result<()> {
    common::on_created_database(
        &COMMITTED_DATABASE,
        Box::pin(async {
            app.command("migrate --force").await.assert_successful();
            let actor = album_actor().await?;
            let savepoints = Arc::new(AtomicUsize::new(0));
            let counter = Arc::clone(&savepoints);
            db::listen(move |query| {
                if query.sql.to_lowercase().contains("savepoint") {
                    counter.fetch_add(1, Ordering::SeqCst);
                }
            });

            let attempts = AtomicUsize::new(0);
            let values = Album::prepare(None, album_input("Blue", "Carey"), &actor).await?;
            let album = db::transaction_with_attempts(3, async |_| {
                let album = Album::write_new(&values).await?;
                if attempts.fetch_add(1, Ordering::SeqCst) == 0 {
                    cancel_transaction().await?;
                }
                Ok(album)
            })
            .await?;
            assert_eq!(attempts.swap(0, Ordering::SeqCst), 2);
            assert_eq!(
                stored().await?,
                (vec!["Blue".to_owned()], vec![(album.id, "Carey".to_owned())])
            );

            let values = Album::prepare(Some(&album), album_input("Court", "Help me"), &actor).await?;
            db::transaction_with_attempts(3, async |_| {
                let mut album = Album::query().lock_for_update().find_or_fail(album.id).await?;
                album.write_changes(&values).await?;
                if attempts.fetch_add(1, Ordering::SeqCst) == 0 {
                    cancel_transaction().await?;
                }
                Ok(())
            })
            .await?;
            assert_eq!(attempts.load(Ordering::SeqCst), 2);
            assert_eq!(
                stored().await?,
                (
                    vec!["Court".to_owned()],
                    vec![(album.id, "Carey".to_owned()), (album.id, "Help me".to_owned())]
                )
            );
            assert_eq!(savepoints.load(Ordering::SeqCst), 0);
            Ok(())
        }),
    )
    .await
}
