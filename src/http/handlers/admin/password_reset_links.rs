use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::mail::{self, Address};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::http::handlers::admin::password_resets;
use crate::mail::AdminResetPasswordEmail;
use crate::models::admin_user::password_reset;
use crate::models::{AdminUser, AdminUserBuilder, StatusBuilder};

/// Messages are Label keys of the admin interface, translated by the page.
#[laravel::input]
#[validate(anyone)]
pub struct ResetLinkRequest {
    #[validate(required.message("passwordReset.emailRequired"), email.message("list.emailInvalid"))]
    email: String,
}

pub async fn create() -> Page {
    head::merge(Head::new().exact_title("eraCmsRust"));

    inertia::render("Admin/ForgotPassword", props! { year => laravel::now().year() })
}

/// Answers the same whether or not an email was sent, so that it does not tell who has an account.
pub async fn store(session: Session, form: ValidRequest<ResetLinkRequest>) -> laravel::Result<Redirect> {
    let admin_user = AdminUser::query()
        .active()
        .by_email(&form.email)
        // A replica could still hold an account since deactivated.
        .use_write_connection()
        .first()
        .await?;
    if let Some(admin_user) = admin_user
        && send_link(&admin_user, form.request()).await.is_err()
    {
        // Mail errors can include the recipient or the reset URL.
        tracing::error!("Failed to queue an admin password reset email");
    }
    session.flash("status", "passwordReset.sent");

    Ok(redirect!(create))
}

async fn send_link(admin_user: &AdminUser, request: &Request) -> laravel::Result<()> {
    let Some(token) = password_reset::issue(admin_user, request.encrypter()?.key()).await? else {
        return Ok(());
    };
    let queued = queue_email(admin_user, request, &token).await;
    if queued.is_err() {
        password_reset::discard(admin_user, request.encrypter()?.key(), &token).await?;
    }

    queued
}

async fn queue_email(admin_user: &AdminUser, request: &Request, token: &str) -> laravel::Result<()> {
    let url = reset_url(request, token, &admin_user.email)?;
    let recipient = Address::new(&admin_user.email).with_locale(admin_user.admin_locale());

    mail::to(recipient).queue(AdminResetPasswordEmail { url }).await?;

    Ok(())
}

/// The link on `APP_URL`: built on the request's host, a forged `Host` header would send the token elsewhere.
fn reset_url(request: &Request, token: &str, email: &str) -> laravel::Result<String> {
    let url = route!(password_resets::edit, token = token, email = email)?;
    let path = url.strip_prefix(&request.origin()).unwrap_or(&url);
    let app_url = laravel::config().app.url.clone();

    Ok(format!("{}{path}", app_url.trim_end_matches('/')))
}
