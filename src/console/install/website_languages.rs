//! The questions of `eracms:install` about the Website Locales. The seeders read them from the configuration, so they
//! come before the restart that a new database needs.

use laravel::console::{Choice, Console};

use super::database::report_overriding;
use super::environment::Installation;
use crate::config::website_locales::WebsiteLocales;
use crate::languages::{Language, find_language};

/// Asks for the Primary Locale and whether the website is multilingual, and saves the changed answers. `false` when a
/// server variable would override one.
pub(super) async fn configure(console: &mut Console, installation: &Installation) -> laravel::Result<bool> {
    let active = laravel::config().section::<WebsiteLocales>().active.clone();
    let configured = WebsiteLocales::from_env(&installation.env()?, active);
    let languages: Vec<&Language> = configured
        .active
        .iter()
        .filter_map(|code| find_language(code))
        .collect();
    report_untranslated(console, &languages);

    // A template may name a language that is no longer active.
    let proposed = languages
        .iter()
        .find(|language| language.code == configured.primary)
        .or(languages.first())
        .map(|language| language.code.clone())
        .unwrap_or_default();
    let primary = console
        .choice(
            "What is the primary language of the website?",
            languages
                .iter()
                .map(|language| Choice::new(language.code.clone(), language.title())),
        )
        .default(proposed)
        .await?;
    let mut answers = Vec::new();
    if primary != configured.primary {
        answers.push(("WEBSITE_PRIMARY_LOCALE", primary));
    }
    if languages.len() > 1 {
        let multilingual = console
            .confirm("Is the website multilingual?")
            .default(configured.is_multilingual())
            .await?;
        if multilingual != configured.is_multilingual() {
            answers.push(("ERACMS_LANG_ENABLED", multilingual.to_string()));
        }
    }

    let overriding = installation.overriding(&answers);
    if !overriding.is_empty() {
        report_overriding(console, &overriding);
        return Ok(false);
    }
    installation.write(&answers)?;
    Ok(true)
}

fn report_untranslated(console: &mut Console, languages: &[&Language]) {
    let untranslated: Vec<String> = languages
        .iter()
        .filter(|language| !language.has_website_labels())
        .map(|language| language.title())
        .collect();
    if !untranslated.is_empty() {
        console.warn(format!(
            "No website translations yet, so the website shows its English ones: {}.",
            untranslated.join(", ")
        ));
    }
}
