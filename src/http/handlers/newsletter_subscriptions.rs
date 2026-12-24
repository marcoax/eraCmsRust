//! The newsletter subscription of the website's footer, as eraCms PHP `APIController::subscribeNewsletter`.

use laravel::inertia;
use laravel::lang;
use laravel::mail;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::config::company::Company;
use crate::config::website_locales::WebsiteLocales;
use crate::http::captcha;
use crate::mail::{NewsletterSubscriberEmail, NewsletterWelcomeEmail};
use crate::models::{Newsletter, NewsletterSubscription};

/// The path of the form's route under each Website Locale. `api` is reserved, so no page of the site can take it.
pub(crate) const PATH: &str = "api/newsletter";
const CAPTCHA_ACTION: &str = "newsletter";
/// Set on the page that follows a stored subscription, which shows the confirmation.
const SUBSCRIBED: &str = "newsletterSubscribed";

pub async fn store(request: Request) -> laravel::Result<Response> {
    let client = request.ip();
    let locale = laravel::config()
        .section::<WebsiteLocales>()
        .for_path(request.path())
        .0
        .to_owned();
    let input = request.validate::<NewsletterSubscription>().await?;

    if !captcha::passes(input.captcha_token.as_deref(), CAPTCHA_ACTION, client).await? {
        return Err(InvalidInput::new()
            .for_form("newsletter")
            .with(
                "form",
                lang::get!("The reCAPTCHA verification failed. Please try again."),
            )
            .into());
    }

    let subscription = create!(Newsletter {
        locale: locale.clone(),
        email: input.email,
    })
    .await?;
    mail::to(subscription.email.as_str())
        .locale(locale.clone())
        .queue(NewsletterWelcomeEmail)
        .await?;
    if let Some(company) = laravel::config().section::<Company>().email.as_deref() {
        mail::to(company)
            .locale(locale)
            .queue(NewsletterSubscriberEmail {
                email: subscription.email,
            })
            .await?;
    }
    inertia::flash(SUBSCRIBED, true)?;

    Ok(Redirect::back().into_response())
}
