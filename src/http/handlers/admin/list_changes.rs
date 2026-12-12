use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::invalid;

use crate::admin_list::{AdminList, ListChange};
use crate::http::handlers::admin::Notice;
use crate::models::AdminUser;

#[laravel::input]
#[validate(anyone)]
pub struct ListCellChange {
    is_active: Option<bool>,
    top_menu: Option<bool>,
    #[validate(regex(r"\A[0-9]+\z").message("list.sortInvalid"))]
    sort: Option<String>,
}

/// Saves a value of a column the section's configuration entry declares editable and the Admin User's roles show; any
/// other column is refused.
pub async fn update<S: AdminList>(
    Authenticated(admin_user): Authenticated<AdminUser>,
    Bound(record): Bound<S>,
    Valid(change): Valid<ListCellChange>,
) -> laravel::Result<Redirect> {
    let change = match (change.is_active, change.top_menu, change.sort) {
        (Some(is_active), _, _) => ListChange::IsActive(is_active),
        (None, Some(top_menu), _) => ListChange::TopMenu(top_menu),
        (None, None, Some(sort)) => {
            let Ok(sort) = sort.parse::<i32>() else {
                invalid!(sort => "list.sortInvalid");
            };
            ListChange::Sort(sort)
        }
        (None, None, None) => invalid!(sort => "list.sortInvalid"),
    };
    if !S::LIST.is_editable(change.column(), &admin_user) {
        laravel::abort!(403);
    }

    record.change(change).await?;

    Notice::success("message.dataUpdated").flash()?;

    Ok(Redirect::back())
}
