use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::config::password_policy::PasswordPolicy;
use crate::http::guards::AdminSession;
use crate::http::handlers::admin::dashboard;
use crate::models::admin_user::password_reset;
use crate::models::{AdminUser, AdminUserBuilder, StatusBuilder};

#[laravel::query]
pub struct ResetLinkQuery {
    email: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct AdminPasswordReset {
    token: String,
    #[validate(required.message("passwordReset.emailRequired"), email.message("list.emailInvalid"))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
    password_confirmation: Option<Password>,
}

pub async fn edit(Params(token): Params<String>, Query(query): Query<ResetLinkQuery>) -> Page {
    head::merge(Head::new().exact_title("eraCmsRust"));
    let min_length = laravel::config().section::<PasswordPolicy>().required_length();

    inertia::render(
        "Admin/ResetPassword",
        props! {
            token,
            email => query.email.unwrap_or_default(),
            passwordMinLength => min_length,
            year => laravel::now().year(),
        },
    )
}

pub async fn update(form: ValidRequest<AdminPasswordReset>) -> laravel::Result<Redirect> {
    let request = form.request();
    let admin_user = AdminUser::query()
        .active()
        .by_email(&form.email)
        // A replica could still hold the old password, or an account since deactivated.
        .use_write_connection()
        .first()
        .await?;
    let Some(mut admin_user) = admin_user else {
        invalid!(email => "passwordReset.token");
    };
    if !password_reset::redeem(&admin_user, request.encrypter()?.keys(), &form.token).await? {
        invalid!(email => "passwordReset.token");
    }

    update!(admin_user {
        password: form.password.as_str()
    })
    .await?;
    AdminSession::log_in(request, &admin_user)?;

    Ok(redirect!(dashboard::show))
}
