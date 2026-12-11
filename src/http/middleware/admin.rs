use laravel::auth::RequestGuard;
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::{Next, Response, middleware};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::admin_list::ListSection;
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
    dashboard_create_url: Option<String>,
}

impl SectionNavigation {
    fn from_section(section: &ListSection) -> laravel::Result<Self> {
        let menu = &section.menu;
        let create_url = (menu.top_bar.add || section.actions.create)
            .then(menu.create_url)
            .transpose()?;
        Ok(Self {
            key: menu.key,
            title: menu.title,
            icon: menu.icon,
            group: menu.group,
            home: menu.home,
            top_bar: menu.top_bar.show,
            group_in_sidebar: menu.top_bar.group,
            list_url: (menu.list_url)()?,
            create_url: create_url.as_ref().filter(|_| menu.top_bar.add).cloned(),
            dashboard_create_url: create_url.filter(|_| section.actions.create),
        })
    }
}

fn section_navigation() -> laravel::Result<Vec<SectionNavigation>> {
    SECTIONS
        .iter()
        .map(|section| SectionNavigation::from_section(section))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::admin_list::{Actions, SectionMenu, TopBar};
    use crate::config::admin_list::ARTICLES;

    #[test]
    fn section_navigation_gates_create_urls_independently() -> laravel::Result<()> {
        for (add, create) in [(true, false), (false, true)] {
            let section = ListSection {
                menu: SectionMenu {
                    top_bar: TopBar {
                        add,
                        ..ARTICLES.menu.top_bar
                    },
                    list_url: || Ok("/list/articles".into()),
                    create_url: || Ok("/create/articles".into()),
                    ..ARTICLES.menu
                },
                actions: Actions {
                    create,
                    ..ARTICLES.actions
                },
                ..ARTICLES
            };
            let navigation = SectionNavigation::from_section(&section)?;
            assert_eq!(navigation.create_url.as_deref(), add.then_some("/create/articles"));
            assert_eq!(
                navigation.dashboard_create_url.as_deref(),
                create.then_some("/create/articles")
            );
        }
        Ok(())
    }
}
