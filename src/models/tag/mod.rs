use super::translated_text::TITLE;
use crate::admin_form::AdminSection;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Str;
use laravel::time::Timestamp;
use laravel::validation::{Rule, Rules, Sometimes, Validate, ValidatesRequest};
use serde::Serialize;

use crate::admin_fields::{RequiredTextField, TextField, TextRules, serialize_optional};
use crate::config::website_locales::WebsiteLocales;

mod form;
mod list;

const SLUG: TextField = TextField { max_length: Some(255) };

#[model]
pub struct Tag {
    pub id: u64,
    pub slug: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<TagTranslation>,
}

super::translated_text::translated_fields! {
    record: Tag,
    translation: TagTranslation(tag_id, tag),
    text_input: TagTextInput,
    title: Some(""),
    primary: |record| record.primary_translation(),
    input: TagInput,
    text_fields: {},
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

impl From<&Tag> for TagInput {
    fn from(tag: &Tag) -> Self {
        Self {
            title: tag.primary_translation().map(|text| text.title.clone()),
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
        Ok(Tag::field_spec().rules(rules.field("slug", SLUG.rules()), None))
    }
}

impl Tag {
    fn primary_translation(&self) -> Option<&TagTranslation> {
        let config = laravel::config();
        let primary = &config.section::<WebsiteLocales>().primary;
        self.translations.iter().find(|text| text.locale == *primary)
    }
}
