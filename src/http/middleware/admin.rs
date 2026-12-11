use laravel::auth::RequestGuard;
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::{Next, Response, middleware};
use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::http::guards::AdminSession;
use crate::http::handlers::admin::{dashboard, lists, sessions};
use crate::models::{Article, Example};

/// Sends a guest to the admin login instead of the website login that `Authenticate` would choose.
///
/// `Authenticate::via::<AdminSession>()` runs after it and reads the same Admin User, for `Authenticated<AdminUser>`...
#[middleware]
pub async fn authenticate_admin(
    admin_session: Inject<AdminSession>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let Some(admin_user) = admin_session.user(&request).await? else {
        if request.expects_json() {
            laravel::abort!(401);
        }
        return Ok(redirect!(sessions::create).into_response());
    };

    inertia::share(
        "adminUser",
        props! {
            fullName => admin_user.full_name(),
            initials => admin_user.initials(),
        },
    )?;
    inertia::share("adminDashboardUrl", route!(dashboard::show)?)?;
    inertia::share("adminLogoutUrl", route!(sessions::destroy)?)?;
    inertia::share("adminExamplesUrl", route!(lists::index::<Example>)?)?;
    inertia::share("adminArticlesUrl", route!(lists::index::<Article>)?)?;

    Ok(next.run(request).await)
}

#[middleware]
pub async fn redirect_authenticated_admin(
    admin_session: Inject<AdminSession>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if admin_session.user(&request).await?.is_some() {
        return Ok(redirect!(dashboard::show).into_response());
    }

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_csrf_token(mut request: Request, next: Next) -> laravel::Result<Response> {
    // Force the framework's session-token check even for same-origin writes...
    request.headers_mut().remove("sec-fetch-site");
    PreventRequestForgery::new().handle(request, next).await
}
