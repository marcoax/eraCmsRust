use laravel::db::{self, Builder, Condition, Driver};
use laravel::errors::Status;
use laravel::model::{
    BelongsTo, Changes, Draft, Faker, HasMany, HasOne, Hooks, IntoCreate, create, factory, model, update,
};
use laravel::str::Str;
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, Validate};

use crate::config::admin_path::{AdminPath, RESERVED_PREFIXES};
use crate::config::website_locales::WebsiteLocales;

mod form;
mod rich_text;

pub const HOME_SLUG: &str = "home";

const SLUG_MAX_LENGTH: usize = 255;

#[model(hooks)]
pub struct Article {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub template_id: Option<u64>,
    pub color: Option<String>,
    pub link: Option<String>,
    pub video: Option<String>,
    #[default]
    pub sort: i32,
    #[default]
    pub is_active: bool,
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

/// What `Article::compose` and `Article::revise` take: the Article's own fields and its required Primary Locale text, plus optional Secondary Locale text.
///
/// A `slug` left as `None` (or blank) is generated from the title by both `compose` and `revise`; `sort` left as `None` is filled in by `compose` and kept by `revise`.
/// `parent_id: None` moves an Article to the root.
/// `secondary: None` leaves any Secondary Locale text unchanged on `revise`, while an entirely blank `secondary` means the Article has no text in that locale: `revise` deletes it.
///
/// Validation reports Article, Primary Locale, and Secondary Locale field errors together.
/// Any Admin User may submit it: the admin routes taking it already require the admin login.
#[laravel::input]
#[validate(anyone)]
#[derive(Debug, Default, Clone)]
pub struct ArticleInput {
    pub parent_id: Option<u64>,
    pub template_id: Option<u64>,
    #[validate(regex(r"\A#[0-9a-fA-F]{6}\z"))]
    pub color: Option<String>,
    #[validate(url, max_length(255))]
    pub link: Option<String>,
    #[validate(url, max_length(255))]
    pub video: Option<String>,
    #[validate(min_value(0))]
    pub sort: Option<i32>,
    pub is_active: bool,
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(255))]
    pub menu_title: Option<String>,
    #[validate(max_length(255))]
    pub subtitle: Option<String>,
    #[validate(regex(r"\A[a-z0-9-]+\z"), max_length(255))]
    pub slug: Option<String>,
    pub r#abstract: Option<String>,
    pub description: Option<String>,
    #[validate(max_length(255))]
    pub seo_title: Option<String>,
    #[validate(max_length(255))]
    pub seo_description: Option<String>,
    #[serde(default)]
    pub seo_no_index: bool,
    pub secondary: Option<ArticleTextInput>,
}

/// Secondary Locale input uses the same text validation rules as the Primary Locale fields on [`ArticleInput`],
/// except that a text left entirely blank needs no title: it stands for no text in that locale.
#[laravel::input]
#[derive(Debug, Default, Clone)]
pub struct ArticleTextInput {
    #[validate(
        required_with(menu_title, subtitle, slug, r#abstract, description, seo_title, seo_description),
        max_length(255)
    )]
    pub title: Option<String>,
    #[validate(max_length(255))]
    pub menu_title: Option<String>,
    #[validate(max_length(255))]
    pub subtitle: Option<String>,
    #[validate(regex(r"\A[a-z0-9-]+\z"), max_length(255))]
    pub slug: Option<String>,
    pub r#abstract: Option<String>,
    pub description: Option<String>,
    #[validate(max_length(255))]
    pub seo_title: Option<String>,
    #[validate(max_length(255))]
    pub seo_description: Option<String>,
    #[serde(default)]
    pub seo_no_index: bool,
}

/// The texts an [`ArticleInput`] writes, each with its locale, and the Secondary Locale whose text it removes.
struct Texts<'a> {
    written: Vec<(&'a str, ArticleTextInput)>,
    removed: Option<&'a str>,
}

impl ArticleTextInput {
    fn is_blank(&self) -> bool {
        [
            &self.title,
            &self.menu_title,
            &self.subtitle,
            &self.slug,
            &self.r#abstract,
            &self.description,
            &self.seo_title,
            &self.seo_description,
        ]
        .into_iter()
        .all(|field| drop_blank(field.as_deref()).is_none())
    }
}

impl ArticleInput {
    async fn take_validated_texts<'a>(&mut self, locales: &'a WebsiteLocales) -> laravel::Result<Texts<'a>> {
        self.validate().await?;
        let primary = ArticleTextInput {
            title: Some(std::mem::take(&mut self.title)),
            menu_title: self.menu_title.take(),
            subtitle: self.subtitle.take(),
            slug: self.slug.take(),
            r#abstract: self.r#abstract.take(),
            description: self.description.take(),
            seo_title: self.seo_title.take(),
            seo_description: self.seo_description.take(),
            seo_no_index: self.seo_no_index,
        };

        let mut texts = Texts {
            written: vec![(locales.primary.as_str(), primary)],
            removed: None,
        };
        match self.secondary.take() {
            None => {}
            Some(text) if text.is_blank() => {
                if text.seo_no_index {
                    return Err(InvalidInput::new()
                        .with("secondary.seo_no_index", "seo.noIndexNeedsTitle")
                        .into());
                }
                texts.removed = locales.secondary();
            }
            Some(text) => {
                let locale = locales
                    .secondary()
                    .ok_or_else(|| InvalidInput::new().with("secondary", "No Secondary Locale is configured."))?;
                texts.written.push((locale, text));
            }
        }
        Ok(texts)
    }
}

impl Article {
    pub fn with_translation() -> Builder<Article> {
        Article::query().with(Article::translation)
    }

    pub fn published() -> Builder<Article> {
        Article::with_translation().filter(Article::is_active.eq(true))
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

    pub async fn translation_in(&self, locale: &str) -> laravel::Result<Option<ArticleTranslation>> {
        self.translations()
            .filter(ArticleTranslation::locale.eq(locale))
            .first()
            .await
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
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;

        db::transaction_with_attempts(3, async |_| {
            lock_article_writes().await?;
            let input = input.clone();
            reject_missing_parent(input.parent_id).await?;

            let sort = match input.sort {
                Some(sort) => sort,
                None => sort_after_children_of(input.parent_id).await?,
            };
            let article = create!(Article {
                parent_id: input.parent_id,
                template_id: input.template_id,
                color: input.color,
                link: input.link,
                video: input.video,
                sort: sort,
                is_active: input.is_active,
            })
            .await?;

            for (locale, text) in &texts.written {
                save_text(&article, locale, text.clone(), None).await?;
            }

            Ok(article)
        })
        .await
    }

    /// Updates an Article and its text together: the only way to save changes to its text.
    ///
    /// Rejects a parent that is the Article itself or one of its descendants.
    /// The slug never follows a changed title: only a blank one is generated again, from the current title.
    pub async fn revise(&mut self, mut input: ArticleInput) -> laravel::Result<()> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let id = self.id;

        let article = db::transaction_with_attempts(3, async |_| {
            lock_article_writes().await?;
            let input = input.clone();
            reject_missing_parent(input.parent_id).await?;

            if ancestors_from(input.parent_id).await?.contains(&id) {
                return Err(rejected_parent(
                    "An Article cannot sit under itself or one of its descendants.",
                ));
            }

            let mut article = Article::find_or_fail(id).await?;
            let sort = input.sort.unwrap_or(article.sort);

            update!(article {
                parent_id: input.parent_id,
                template_id: input.template_id,
                color: input.color,
                link: input.link,
                video: input.video,
                sort: sort,
                is_active: input.is_active,
            })
            .await?;

            for (locale, text) in &texts.written {
                let translation = article.translation_in(locale).await?;
                save_text(&article, locale, text.clone(), translation).await?;
            }
            if let Some(locale) = texts.removed
                && let Some(translation) = article.translation_in(locale).await?
            {
                translation.delete().await?;
            }

            Article::with_translation().find_or_fail(id).await
        })
        .await?;

        *self = article;
        Ok(())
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

async fn save_text(
    article: &Article,
    locale: &str,
    text: ArticleTextInput,
    translation: Option<ArticleTranslation>,
) -> laravel::Result<()> {
    let slug_field = if locale == laravel::config().section::<WebsiteLocales>().primary {
        "slug"
    } else {
        "secondary.slug"
    };
    let title = text.title.unwrap_or_default();
    let stored_slug = translation.as_ref().and_then(|translation| translation.slug.as_deref());
    let slug = match drop_blank(text.slug) {
        // A slug saved before reserved slugs were refused stays: with several Website Locales its page still resolves.
        Some(slug) if is_reserved_slug(&slug) && stored_slug != Some(slug.as_str()) => {
            return Err(InvalidInput::new()
                .with(slug_field, "The slug is the address of another part of the website.")
                .into());
        }
        Some(slug) => slug,
        None => slug_from_title(locale, &title, slug_field, translation.as_ref()).await?,
    };

    // Both model writes must run the ArticleTranslation HTML sanitization hooks.
    if let Some(mut translation) = translation {
        update!(translation {
            title: title,
            menu_title: text.menu_title,
            subtitle: text.subtitle,
            slug: Some(slug),
            r#abstract: text.r#abstract,
            description: text.description,
            seo_title: drop_blank(text.seo_title),
            seo_description: drop_blank(text.seo_description),
            seo_no_index: text.seo_no_index,
        })
        .await
        .map_err(|error| reject_taken_slug(error, slug_field))?;
    } else {
        create!(article.translations() {
            locale: locale,
            title: title,
            menu_title: text.menu_title,
            subtitle: text.subtitle,
            slug: Some(slug),
            r#abstract: text.r#abstract,
            description: text.description,
            seo_title: drop_blank(text.seo_title),
            seo_description: drop_blank(text.seo_description),
            seo_no_index: text.seo_no_index,
        })
        .await
        .map_err(|error| reject_taken_slug(error, slug_field))?;
    }
    Ok(())
}

async fn lock_article_writes() -> laravel::Result<()> {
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

/// Blank means absent: a text left empty or made only of spaces counts as not written.
pub(crate) fn drop_blank<T: AsRef<str>>(text: Option<T>) -> Option<T> {
    text.filter(|text| !text.as_ref().trim().is_empty())
}

/// `own` is the text being revised: the slug it holds now is free for it to take again.
async fn slug_from_title(
    locale: &str,
    title: &str,
    slug_field: &str,
    own: Option<&ArticleTranslation>,
) -> laravel::Result<String> {
    let slug = title.ascii().slug();
    let base = shorten_slug(&slug, SLUG_MAX_LENGTH);

    if base.is_empty() {
        return Err(InvalidInput::new()
            .with(
                slug_field,
                "The slug cannot be generated from the title, please enter one.",
            )
            .into());
    }

    let mut slug = base.to_string();
    let mut number = 2;

    while is_reserved_slug(&slug) || is_slug_taken(locale, &slug, own).await? {
        let suffix = format!("-{number}");
        slug = format!("{}{suffix}", shorten_slug(base, SLUG_MAX_LENGTH - suffix.len()));
        number += 1;
    }

    Ok(slug)
}

fn shorten_slug(slug: &str, max_length: usize) -> &str {
    let end = slug
        .char_indices()
        .nth(max_length)
        .map_or(slug.len(), |(index, _)| index);

    slug[..end].trim_end_matches('-')
}

/// With a single Website Locale, pages sit at `/{slug}` beside the application's own first path segments, which win.
pub(crate) fn is_reserved_slug(slug: &str) -> bool {
    RESERVED_PREFIXES.contains(&slug) || laravel::config().section::<AdminPath>().prefix.as_str() == slug
}

async fn is_slug_taken(locale: &str, slug: &str, own: Option<&ArticleTranslation>) -> laravel::Result<bool> {
    ArticleTranslation::query()
        .filter(ArticleTranslation::locale.eq(locale) & ArticleTranslation::slug.eq(slug))
        .filter(own.map(|own| ArticleTranslation::id.ne(own.id)))
        .exists()
        .await
}

fn reject_taken_slug(error: laravel::Error, slug_field: &str) -> laravel::Error {
    if !db::is_unique_violation(&error) {
        return error;
    }

    InvalidInput::new()
        .with(slug_field, "The slug has already been taken.")
        .into()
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

#[model(hooks)]
pub struct ArticleTranslation {
    pub id: u64,
    pub article_id: u64,
    pub locale: String,
    pub title: String,
    pub menu_title: Option<String>,
    pub subtitle: Option<String>,
    pub slug: Option<String>,
    pub r#abstract: Option<String>,
    pub description: Option<String>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    #[default]
    pub seo_no_index: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub article: BelongsTo<Article>,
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

/// HTML sanitization of `abstract` and `description` happens here, on every create and update of a translation.
///
/// Writes that skip hooks (`insert`, `upsert`, `update!` on a query) would save the HTML as it is.
impl Hooks for ArticleTranslation {
    async fn creating(translation: &mut Draft<Self>) -> laravel::Result<()> {
        for column in [ArticleTranslation::r#abstract, ArticleTranslation::description] {
            if let Some(cleaned) = translation.get(column).map(clean_html) {
                translation.set(column, cleaned);
            }
        }

        Ok(())
    }

    async fn updating(&mut self, _changes: &Changes<Self>) -> laravel::Result<()> {
        self.r#abstract = clean_html(&self.r#abstract);
        self.description = clean_html(&self.description);

        Ok(())
    }

    async fn deleting(&self) -> laravel::Result<()> {
        laravel::abort_if(
            self.locale == laravel::config().section::<WebsiteLocales>().primary,
            409,
        )
    }
}

fn clean_html(html: &Option<String>) -> Option<String> {
    html.as_deref().map(rich_text::clean)
}
