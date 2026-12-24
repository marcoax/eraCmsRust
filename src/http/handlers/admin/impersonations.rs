//! A superuser impersonating an Admin User, as eraCms PHP `AdminImpersonateController`.

use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::admin_form::AdminSection;
use crate::admin_list::Sections;
use crate::http::guards::AdminSession;
use crate::http::handlers::admin::dashboard;
use crate::models::AdminUser;

/// As PHP, who is not `su` goes back to the dashboard before the target is looked up.
pub async fn store(
    registry: Inject<Sections>,
    Authenticated(impersonator): Authenticated<AdminUser>,
    request: Request,
) -> laravel::Result<Redirect> {
    if !impersonator.is_su() {
        return Ok(redirect!(dashboard::show));
    }
    let is_offered = registry
        .find(AdminUser::SECTION)
        .is_some_and(|section| section.can_impersonate(&impersonator));
    laravel::abort_unless(is_offered, 403)?;
    let id: u64 = request
        .route("admin_user")
        .and_then(|id| id.parse().ok())
        .or_abort(404)?;
    let target = AdminUser::with_roles()
        // A replica could still hold the old password, or an account since deactivated.
        .use_write_connection()
        .filter(AdminUser::id.eq(id))
        .first()
        .await?
        .or_abort(404)?;
    let impersonating = AdminSession::is_impersonating(&request)?;
    laravel::abort_unless(target.may_be_impersonated_by(&impersonator, impersonating), 403)?;
    AdminSession::start_impersonation(&request, &target)?;

    Ok(redirect!(dashboard::show))
}

/// Open to the impersonated Admin User, who is not `su`.
pub async fn destroy(request: Request) -> laravel::Result<Redirect> {
    AdminSession::stop_impersonation(&request).await?;

    Ok(redirect!(dashboard::show))
}
