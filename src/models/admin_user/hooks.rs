use laravel::model::{Changes, Draft, Hooks};

use super::AdminUser;

impl AdminUser {
    pub fn normalize_email(email: &str) -> String {
        email.trim().to_lowercase()
    }
}

/// Writes that skip hooks (`insert`, `upsert`, `update!` on a query) save the email as it is.
impl Hooks for AdminUser {
    async fn creating(admin_user: &mut Draft<Self>) -> laravel::Result<()> {
        if let Some(email) = admin_user
            .get(AdminUser::email)
            .map(|email| AdminUser::normalize_email(email))
        {
            admin_user.set(AdminUser::email, email);
        }

        Ok(())
    }

    async fn updating(&mut self, _changes: &Changes<Self>) -> laravel::Result<()> {
        self.email = AdminUser::normalize_email(&self.email);

        Ok(())
    }
}
