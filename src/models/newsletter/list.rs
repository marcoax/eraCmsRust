use laravel::db::Builder;
use serde::Serialize;
use serde_json::{Value, json};

use super::Newsletter;
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList};
use crate::models::AdminUser;

impl AdminSection for Newsletter {
    const SECTION: &'static str = "newsletters";
    const PAGE_TITLE: &'static str = "Newsletter";

    fn id(&self) -> u64 {
        self.id
    }

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Self::find_or_fail(id).await
    }

    /// The email, as a subscription has no title: PHP names the record by its number.
    fn title(&self) -> &str {
        &self.email
    }

    async fn delete_record(self) -> laravel::Result<()> {
        self.delete().await
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct NewsletterFilters {}

impl AdminList for Newsletter {
    type Filters = NewsletterFilters;
    type Page = ();

    fn list_query(_: &AdminUser) -> Builder<Self> {
        Self::query()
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
            "locale" => json!(self.locale),
            "email" => json!(self.email),
            "coupon" => json!(self.coupon_code),
            "created_at" => admin_list::date(&self.created_at)?,
            _ => Value::Null,
        })
    }

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Self>> {
        Self::query().filter(Self::id.is_in(ids)).get().await
    }
}
