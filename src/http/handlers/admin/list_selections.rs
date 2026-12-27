use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::admin_form::delete_with_gallery;
use crate::admin_list::{AccessRefused, AdminList};
use crate::http::guards::AdminSessionEnded;
use crate::http::handlers::admin::Notice;
use crate::models::AdminUser;

/// The records the Admin User selected on one page of the list.
#[laravel::input]
#[validate(anyone)]
pub struct ListSelection {
    #[validate(required, max_items(500))]
    ids: Vec<u64>,
}

/// Deletes every selected record its section's rules let go, in the order the section gives, each on its own. The Admin
/// User's own record goes last, since deleting it ends their session.
///
/// Stops when the Admin User may no longer delete, keeping what is already deleted.
///
/// An id that no longer exists is already gone, so it counts neither as deleted nor as refused.
pub async fn destroy<S: AdminList>(
    Authenticated(admin_user): Authenticated<AdminUser>,
    Valid(selection): Valid<ListSelection>,
) -> laravel::Result<Redirect> {
    S::authorize_targets(&admin_user, &selection.ids).await?;

    let mut records = S::selected(&selection.ids).await?;
    records.sort_by_key(|record| S::is_own_record(&admin_user, record.id()));
    let found = records.len();
    let mut deleted = 0;

    // One transaction per record, as PHP sends one request per row: a failure leaves the others deleted.
    for record in records {
        let id = record.id();
        match delete_with_gallery(record, &admin_user).await {
            Ok(()) => deleted += 1,
            Err(error) if S::refused_deletion(&error).is_some() => {}
            Err(error) if error.is::<AccessRefused>() || error.is::<AdminSessionEnded>() => return Err(error),
            Err(error) => laravel::report(error.context(format!("Cannot delete {} {id} of a selection", S::SECTION))),
        }
    }
    let failed = found - deleted;
    if failed == 0 {
        Notice::success("dialog.deletedItems").with("count", deleted).flash()?;
    } else {
        Notice::error("dialog.deletedPartially")
            .with("deleted", deleted)
            .with("failed", failed)
            .flash()?;
    }

    Ok(Redirect::back())
}
