use laravel::db::{self, Builder, Condition, Driver};
use laravel::errors::Status;
use laravel::model::{
    BelongsTo, Changes, Draft, Faker, HasMany, HasOne, Hooks, IntoCreate, create, factory, model, update,
};
use laravel::str::Str;
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, Validate};

pub const WEBSITE_LOCALE: &str = "en";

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
    #[has_one(filter = ArticleTranslation::locale.eq(WEBSITE_LOCALE))]
    pub translation: HasOne<ArticleTranslation>,
}

/// What `Article::compose` and `Article::revise` take: the Article's own fields and its text in the website locale.
///
/// `sort` and `slug` left as `None` (or a blank slug) are filled in by `compose` and kept as they are by `revise`.
/// `parent_id: None` is a value, not "unchanged": on `revise` it moves the Article to the root.
#[derive(Debug, Default, Clone, Validate)]
pub struct ArticleInput {
    pub parent_id: Option<u64>,
    pub template_id: Option<u64>,
    #[validate(regex(r"\A#[0-9a-fA-F]{6}\z"))]
    pub color: Option<String>,
    #[validate(url)]
    pub link: Option<String>,
    #[validate(url)]
    pub video: Option<String>,
    #[validate(min_value(0))]
    pub sort: Option<i32>,
    pub is_active: bool,
    #[validate(required, max_length(255))]
    pub title: String,
    pub menu_title: Option<String>,
    pub subtitle: Option<String>,
    #[validate(regex(r"\A[a-z0-9-]+\z"), max_length(255))]
    pub slug: Option<String>,
    pub r#abstract: Option<String>,
    pub description: Option<String>,
}

impl Article {
    pub fn with_translation() -> Builder<Article> {
        Article::query().with(Article::translation)
    }

    pub fn published() -> Builder<Article> {
        Article::with_translation().filter(Article::is_active.eq(true))
    }

    /// The Article the Home shows: the Published one whose text in the website locale has the slug `home`.
    pub fn home() -> Builder<Article> {
        Article::published().has_where(Article::translation, ArticleTranslation::slug.eq(HOME_SLUG))
    }

    /// Siblings in reading order: by `sort`, then by `id`. `None` reads the root Articles, those without a parent.
    pub fn children_of(parent_id: Option<u64>) -> Builder<Article> {
        Article::with_translation()
            .filter(sits_under(parent_id))
            .order_by(Article::sort)
            .order_by(Article::id)
    }

    /// Creates an Article with its translation: the only way to create one outside factories.
    ///
    /// Generates the slug from the title when none is given and puts the Article after the last of its siblings.
    pub async fn compose(input: ArticleInput) -> laravel::Result<Article> {
        input.validate().await?;

        db::transaction_with_attempts(3, async |_| {
            lock_article_writes().await?;
            let input = input.clone();
            reject_missing_parent(input.parent_id).await?;

            let sort = match input.sort {
                Some(sort) => sort,
                None => sort_after_children_of(input.parent_id).await?,
            };
            let slug = match drop_blank(input.slug) {
                Some(slug) => slug,
                None => slug_from_title(&input.title).await?,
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

            create!(article.translations() {
                locale: WEBSITE_LOCALE,
                title: input.title,
                menu_title: input.menu_title,
                subtitle: input.subtitle,
                slug: slug,
                r#abstract: input.r#abstract,
                description: input.description,
            })
            .await
            .map_err(reject_taken_slug)?;

            Ok(article)
        })
        .await
    }

    /// Updates an Article and its translation together: the only way to save changes to either.
    ///
    /// Rejects a parent that is the Article itself or one of its descendants. The slug never follows the title.
    pub async fn revise(&mut self, input: ArticleInput) -> laravel::Result<()> {
        input.validate().await?;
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
            let mut translation = article.translation().first_or_fail().await?;
            let slug = drop_blank(input.slug).or_else(|| translation.slug.clone());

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

            // Updating the model, not the relationship query, is what runs the hook that cleans the HTML...
            update!(translation {
                title: input.title,
                menu_title: input.menu_title,
                subtitle: input.subtitle,
                slug: slug,
                r#abstract: input.r#abstract,
                description: input.description,
            })
            .await
            .map_err(reject_taken_slug)?;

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

async fn slug_from_title(title: &str) -> laravel::Result<String> {
    let slug = title.ascii().slug();
    let base = shorten_slug(&slug, SLUG_MAX_LENGTH);

    if base.is_empty() {
        return Err(InvalidInput::new()
            .with("slug", "The slug cannot be generated from the title, please enter one.")
            .into());
    }

    let mut slug = base.to_string();
    let mut number = 2;

    while is_slug_taken(&slug).await? {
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

async fn is_slug_taken(slug: &str) -> laravel::Result<bool> {
    ArticleTranslation::query()
        .filter(ArticleTranslation::locale.eq(WEBSITE_LOCALE) & ArticleTranslation::slug.eq(slug))
        .exists()
        .await
}

fn reject_taken_slug(error: laravel::Error) -> laravel::Error {
    if !db::is_unique_violation(&error) {
        return error;
    }

    InvalidInput::new()
        .with("slug", "The slug has already been taken.")
        .into()
}

#[factory(Article)]
pub struct ArticleFactory;

impl ArticleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Article> {
        create!(Article {
            translation: ArticleTranslation {
                locale: WEBSITE_LOCALE,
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
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub article: BelongsTo<Article>,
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
        laravel::abort_if(self.locale == WEBSITE_LOCALE, 409)
    }
}

/// Sanitizes HTML written by an Admin User with ammonia's default allowlist, so it can be printed as it is.
fn clean_html(html: &Option<String>) -> Option<String> {
    html.as_deref().map(ammonia::clean)
}
