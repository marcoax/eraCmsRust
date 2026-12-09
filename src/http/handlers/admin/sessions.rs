use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::guards::ADMIN_USER_KEY;
use crate::http::handlers::admin::dashboard;
use crate::models::AdminUser;

/// Messages are Label keys of the admin interface, translated by the login page.
#[laravel::input]
#[validate(anyone)]
pub struct AdminLogin {
    #[validate(required.message("login.emailRequired"))]
    email: String,
    #[validate(required.message("login.passwordRequired"))]
    password: Password,
}

pub async fn create() -> Page {
    head::merge(Head::new().exact_title("eraCms"));

    inertia::render("Admin/Login", props! { year => laravel::now().year() })
}

pub async fn store(session: Session, Valid(login): Valid<AdminLogin>) -> laravel::Result<Redirect> {
    let Some(admin_user) = AdminUser::find_by_credentials(&login.email, login.password.as_str()).await? else {
        invalid!(email => "login.failed");
    };

    session.regenerate()?;
    session.put(ADMIN_USER_KEY, admin_user.id);

    Ok(redirect!(dashboard::show))
}
