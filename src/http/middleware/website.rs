//! Middleware of the website's own routes.

use laravel::http::middleware::Throttle;
use laravel::http::{Next, middleware};
use laravel::lang;
use laravel::prelude::*;
use laravel::rate_limit::TooManyAttempts;
use laravel::validation::InvalidInput;

use crate::config::capabilities::Capabilities;
use crate::config::website_locales::WebsiteLocales;

/// Translates the request's messages in the Website Locale of its address.
#[middleware]
pub async fn set_website_locale(request: Request, next: Next) -> laravel::Result<Response> {
    let config = laravel::config();
    let (locale, _) = config.section::<WebsiteLocales>().for_path(request.path());
    lang::set_locale(locale);

    Ok(next.run(request).await)
}

/// Refuses a route whose capability is off, as eraCms PHP `CapabilityEnabled`: 404 to a request that expects JSON,
/// the Home for every other.
#[middleware]
pub(crate) async fn require_capability(
    request: Request,
    next: Next,
    enabled: fn(&Capabilities) -> bool,
) -> laravel::Result<Response> {
    if enabled(laravel::config().section::<Capabilities>()) {
        return Ok(next.run(request).await);
    }
    laravel::abort_if(request.expects_json(), 404)?;

    Ok(Redirect::to("/").into_response())
}

/// At most `per_minute` submissions for each client, counted in `bucket` whatever their outcome. Beyond that a form
/// goes back with the message as the `form` error of the form named `form`, so what was typed stays.
#[middleware]
pub async fn limit_submissions(
    request: Request,
    next: Next,
    bucket: &'static str,
    form: &'static str,
    per_minute: u32,
) -> laravel::Result<Response> {
    let path = request.path().to_owned();
    let expects_json = request.expects_json();
    let result = Throttle::per_minute(per_minute)
        .bucket(bucket)
        .handle(request, next)
        .await;

    match result {
        Err(error) if !expects_json && error.downcast_ref::<TooManyAttempts>().is_some() => {
            let config = laravel::config();
            lang::set_locale(config.section::<WebsiteLocales>().for_path(&path).0);
            let mut errors = InvalidInput::new().for_form(form);
            errors.add("form", lang::get!("Too many requests. Please try again in a minute."));

            Ok(Redirect::back().with_errors(errors).into_response())
        }
        result => result,
    }
}
