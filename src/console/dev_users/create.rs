use laravel::console::{Console, command};
use laravel::db;
use laravel::model::create;

use super::{DEV_ADMIN_USERS, DEV_WEBSITE_USER, DevAdminUser, PUBLIC_PASSWORD};
use crate::models::{AdminUser, Role, User};

/// Create one development login per role and a website user, all with a public password. Local environment only.
#[command("eracms:create-dev-users")]
async fn create_dev_users(console: &mut Console) -> laravel::Result<u8> {
    if !laravel::config().app.env.is_local() {
        console.error("eracms:create-dev-users only runs with APP_ENV=local: the password of its accounts is public.");
        return Ok(1);
    }
    if !is_installed().await? {
        console.error("The installation is incomplete. Run `laravel eracms:install` first.");
        return Ok(1);
    }

    let outcomes = db::transaction(async |_| {
        let mut outcomes = Vec::new();
        for account in &DEV_ADMIN_USERS {
            outcomes.push((account.email, create_admin_user(account).await?));
        }
        outcomes.push((DEV_WEBSITE_USER, create_website_user().await?));
        Ok(outcomes)
    })
    .await?;

    for (email, created) in outcomes {
        if created {
            console.success(format!("{email} created."));
        } else {
            console.info(format!("{email} already exists and was left as it is."));
        }
    }
    Ok(0)
}

/// Every built-in role exists and someone holds `su`, so a development account never becomes the First Administrator.
async fn is_installed() -> laravel::Result<bool> {
    if !db::default_connection()?.schema().has_table("roles").await? {
        return Ok(false);
    }
    let roles = DEV_ADMIN_USERS.map(|account| account.role);
    let found = Role::query().filter(Role::name.is_in(roles)).count().await?;

    Ok(found as usize == roles.len()
        && AdminUser::query()
            .has_where(AdminUser::roles, Role::name.eq(Role::SU))
            .exists()
            .await?)
}

async fn create_admin_user(account: &DevAdminUser) -> laravel::Result<bool> {
    let email = account.email;
    if AdminUser::query()
        .filter(db::raw!("lower(trim(email)) = {email}"))
        .exists()
        .await?
    {
        return Ok(false);
    }

    let role = Role::query()
        .filter(Role::name.eq(account.role))
        .first_or_fail()
        .await?;
    let admin_user = create!(AdminUser {
        first_name: account.first_name,
        last_name: "eraCms",
        email: email,
        password: PUBLIC_PASSWORD,
        is_active: true,
        locale: "en",
    })
    .await?;
    admin_user.roles().attach(&role).await?;

    Ok(true)
}

async fn create_website_user() -> laravel::Result<bool> {
    if User::query()
        .filter(db::raw!("lower(trim(email)) = {DEV_WEBSITE_USER}"))
        .exists()
        .await?
    {
        return Ok(false);
    }
    create!(User {
        name: "Test User",
        email: DEV_WEBSITE_USER,
        email_verified_at: laravel::now(),
        password: PUBLIC_PASSWORD,
    })
    .await?;

    Ok(true)
}
