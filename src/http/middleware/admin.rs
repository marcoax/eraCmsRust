use laravel::auth::{Authenticated, RequestGuard};
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::{Next, Response, middleware};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::admin_list::ListSection;
use crate::config::admin_list::SECTIONS;
use crate::http::guards::AdminSession;
use crate::http::handlers::admin::{dashboard, sessions};
use crate::models::AdminUser;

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
    tool: Option<u32>,
    list_url: String,
    /// The dashboard card's "+": PHP's sidebar offers none.
    create_url: Option<String>,
}

impl SectionNavigation {
    fn from_section(section: &ListSection) -> laravel::Result<Self> {
        let menu = &section.menu;
        Ok(Self {
            key: menu.key,
            title: menu.title,
            icon: menu.icon,
            group: menu.group,
            home: menu.home,
            top_bar: menu.top_bar.show,
            group_in_sidebar: menu.top_bar.group,
            tool: menu.tool,
            list_url: (menu.list_url)()?,
            create_url: menu
                .form
                .as_ref()
                .filter(|_| section.actions.create)
                .map(|form| (form.create)())
                .transpose()?,
        })
    }
}

/// The sections the Admin User may open, as PHP `NavigationBaseComponent::isVisible`.
fn section_navigation(admin_user: &AdminUser) -> laravel::Result<Vec<SectionNavigation>> {
    SECTIONS
        .iter()
        .filter(|section| section.is_open_to(admin_user))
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
    inertia::share("sections", inertia::lazy(async move || section_navigation(&admin_user)))?;

    Ok(next.run(request).await)
}

/// Which eraCms PHP `AdminRole` middleware a route of an Admin Section follows.
#[derive(Clone, Copy)]
pub enum SectionAccess {
    /// The list, as `AdminRole`.
    List,
    /// The new record form, as `AdminCreateRole`.
    Create,
    /// The edit form and the form saves, as `AdminEditRole` and `AdminStoreRole`.
    Edit,
    /// A save from the list, as `AdminJsonStoreRole`.
    ListEdit,
    /// A delete from the list, one row or the selection, as `AdminJsonDeleteRole`.
    Delete,
}

/// Lets through an Admin User the section's roles allow. As PHP, a refused page goes back to the dashboard and a
/// refused list write answers 403.
#[middleware]
pub async fn require_section_role(
    Authenticated(admin_user): Authenticated<AdminUser>,
    request: Request,
    next: Next,
    section: &'static ListSection,
    access: SectionAccess,
) -> laravel::Result<Response> {
    let allowed = match access {
        SectionAccess::List | SectionAccess::Create => section.is_open_to(&admin_user),
        SectionAccess::Edit | SectionAccess::ListEdit => section.is_editable_by(&admin_user),
        SectionAccess::Delete => section.is_open_to(&admin_user) && section.actions.delete.allows(&admin_user),
    };
    if allowed {
        return Ok(next.run(request).await);
    }

    match access {
        SectionAccess::List | SectionAccess::Create | SectionAccess::Edit => {
            Ok(redirect!(dashboard::show).into_response())
        }
        SectionAccess::ListEdit | SectionAccess::Delete => laravel::abort!(403),
    }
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
    use crate::admin_list::{Actions, FormUrls, SectionMenu};
    use crate::config::admin_list::ARTICLES;

    #[test]
    fn section_navigation_offers_create_url_only_with_the_create_action() -> laravel::Result<()> {
        for create in [true, false] {
            let section = ListSection {
                menu: SectionMenu {
                    list_url: || Ok("/list/articles".into()),
                    form: Some(FormUrls {
                        create: || Ok("/create/articles".into()),
                        edit: |id| Ok(format!("/edit/articles/{id}")),
                    }),
                    ..ARTICLES.menu
                },
                actions: Actions {
                    create,
                    ..ARTICLES.actions
                },
                ..ARTICLES
            };
            let navigation = SectionNavigation::from_section(&section)?;
            assert_eq!(navigation.create_url.as_deref(), create.then_some("/create/articles"));
        }
        Ok(())
    }
}
