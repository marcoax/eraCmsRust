use laravel::db::Builder;
use laravel::prelude::*;
use serde::Serialize;

use super::Role;
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, ListChange, ListSection};

use crate::config::admin_list::ROLES;
use crate::http::handlers::admin::lists;
use serde_json::{Value, json};

impl AdminSection for Role {
    const SECTION: &'static str = "roles";
    const PAGE_TITLE: &'static str = "Role";

    fn id(&self) -> u64 {
        self.id
    }

    fn list_url() -> laravel::Result<String> {
        route!(lists::index::<Role>)
    }

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Role::find_or_fail(id).await
    }

    fn title(&self) -> &str {
        &self.name
    }

    async fn delete_record(self) -> laravel::Result<()> {
        self.delete().await
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct RoleFilters {}

impl AdminList for Role {
    const LIST: &'static ListSection = &ROLES;

    type Filters = RoleFilters;

    type Page = ();

    fn list_query() -> Builder<Role> {
        Role::query()
    }

    async fn list_page(_setting: &[Role]) -> laravel::Result<()> {
        Ok(())
    }

    fn filter(query: Builder<Role>, _key: &str, _filters: &RoleFilters) -> Builder<Role> {
        query
    }

    fn cell(&self, key: &str, _page: &()) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "name" => json!(self.name),
            "display_name" => json!(self.display_name),
            "level" => json!(self.level),
            "description" => json!(self.description),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }

    async fn change(self, _change: ListChange) -> laravel::Result<()> {
        laravel::abort!(403)
    }

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Role>> {
        Role::query().filter(Role::id.is_in(ids)).get().await
    }
}
