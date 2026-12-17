use laravel::console::{Console, command};
use laravel::db;
use laravel::hash::Password;
use laravel::model::create;
use laravel::validation::{Validate, ValidationError};

use crate::models::{AdminUser, Role};

#[derive(Validate)]
struct FirstAdministrator {
    #[validate(required, max_length(255))]
    first_name: String,
    #[validate(required, max_length(255))]
    last_name: String,
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
    password_confirmation: Password,
}

const ALREADY_EXISTS: &str = "An Admin User already exists.";
const SU_ROLE_MISSING: &str = "The database has no `su` role, so nothing was created. \
     Install the site locally with `laravel eracms:install`, then deploy it with its prepared database.";

/// Create the First Administrator of this installation.
#[command("eracms:create-admin")]
async fn create_admin(console: &mut Console) -> laravel::Result<u8> {
    create_first_administrator(console).await
}

pub(super) async fn create_first_administrator(console: &mut Console) -> laravel::Result<u8> {
    if AdminUser::query().exists().await? {
        console.error(ALREADY_EXISTS);
        return Ok(1);
    }
    if !Role::su().exists().await? {
        console.error(SU_ROLE_MISSING);
        return Ok(1);
    }

    let input = FirstAdministrator {
        first_name: console.ask("First name").await?.trim().to_owned(),
        last_name: console.ask("Last name").await?.trim().to_owned(),
        email: AdminUser::normalize_email(&console.ask("Email").await?),
        password: console.password("Password").await?.into(),
        password_confirmation: console.password("Confirm password").await?.into(),
    };

    match input.validate().await {
        Ok(()) => {}
        Err(ValidationError::Invalid(errors)) => {
            for messages in errors.errors().values() {
                for message in messages {
                    console.error(message);
                }
            }
            return Ok(1);
        }
        Err(ValidationError::Failed(error)) => return Err(error),
    }

    let email = db::transaction(async |_| {
        // The seeded role gives concurrent installers a row to lock even when admin_users is empty.
        let su = Role::su().lock_for_update().first_or_fail().await?;
        if AdminUser::query().exists().await? {
            return Ok(None);
        }
        let admin_user = create!(AdminUser {
            first_name: &input.first_name,
            last_name: &input.last_name,
            email: &input.email,
            password: input.password.as_ref(),
            is_active: true,
            locale: "en",
        })
        .await?;
        admin_user.roles().attach(&su).await?;
        Ok(Some(admin_user.email))
    })
    .await?;

    let Some(email) = email else {
        console.error(ALREADY_EXISTS);
        return Ok(1);
    };
    console.success(format!("First Administrator created: {email}"));
    Ok(0)
}
