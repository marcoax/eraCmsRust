use std::thread::available_parallelism;

use laravel::console::{Console, command};
use laravel::{db, hash, task};

use super::{DEV_ADMIN_USERS, DEV_WEBSITE_USER, PUBLIC_PASSWORD};
use crate::models::{AdminUser, User};

struct Account {
    kind: &'static str,
    email: String,
    password_hash: String,
}

/// Report development accounts before a deployment. Fails when an account uses the public development password.
#[command("eracms:check-dev-users")]
async fn check_dev_users(console: &mut Console) -> laravel::Result<u8> {
    let accounts = accounts().await?;
    console.step(format!("Checking {} accounts...", accounts.len()));

    // Verifying one hash keeps a core busy for a good part of a second, so the checks spread over all of them.
    let cores = available_parallelism().map_or(1, usize::from);
    let checked = task::map(accounts, cores, async |account: Account| {
        let public_password = hash::check(PUBLIC_PASSWORD, &account.password_hash).await;
        Ok::<_, laravel::Error>((account, public_password))
    })
    .await?;

    let mut failures = 0;
    for (Account { kind, email, .. }, public_password) in &checked {
        if is_development_address(email) {
            console.warn(format!("{email} ({kind}) is a development address."));
        }
        if *public_password {
            failures += 1;
            console.error(format!("{email} ({kind}) still uses the public development password."));
        }
    }

    if failures > 0 {
        console.error(format!(
            "Accounts to fix before deploying: {failures}. Change their password, or delete them with \
             `laravel eracms:remove-dev-users`."
        ));
        return Ok(1);
    }
    console.success("No account uses the public development password.");
    Ok(0)
}

async fn accounts() -> laravel::Result<Vec<Account>> {
    // A read replica may lag behind and miss an account just created...
    db::default_connection()?.use_write_connection_when_reading(true);
    let admin_users = AdminUser::query().order_by(AdminUser::email).get().await?;
    let website_users = User::query().order_by(User::email).get().await?;

    Ok(admin_users
        .into_iter()
        .map(|user| Account {
            kind: "Admin User",
            password_hash: user.password.as_str().to_owned(),
            email: user.email,
        })
        .chain(website_users.into_iter().map(|user| Account {
            kind: "Website user",
            password_hash: user.password.as_str().to_owned(),
            email: user.email,
        }))
        .collect())
}

fn is_development_address(email: &str) -> bool {
    DEV_ADMIN_USERS
        .iter()
        .map(|account| account.email)
        .chain([DEV_WEBSITE_USER])
        .any(|address| address.eq_ignore_ascii_case(email.trim()))
}
