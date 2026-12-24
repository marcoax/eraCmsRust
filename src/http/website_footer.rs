//! The footer of the website pages, as eraCms PHP `resources/views/components/website/partials/footer.blade.php`.

use serde::Serialize;

use crate::config::capabilities::Capabilities;
use crate::config::company::Company;
use crate::config::website_locales::WebsiteLocales;
use crate::http::captcha;
use crate::http::handlers::newsletter_subscriptions;
use crate::http::website_menu::{MenuEntry, support_links};
use crate::models::{Article, Setting, Social, SortedBuilder};

/// eraCms PHP finds these pages by the ids of its dump. Here the slug in the Primary Locale names them.
const PRIVACY_SLUG: &str = "privacy";
const COOKIE_SLUG: &str = "cookie-policy";

const CREDITS_URL: &str = "credits_url";
/// The Setting that turns on the bar with the email and phone links on phones.
const FOOTER_CONTACT: &str = "widgets:footer_contact";

/// What has no content is left out, so the page draws nothing for it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WebsiteFooter {
    year: i16,
    /// The framework version, as eraCms PHP prints the one of Laravel.
    version: &'static str,
    company: Company,
    #[serde(skip_serializing_if = "Option::is_none")]
    newsletter: Option<NewsletterForm>,
    socials: Vec<SocialLink>,
    /// The "Support" column. The "Site" one shows the entries of the main menu.
    support_links: Vec<MenuEntry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    privacy_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cookie_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    credits_url: Option<String>,
    has_contact_bar: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NewsletterForm {
    action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    captcha_key: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SocialLink {
    title: String,
    /// An icon name, or two comma separated for a stacked icon.
    icon: String,
    href: String,
    opens_in_new_tab: bool,
}

impl WebsiteFooter {
    pub async fn in_locale(locale: &str) -> laravel::Result<Self> {
        let contact_bar = Setting::filled(FOOTER_CONTACT).await?;

        Ok(Self {
            year: laravel::now().year(),
            version: laravel::VERSION,
            company: laravel::config().section::<Company>().clone(),
            newsletter: newsletter_form(locale).await?,
            socials: social_links().await?,
            support_links: support_links(locale).await?,
            privacy_url: page_url(PRIVACY_SLUG, locale).await?,
            cookie_url: page_url(COOKIE_SLUG, locale).await?,
            credits_url: Setting::filled(CREDITS_URL).await?,
            has_contact_bar: contact_bar.is_some_and(|value| value != "0"),
        })
    }
}

async fn newsletter_form(locale: &str) -> laravel::Result<Option<NewsletterForm>> {
    let config = laravel::config();
    if !config.section::<Capabilities>().newsletter {
        return Ok(None);
    }

    Ok(Some(NewsletterForm {
        action: config
            .section::<WebsiteLocales>()
            .address(locale, newsletter_subscriptions::PATH),
        captcha_key: captcha::site_key().await?,
    }))
}

async fn social_links() -> laravel::Result<Vec<SocialLink>> {
    let socials = Social::query().sorted().order_by(Social::id).get().await?;

    Ok(socials
        .into_iter()
        .filter_map(|social| {
            Some(SocialLink {
                href: social.link_href()?,
                opens_in_new_tab: social.opens_in_new_tab(),
                icon: social.icon.filter(|icon| !icon.is_empty())?,
                title: social.title,
            })
        })
        .collect())
}

async fn page_url(primary_slug: &str, locale: &str) -> laravel::Result<Option<String>> {
    let text = Article::page_by_primary_slug(locale, primary_slug).await?;

    Ok(text.and_then(|text| text.page_path()))
}
