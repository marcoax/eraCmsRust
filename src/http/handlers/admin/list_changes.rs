use crate::admin_list::{AdminList, Sections};
use crate::http::handlers::admin::Notice;
use crate::models::AdminUser;
use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::routing::Bound;
use serde_json::Value;
use std::collections::HashMap;

fn cell_change(request: &Request) -> laravel::Result<(String, Value)> {
    let mut fields: HashMap<String, Value> = request.parse()?;
    if let Some(field) = fields.remove("field") {
        if let (Value::String(key), Some(value)) = (field, fields.remove("value"))
            && fields.is_empty()
        {
            return Ok((key, value));
        }
        laravel::abort!(403);
    }
    // Older list clients submit one column key instead of field + value.
    if fields.len() != 1 {
        laravel::abort!(403);
    }
    fields.into_iter().next().or_abort(403)
}

pub async fn update<S: AdminList>(
    registry: Inject<Sections>,
    Authenticated(admin_user): Authenticated<AdminUser>,
    Bound(record): Bound<S>,
    request: Request,
) -> laravel::Result<Redirect> {
    let (key, value) = cell_change(&request)?;
    if !registry.find(S::SECTION).or_abort(404)?.is_editable(&key, &admin_user) {
        laravel::abort!(403);
    }
    S::authorize_targets(&admin_user, &[record.id()]).await?;
    let column = S::BINDINGS.iter().find(|column| column.key() == key).or_abort(403)?;
    column.save(record, value, admin_user).await?;
    Notice::success("message.dataUpdated").flash()?;
    Ok(Redirect::back())
}
