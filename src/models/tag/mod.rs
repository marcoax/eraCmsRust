use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Str;
use laravel::time::Timestamp;
use laravel::validation::{Rules, Sometimes, ValidatesRequest};
use serde::Serialize;

use crate::admin_fields::{RequiredTextField, TextField, TextRules, serialize_optional};
use crate::config::website_locales::WebsiteLocales;

mod form;
mod list;

const TITLE: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.titleRequired",
    unique: None,
};
const SLUG: TextField = TextField { max_length: Some(255) };

#[model]
pub struct Tag {
    pub id: u64,
    pub slug: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    #[has_many]
    pub translations: HasMany<TagTranslation>,
}

#[model]
pub struct TagTranslation {
    pub id: u64,
    pub tag_id: u64,
    pub locale: String,
    pub title: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    #[belongs_to]
    pub tag: BelongsTo<Tag>,
}

#[factory(Tag)]
pub struct TagFactory;

impl TagFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Tag> {
        let title = fake.sentence();
        create!(Tag {
            slug: Some(title.ascii().slug()),
            translations: [TagTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: title,
            }],
        })
    }
}

#[laravel::input(fills = Tag)]
#[derive(Default, Serialize)]
pub struct TagInput {
    #[fill(skip)]
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    #[serde(serialize_with = "serialize_optional")]
    pub slug: Sometimes<Option<String>>,
    #[fill(skip)]
    #[serde(skip_serializing)]
    pub secondary: Option<TagTextInput>,
}

#[laravel::input]
pub struct TagTextInput {
    pub title: Option<String>,
}

impl From<&Tag> for TagInput {
    fn from(tag: &Tag) -> Self {
        Self {
            title: tag
                .title_in(&laravel::config().section::<WebsiteLocales>().primary)
                .map(str::to_owned),
            slug: Sometimes::Present(tag.slug.clone()),
            secondary: None,
        }
    }
}

impl ValidatesRequest for TagInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let rules = rules.field("title", TITLE.rules()).field("slug", SLUG.rules());
        Ok(if laravel::config().section::<WebsiteLocales>().is_multilingual() {
            rules.field("secondary.title", TITLE.rules())
        } else {
            rules
        })
    }
}

impl Tag {
    fn title_in(&self, locale: &str) -> Option<&str> {
        self.translations
            .iter()
            .find(|text| text.locale == locale)
            .map(|text| text.title.as_str())
    }
}
