use laravel::console::{Choice, Console, command};
use laravel::db;

use crate::models::{AdminUser, User};

/// An account as the operator picks it. Its key tells an Admin User from a website user with the same id or email.
struct Account {
    key: String,
    label: String,
}

/// Choose Admin Users and website users to delete, such as the development accounts before a deployment.
#[command("eracms:remove-dev-users")]
async fn remove_dev_users(console: &mut Console) -> laravel::Result<u8> {
    let accounts = accounts().await?;
    if accounts.is_empty() {
        console.info("There are no accounts.");
        return Ok(0);
    }

    let choices = accounts
        .iter()
        .map(|account| Choice::new(account.key.clone(), &account.label));
    let selected = console
        .multiselect("Which accounts do you want to delete?", choices)
        .await?;
    if selected.is_empty() {
        console.info("No account selected: nothing was deleted.");
        return Ok(0);
    }

    for account in accounts.iter().filter(|account| selected.contains(&account.key)) {
        console.line(&account.label);
    }
    let confirmed = console
        .confirm(format!("Delete these accounts ({})?", selected.len()))
        .default(false)
        .await?;
    if !confirmed {
        console.info("Nothing was deleted.");
        return Ok(0);
    }

    if !delete(&ids(&selected, ADMIN_USER), &ids(&selected, WEBSITE_USER)).await? {
        console.error("The selection holds every active superuser, so nothing was deleted. Keep at least one.");
        return Ok(1);
    }
    console.success(format!("Accounts deleted: {}.", selected.len()));
    Ok(0)
}

const ADMIN_USER: &str = "admin-user:";
const WEBSITE_USER: &str = "website-user:";

async fn accounts() -> laravel::Result<Vec<Account>> {
    let admin_users = AdminUser::with_roles().order_by(AdminUser::email).get().await?;
    let website_users = User::query().order_by(User::email).get().await?;

    Ok(admin_users
        .iter()
        .map(|user| Account {
            key: format!("{ADMIN_USER}{}", user.id),
            label: admin_user_label(user),
        })
        .chain(website_users.iter().map(|user| Account {
            key: format!("{WEBSITE_USER}{}", user.id),
            label: format!("{} | Website user", user.email),
        }))
        .collect())
}

fn admin_user_label(user: &AdminUser) -> String {
    let roles: Vec<_> = user.roles.iter().map(|role| role.name.as_str()).collect();
    let roles = if roles.is_empty() {
        "no role".to_owned()
    } else {
        roles.join(", ")
    };
    let state = if user.is_active { "" } else { " | inactive" };

    format!("{} | Admin User | {roles}{state}", user.email)
}

fn ids(selected: &[String], kind: &str) -> Vec<u64> {
    selected
        .iter()
        .filter_map(|key| key.strip_prefix(kind)?.parse().ok())
        .collect()
}

/// Deletes all the accounts or, when no active superuser would be left, none of them and returns `false`.
async fn delete(admin_users: &[u64], website_users: &[u64]) -> laravel::Result<bool> {
    db::transaction(async |_| {
        if !admin_users.is_empty() && AdminUser::removing_leaves_no_su(admin_users).await? {
            return Ok(false);
        }
        for user in AdminUser::query()
            .filter(AdminUser::id.is_in(admin_users))
            .get()
            .await?
        {
            user.delete().await?;
        }
        for user in User::query().filter(User::id.is_in(website_users)).get().await? {
            user.delete().await?;
        }
        Ok(true)
    })
    .await
}
