use hmac::{Hmac, KeyInit, Mac};
use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::errors::Status;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use crate::models::AdminUser;

/// The session key holding the logged-in Admin User, apart from the session guard that belongs to `User`.
const ADMIN_SESSION_KEY: &str = "_auth.admin";

/// What the session keeps of the logged-in Admin User. Sessions older than the fingerprint fail to read as one.
#[derive(Serialize, Deserialize)]
struct LoggedInAdmin {
    id: u64,
    /// The password hash signed with the application's key, as the framework's own session guard keeps it.
    password_fingerprint: String,
}

/// A request whose admin session ended after it was authenticated. `src/app.rs` sends a browser to the admin login.
#[derive(Debug, thiserror::Error, Status)]
#[error("The admin session has ended.")]
#[status(401)]
pub struct AdminSessionEnded;

/// Resolves the Admin User from its own session key, since the framework allows one session guard (#2).
///
/// The session is valid while the Admin User is active and their stored password hash is the one it was opened with.
#[singleton]
pub struct AdminSession;

impl AdminSession {
    /// Logs `admin_user` in on this browser under a new session id, keeping the rest of the session.
    ///
    /// `admin_user` must carry the password hash as stored.
    pub fn log_in(request: &Request, admin_user: &AdminUser) -> laravel::Result<()> {
        let signature = password_signature(request.encrypter()?.key(), admin_user).finalize();
        let session = request.session()?;
        session.regenerate()?;
        session.put(
            ADMIN_SESSION_KEY,
            LoggedInAdmin {
                id: admin_user.id,
                password_fingerprint: hex::encode(signature.into_bytes()),
            },
        );

        Ok(())
    }

    /// Forgets only the Admin User, so that a website User logged in on the same browser stays logged in.
    pub fn log_out(session: &Session) -> laravel::Result<()> {
        session.forget(ADMIN_SESSION_KEY);
        session.regenerate()
    }

    pub async fn admin_user(&self, request: &Request) -> laravel::Result<Option<AdminUser>> {
        let Some(login) = request.session()?.get::<LoggedInAdmin>(ADMIN_SESSION_KEY) else {
            return Ok(None);
        };

        // The admin middleware and `Authenticate::via` both ask, so the request queries once. The fingerprint is part
        // of the key because a request that changes the password must not check its new one against the old user.
        let admin_user = laravel::once_for((login.id, login.password_fingerprint.clone()), async |(id, _)| {
            AdminUser::active()
                // A replica could still hold the old password, or an account since deactivated.
                .use_write_connection()
                .with(AdminUser::roles)
                .filter(AdminUser::id.eq(id))
                .first()
                .await
        })
        .await?;
        let Some(admin_user) = admin_user else {
            return Ok(None);
        };

        let Ok(fingerprint) = hex::decode(&login.password_fingerprint) else {
            return Ok(None);
        };
        // The previous keys too, as the framework's guard does. `verify_slice` compares in constant time.
        let is_current = request
            .encrypter()?
            .keys()
            .any(|key| password_signature(key, &admin_user).verify_slice(&fingerprint).is_ok());

        Ok(is_current.then_some(admin_user))
    }
}

fn password_signature(key: &[u8], admin_user: &AdminUser) -> Hmac<Sha256> {
    let mut signature = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts keys of any length");
    signature.update(admin_user.password.as_str().as_bytes());
    signature
}

impl RequestGuard for AdminSession {
    type User = AdminUser;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<AdminUser>> {
        self.admin_user(request).await
    }
}
