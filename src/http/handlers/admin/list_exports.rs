//! The download of a section's list, in one of the formats of `admin_list::export`.

use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;
use laravel::task;

use super::lists::{ListQuery, matching_records};
use crate::admin_list::export::{ExportTable, export_format};
use crate::admin_list::{AdminList, Sections, today};
use crate::models::AdminUser;

/// Every record that matches the list's filters, in its order and without paging.
pub async fn show<S: AdminList>(
    registry: Inject<Sections>,
    Authenticated(admin_user): Authenticated<AdminUser>,
    Query(list): Query<ListQuery>,
    Query(filters): Query<S::Filters>,
    request: Request,
) -> laravel::Result<Download> {
    let format = request.route("format").and_then(export_format).or_abort(404)?;
    let config = registry.find(S::SECTION).or_abort(404)?;
    let records = matching_records::<S>(config, &admin_user, &list, &filters)?
        .get()
        .await?;

    let contents = task::spawn_blocking(move || format.write(&ExportTable::of(&records)?)).await??;
    let name = format!("{}-{}.{}", S::SECTION, today()?, format.key());

    Ok(Download::new(name, contents).content_type(format.content_type()))
}
