//! The question of `eracms:install` about the Website Locales. The seeders read them from the configuration, so it comes
//! before the restart that a new database needs.

use laravel::console::Console;

use super::database::report_overriding;
use super::environment::Installation;
use crate::config::website_locales::WebsiteLocales;

/// Each answer with its Website Locales, the Primary Locale first.
const LANGUAGES: [(&str, &[&str]); 4] = [
    ("English and Italian, English first", &["en", "it"]),
    ("Italian and English, Italian first", &["it", "en"]),
    ("English only", &["en"]),
    ("Italian only", &["it"]),
];

/// Asks for the Website Locales and saves a changed answer. `false` when a server variable would override it.
pub(super) async fn configure(console: &mut Console, installation: &Installation) -> laravel::Result<bool> {
    let configured = WebsiteLocales::from_env(&installation.env()?);
    let current = LANGUAGES
        .iter()
        .find(|(_, locales)| {
            locales[0] == configured.primary
                && locales.len() == configured.locales.len()
                && locales
                    .iter()
                    .all(|locale| configured.locales.iter().any(|other| other == locale))
        })
        .map(|(answer, _)| *answer);
    // Other languages are set by hand in `.env`, and offered to stay.
    let kept = current
        .is_none()
        .then(|| format!("Keep {}", configured.locales.join(", ")));
    let current = current.map(str::to_owned).or_else(|| kept.clone()).unwrap_or_default();

    let answer = console
        .choice(
            "Which languages does the website use?",
            LANGUAGES.map(|(answer, _)| answer.to_owned()).into_iter().chain(kept),
        )
        .default(&current)
        .await?;
    if answer == current {
        return Ok(true);
    }

    let Some((_, locales)) = LANGUAGES.iter().find(|(label, _)| answer == *label) else {
        return Err(laravel::Error::msg(format!("`{answer}` is not one of the languages.")));
    };
    let answers = [
        ("WEBSITE_LOCALES", locales.join(",")),
        ("WEBSITE_PRIMARY_LOCALE", locales[0].to_owned()),
    ];
    let overriding = installation.overriding(&answers);
    if !overriding.is_empty() {
        report_overriding(console, &overriding);
        return Ok(false);
    }
    installation.write(&answers)?;
    Ok(true)
}
