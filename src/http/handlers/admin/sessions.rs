use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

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

/// Like the PHP admin's `ThrottlesLogins`: five failures a minute for each email and address, reset by a success.
pub async fn store(session: Session, login: ValidRequest<AdminLogin>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!(
        "admin-login:{}|{}",
        AdminUser::normalize_email(&login.email),
        login.request().ip()
    );

    if rate_limit::check(&key, limit).await?.is_err() {
        invalid!(email => "login.throttle");
    }

    let Some(admin_user) = AdminUser::find_by_credentials(&login.email, login.password.as_str()).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "login.failed");
    };

    rate_limit::clear(&key).await?;
    session.regenerate()?;
    session.put(ADMIN_USER_KEY, admin_user.id);

    Ok(redirect!(dashboard::show))
}
