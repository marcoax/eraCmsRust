use crate::admin_fields::{RequiredTextField, SORT, TextRules};
use crate::config::website_locales::WebsiteLocales;
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
mod form;
mod list;
use super::translated_text::{self, LocaleText, Texts, drop_blank};
use laravel::prelude::*;
use laravel::validation::{Rules, ValidatesRequest};
use serde::Serialize;

pub(crate) const VALUE: RequiredTextField = RequiredTextField {
    max_length: None,
    required_message: "list.valueRequired",
    unique: None,
};

#[model]
pub struct Domain {
    pub id: u64,
    pub domain: String,
    pub value: String,
    #[default]
    pub sort: i32,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<DomainTranslation>,
    #[has_one(filter = DomainTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<DomainTranslation>,
}

#[model]
pub struct DomainTranslation {
    pub id: u64,
    pub domain_id: u64,
    pub locale: String,
    pub title: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub domain: BelongsTo<Domain>,
}

#[factory(Domain)]
pub struct DomainFactory;

impl DomainFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Domain> {
        create!(Domain {
            domain: fake.word(),
            value: fake.word(),
            translation: DomainTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
            },
        })
    }
}

#[laravel::input]
#[derive(Debug, Default, Clone, Serialize)]
pub struct DomainInput {
    #[validate(required, max_length(100))]
    pub domain: String,
    #[validate(required, max_length(255))]
    pub title: String,
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub value: Option<String>,
    pub sort: Option<i32>,
    pub is_active: bool,
    /// Shown by the form through `extra_values`, never from the record alone.
    #[serde(skip_serializing)]
    pub secondary: Option<DomainTextInput>,
}

impl From<&Domain> for DomainInput {
    /// The Primary Locale title is read from `translation`, which `find_with_title` loads.
    fn from(domain: &Domain) -> Self {
        Self {
            domain: domain.domain.clone(),
            title: domain.translation.title.clone(),
            value: Some(domain.value.clone()),
            sort: Some(domain.sort),
            is_active: domain.is_active,
            secondary: None,
        }
    }
}

#[laravel::input]
#[derive(Debug, Default, Clone)]
pub struct DomainTextInput {
    #[validate(max_length(255))]
    pub title: Option<String>,
}

impl DomainInput {
    fn take_texts<'a>(&mut self, locales: &'a WebsiteLocales) -> laravel::Result<Texts<'a, DomainTextInput>> {
        let primary = DomainTextInput {
            title: Some(std::mem::take(&mut self.title)),
        };

        translated_text::texts(primary, self.secondary.take(), locales)
    }
}

impl LocaleText for DomainTextInput {
    fn is_blank(&self) -> bool {
        drop_blank(self.title.as_deref()).is_none()
    }
    fn excludes_from_search_engines(&self) -> bool {
        false
    }
}

impl ValidatesRequest for DomainInput {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(rules.field("value", VALUE.rules()).field("sort", SORT.rules()))
    }
}
