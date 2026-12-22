use laravel::model::{Faker, IntoCreate, create, factory};

use super::{Article, ArticleTranslation};
use crate::config::website_locales::WebsiteLocales;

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
