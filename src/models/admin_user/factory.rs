use laravel::model::{Faker, IntoCreate, create, factory};

use super::AdminUser;
use crate::models::Role;

#[factory(AdminUser)]
pub struct AdminUserFactory;

impl AdminUserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AdminUser> {
        create!(AdminUser {
            first_name: fake.first_name(),
            last_name: fake.last_name(),
            email: fake.unique().email(),
            password: "password",
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|admin_user, _| admin_user.is_active(false))
    }

    pub fn su(self) -> Self {
        self.role(Role::SU)
    }

    /// Gives the role `name`, creating it if missing.
    pub fn role(self, name: &'static str) -> Self {
        self.after_creating(move |admin_user| async move {
            let role = Role::first_or_create(
                Role::name.eq(name),
                create!(Role {
                    name,
                    display_name: None,
                    description: None,
                    level: None
                }),
            )
            .await?;

            admin_user.roles().attach(&role).await?;

            Ok(())
        })
    }
}
