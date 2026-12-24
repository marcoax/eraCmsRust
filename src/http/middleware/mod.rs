mod admin;
mod handle_inertia_requests;
mod website;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use admin::{
    SectionAccess, authenticate_admin, redirect_authenticated_admin, require_csrf_token, require_list_access,
    require_section_role, reset_locale,
};
pub use handle_inertia_requests::HandleInertiaRequests;
pub(crate) use handle_inertia_requests::language_links;
pub(crate) use website::{limit_submissions, require_capability, set_website_locale};

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
