use std::sync::LazyLock;

use crate::common::{self, PDF, authenticated, edit_article, login, on_created_database, upload_media};
use app::admin_form::{AdminForm, AdminFormProcessor, AdminSection, FormField, media_uploads};
use app::admin_list::{
    AdminList, Column, ColumnBinding, ListColumns, ListSection, NoFilters, SectionMenu, SectionRoutes,
};
use app::config::admin_list::{ADMIN_CMS_GROUP, ARTICLES, EXAMPLES, ROLES, SOCIALS, WIDGETS};
use app::field_spec::{Field, FieldSpec};
use app::models::{AdminUser, Article, Example, ExampleInput, Media, Social, SocialInput, Widget};
use app::testing::on_committed_database_with_sections;
use laravel::db::{self, Builder};
use laravel::http::Request;
use laravel::http::client::Attachment;
use laravel::model::{Column as ModelColumn, Fill, create, model, update};
use laravel::routing::RouteModel;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::validation::{InvalidInput, Rules, ValidatesRequest};
use serde::Serialize;
use serde_json::{Value, json};
use tokio::sync::Semaphore;

/// A section whose only media is an image, declared here alone: nothing shared names it.
#[model]
pub struct Poster {
    pub id: u64,
    pub name: String,
    pub image_media_id: Option<u64>,
}

impl AdminSection for Poster {
    const SECTION: &'static str = "posters";
    const PAGE_TITLE: &'static str = "Posters";
    const ATTACHED_MEDIA: &'static [ModelColumn<Self, Option<u64>>] = &[Poster::image_media_id];

    fn field_spec() -> FieldSpec {
        FieldSpec::new(Self::SECTION).add(Field::image("image_media_id"))
    }

    fn id(&self) -> u64 {
        self.id
    }

    fn title(&self) -> &str {
        &self.name
    }
}

impl ListColumns for Poster {
    const BINDINGS: &'static [ColumnBinding<Self>] = &[];
    const COLUMNS: &'static [Column] = &[];
}

impl AdminList for Poster {
    type Filters = NoFilters;
    type Page = ();

    fn list_query(_: &AdminUser) -> Builder<Self> {
        Self::query()
    }

    fn cell(&self, _: &str, _: &()) -> laravel::Result<Value> {
        unreachable!("the list has no columns")
    }
}

#[laravel::input]
#[derive(Default, Serialize)]
pub struct PosterInput {
    name: String,
    image_media_id: Option<u64>,
}

impl From<&Poster> for PosterInput {
    fn from(poster: &Poster) -> Self {
        Self {
            name: poster.name.clone(),
            image_media_id: poster.image_media_id,
        }
    }
}

impl ValidatesRequest for PosterInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let current_id = request.route(Poster::PARAMETER).and_then(|id| id.parse().ok());
        Ok(Poster::field_spec().rules(rules, current_id))
    }
}

impl AdminForm for Poster {
    type Input = PosterInput;

    async fn fields(record: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(Self::field_spec().form_fields_with(media_uploads(record).await?))
    }
}

#[derive(Fill)]
#[fills(Poster)]
pub struct PosterValues {
    name: String,
    image_media_id: Option<u64>,
}

impl AdminFormProcessor for Poster {
    type Prepared = PosterValues;

    async fn prepare(_: Option<&Self>, input: PosterInput, _: &AdminUser) -> laravel::Result<PosterValues> {
        Ok(PosterValues {
            name: input.name,
            image_media_id: input.image_media_id,
        })
    }

    async fn insert(values: &PosterValues) -> laravel::Result<Self> {
        create!(Poster { ..values }).await
    }

    async fn change(&mut self, values: &PosterValues) -> laravel::Result<()> {
        update!(self { ..values }).await
    }
}

const POSTERS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Poster>(),
    menu: SectionMenu::new("section.posters", "fas fa-image", ADMIN_CMS_GROUP),
    columns: Poster::COLUMNS,
    ..ROLES
};

const SECTIONS: &[&ListSection] = &[&POSTERS, &ARTICLES, &EXAMPLES, &SOCIALS, &WIDGETS];

fn with_posters() -> Application {
    app::testing::with_sections(SECTIONS).create()
}

const CREATE_POSTER: &str = "/admin-era/create/posters";

fn edit_poster(id: u64) -> String {
    format!("/admin-era/edit/posters/{id}")
}

async fn create_posters_table() -> laravel::Result<()> {
    db::query!("CREATE TABLE posters (id BIGSERIAL PRIMARY KEY, name TEXT NOT NULL, image_media_id BIGINT NULL)")
        .statement()
        .await?;
    Ok(())
}

/// The Posters table and a session that may open every section.
async fn poster_session(app: &Application) -> laravel::Result<TestResponse> {
    create_posters_table().await?;
    login(app, "su").await
}

fn article_form(image: Option<u64>) -> Value {
    json!({ "title": "About us", "is_active": true, "image_media_id": image })
}

async fn article_with(image: Option<u64>) -> laravel::Result<Article> {
    create!(Article::factory() { image_media_id: image }).await
}

/// Puts the reference in place without the form, as data older than its checks would.
async fn poster_with(image: Option<u64>) -> laravel::Result<Poster> {
    create!(Poster {
        name: "Spring",
        image_media_id: image
    })
    .await
}

async fn upload_image(app: &Application, session: &TestResponse, name: &str) -> u64 {
    upload_media(
        app,
        session,
        "/admin-era/media/posters/image_media_id",
        Attachment::fake_image(name, 64, 48),
    )
    .await
}

#[laravel::test(app = with_posters)]
async fn an_image_only_section_attaches_its_image_and_refuses_a_document(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let session = poster_session(&app).await?;
    let image = upload_image(&app, &session, "poster.png").await;
    let document = upload_media(
        &app,
        &session,
        "/admin-era/media/articles/doc_media_id",
        Attachment::from_data(PDF.to_vec(), "scheda.pdf"),
    )
    .await;

    authenticated(app.post(CREATE_POSTER), &session)
        .json(json!({ "name": "Spring", "image_media_id": image }))
        .await
        .assert_redirect();
    let poster = Poster::query().first_or_fail().await?;
    assert_eq!(poster.image_media_id, Some(image));
    app.get(edit_poster(poster.id))
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .has_count("fields", 1)
        .equals("fields.0.key", "image_media_id")
        .equals("fields.0.stored.name", "poster.png")
        .equals("values.image_media_id", image);

    for refused in [document, 999_999, u64::MAX] {
        authenticated(app.put(edit_poster(poster.id)), &session)
            .json(json!({ "name": "Changed", "image_media_id": refused }))
            .await
            .assert_invalid(&["image_media_id"]);
    }
    let kept = Poster::find_or_fail(poster.id).await?;
    assert_eq!((kept.name.as_str(), kept.image_media_id), ("Spring", Some(image)));
    Ok(())
}

#[laravel::test(app = with_posters)]
async fn replacing_clearing_and_deleting_leave_every_image_and_file_behind(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let session = poster_session(&app).await?;
    let first = upload_image(&app, &session, "first.png").await;
    let second = upload_image(&app, &session, "second.png").await;
    let poster = poster_with(Some(first)).await?;
    let other = poster_with(Some(upload_image(&app, &session, "other.png").await)).await?;

    for image in [Some(first), Some(second), None, Some(second)] {
        authenticated(app.put(edit_poster(poster.id)), &session)
            .json(json!({ "name": "Spring", "image_media_id": image }))
            .await
            .assert_redirect()
            .assert_valid(&["image_media_id"]);
        assert_eq!(Poster::find_or_fail(poster.id).await?.image_media_id, image);
    }
    authenticated(app.delete(format!("/admin-era/list/posters/{}", poster.id)), &session)
        .await
        .assert_redirect();

    assert!(Poster::find(poster.id).await?.is_none());
    assert_eq!(
        Poster::find_or_fail(other.id).await?.image_media_id,
        other.image_media_id
    );
    assert_eq!(Media::query().count().await?, 3);
    for name in ["first", "second", "other"] {
        disk.assert_exists(&format!("images/posters/{name}.png")).await;
    }
    Ok(())
}

#[laravel::test(app = with_posters)]
async fn sections_refuse_each_others_images_even_between_records_with_the_same_id(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("media")?;
    let session = poster_session(&app).await?;
    let of_article = upload_image(&app, &session, "article.png").await;
    let of_poster = upload_image(&app, &session, "poster.png").await;
    let article = article_with(Some(of_article)).await?;
    db::query!("INSERT INTO posters (id, name, image_media_id) VALUES ({article.id}, 'Spring', {of_poster})")
        .statement()
        .await?;

    authenticated(app.put(edit_article(article.id)), &session)
        .json(article_form(Some(of_poster)))
        .await
        .assert_invalid(&["image_media_id"]);
    authenticated(app.put(edit_poster(article.id)), &session)
        .json(json!({ "name": "Changed", "image_media_id": of_article }))
        .await
        .assert_invalid(&["image_media_id"]);

    assert_eq!(
        Article::find_or_fail(article.id).await?.image_media_id,
        Some(of_article)
    );
    let poster = Poster::find_or_fail(article.id).await?;
    assert_eq!(
        (poster.name.as_str(), poster.image_media_id),
        ("Spring", Some(of_poster))
    );
    Ok(())
}

#[laravel::test(app = with_posters)]
async fn an_image_of_a_social_or_a_widget_is_taken_for_every_other_section(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let session = poster_session(&app).await?;
    let of_social = upload_image(&app, &session, "social.png").await;
    let of_widget = upload_image(&app, &session, "widget.png").await;
    let social = create!(Social::factory() { image_media_id: Some(of_social) }).await?;
    let widget = create!(Widget::factory() { image_media_id: Some(of_widget) }).await?;

    for taken in [of_social, of_widget] {
        for url in [
            CREATE_POSTER,
            "/admin-era/create/articles",
            "/admin-era/create/examples",
        ] {
            authenticated(app.post(url), &session)
                .json(json!({ "name": "Spring", "title": "Spring", "is_active": true, "image_media_id": taken }))
                .await
                .assert_invalid(&["image_media_id"]);
        }
    }

    assert_eq!(Social::find_or_fail(social.id).await?.image_media_id, Some(of_social));
    assert_eq!(Widget::find_or_fail(widget.id).await?.image_media_id, Some(of_widget));
    assert_eq!(Poster::query().count().await?, 0);
    Ok(())
}

#[laravel::test(app = with_posters)]
async fn records_that_already_share_an_image_keep_it_until_one_lets_go(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let session = poster_session(&app).await?;
    let shared = upload_image(&app, &session, "shared.png").await;
    let article = article_with(Some(shared)).await?;
    let poster = poster_with(Some(shared)).await?;

    authenticated(app.put(edit_article(article.id)), &session)
        .json(article_form(Some(shared)))
        .await
        .assert_redirect()
        .assert_valid(&["image_media_id"]);
    authenticated(app.put(edit_poster(poster.id)), &session)
        .json(json!({ "name": "Kept", "image_media_id": shared }))
        .await
        .assert_redirect()
        .assert_valid(&["image_media_id"]);
    assert_eq!(Poster::find_or_fail(poster.id).await?.name, "Kept");

    authenticated(app.put(edit_article(article.id)), &session)
        .json(article_form(None))
        .await
        .assert_redirect();
    authenticated(app.put(edit_article(article.id)), &session)
        .json(article_form(Some(shared)))
        .await
        .assert_invalid(&["image_media_id"]);

    assert_eq!(Article::find_or_fail(article.id).await?.image_media_id, None);
    assert_eq!(Poster::find_or_fail(poster.id).await?.image_media_id, Some(shared));
    assert!(Media::find(shared).await?.is_some());
    disk.assert_exists("images/posters/shared.png").await;
    Ok(())
}

#[laravel::test(app = with_posters)]
async fn a_save_that_omits_the_image_keeps_the_one_stored_since_the_record_was_loaded(
    _app: Application,
) -> laravel::Result<()> {
    let actor = AdminUser::factory().su().create().await?;
    let (first, later) = (image_row("first").await?, image_row("later").await?);
    let stale = create!(Social {
        title: "Mastodon",
        icon: Some("fa-mastodon"),
        link: Some("https://example.com"),
        image_media_id: Some(first)
    })
    .await?;
    let id = stale.id;
    let mut current = Social::find_or_fail(id).await?;
    update!(current {
        image_media_id: Some(later)
    })
    .await?;

    let mut input = SocialInput::from(&stale);
    input.title = Some("Renamed".into());
    input.image_media_id = Default::default();
    stale.update_record(input, &actor).await?;

    let saved = Social::find_or_fail(id).await?;
    assert_eq!((saved.title.as_str(), saved.image_media_id), ("Renamed", Some(later)));
    Ok(())
}

#[laravel::test(app = with_posters)]
async fn one_image_cannot_be_both_a_new_image_and_the_kept_crop(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let session = poster_session(&app).await?;
    let crop = upload_image(&app, &session, "crop.png").await;
    let related = article_with(None).await?;
    let input = |image, crop| ExampleInput {
        article_2_id: Some(related.id),
        image_media_id: image,
        image_crop_media_id: crop,
        ..ExampleInput::titled("Cropped")
    };
    let mut example = Example::save_form(None, input(None, None)).await?;
    update!(example {
        image_crop_media_id: Some(crop)
    })
    .await?;

    let refused = Example::save_form(Some(example.id), input(Some(crop), Some(crop))).await;

    let error = refused.expect_err("the image is the crop the same save keeps");
    let errors = error.downcast_ref::<InvalidInput>().expect("a validation error");
    assert!(format!("{errors:?}").contains("image_media_id"));
    let kept = Example::find_or_fail(example.id).await?;
    assert_eq!((kept.image_media_id, kept.image_crop_media_id), (None, Some(crop)));
    Ok(())
}

#[laravel::test(app = with_posters)]
async fn a_failed_save_and_a_rolled_back_deletion_keep_the_references(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let session = poster_session(&app).await?;
    let old = upload_image(&app, &session, "old.png").await;
    let new = upload_image(&app, &session, "new.png").await;
    let poster = poster_with(Some(old)).await?;
    db::query!("ALTER TABLE posters ADD CONSTRAINT not_renamed CHECK (name <> 'Refused')")
        .statement()
        .await?;

    authenticated(app.put(edit_poster(poster.id)), &session)
        .json(json!({ "name": "Refused", "image_media_id": new }))
        .await
        .assert_status(500);
    let rolled_back = db::transaction(async |_| {
        Poster::find_or_fail(poster.id).await?.delete().await?;
        Err::<(), laravel::Error>(std::io::Error::other("the deletion is rolled back").into())
    })
    .await;
    assert!(rolled_back.is_err());

    let kept = Poster::find_or_fail(poster.id).await?;
    assert_eq!((kept.name.as_str(), kept.image_media_id), ("Spring", Some(old)));
    for name in ["old", "new"] {
        disk.assert_exists(&format!("images/posters/{name}.png")).await;
    }
    // The failed save took nothing: the image is still free.
    authenticated(app.post(CREATE_POSTER), &session)
        .json(json!({ "name": "Autumn", "image_media_id": new }))
        .await
        .assert_redirect()
        .assert_valid(&["image_media_id"]);
    Ok(())
}

#[laravel::test(app = with_posters)]
async fn deleting_a_selection_leaves_images_documents_and_crops_behind(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let session = poster_session(&app).await?;
    let related = article_with(None).await?;
    let mut ids = Vec::new();
    for name in ["one", "two"] {
        let mut example = Example::save_form(
            None,
            ExampleInput {
                article_2_id: Some(related.id),
                ..ExampleInput::titled(name)
            },
        )
        .await?;
        update!(example {
            image_media_id: Some(upload_image(&app, &session, &format!("{name}.png")).await),
            image_crop_media_id: Some(upload_image(&app, &session, &format!("{name}-crop.png")).await)
        })
        .await?;
        ids.push(example.id);
    }

    authenticated(app.delete("/admin-era/list/examples"), &session)
        .json(json!({ "ids": ids }))
        .await
        .assert_redirect();

    assert_eq!(Example::query().count().await?, 0);
    assert_eq!(Media::query().count().await?, 4);
    for name in ["one", "one-crop", "two", "two-crop"] {
        disk.assert_exists(&format!("images/posters/{name}.png")).await;
    }
    Ok(())
}

#[laravel::test(app = with_posters)]
async fn a_form_with_two_uploads_shows_each_field_its_own_file(app: Application) -> laravel::Result<()> {
    storage::fake("media")?;
    let session = poster_session(&app).await?;
    let image = upload_image(&app, &session, "cover.png").await;
    let document = upload_media(
        &app,
        &session,
        "/admin-era/media/articles/doc_media_id",
        Attachment::from_data(PDF.to_vec(), "sheet.pdf"),
    )
    .await;
    let article = create!(Article::factory() {
        image_media_id: Some(image),
        doc_media_id: Some(document)
    })
    .await?;

    let page = app.get(edit_article(article.id)).with_cookies_from(&session).await;

    let inertia = page.assert_inertia();
    let fields = inertia.prop("fields").expect("the page has fields");
    let stored: Vec<_> = fields
        .as_array()
        .expect("the fields are a list")
        .iter()
        .filter(|field| field.get("uploadUrl").is_some())
        .map(|field| (field["key"].clone(), field["stored"]["name"].clone()))
        .collect();
    assert_eq!(
        stored,
        [
            (json!("image_media_id"), json!("cover.png")),
            (json!("doc_media_id"), json!("sheet.pdf"))
        ]
    );
    Ok(())
}

static COMMITTED_DATABASE: LazyLock<String> = LazyLock::new(common::database_name);

fn with_committed_posters() -> Application {
    on_committed_database_with_sections(&COMMITTED_DATABASE, SECTIONS).create()
}

/// Both saves have passed the form's check when they meet at the lock, and only the check made under it can tell the
/// second one that the image is gone.
#[laravel::test(app = with_committed_posters)]
async fn of_two_sections_saving_the_same_image_at_once_only_one_gets_it(app: Application) -> laravel::Result<()> {
    on_created_database(
        &COMMITTED_DATABASE,
        Box::pin(async {
            app.command("migrate --force").await.assert_successful();
            let session = poster_session(&app).await?;
            let own = image_row("own").await?;
            let article = article_with(None).await?;
            let poster = poster_with(Some(own)).await?;

            for round in ["first", "second", "third"] {
                let wanted = image_row(round).await?;
                let locked = Semaphore::new(0);
                let holder = db::transaction(async |_| {
                    Media::query()
                        .filter(Media::id.eq(wanted))
                        .lock_for_update()
                        .first_or_fail()
                        .await?;
                    locked.add_permits(2);
                    common::wait_for_locks("update media set size%", 2).await
                });
                let save = async |request: TestRequest, form: Value| {
                    locked.acquire().await?.forget();
                    Ok(authenticated(request, &session).json(form).await)
                };
                let ((), of_article, of_poster) = tokio::try_join!(
                    holder,
                    save(app.put(edit_article(article.id)), article_form(Some(wanted))),
                    save(
                        app.put(edit_poster(poster.id)),
                        json!({ "name": round, "image_media_id": wanted })
                    ),
                )?;

                let saved_article = Article::find_or_fail(article.id).await?;
                let saved_poster = Poster::find_or_fail(poster.id).await?;
                if saved_article.image_media_id == Some(wanted) {
                    of_article.assert_redirect().assert_valid(&["image_media_id"]);
                    of_poster.assert_invalid(&["image_media_id"]);
                    assert_eq!(
                        (saved_poster.name.as_str(), saved_poster.image_media_id),
                        ("Spring", Some(own))
                    );
                } else {
                    of_poster.assert_redirect().assert_valid(&["image_media_id"]);
                    of_article.assert_invalid(&["image_media_id"]);
                    assert_eq!(saved_article.image_media_id, None);
                    assert_eq!(saved_poster.image_media_id, Some(wanted));
                }

                let (mut article, mut poster) = (saved_article, saved_poster);
                update!(article { image_media_id: None }).await?;
                update!(poster {
                    name: "Spring",
                    image_media_id: Some(own)
                })
                .await?;
            }
            Ok(())
        }),
    )
    .await
}

async fn image_row(name: &str) -> laravel::Result<u64> {
    let media = create!(Media {
        collection_name: "images",
        disk: "media",
        file_name: format!("images/posters/{name}.png"),
        file_ext: "png",
        size: 10_u64,
        original_name: format!("{name}.png"),
        width: Some(64),
        height: Some(48),
    })
    .await?;
    Ok(media.id)
}
