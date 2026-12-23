//! The password reset tokens of Admin Users. The framework's `Passwords<U>` serves only the provider of the one
//! session guard, which belongs to `User`, so this follows its design under cache keys of its own.

use hmac::{Hmac, KeyInit, Mac};
use laravel::cache;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use super::AdminUser;

/// How long after a link is sent that another request for the same account does nothing.
const RESEND_WINDOW_MS: i64 = 60_000;

#[derive(Serialize, Deserialize)]
struct Entry {
    hash: Option<String>,
    created_ms: i64,
}

/// Stores a new token in place of the previous one and returns it, or `None` within a minute of the last one.
pub(crate) async fn issue(admin_user: &AdminUser, key: &[u8]) -> laravel::Result<Option<String>> {
    let cache_key = cache_key(admin_user);

    locked(&cache_key, async || {
        let now = laravel::now().timestamp().as_millisecond();
        let previous = cache::get::<Entry>(&cache_key).await?;
        if previous.is_some_and(|entry| now - entry.created_ms < RESEND_WINDOW_MS) {
            return Ok(None);
        }

        let token = laravel::str::random(64);
        let entry = Entry {
            hash: Some(hex::encode(signature(key, admin_user, &token).finalize().into_bytes())),
            created_ms: now,
        };
        cache::put(&cache_key, entry, 60.minutes()).await?;

        Ok(Some(token))
    })
    .await
}

/// Forgets the token of a link that could not be sent, so that the Admin User can ask again at once.
pub(crate) async fn discard(admin_user: &AdminUser, key: &[u8], token: &str) -> laravel::Result<()> {
    consume(admin_user, &[key], token, Outcome::QueueFailed).await?;
    Ok(())
}

enum Outcome {
    QueueFailed,
    Redeemed,
}

/// Uses up the token, answering whether it was the Admin User's current one. A wrong token leaves it in place.
pub(crate) async fn redeem<'a>(
    admin_user: &AdminUser,
    keys: impl Iterator<Item = &'a [u8]>,
    token: &str,
) -> laravel::Result<bool> {
    let keys: Vec<&[u8]> = keys.collect();
    consume(admin_user, &keys, token, Outcome::Redeemed).await
}

async fn consume(admin_user: &AdminUser, keys: &[&[u8]], token: &str, outcome: Outcome) -> laravel::Result<bool> {
    let cache_key = cache_key(admin_user);

    locked(&cache_key, async || {
        let Some(mut entry) = cache::get::<Entry>(&cache_key).await? else {
            return Ok(false);
        };
        let Some(hash) = entry.hash.take().and_then(|value| hex::decode(value).ok()) else {
            return Ok(false);
        };
        if !keys
            .iter()
            .any(|key| signature(key, admin_user, token).verify_slice(&hash).is_ok())
        {
            return Ok(false);
        }

        let remaining = entry.created_ms + RESEND_WINDOW_MS - laravel::now().timestamp().as_millisecond();
        if matches!(outcome, Outcome::Redeemed) && remaining > 0 {
            // Keep only the original resend deadline after consuming the token.
            cache::put(&cache_key, entry, remaining.milliseconds()).await?;
            return Ok(true);
        }
        cache::forget(&cache_key).await
    })
    .await
}

/// One sender or redeemer of an account's token at a time, so that a link replaced meanwhile cannot be redeemed.
async fn locked<T, Work>(cache_key: &str, work: impl FnOnce() -> Work) -> laravel::Result<T>
where
    Work: Future<Output = laravel::Result<T>>,
{
    cache::lock(&format!("{cache_key}:lock"), 1.minute())?
        .block(10.seconds())
        .get(work)
        .await
}

fn cache_key(admin_user: &AdminUser) -> String {
    format!("admin-password-reset:{}", admin_user.id)
}

/// Covers the account, its email and its password hash, so that a link stops working once either changes.
fn signature(key: &[u8], admin_user: &AdminUser, token: &str) -> Hmac<Sha256> {
    let mut signature = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts keys of any length");
    let email = AdminUser::normalize_email(&admin_user.email);
    let password = admin_user.password.as_str();
    signature.update(format!("{}\n{email}\n{password}\n{token}", admin_user.id).as_bytes());
    signature
}
