//! Google reCAPTCHA v3 for the website forms, as eraCms PHP `app/eraCms/Rules/GoogleRecaptcha.php`. Its keys are the
//! Settings `captcha_site` and `captcha_secret`, and without a site key there is no check.

use std::net::IpAddr;

use laravel::http::client;
use laravel::time::ToSpan;
use serde::Deserialize;

use crate::models::Setting;

const VERIFY_URL: &str = "https://www.google.com/recaptcha/api/siteverify";
const MINIMUM_SCORE: f64 = 0.6;

#[derive(Deserialize)]
struct Verification {
    success: bool,
    #[serde(default)]
    score: f64,
    #[serde(default)]
    action: String,
}

/// The public key the page loads the captcha with.
pub(crate) async fn site_key() -> laravel::Result<Option<String>> {
    Setting::filled("captcha_site").await
}

/// Whether the request may go on: there is no site key, or Google accepts the token for `action`. A Google that
/// cannot be reached or answers something else refuses it.
pub(crate) async fn passes(token: Option<&str>, action: &str, client: IpAddr) -> laravel::Result<bool> {
    if site_key().await?.is_none() {
        return Ok(true);
    }
    let Some(token) = token.filter(|token| !token.is_empty()) else {
        return Ok(false);
    };
    let secret = Setting::filled("captcha_secret").await?.unwrap_or_default();
    let client_ip = client.to_string();
    let response = client::post(VERIFY_URL)
        .form([
            ("secret", secret.as_str()),
            ("response", token),
            ("remoteip", &client_ip),
        ])
        .timeout(5.seconds())
        .await;
    let Ok(response) = response else {
        return Ok(false);
    };

    Ok(response.json::<Verification>().is_ok_and(|verification| {
        verification.success && verification.score >= MINIMUM_SCORE && verification.action == action
    }))
}
