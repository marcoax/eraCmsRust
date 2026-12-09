mod admin;
mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use admin::{authenticate_admin, redirect_authenticated_admin, require_csrf_token};
pub use handle_inertia_requests::HandleInertiaRequests;
pub(crate) use handle_inertia_requests::language_links;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
