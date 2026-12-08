use laravel::db::{self, Builder};
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, Hooks, IntoCreate, create, factory, model, update};
use laravel::str::Str;
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, Validate};

pub const WEBSITE_LOCALE: &str = "it";

const SLUG_MAX_LENGTH: usize = 255;

#[model]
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

    pub async fn compose(input: ArticleInput) -> laravel::Result<Article> {
        input.validate().await?;

        db::transaction(async |_| {
            let slug = match drop_blank_slug(input.slug) {
                Some(slug) => slug,
                None => slug_from_title(&input.title).await?,
            };

            let article = create!(Article {
                parent_id: input.parent_id,
                template_id: input.template_id,
                color: input.color,
                link: input.link,
                video: input.video,
                sort: input.sort.unwrap_or(0),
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

    pub async fn revise(&mut self, input: ArticleInput) -> laravel::Result<()> {
        input.validate().await?;

        db::transaction(async |_| {
            let sort = input.sort.unwrap_or(self.sort);
            let slug = match drop_blank_slug(input.slug) {
                Some(slug) => Some(slug),
                None => self.translation().first_or_fail().await?.slug,
            };

            update!(self {
                parent_id: input.parent_id,
                template_id: input.template_id,
                color: input.color,
                link: input.link,
                video: input.video,
                sort: sort,
                is_active: input.is_active,
            })
            .await?;

            update!(self.translation() {
                title: input.title,
                menu_title: input.menu_title,
                subtitle: input.subtitle,
                slug: slug,
                r#abstract: input.r#abstract,
                description: input.description,
            })
            .await
            .map_err(reject_taken_slug)?;

            Ok(())
        })
        .await
    }
}

fn drop_blank_slug(slug: Option<String>) -> Option<String> {
    slug.filter(|slug| !slug.trim().is_empty())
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

impl Hooks for ArticleTranslation {
    async fn deleting(&self) -> laravel::Result<()> {
        laravel::abort_if(self.locale == WEBSITE_LOCALE, 409)
    }
}
