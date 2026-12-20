use crate::admin_fields::{RequiredTextField, SORT, TextRules};
use crate::admin_form::AdminSection;
use crate::config::website_locales::WebsiteLocales;
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
mod form;
mod list;

use laravel::prelude::*;
use laravel::validation::{Rule, Rules, Validate, ValidatesRequest};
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

super::translated_text::translated_fields! {
    record: Domain,
    translation: DomainTranslation(domain_id, domain),
    text_input: DomainTextInput,
    #[validate(max_length(255))]
    title: Some(""),
    primary: |record| Some(&*record.translation),
    input: DomainInput,
    text_fields: {},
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

impl ValidatesRequest for DomainInput {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(Domain::field_spec()
            .rules(rules, None)
            .field("value", VALUE.rules())
            .field("sort", SORT.rules()))
    }
}
