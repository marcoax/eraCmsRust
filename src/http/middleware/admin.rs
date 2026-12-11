use laravel::auth::RequestGuard;
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::{Next, Response, middleware};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::config::admin_list::SECTIONS;
use crate::http::guards::AdminSession;
use crate::http::handlers::admin::{dashboard, sessions};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SectionNavigation {
    key: &'static str,
    title: &'static str,
    icon: &'static str,
    group: &'static str,
    home: bool,
    top_bar: bool,
    group_in_sidebar: bool,
    list_url: String,
    create_url: Option<String>,
}

fn section_navigation() -> laravel::Result<Vec<SectionNavigation>> {
    SECTIONS
        .iter()
        .map(|section| {
            let menu = &section.menu;
            Ok(SectionNavigation {
                key: menu.key,
                title: menu.title,
                icon: menu.icon,
                group: menu.group,
                home: menu.home,
                top_bar: menu.top_bar.show,
                group_in_sidebar: menu.top_bar.group,
                list_url: (menu.list_url)()?,
                create_url: menu.top_bar.add.then(menu.create_url).transpose()?,
            })
        })
        .collect()
}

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
    inertia::share("sections", inertia::lazy(async || section_navigation()))?;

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
