use super::translated_text::translated_fields;
use laravel::db::{self, Builder, Condition, Driver};
use laravel::errors::Status;
use laravel::http::Request;
use laravel::model::{
    BelongsTo, Changes, Draft, Faker, HasMany, HasOne, Hooks, IntoCreate, create, factory, model, update,
};
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, Rule, Rules, Sometimes, Validate, ValidatesRequest};
use serde::Serialize;

use super::media::delete_unless_kept;
use crate::admin_fields::{SORT, resolve_optional, serialize_optional};
use crate::admin_form::AdminSection;
use crate::config::admin_path::{AdminPath, RESERVED_PREFIXES};
use crate::config::website_locales::WebsiteLocales;
use crate::models::StatusBuilder;

mod builder;
mod fields;
mod form;
mod list;
pub(crate) mod placeholder_content;

pub const HOME_SLUG: &str = "home";

#[model(hooks)]
pub struct Article {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub template_id: Option<u64>,
    pub color: Option<String>,
    pub link: Option<String>,
    pub video: Option<String>,
    pub image_media_id: Option<u64>,
    pub doc_media_id: Option<u64>,
    #[default]
    pub sort: i32,
    #[default]
    pub is_active: bool,
    #[default]
    pub top_menu: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub translations: HasMany<ArticleTranslation>,
    #[has_one(filter = ArticleTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<ArticleTranslation>,
    #[belongs_to(foreign_key = "parent_id")]
    pub parent: BelongsTo<Option<Article>>,
    #[has_many(foreign_key = "parent_id")]
    pub children: HasMany<Article>,
}

translated_fields! {
    record: Article,
    translation: ArticleTranslation(article_id, article),
    text_input: ArticleTextInput,
    input: ArticleInput,
    text_fields: {
        #[validate(max_length(255))]
        menu_title,
        #[validate(max_length(255))]
        subtitle,
        r#abstract,
        description,
    },
    slug_and_seo: slug(Some(is_reserved_slug)),
    rich_text: [r#abstract, description],
}

/// What `Article::compose` and `Article::revise` take: the Article's own fields and its required Primary Locale text, plus optional Secondary Locale text.
///
/// An omitted `slug` is generated on create and kept on update. Sending a blank slug regenerates it from the title.
/// A `sort` left as `None` is filled in by `compose` and kept by `revise`.
/// `parent_id: None` moves an Article to the root.
/// `secondary: None` leaves any Secondary Locale text unchanged on `revise`, and a field the panel leaves out keeps its stored value.
/// A panel whose sent fields are all empty, its title among them, removes the translation on `revise`.
///
/// Validation reports Article, Primary Locale, and Secondary Locale field errors together.
/// `image_media_id: None` and `doc_media_id: None` remove the Article's image and document; replacing or removing
/// one deletes it on save.
#[laravel::input]
#[derive(Debug, Default, Clone, Serialize)]
pub struct ArticleInput {
    pub parent_id: Option<u64>,
    /// The form never writes or shows it.
    #[serde(skip_serializing)]
    pub template_id: Option<u64>,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(regex(r"\A#[0-9a-fA-F]{6}\z"))]
    pub color: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(url, max_length(255))]
    pub link: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(url, max_length(255))]
    pub video: Sometimes<Option<String>>,
    pub image_media_id: Option<u64>,
    pub doc_media_id: Option<u64>,
    pub sort: Option<i32>,
    pub top_menu: Option<bool>,
    pub is_active: bool,
    #[validate(required, max_length(255))]
    pub title: String,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(max_length(255))]
    pub menu_title: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(max_length(255))]
    pub subtitle: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(regex(r"\A[a-z0-9-]+\z"), max_length(255))]
    pub slug: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub r#abstract: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub description: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub seo_title: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub seo_description: Sometimes<Option<String>>,
    #[serde(skip_serializing)]
    pub seo_no_index: Sometimes<bool>,
    /// Shown by the form through `extra_values`.
    #[serde(skip_serializing)]
    pub secondary: Option<ArticleTextInput>,
}

impl ArticleInput {
    /// An input with only its title, for code that builds one outside a request.
    pub fn titled(title: &str) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }
}

impl From<&Article> for ArticleInput {
    /// The Article's own fields: its text comes from the translated text block.
    fn from(article: &Article) -> Self {
        Self {
            parent_id: article.parent_id,
            color: Sometimes::Present(article.color.clone()),
            link: Sometimes::Present(article.link.clone()),
            video: Sometimes::Present(article.video.clone()),
            image_media_id: article.image_media_id,
            doc_media_id: article.doc_media_id,
            sort: Some(article.sort),
            top_menu: Some(article.top_menu),
            is_active: article.is_active,
            ..Self::default()
        }
    }
}

impl Article {
    pub fn with_translation() -> Builder<Article> {
        Article::query().with(Article::translation)
    }

    pub fn published() -> Builder<Article> {
        Article::with_translation().active()
    }

    /// The Home text in this Website Locale, without content fallback.
    pub fn home(locale: &str) -> Builder<ArticleTranslation> {
        Article::page(locale, HOME_SLUG)
    }

    /// The text with this slug in this Website Locale of a Published Article, without content fallback.
    pub fn page(locale: &str, slug: &str) -> Builder<ArticleTranslation> {
        Article::published_texts(locale).filter(ArticleTranslation::slug.eq(slug))
    }

    /// The texts in this Website Locale of the Published Articles: an Article without one does not exist in that locale.
    pub fn published_texts(locale: &str) -> Builder<ArticleTranslation> {
        ArticleTranslation::query()
            .filter(ArticleTranslation::locale.eq(locale))
            .has_where(ArticleTranslation::article, Article::is_active.eq(true))
    }

    /// Siblings in reading order: by `sort`, then by `id`. `None` reads the root Articles, those without a parent.
    pub fn children_of(parent_id: Option<u64>) -> Builder<Article> {
        Article::with_translation()
            .filter(sits_under(parent_id))
            .order_by(Article::sort)
            .order_by(Article::id)
    }

    /// Creates an Article with its text: the only way to create one outside factories.
    ///
    /// Generates the slug from the title when none is given and puts the Article after the last of its siblings.
    pub async fn compose(mut input: ArticleInput) -> laravel::Result<Article> {
        SORT.validate("sort", input.sort).await?;
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;

        db::transaction_with_attempts(3, async |_| {
            lock_article_writes().await?;
            super::media::validate_attachments::<Self>(input.image_media_id, input.doc_media_id, None, None).await?;
            let input = input.clone();
            reject_missing_parent(input.parent_id).await?;

            let sort = match input.sort {
                Some(sort) => sort,
                None => sort_after_children_of(input.parent_id).await?,
            };
            let article = create!(Article {
                parent_id: input.parent_id,
                template_id: input.template_id,
                color: resolve_optional(input.color, None),
                link: resolve_optional(input.link, None),
                video: resolve_optional(input.video, None),
                image_media_id: input.image_media_id,
                doc_media_id: input.doc_media_id,
                sort: sort,
                is_active: input.is_active,
                top_menu: input.top_menu.unwrap_or(true),
            })
            .await?;

            article.save_texts(&texts).await?;

            Ok(article)
        })
        .await
    }

    /// Updates an Article and its text together: the only way to save changes to its text.
    ///
    /// Rejects a parent that is the Article itself or one of its descendants.
    /// The slug never follows a changed title: only a blank one is generated again, from the current title.
    pub async fn revise(&mut self, mut input: ArticleInput) -> laravel::Result<()> {
        SORT.validate("sort", input.sort).await?;
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let id = self.id;

        let article = db::transaction_with_attempts(3, async |_| {
            lock_article_writes().await?;
            super::media::validate_attachments::<Self>(input.image_media_id, input.doc_media_id, Some(id), None)
                .await?;
            let input = input.clone();
            reject_missing_parent(input.parent_id).await?;

            if ancestors_from(input.parent_id).await?.contains(&id) {
                return Err(rejected_parent(
                    "An Article cannot sit under itself or one of its descendants.",
                ));
            }

            let mut article = Article::find_or_fail(id).await?;
            let sort = input.sort.unwrap_or(article.sort);
            let stored_image = article.image_media_id;
            let stored_doc = article.doc_media_id;

            update!(article {
                parent_id: input.parent_id,
                template_id: input.template_id,
                color: resolve_optional(input.color, article.color.clone()),
                link: resolve_optional(input.link, article.link.clone()),
                video: resolve_optional(input.video, article.video.clone()),
                image_media_id: input.image_media_id,
                doc_media_id: input.doc_media_id,
                sort: sort,
                is_active: input.is_active,
                top_menu: input.top_menu.unwrap_or(article.top_menu),
            })
            .await?;
            delete_unless_kept(stored_image, input.image_media_id).await?;
            delete_unless_kept(stored_doc, input.doc_media_id).await?;

            article.save_texts(&texts).await?;

            Article::with_translation().find_or_fail(id).await
        })
        .await?;

        *self = article;
        Ok(())
    }
}

/// Any Admin User may submit it: the admin routes taking it already require the admin login.
impl ValidatesRequest for ArticleInput {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        super::media::attachment_rules(
            request,
            Article::field_spec().rules(rules.field("sort", SORT.rules()), None),
        )
    }
}

#[derive(Debug, thiserror::Error, Status)]
#[error("An Article with children cannot be deleted.")]
#[status(409)]
pub struct ArticleHasChildren;

impl Hooks for Article {
    async fn deleting(&self) -> laravel::Result<()> {
        let has_children = Article::query().filter(sits_under(Some(self.id))).exists().await?;

        if has_children {
            return Err(ArticleHasChildren.into());
        }

        Ok(())
    }
}

pub(super) async fn lock_article_writes() -> laravel::Result<()> {
    // Take the write lock before reading ancestors, sibling order, or available slugs...
    if db::default_connection()?.driver() == Driver::Postgres {
        db::query!("LOCK TABLE articles IN SHARE ROW EXCLUSIVE MODE")
            .statement()
            .await?;
    } else {
        // SQLite enters a write transaction even when the update matches no rows...
        db::query!("UPDATE articles SET sort = sort WHERE 1 = 0")
            .update()
            .await?;
    }

    Ok(())
}

fn sits_under(parent_id: Option<u64>) -> Condition {
    match parent_id {
        Some(parent_id) => Article::parent_id.eq(parent_id),
        None => Article::parent_id.is_null(),
    }
}

async fn sort_after_children_of(parent_id: Option<u64>) -> laravel::Result<i32> {
    let last: Option<i32> = Article::query()
        .filter(sits_under(parent_id))
        .max(Article::sort)
        .await?;

    let Some(last) = last else {
        return Ok(0);
    };

    last.checked_add(1).ok_or_else(|| {
        InvalidInput::new()
            .with("sort", "No automatic sort value is available for these siblings.")
            .into()
    })
}

async fn reject_missing_parent(parent_id: Option<u64>) -> laravel::Result<()> {
    let Some(parent_id) = parent_id else {
        return Ok(());
    };

    if Article::find(parent_id).await?.is_none() {
        return Err(rejected_parent("The parent Article does not exist."));
    }

    Ok(())
}

async fn ancestors_from(parent_id: Option<u64>) -> laravel::Result<Vec<u64>> {
    let mut ancestors = Vec::new();
    let mut next = parent_id;

    // A cycle already in the data must end the walk, not loop forever.
    while let Some(id) = next.filter(|id| !ancestors.contains(id)) {
        ancestors.push(id);
        next = Article::find(id).await?.and_then(|ancestor| ancestor.parent_id);
    }

    Ok(ancestors)
}

fn rejected_parent(message: &str) -> laravel::Error {
    InvalidInput::new().with("parent_id", message).into()
}

/// With a single Website Locale, pages sit at `/{slug}` beside the application's own first path segments, which win.
pub(crate) fn is_reserved_slug(slug: &str) -> bool {
    RESERVED_PREFIXES.contains(&slug) || laravel::config().section::<AdminPath>().prefix.as_str() == slug
}

#[factory(Article)]
pub struct ArticleFactory;

impl ArticleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Article> {
        create!(Article {
            translation: ArticleTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
                slug: fake.unique().slug(),
            },
        })
    }

    pub fn published(self) -> Self {
        self.state(|article, _| article.is_active(true))
    }
}

impl ArticleTranslation {
    /// The address of this text's page on the website, Home sitting at the root of its Website Locale.
    ///
    /// `None` without a slug, and with a single Website Locale for a reserved slug saved before such slugs were
    /// refused: that address belongs to another part of the website. The page itself shows only once Published.
    pub fn page_path(&self) -> Option<String> {
        let slug = self.slug.as_deref()?;
        let config = laravel::config();
        let locales = config.section::<WebsiteLocales>();
        if !locales.is_multilingual() && is_reserved_slug(slug) {
            return None;
        }
        let path = if slug == HOME_SLUG { "" } else { slug };

        Some(locales.address(&self.locale, path))
    }
}
