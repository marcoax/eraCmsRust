//! How a Project is shown, as eraCms PHP `ProjectPresenter`.

use super::Project;
use crate::config::website_routes;

impl Project {
    /// Its public path in `locale` with `slug`, which a save passes before storing it.
    pub(super) async fn full_slug(&self, locale: &str, slug: &str) -> laravel::Result<Option<String>> {
        Ok(website_routes::PROJECT.resolve(locale, &[("project", slug)]))
    }
}
