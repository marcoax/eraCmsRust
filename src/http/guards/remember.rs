//! The admin "Remember me" cookie, following the framework's session guard, which only logs `User` in.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use laravel::auth::Authenticatable;
use laravel::cookie::{Cookie, Removal};
use laravel::db;
use laravel::http::middleware;
use laravel::http::{Next, Response};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

use crate::models::AdminUser;

const COOKIE: &str = "remember_admin";

/// 400 days, the framework's own default.
const LIFETIME: Duration = Duration::from_secs(400 * 24 * 60 * 60);

const TOKEN_LENGTH: usize = 60;

#[derive(Serialize, Deserialize)]
pub(super) struct Remembered {
    pub(super) id: u64,
    token: String,
    pub(super) password_fingerprint: String,
    expires_at: i64,
}

impl Remembered {
    pub(super) fn is_expired(&self) -> bool {
        self.expires_at <= laravel::now().timestamp().as_second()
    }

    pub(super) fn has_token_of(&self, admin_user: &AdminUser) -> bool {
        admin_user
            .remember_token()
            .is_some_and(|token| token.as_bytes().ct_eq(self.token.as_bytes()).into())
    }
}

#[derive(Clone)]
enum Outcome {
    Set(String),
    Forget,
}

/// The remember cookie of one request: whether the browser sent it, and what the response does to it.
#[derive(Clone)]
pub(super) struct RememberCookie {
    sent: bool,
    outcome: Arc<Mutex<Option<Outcome>>>,
}

impl RememberCookie {
    pub(super) fn of(request: &Request) -> Option<&Self> {
        request.extension()
    }

    /// What the browser sent, unless this request already removed it.
    ///
    /// A cookie that can't be decrypted or read is removed.
    pub(super) fn read(&self, request: &Request) -> Option<Remembered> {
        if !self.sent || matches!(*self.outcome(), Some(Outcome::Forget)) {
            return None;
        }
        let remembered = request
            .cookie(COOKIE)
            .and_then(|value| serde_json::from_str(&value).ok());
        if remembered.is_none() {
            self.forget();
        }
        remembered
    }

    pub(super) fn forget(&self) {
        *self.outcome() = Some(Outcome::Forget);
    }

    /// Gives this browser a new cookie, creating the Admin User's token at their first remembered login.
    ///
    /// `admin_user` must carry the password hash and the token as stored.
    pub(super) async fn remember(&self, admin_user: &AdminUser, password_fingerprint: String) -> laravel::Result<()> {
        let token = match admin_user.remember_token().filter(|token| !token.is_empty()) {
            Some(token) => token.to_owned(),
            None => new_token(admin_user).await?,
        };
        let value = serde_json::to_string(&Remembered {
            id: admin_user.id,
            token,
            password_fingerprint,
            expires_at: laravel::now().timestamp().as_second() + LIFETIME.as_secs() as i64,
        })?;
        *self.outcome() = Some(Outcome::Set(value));

        Ok(())
    }

    fn outcome(&self) -> std::sync::MutexGuard<'_, Option<Outcome>> {
        self.outcome.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Saves a new remember token, writing that column only: no hooks run and `updated_at` stays.
pub(super) async fn new_token(admin_user: &AdminUser) -> laravel::Result<String> {
    let token = laravel::str::random(TOKEN_LENGTH);
    db::table("admin_users")
        .filter(db::col("id").eq(admin_user.id))
        .update(db::values! { remember_token: token.clone() })
        .await?;
    Ok(token)
}

/// Notes whether the browser sent the cookie. It must run before `EncryptCookies`, which drops a forged one unseen.
#[middleware]
pub async fn note_admin_remember_cookie(mut request: Request, next: Next) -> Response {
    let sent = request.cookie(COOKIE).is_some();
    request.extensions_mut().insert(RememberCookie {
        sent,
        outcome: Arc::default(),
    });
    next.run(request).await
}

/// Sets or removes the cookie on the response. It must run after `EncryptCookies`, which then encrypts it.
#[middleware]
pub async fn attach_admin_remember_cookie(request: Request, next: Next) -> Response {
    let cookie = RememberCookie::of(&request).cloned();
    let response = next.run(request).await;
    match cookie.and_then(|cookie| cookie.outcome().take()) {
        Some(Outcome::Set(value)) => response.with_cookie(Cookie::new(COOKIE, value).max_age(LIFETIME)),
        Some(Outcome::Forget) => response.without_cookie(Removal::from(COOKIE)),
        None => response,
    }
}
