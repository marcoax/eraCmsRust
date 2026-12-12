use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::admin_list::{AdminList, FilterKind, Suggestion};
use crate::models::AdminUser;

#[laravel::query]
pub struct Search {
    #[validate(max_length(255))]
    term: Option<String>,
}

pub async fn index<S: AdminList>(
    Authenticated(admin): Authenticated<AdminUser>,
    Query(search): Query<Search>,
    request: Request,
) -> laravel::Result<Json<Vec<Suggestion>>> {
    let key = request.route("field").or_abort(404)?;
    let field = S::LIST
        .search_for(&admin)
        .into_iter()
        .find(|field| field.key == key && matches!(field.kind, FilterKind::Suggest))
        .or_abort(404)?;
    let Some(term) = search.term else {
        return Ok(Json(Vec::new()));
    };
    Ok(Json(S::suggestions(field.key, &term).await?))
}
