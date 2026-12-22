use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::admin_list::{FilterKind, Sections, Suggestion};
use crate::models::AdminUser;

#[laravel::query]
pub struct Search {
    #[validate(max_length(255))]
    term: Option<String>,
}

pub async fn index(
    registry: Inject<Sections>,
    Authenticated(admin): Authenticated<AdminUser>,
    Query(search): Query<Search>,
    request: Request,
) -> laravel::Result<Json<Vec<Suggestion>>> {
    let key = request.route("field").or_abort(404)?;
    let section = registry.find(request.route("section").or_abort(404)?).or_abort(404)?;
    let field = section
        .search_for(&admin)
        .into_iter()
        .find(|field| field.key() == key)
        .or_abort(404)?;
    let FilterKind::Suggest(resolve) = field.kind else {
        laravel::abort!(404)
    };
    let Some(term) = search.term else {
        return Ok(Json(Vec::new()));
    };
    Ok(Json(resolve(term).await?))
}
