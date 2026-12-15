use crate::admin_fields::SORT;
use crate::admin_list::{AdminList, CellInput, ListChange, Sections};
use crate::http::handlers::admin::Notice;
use crate::models::AdminUser;
use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{Rules, Sometimes, ValidatesRequest, invalid};

#[laravel::input]
pub struct ListCellChange {
    is_active: Option<bool>,
    top_menu: Option<bool>,
    #[validate(invalid = "list.sortInvalid")]
    sort: Option<i32>,
    value: Sometimes<Option<String>>,
    domain: Sometimes<Option<String>>,
    description: Sometimes<Option<String>>,
    name: Sometimes<Option<String>>,
    display_name: Sometimes<Option<String>>,
    #[validate(invalid = "list.levelInvalid")]
    level: Sometimes<Option<i32>>,
}

impl ValidatesRequest for ListCellChange {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let sort = SORT.rules().into_iter().map(|rule| rule.message("list.sortInvalid"));
        Ok(rules.field("sort", sort))
    }
}

/// Saves a value of a column the section's configuration entry declares editable and the Admin User's roles show; any
/// other column is refused.
pub async fn update<S: AdminList>(
    registry: Inject<Sections>,
    Authenticated(admin_user): Authenticated<AdminUser>,
    Bound(record): Bound<S>,
    Valid(change): Valid<S::CellInput>,
) -> laravel::Result<Redirect> {
    let (column, change) = change.resolve()?;
    if !registry
        .find(S::SECTION)
        .or_abort(404)?
        .is_editable(column, &admin_user)
    {
        laravel::abort!(403);
    }

    S::authorize_targets(&admin_user, &[record.id()]).await?;
    record.change(change).await?;

    Notice::success("message.dataUpdated").flash()?;

    Ok(Redirect::back())
}

impl CellInput for ListCellChange {
    type Change = ListChange;
    fn resolve(self) -> laravel::Result<(&'static str, ListChange)> {
        let change = if let Some(is_active) = self.is_active {
            ListChange::IsActive(is_active)
        } else if let Some(top_menu) = self.top_menu {
            ListChange::TopMenu(top_menu)
        } else if let Some(sort) = self.sort {
            ListChange::Sort(sort)
        } else if let Sometimes::Present(value) = self.value {
            ListChange::Value(value)
        } else if let Sometimes::Present(domain) = self.domain {
            ListChange::Domain(domain)
        } else if let Sometimes::Present(description) = self.description {
            ListChange::Description(description)
        } else if let Sometimes::Present(name) = self.name {
            ListChange::Name(name)
        } else if let Sometimes::Present(display_name) = self.display_name {
            ListChange::DisplayName(display_name)
        } else if let Sometimes::Present(level) = self.level {
            ListChange::Level(level)
        } else {
            invalid!(sort => "list.sortInvalid")
        };
        Ok((change.column(), change))
    }
}
