//! The development accounts: created after a local installation, reviewed before deployment.

mod check;
mod create;
mod remove;

use crate::models::Role;

/// The password of every development account. It is public, so it must never reach production.
const PUBLIC_PASSWORD: &str = "password";

struct DevAdminUser {
    email: &'static str,
    first_name: &'static str,
    role: &'static str,
}

/// One Admin User per built-in role.
const DEV_ADMIN_USERS: [DevAdminUser; 4] = [
    DevAdminUser {
        email: "admin@example.com",
        first_name: "Admin",
        role: Role::SU,
    },
    DevAdminUser {
        email: "operator@example.com",
        first_name: "Operator",
        role: Role::ADMIN,
    },
    DevAdminUser {
        email: "user@example.com",
        first_name: "User",
        role: Role::USER,
    },
    DevAdminUser {
        email: "guest@example.com",
        first_name: "Guest",
        role: Role::GUEST,
    },
];

const DEV_WEBSITE_USER: &str = "test@example.com";
