use laravel::hash;

use super::{AdminUser, AdminUserBuilder};
use crate::models::StatusBuilder;

impl AdminUser {
    /// The active Admin User the email and password belong to, without its roles.
    ///
    /// A missing email hashes the password too, so the time to fail doesn't reveal which emails exist.
    pub async fn find_by_credentials(email: &str, password: &str) -> laravel::Result<Option<AdminUser>> {
        let admin_user = AdminUser::query()
            .active()
            .by_email(email)
            // A replica could still hold the old password, or an account since deactivated.
            .use_write_connection()
            .first()
            .await?;
        let Some(admin_user) = admin_user else {
            hash::make(password).await?;
            return Ok(None);
        };

        Ok(hash::check(password, &admin_user.password).await.then_some(admin_user))
    }
}
