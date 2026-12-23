use hmac::{Hmac, KeyInit, Mac};
use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::errors::Status;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use crate::models::AdminUser;

mod remember;

use remember::{RememberCookie, new_token};
pub use remember::{attach_admin_remember_cookie, note_admin_remember_cookie};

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
/// Without a valid session, the "Remember me" cookie opens one.
#[singleton]
pub struct AdminSession;

impl AdminSession {
    /// Logs `admin_user` in on this browser under a new session id, keeping the rest of the session.
    ///
    /// `admin_user` must carry the password hash as stored.
    pub fn log_in(request: &Request, admin_user: &AdminUser) -> laravel::Result<()> {
        let password_fingerprint = fingerprint(request, admin_user)?;
        let session = request.session()?;
        session.regenerate()?;
        session.put(
            ADMIN_SESSION_KEY,
            LoggedInAdmin {
                id: admin_user.id,
                password_fingerprint,
            },
        );

        Ok(())
    }

    /// Remembers `admin_user`, just logged in, on this browser.
    pub async fn remember(request: &Request, admin_user: &AdminUser) -> laravel::Result<()> {
        let Some(cookie) = RememberCookie::of(request) else {
            return Ok(());
        };
        cookie.remember(admin_user, fingerprint(request, admin_user)?).await
    }

    /// Gives a browser that remembered `admin_user` a new cookie, for the password they have just changed.
    pub async fn stay_remembered(request: &Request, admin_user: &AdminUser) -> laravel::Result<()> {
        let remembered = RememberCookie::of(request).and_then(|cookie| cookie.read(request));
        if remembered.is_some_and(|remembered| {
            remembered.id == admin_user.id && !remembered.is_expired() && remembered.has_token_of(admin_user)
        }) {
            Self::remember(request, admin_user).await?;
        }
        Ok(())
    }

    /// Ends the remembered logins of `admin_user` on every device, and logs this browser out.
    ///
    /// Forgets only the Admin User, so that a website User logged in on the same browser stays logged in.
    pub async fn log_out(request: &Request, admin_user: &AdminUser) -> laravel::Result<()> {
        new_token(admin_user).await?;
        if let Some(cookie) = RememberCookie::of(request) {
            cookie.forget();
        }
        let session = request.session()?;
        session.forget(ADMIN_SESSION_KEY);
        session.regenerate()
    }

    pub async fn admin_user(&self, request: &Request) -> laravel::Result<Option<AdminUser>> {
        if let Some(login) = request.session()?.get::<LoggedInAdmin>(ADMIN_SESSION_KEY)
            && let Some(admin_user) = find_logged_in(request, login.id, login.password_fingerprint).await?
        {
            return Ok(Some(admin_user));
        }

        recall(request).await
    }
}

/// Logs in the Admin User the remember cookie identifies, and removes a cookie that identifies none.
async fn recall(request: &Request) -> laravel::Result<Option<AdminUser>> {
    let Some(cookie) = RememberCookie::of(request) else {
        return Ok(None);
    };
    let Some(remembered) = cookie.read(request) else {
        return Ok(None);
    };
    let admin_user = if remembered.is_expired() {
        None
    } else {
        find_logged_in(request, remembered.id, remembered.password_fingerprint.clone())
            .await?
            .filter(|admin_user| remembered.has_token_of(admin_user))
    };

    match &admin_user {
        Some(admin_user) => AdminSession::log_in(request, admin_user)?,
        None => cookie.forget(),
    }

    Ok(admin_user)
}

/// The active Admin User with that id, if their password is the one the fingerprint was signed from.
async fn find_logged_in(
    request: &Request,
    id: u64,
    password_fingerprint: String,
) -> laravel::Result<Option<AdminUser>> {
    // The admin middleware and `Authenticate::via` both ask, so the request queries once. The fingerprint is part
    // of the key because a request that changes the password must not check its new one against the old user.
    let admin_user = laravel::once_for((id, password_fingerprint.clone()), async |(id, _)| {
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

    let Ok(fingerprint) = hex::decode(&password_fingerprint) else {
        return Ok(None);
    };
    // The previous keys too, as the framework's guard does. `verify_slice` compares in constant time.
    let is_current = request
        .encrypter()?
        .keys()
        .any(|key| password_signature(key, &admin_user).verify_slice(&fingerprint).is_ok());

    Ok(is_current.then_some(admin_user))
}

fn fingerprint(request: &Request, admin_user: &AdminUser) -> laravel::Result<String> {
    let signature = password_signature(request.encrypter()?.key(), admin_user).finalize();
    Ok(hex::encode(signature.into_bytes()))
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
