use laravel::prelude::*;

use super::news;

/// The News list of one tag. An unknown tag gives the empty list, not a 404.
pub async fn show(request: Request) -> laravel::Result<Response> {
    let tag = request.route("tag").or_abort(404)?.to_owned();

    news::list(request, Some(tag)).await
}
