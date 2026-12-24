//! The Contacts page of the website, as eraCms PHP `ContactViewModel` and `WebsiteFormController`.

use laravel::head;
use laravel::inertia::{self, props};
use laravel::lang;
use laravel::mail;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::config::capabilities::Capabilities;
use crate::config::company::Company;
use crate::config::services::GoogleMaps;
use crate::config::website_locales::WebsiteLocales;
use crate::config::website_routes::CONTACTS;
use crate::http::captcha;
use crate::http::middleware::language_links;
use crate::http::page_meta::{content_page_meta, title_page_meta};
use crate::mail::ContactRequestEmail;
use crate::models::{Article, ArticleTranslation, Contact, ContactRequest, Setting, drop_blank};

const CAPTCHA_ACTION: &str = "contact";
/// Set on the page that follows a stored request, which shows the confirmation instead of the form.
const SENT: &str = "contactSent";

#[derive(Serialize)]
struct Map {
    key: String,
    lat: f64,
    lng: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Form {
    action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    captcha_key: Option<String>,
}

pub async fn show(request: Request) -> laravel::Result<inertia::Page> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let (locale, _) = locales.for_path(request.path());
    // As eraCms PHP, the page takes its title and text from the Article at its address, and works without it.
    let slug = CONTACTS.resolve(locale, &[]).or_abort(404)?;
    let article = Article::page(locale, &slug)
        .with(ArticleTranslation::article)
        .first()
        .await?;
    let title = article
        .as_ref()
        .map_or_else(|| lang::get!("Contacts"), |text| text.title.clone());
    let website_locales = locales.is_multilingual().then(|| {
        let pages = locales
            .locales
            .iter()
            .filter_map(|code| Some((code.as_str(), locales.address(code, &CONTACTS.resolve(code, &[])?))));
        language_links(&request, locale, pages)
    });
    let form = match config.section::<Capabilities>().contact_form {
        true => Some(Form {
            action: locales.address(locale, &slug),
            captcha_key: captcha::site_key().await?,
        }),
        false => None,
    };
    let map = map().await?;

    head::merge(match &article {
        Some(text) => content_page_meta(&request, text.into(), None),
        None => title_page_meta(&title),
    });

    Ok(inertia::render(
        "Contacts",
        props! {
            if let Some(links) = website_locales {
                "websiteLocales" => inertia::always(links),
            }
            if let Some(text) = &article {
                "currentArticle.id" => text.article_id,
                if let Some(parent_id) = text.article.parent_id {
                    "currentArticle.parentId" => parent_id,
                }
            }
            title => title,
            if let Some(description) = article.as_ref().and_then(|text| drop_blank(text.description.as_deref())) {
                description => description,
            }
            company => config.section::<Company>().clone(),
            if let Some(map) = map {
                map => map,
            }
            if let Some(form) = form {
                form => form,
            }
        },
    ))
}

pub async fn store(request: Request) -> laravel::Result<Response> {
    let client = request.ip();
    let back = request.path().to_owned();
    let (locale, _) = {
        let config = laravel::config();
        let (locale, path) = config.section::<WebsiteLocales>().for_path(&back);
        (locale.to_owned(), path.to_owned())
    };
    let input = request.validate::<ContactRequest>().await?;

    if !captcha::passes(input.captcha_token.as_deref(), CAPTCHA_ACTION, client).await? {
        let mut errors = InvalidInput::new();
        errors.add(
            "form",
            lang::get!("The reCAPTCHA verification failed. Please try again."),
        );
        return Err(errors.into());
    }

    let contact = create!(Contact {
        name: input.name,
        surname: input.surname,
        email: input.email,
        phone: input.phone,
        company: input.company,
        subject: input.subject.unwrap_or_default(),
        message: input.message.unwrap_or_default(),
    })
    .await?;
    if let Some(company) = laravel::config().section::<Company>().email.as_deref() {
        mail::to(company)
            .locale(locale)
            .queue(ContactRequestEmail { contact })
            .await?;
    }
    inertia::flash(SENT, true)?;

    Ok(Redirect::to(back).into_response())
}

/// The company's marker, when there is a key to draw the map with and the Settings hold a position.
async fn map() -> laravel::Result<Option<Map>> {
    let Some(key) = laravel::config()
        .section::<GoogleMaps>()
        .browser_key
        .clone()
        .filter(|key| !key.is_empty())
    else {
        return Ok(None);
    };
    let lat = coordinate("LAT", 90.0).await?;
    let lng = coordinate("LNG", 180.0).await?;

    Ok(lat.zip(lng).map(|(lat, lng)| Map { key, lat, lng }))
}

async fn coordinate(key: &str, limit: f64) -> laravel::Result<Option<f64>> {
    Ok(Setting::filled(key)
        .await?
        .and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|value| value.abs() <= limit))
}
