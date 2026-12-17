use std::collections::BTreeSet;

use laravel::console::{Choice, Console, command};
use laravel::db::{self, Builder};

use crate::models::{AdminUser, User};

/// An account as the operator picks it. Its key tells an Admin User from a website user with the same id or email.
#[derive(PartialEq)]
struct Account {
    key: String,
    email: String,
    /// Only for an Admin User.
    access: Option<Access>,
}

#[derive(PartialEq)]
struct Access {
    is_active: bool,
    /// Names first, for the order of the label. The ids tell apart what the label cannot, as a role named "no role".
    roles: BTreeSet<(String, u64)>,
}

impl Account {
    fn label(&self) -> String {
        let Some(access) = &self.access else {
            return format!("{} | Website user", self.email);
        };
        let roles: Vec<_> = access.roles.iter().map(|(name, _)| name.as_str()).collect();
        let roles = if roles.is_empty() {
            "no role".to_owned()
        } else {
            roles.join(", ")
        };
        let state = if access.is_active { "" } else { " | inactive" };

        format!("{} | Admin User | {roles}{state}", self.email)
    }
}

/// Choose Admin Users and website users to delete, such as the development accounts before a deployment.
#[command("eracms:remove-dev-users")]
async fn remove_dev_users(console: &mut Console) -> laravel::Result<u8> {
    let accounts = accounts(AdminUser::query(), User::query()).await?;
    if accounts.is_empty() {
        console.info("There are no accounts.");
        return Ok(0);
    }

    let choices = accounts
        .iter()
        .map(|account| Choice::new(account.key.clone(), account.label()));
    let selected = console
        .multiselect("Which accounts do you want to delete?", choices)
        .await?;
    if selected.is_empty() {
        console.info("No account selected: nothing was deleted.");
        return Ok(0);
    }

    let chosen: Vec<_> = accounts
        .into_iter()
        .filter(|account| selected.contains(&account.key))
        .collect();
    for account in &chosen {
        console.line(account.label());
    }
    let confirmed = console
        .confirm(format!("Delete these accounts ({})?", chosen.len()))
        .default(false)
        .await?;
    if !confirmed {
        console.info("Nothing was deleted.");
        return Ok(0);
    }

    match delete(&chosen).await? {
        Outcome::Deleted => {
            console.success(format!("Accounts deleted: {}.", chosen.len()));
            Ok(0)
        }
        Outcome::Changed => {
            console.error(
                "The selected accounts changed after you chose them, so nothing was deleted. \
                 Run the command again to see them as they are now.",
            );
            Ok(1)
        }
        Outcome::NoSuperuserLeft => {
            console.error("The selection holds every active superuser, so nothing was deleted. Keep at least one.");
            Ok(1)
        }
    }
}

const ADMIN_USER: &str = "admin-user:";
const WEBSITE_USER: &str = "website-user:";

async fn accounts(admin_users: Builder<AdminUser>, website_users: Builder<User>) -> laravel::Result<Vec<Account>> {
    let admin_users = admin_users
        .with(AdminUser::roles)
        .order_by(AdminUser::email)
        .get()
        .await?;
    let website_users = website_users.order_by(User::email).get().await?;

    Ok(admin_users
        .iter()
        .map(|user| Account {
            key: format!("{ADMIN_USER}{}", user.id),
            email: user.email.clone(),
            access: Some(Access {
                is_active: user.is_active,
                roles: user.roles.iter().map(|role| (role.name.clone(), role.id)).collect(),
            }),
        })
        .chain(website_users.iter().map(|user| Account {
            key: format!("{WEBSITE_USER}{}", user.id),
            email: user.email.clone(),
            access: None,
        }))
        .collect())
}

fn ids(accounts: &[Account], kind: &str) -> Vec<u64> {
    accounts
        .iter()
        .filter_map(|account| account.key.strip_prefix(kind)?.parse().ok())
        .collect()
}

enum Outcome {
    Deleted,
    /// An account is no longer as the operator confirmed it, or no longer there.
    Changed,
    NoSuperuserLeft,
}

/// Deletes all of `confirmed`, or none of them.
async fn delete(confirmed: &[Account]) -> laravel::Result<Outcome> {
    let admin_ids = ids(confirmed, ADMIN_USER);
    let admin_users = || AdminUser::query().filter(AdminUser::id.is_in(&admin_ids));
    let website_users = || User::query().filter(User::id.is_in(ids(confirmed, WEBSITE_USER)));

    db::transaction(async |_| {
        // First, because it locks the superuser role, which serializes the changes to who is a superuser...
        let leaves_no_su = !admin_ids.is_empty() && AdminUser::removing_leaves_no_su(&admin_ids).await?;
        let current = accounts(admin_users().lock_for_update(), website_users().lock_for_update()).await?;
        if current != confirmed {
            return Ok(Outcome::Changed);
        }
        if leaves_no_su {
            return Ok(Outcome::NoSuperuserLeft);
        }

        for user in admin_users().get().await? {
            user.delete().await?;
        }
        for user in website_users().get().await? {
            user.delete().await?;
        }
        Ok(Outcome::Deleted)
    })
    .await
}
