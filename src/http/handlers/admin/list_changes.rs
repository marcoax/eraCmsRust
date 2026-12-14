use crate::admin_list::{AdminList, ListChange};
use crate::http::handlers::admin::Notice;
use crate::models::AdminUser;
use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{Sometimes, invalid};
#[laravel::input]
#[validate(anyone)]
pub struct ListCellChange {
    is_active: Option<bool>,
    top_menu: Option<bool>,
    #[validate(regex(r"\A[0-9]+\z").message("list.sortInvalid"))]
    sort: Option<String>,
    value: Sometimes<Option<String>>,
    #[validate(required.message("list.domainRequired"))]
    domain: Sometimes<String>,
    description: Sometimes<Option<String>>,
    #[validate(required.message("list.nameRequired"))]
    name: Sometimes<String>,
    #[validate(required.message("list.displayNameRequired"))]
    display_name: Sometimes<String>,
    #[validate(regex(r"\A[0-9]+\z").message("list.levelInvalid"))]
    level: Option<String>,
}

/// Saves a value of a column the section's configuration entry declares editable and the Admin User's roles show; any
/// other column is refused.
pub async fn update<S: AdminList>(
    Authenticated(admin_user): Authenticated<AdminUser>,
    Bound(record): Bound<S>,
    Valid(change): Valid<ListCellChange>,
) -> laravel::Result<Redirect> {
    let change = if let Some(is_active) = change.is_active {
        ListChange::IsActive(is_active)
    } else if let Some(top_menu) = change.top_menu {
        ListChange::TopMenu(top_menu)
    } else if let Some(sort) = change.sort {
        let Ok(sort) = sort.parse::<i32>() else {
            invalid!(sort => "list.sortInvalid");
        };
        ListChange::Sort(sort)
    } else if let Sometimes::Present(value) = change.value {
        ListChange::Value(value)
    } else if let Sometimes::Present(domain) = change.domain {
        ListChange::Domain(domain)
    } else if let Sometimes::Present(description) = change.description {
        ListChange::Description(description)
    } else if let Sometimes::Present(name) = change.name {
        ListChange::Name(name)
    } else if let Sometimes::Present(display_name) = change.display_name {
        ListChange::DisplayName(display_name)
    } else if let Some(level) = change.level {
        let Ok(level) = level.parse::<i32>() else {
            invalid!(level => "list.levelInvalid");
        };
        ListChange::Level(level)
    } else {
        invalid!(sort => "list.sortInvalid")
    };
    if !S::LIST.is_editable(change.column(), &admin_user) {
        laravel::abort!(403);
    }

    record.change(change).await?;

    Notice::success("message.dataUpdated").flash()?;

    Ok(Redirect::back())
}
