use laravel::db::Builder;
use serde::Serialize;
use serde_json::{Value, json};

use super::State;
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList};
use crate::models::AdminUser;

impl AdminSection for State {
    const SECTION: &'static str = "states";
    const PAGE_TITLE: &'static str = "State";

    fn id(&self) -> u64 {
        self.id
    }

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Self::find_or_fail(id).await
    }

    fn title(&self) -> &str {
        &self.title
    }

    async fn delete_record(self) -> laravel::Result<()> {
        self.delete().await
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct StateFilters {}

impl AdminList for State {
    type Filters = StateFilters;
    type Page = ();

    fn list_query(_: &AdminUser) -> Builder<Self> {
        Self::query().with(State::country)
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
            "country" => json!(self.country.name),
            "title" => json!(self.title),
            "is_active" => json!(self.is_active),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Self>> {
        Self::query().filter(Self::id.is_in(ids)).get().await
    }
}
