use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::models::AdminUser;

/// The session key holding the logged-in Admin User, apart from the session guard that belongs to `User`.
pub const ADMIN_USER_KEY: &str = "_auth.admin.id";

/// Resolves the Admin User from its own session key, since the framework allows one session guard (#2).
#[singleton]
pub struct AdminSession;

impl AdminSession {
    pub async fn admin_user(&self, request: &Request) -> laravel::Result<Option<AdminUser>> {
        let Some(id) = request.session()?.get::<u64>(ADMIN_USER_KEY) else {
            return Ok(None);
        };

        // The admin middleware and `Authenticate::via` both ask, so the request queries once.
        laravel::once_for(id, async |id| {
            AdminUser::active()
                .with(AdminUser::roles)
                .filter(AdminUser::id.eq(id))
                .first()
                .await
        })
        .await
    }
}

impl RequestGuard for AdminSession {
    type User = AdminUser;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<AdminUser>> {
        self.admin_user(request).await
    }
}
