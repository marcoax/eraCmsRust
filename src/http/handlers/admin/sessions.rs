use laravel::auth::Authenticated;
use laravel::cache;
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::http::guards::AdminSession;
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
    remember: Option<bool>,
}

pub async fn create(session: Session) -> Page {
    head::merge(Head::new().exact_title("eraCmsRust"));

    inertia::render(
        "Admin/Login",
        props! { year => laravel::now().year(), retryAfter => session.get::<u64>("admin_login_retry_after") },
    )
}

pub async fn store(session: Session, login: ValidRequest<AdminLogin>) -> laravel::Result<Redirect> {
    // The network, not the address: an IPv6 client can change address within its /64 on every attempt.
    let identity = format!(
        "{}|{}",
        AdminUser::normalize_email(&login.email),
        login.request().ip_network()
    );
    let key = format!(
        "admin-login-window:{}",
        hex::encode(Sha256::digest(identity.as_bytes()))
    );
    let admin_user = cache::lock(&format!("{key}:lock"), 1.minute())?
        .block(10.seconds())
        .get(async || authenticate(&key, &login, &session).await)
        .await?;

    AdminSession::log_in(login.request(), &admin_user)?;
    if login.remember == Some(true) {
        AdminSession::remember(login.request(), &admin_user).await?;
    }

    Ok(redirect!(dashboard::show))
}

pub async fn destroy(
    Authenticated(admin_user): Authenticated<AdminUser>,
    request: Request,
) -> laravel::Result<Redirect> {
    AdminSession::log_out(&request, &admin_user).await?;

    Ok(redirect!(create))
}

/// Five failures lock the login until a minute after the first. `laravel::rate_limit` can't keep that window: it gives
/// attempts back one at a time, so a sixth would be allowed after 12 seconds.
#[derive(Serialize, Deserialize)]
struct FailedLoginWindow {
    failures: u8,
    expires_at_ms: i64,
}

async fn authenticate(key: &str, login: &AdminLogin, session: &Session) -> laravel::Result<AdminUser> {
    let now = laravel::now().timestamp().as_millisecond();
    let window = cache::get::<FailedLoginWindow>(key)
        .await?
        .filter(|window| window.expires_at_ms > now);
    if let Some(window) = &window
        && window.failures >= 5
    {
        let remaining_ms = (window.expires_at_ms - now) as u64;
        session.flash("admin_login_retry_after", remaining_ms.div_ceil(1000));
        invalid!(email => "login.throttle");
    }

    if let Some(user) = AdminUser::find_by_credentials(&login.email, login.password.as_str()).await? {
        cache::forget(key).await?;
        return Ok(user);
    }

    let now = laravel::now().timestamp().as_millisecond();
    let mut window = window
        .filter(|window| window.expires_at_ms > now)
        .unwrap_or(FailedLoginWindow {
            failures: 0,
            expires_at_ms: now + 60_000,
        });
    window.failures += 1;
    let ttl = (window.expires_at_ms - now).milliseconds();
    cache::put(key, window, ttl).await?;
    invalid!(email => "login.failed");
}
