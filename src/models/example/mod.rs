use super::{
    article::lock_article_writes,
    media::{attachment_rules, delete_unless_kept},
    translated_text::{no_reserved_slug, translated_text},
};
use crate::config::website_locales::WebsiteLocales;
use crate::models::Article;
use laravel::db;
use laravel::http::Request;
use laravel::model::{
    BelongsTo, Changes, Draft, Faker, HasMany, HasOne, Hooks, IntoCreate, create, factory, model, update,
};
use laravel::numeric::Decimal;
use laravel::time::{
    Timestamp,
    civil::{Date, Time},
};
use laravel::validation::{InvalidInput, Rule, Rules, Validate, ValidatesRequest};
use serde_json::{Map, Value, json};

mod form;
mod list;

#[model]
pub struct Example {
    pub id: u64,
    pub article_id: Option<u64>,
    pub article_2_id: Option<u64>,
    pub article_3_id: Option<u64>,
    pub date: Option<Date>,
    pub date_start: Option<Date>,
    pub date_end: Option<Date>,
    pub time: Option<Time>,
    pub lat: Option<Decimal>,
    pub lng: Option<Decimal>,
    pub code: Option<String>,
    pub color: Option<String>,
    pub link: Option<String>,
    pub image_media_id: Option<u64>,
    pub doc_media_id: Option<u64>,
    #[default]
    pub sort: i32,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<ExampleTranslation>,
    #[has_one(filter = ExampleTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<ExampleTranslation>,
    #[belongs_to(foreign_key = "article_id")]
    pub article: BelongsTo<Option<Article>>,
    #[belongs_to(foreign_key = "article_2_id")]
    pub article_2: BelongsTo<Option<Article>>,
}
translated_text! {
    record: Example,
    translation: ExampleTranslation(example_id, example),
    text_input: ExampleTextInput,
    reserved_slug: no_reserved_slug,
    rich_text: [description_2],
    text_fields: {
        description_2,
        description,
    },
    input: ExampleInput,
}

#[laravel::input]
#[derive(Debug, Default, Clone)]
pub struct ExampleInput {
    #[validate(regex(r"\A#[0-9a-fA-F]{6}\z"))]
    pub color: Option<String>,
    #[validate(url, max_length(255))]
    pub link: Option<String>,
    pub image_media_id: Option<u64>,
    pub doc_media_id: Option<u64>,
    #[validate(min_value(0))]
    pub sort: Option<i32>,
    pub is_active: bool,
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(regex(r"\A[a-z0-9-]+\z"), max_length(255))]
    pub slug: Option<String>,
    pub description_2: Option<String>,
    pub description: Option<String>,
    #[validate(max_length(255))]
    pub seo_title: Option<String>,
    #[validate(max_length(255))]
    pub seo_description: Option<String>,
    #[serde(default)]
    pub seo_no_index: bool,
    pub secondary: Option<ExampleTextInput>,
}

impl Example {
    pub async fn save_form(id: Option<u64>, mut input: ExampleInput) -> laravel::Result<Example> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        db::transaction_with_attempts(3, async |_| {
            lock_article_writes().await?;
            super::media::validate_attachment_owners(input.image_media_id, input.doc_media_id, None, id).await?;
            let example = if let Some(id) = id {
                let mut record = Example::find_or_fail(id).await?;
                let old_image = record.image_media_id;
                let old_doc = record.doc_media_id;
                let sort = input.sort.unwrap_or(record.sort);
                update!(record {
                    color: input.color.clone(),
                    link: input.link.clone(),
                    image_media_id: input.image_media_id,
                    doc_media_id: input.doc_media_id,
                    sort: sort,
                    is_active: input.is_active
                })
                .await?;
                delete_unless_kept(old_image, input.image_media_id).await?;
                delete_unless_kept(old_doc, input.doc_media_id).await?;
                record
            } else {
                let sort = match input.sort {
                    Some(sort) => sort,
                    None => Example::query()
                        .max(Example::sort)
                        .await?
                        .unwrap_or(-1_i32)
                        .checked_add(1)
                        .ok_or_else(|| InvalidInput::new().with("sort", "No automatic sort value is available."))?,
                };
                create!(Example {
                    color: input.color.clone(),
                    link: input.link.clone(),
                    image_media_id: input.image_media_id,
                    doc_media_id: input.doc_media_id,
                    sort: sort,
                    is_active: input.is_active
                })
                .await?
            };
            example.save_texts(&texts).await?;
            Ok(example)
        })
        .await
    }
}

impl ValidatesRequest for ExampleInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        attachment_rules(request, rules)
    }
}

#[factory(Example)]
pub struct ExampleFactory;

impl ExampleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Example> {
        create!(Example {
            translation: ExampleTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
                slug: fake.unique().slug(),
            },
        })
    }
}
