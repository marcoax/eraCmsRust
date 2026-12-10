use super::{
    article::{clean_html, drop_blank, lock_article_writes, reject_taken_slug},
    media::{attachment_rules, delete_unless_kept},
    slug::slug_from_title,
};
use crate::config::website_locales::WebsiteLocales;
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
}
// Laravel's Validate derive requires the Primary Locale fields to be declared directly in ExampleInput.
macro_rules! example_text_fields {
    ($($(#[$rule:meta])* $field:ident $(=> $fill:ident)?,)+) => {
        #[model(hooks)]
        pub struct ExampleTranslation {
            pub id: u64,
            pub example_id: u64,
            pub locale: String,
            pub title: String,
            $(pub $field: Option<String>,)+
            #[default]
            pub seo_no_index: bool,
            pub created_at: Timestamp,
            pub updated_at: Timestamp,

            #[belongs_to]
            pub example: BelongsTo<Example>,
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
            $(
                $(#[$rule])*
                pub $field: Option<String>,
            )+
            #[serde(default)]
            pub seo_no_index: bool,
            pub secondary: Option<ExampleTextInput>,
        }

        /// Optional Secondary Locale input and the text used to write either Website Locale.
        #[laravel::input(fills = ExampleTranslation)]
        #[derive(Debug, Default, Clone)]
        pub struct ExampleTextInput {
            #[fill(skip)]
            #[validate(Rule::required_with([$(stringify!($field).trim_start_matches("r#")),+]), max_length(255))]
            pub title: Option<String>,
            $(
                $(#[$rule])*
                $(#[fill($fill)])?
                pub $field: Option<String>,
            )+
            #[serde(default)]
            pub seo_no_index: bool,
        }

        impl ExampleInput {
            fn take_primary_text(&mut self) -> ExampleTextInput {
                ExampleTextInput {
                    title: Some(std::mem::take(&mut self.title)),
                    $($field: self.$field.take(),)+
                    seo_no_index: self.seo_no_index,
                }
            }
        }

        impl ExampleTextInput {
            fn is_blank(&self) -> bool {
                [&self.title, $(&self.$field,)+]
                    .into_iter()
                    .all(|field| drop_blank(field.as_deref()).is_none())
            }
        }

        impl ExampleTranslation {
            fn form_text_values(text: Option<&Self>) -> Map<String, Value> {
                Map::from_iter([
                    ("title".into(), json!(text.map(|text| &text.title))),
                    $(
                        (
                            stringify!($field).trim_start_matches("r#").into(),
                            json!(text.and_then(|text| text.$field.as_ref())),
                        ),
                    )+
                    ("seo_no_index".into(), json!(text.is_some_and(|text| text.seo_no_index))),
                ])
            }
        }
    };
}

example_text_fields! {
    #[validate(regex(r"\A[a-z0-9-]+\z"), max_length(255))]
    slug => skip,
    description_2,
    description,
    #[validate(max_length(255))]
    seo_title,
    #[validate(max_length(255))]
    seo_description,
}

struct Texts<'a> {
    written: Vec<(&'a str, ExampleTextInput)>,
    removed: Option<&'a str>,
}

impl ExampleInput {
    async fn take_validated_texts<'a>(&mut self, locales: &'a WebsiteLocales) -> laravel::Result<Texts<'a>> {
        self.validate().await?;
        let mut texts = Texts {
            written: vec![(locales.primary.as_str(), self.take_primary_text())],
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

impl Example {
    pub async fn translation_in(&self, locale: &str) -> laravel::Result<Option<ExampleTranslation>> {
        self.translations()
            .filter(ExampleTranslation::locale.eq(locale))
            .first()
            .await
    }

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
            for (locale, text) in &texts.written {
                let existing = example.translation_in(locale).await?;
                save_text(&example, locale, text.clone(), existing).await?;
            }
            if let Some(locale) = texts.removed
                && let Some(text) = example.translation_in(locale).await?
            {
                text.delete().await?;
            }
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

async fn save_text(
    example: &Example,
    locale: &str,
    mut text: ExampleTextInput,
    translation: Option<ExampleTranslation>,
) -> laravel::Result<()> {
    let slug_field = if locale == laravel::config().section::<WebsiteLocales>().primary {
        "slug"
    } else {
        "secondary.slug"
    };
    let title = text.title.take().unwrap_or_default();
    let own = translation.as_ref();
    let slug = match drop_blank(text.slug.take()) {
        Some(slug) => slug,
        None => {
            slug_from_title(&title, slug_field, |slug| async move {
                ExampleTranslation::query()
                    .filter(ExampleTranslation::locale.eq(locale) & ExampleTranslation::slug.eq(slug))
                    .filter(own.map(|own| ExampleTranslation::id.ne(own.id)))
                    .exists()
                    .await
            })
            .await?
        }
    };

    text.seo_title = drop_blank(text.seo_title);
    text.seo_description = drop_blank(text.seo_description);

    if let Some(mut translation) = translation {
        update!(translation {
            title: title,
            slug: Some(slug),
            ..text
        })
        .await
    } else {
        create!(example.translations() { locale: locale, title: title, slug: Some(slug), ..text })
            .await
            .map(drop)
    }
    .map_err(|error| reject_taken_slug(error, slug_field))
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

impl Hooks for ExampleTranslation {
    async fn creating(text: &mut Draft<Self>) -> laravel::Result<()> {
        if let Some(cleaned) = text.get(Self::description_2).map(clean_html) {
            text.set(Self::description_2, cleaned);
        }
        Ok(())
    }
    async fn updating(&mut self, _: &Changes<Self>) -> laravel::Result<()> {
        self.description_2 = clean_html(&self.description_2);
        Ok(())
    }
}
