use crate::field_spec::{Field, FieldSpec};
use laravel::db::Builder;
use serde::Serialize;
use serde_json::{Value, json};

use super::{Tag, TagTranslation};
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;

impl AdminSection for Tag {
    const SECTION: &'static str = "tags";
    const PAGE_TITLE: &'static str = "Tags";

    fn field_spec() -> FieldSpec {
        FieldSpec::translated(Self::SECTION, Self::TRANSLATED_ATTRIBUTES)
            .add(Field::required_text("title", super::TITLE).required_in_each_locale())
    }

    fn id(&self) -> u64 {
        self.id
    }

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Self::query().with(Self::translations).find_or_fail(id).await
    }

    fn title(&self) -> &str {
        self.primary_translation()
            .map(|text| text.title.as_str())
            .unwrap_or_default()
    }

    async fn delete_record(self) -> laravel::Result<()> {
        self.delete().await
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct TagFilters {}

impl AdminList for Tag {
    type Filters = TagFilters;
    type Page = ();

    fn list_query(_: &AdminUser) -> Builder<Self> {
        let primary = laravel::config().section::<WebsiteLocales>().primary.clone();
        Self::query()
            .left_join(
                "tag_translations",
                TagTranslation::tag_id.eq(Self::id) & TagTranslation::locale.eq(primary),
            )
            .with(Self::translations)
    }

    async fn list_page(_: &[Self]) -> laravel::Result<()> {
        Ok(())
    }

    fn filter(query: Builder<Self>, _: &str, _: &Self::Filters) -> Builder<Self> {
        query
    }

    fn cell(&self, key: &str, _: &()) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "title" => json!(self.title()),
            "slug" => json!(self.slug),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Self>> {
        Self::query().filter(Self::id.is_in(ids)).get().await
    }
}
