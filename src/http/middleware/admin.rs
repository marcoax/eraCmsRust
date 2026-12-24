use laravel::auth::Authenticated;
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::{Next, Response, middleware};
use laravel::inertia::{self, props};
use laravel::lang;
use laravel::prelude::*;
use serde::Serialize;

use crate::admin_form::AdminSection;
use crate::admin_list::{ListSection, Sections};
use crate::http::guards::AdminSession;
use crate::http::handlers::admin::{dashboard, impersonations, sessions};
use crate::models::AdminUser;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SubmenuLink {
    key: &'static str,
    title: &'static str,
    icon: &'static str,
    list_url: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SectionNavigation {
    key: &'static str,
    title: &'static str,
    icon: &'static str,
    group: &'static str,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    start_closed: bool,
    home: bool,
    top_bar: bool,
    group_in_sidebar: bool,
    tool: Option<u32>,
    submenu: Vec<SubmenuLink>,
    list_url: String,
    /// The dashboard card's "+": PHP's sidebar offers none.
    create_url: Option<String>,
}

impl SectionNavigation {
    fn from_section(section: &ListSection, user: &AdminUser, registry: &Sections) -> laravel::Result<Self> {
        let menu = &section.menu;
        let submenu = menu
            .top_bar
            .submodels
            .iter()
            .filter_map(|key| registry.find(key))
            .filter(|section| section.is_visible_to(user))
            .map(|section| {
                Ok(SubmenuLink {
                    key: section.routes.key,
                    title: section.menu.title,
                    icon: section.menu.icon,
                    list_url: (section.routes.list_url)()?,
                })
            });

        Ok(Self {
            key: section.routes.key,
            title: menu.title,
            icon: menu.icon,
            group: menu.group.label,
            start_closed: menu.group.start_closed,
            home: menu.home,
            top_bar: menu.top_bar.show,
            group_in_sidebar: menu.top_bar.group,
            tool: menu.tool,
            submenu: submenu.collect::<laravel::Result<Vec<SubmenuLink>>>()?,
            list_url: (section.routes.list_url)()?,
            create_url: section.create_url(user)?,
        })
    }
}

/// The sections the Admin User may open, as PHP `NavigationBaseComponent::isVisible`.
fn section_navigation(registry: &Sections, admin_user: &AdminUser) -> laravel::Result<Vec<SectionNavigation>> {
    registry
        .0
        .iter()
        .filter(|section| section.is_visible_to(admin_user))
        .map(|section| SectionNavigation::from_section(section, admin_user, registry))
        .collect()
}

/// Sends a guest to the admin login instead of the website login that `Authenticate` would choose.
///
/// `Authenticate::via::<AdminSession>()` runs after it and reads the same Admin User, for `Authenticated<AdminUser>`...
#[middleware]
pub async fn authenticate_admin(
    admin_session: Inject<AdminSession>,
    registry: Inject<Sections>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let Some(admin_user) = admin_session.admin_user(&request).await? else {
        if request.expects_json() {
            laravel::abort!(401);
        }
        return Ok(redirect!(sessions::create).into_response());
    };
    lang::set_locale(admin_user.admin_locale());

    inertia::share(
        "adminUser",
        props! {
            fullName => admin_user.full_name(),
            initials => admin_user.initials(),
        },
    )?;
    if AdminSession::is_impersonating(&request)? {
        inertia::share(
            "impersonation",
            props! {
                name => admin_user.full_name(),
                stopUrl => route!(impersonations::destroy)?,
            },
        )?;
    }
    inertia::share("adminDashboardUrl", route!(dashboard::show)?)?;
    let profile_url = match registry.find(AdminUser::SECTION) {
        Some(section) => section.edit_url(&admin_user, admin_user.id)?,
        None => None,
    };
    inertia::share("adminProfileUrl", profile_url)?;
    inertia::share("adminLogoutUrl", route!(sessions::destroy)?)?;
    inertia::share(
        "sections",
        inertia::lazy(async move || section_navigation(&registry, &admin_user)),
    )?;

    Ok(next.run(request).await)
}

/// Which eraCms PHP `AdminRole` middleware a route of an Admin Section follows.
#[derive(Clone, Copy)]
pub enum SectionAccess {
    /// The list, as `AdminRole`.
    List,
    /// The new record form, as `AdminCreateRole`.
    Create,
    Store,
    /// The edit form and the form saves, as `AdminEditRole` and `AdminStoreRole`.
    Edit,
    /// A save from the list, as `AdminJsonStoreRole`.
    ListEdit,
    /// A delete from the list, one row or the selection, as `AdminJsonDeleteRole`.
    Delete,
    DeleteSelection,
}

#[middleware]
pub async fn require_list_access(
    registry: Inject<Sections>,
    Authenticated(user): Authenticated<AdminUser>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let section = registry.find(request.route("section").or_abort(404)?).or_abort(404)?;
    if !section.is_open_to(&user) {
        return Ok(redirect!(dashboard::show).into_response());
    }
    Ok(next.run(request).await)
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
        SectionAccess::List => section.is_open_to(&admin_user),
        SectionAccess::Create => section.can_create(&admin_user),
        SectionAccess::Store => {
            section.actions.create.allows(&admin_user)
                && if section.actions.store_requires_section_role {
                    section.is_open_to(&admin_user)
                } else {
                    section.is_editable_by(&admin_user)
                }
        }
        SectionAccess::Edit => request
            .route(section.routes.parameter)
            .and_then(|id| id.parse().ok())
            .map_or_else(
                || section.can_edit(&admin_user),
                |id| section.can_edit_record(&admin_user, id),
            ),
        SectionAccess::ListEdit => section.can_edit(&admin_user),
        SectionAccess::Delete => section.can_delete(&admin_user),
        SectionAccess::DeleteSelection => section.is_selectable_by(&admin_user),
    };
    if allowed {
        return Ok(next.run(request).await);
    }
    if matches!(
        access,
        SectionAccess::ListEdit | SectionAccess::Delete | SectionAccess::DeleteSelection
    ) || section.is_open_to(&admin_user)
    {
        laravel::abort!(403);
    }
    Ok(redirect!(dashboard::show).into_response())
}

#[middleware]
pub async fn redirect_authenticated_admin(
    admin_session: Inject<AdminSession>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if admin_session.admin_user(&request).await?.is_some() {
        return Ok(redirect!(dashboard::show).into_response());
    }

    Ok(next.run(request).await)
}

#[middleware]
pub async fn reset_locale(request: Request, next: Next) -> laravel::Result<Response> {
    let locale = match request.preferred_locale().as_str() {
        "it" => "it",
        _ => "en",
    };
    lang::set_locale(locale);
    inertia::share("adminLocale", locale)?;
    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_csrf_token(mut request: Request, next: Next) -> laravel::Result<Response> {
    // Force the framework's session-token check even for same-origin writes...
    request.headers_mut().remove("sec-fetch-site");
    PreventRequestForgery::new().handle(request, next).await
}
