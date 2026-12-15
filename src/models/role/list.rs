use laravel::db::Builder;
use serde::Serialize;

use super::{DISPLAY_NAME, LEVEL, Role, SuRoleProtected, name_rules};
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, ListChange};

use serde_json::{Map, Value, json};

use laravel::model::update;
use laravel::validation::Rules;

impl AdminSection for Role {
    const SECTION: &'static str = "roles";
    const PAGE_TITLE: &'static str = "Role";

    fn id(&self) -> u64 {
        self.id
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

    fn refused_deletion(error: &laravel::Error) -> Option<&'static str> {
        error.is::<SuRoleProtected>().then_some("list.roleProtected")
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct RoleFilters {}

impl AdminList for Role {
    type CellInput = crate::http::handlers::admin::list_changes::ListCellChange;
    type Filters = RoleFilters;

    type Page = ();

    fn list_query(_user: &crate::models::AdminUser) -> Builder<Role> {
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

    async fn change(mut self, change: ListChange) -> laravel::Result<()> {
        match change {
            ListChange::Name(name) => {
                let name = name.unwrap_or_default();
                let input = Map::from_iter([("name".to_owned(), json!(name))]);
                Rules::new()
                    .field("name", name_rules(Some(self.id)))
                    .validate(&input)
                    .await?;
                update!(self { name: name }).await?
            }
            ListChange::DisplayName(display_name) => {
                let display_name = DISPLAY_NAME
                    .validate_required("display_name", display_name, "list.displayNameRequired")
                    .await?;
                update!(self {
                    display_name: display_name
                })
                .await?
            }
            ListChange::Level(level) => {
                let rules = LEVEL.rules().into_iter().map(|rule| rule.message("list.levelInvalid"));
                let input = Map::from_iter([("level".to_owned(), json!(level))]);
                Rules::new().field("level", rules).validate(&input).await?;
                update!(self { level: level }).await?
            }
            _ => laravel::abort!(403),
        };

        Ok(())
    }

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Role>> {
        Role::query().filter(Role::id.is_in(ids)).get().await
    }
}
