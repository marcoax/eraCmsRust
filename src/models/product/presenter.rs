//! How a Product is shown, as eraCms PHP `ProductPresenter`.

use super::Product;
use crate::config::website_routes;
use crate::models::Category;

impl Product {
    /// Its public path in `locale` with `slug`, which a save passes before storing it. `None` while its category has no
    /// slug in that locale, where PHP writes an address with an empty segment.
    pub(super) async fn full_slug(&self, locale: &str, slug: &str) -> laravel::Result<Option<String>> {
        let Some(category_id) = self.category_id else {
            return Ok(None);
        };
        let category = Category::find_or_fail(category_id).await?;
        let Some(category_slug) = category.translation_in(locale).await?.and_then(|text| text.slug) else {
            return Ok(None);
        };

        Ok(website_routes::PRODUCT.resolve(locale, &[("category", &category_slug), ("product", slug)]))
    }
}
