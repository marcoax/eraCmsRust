use crate::config::website_locales::WebsiteLocales;
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
mod list;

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
