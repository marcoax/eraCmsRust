//! The title an Admin Section keeps in each Website Locale when it has no other translated text: found, saved, removed
//! and given to the form the same way. A section with more text per locale uses `translated_text!`.

use laravel::validation::Rules;
use serde_json::{Map, Value, json};

use super::translated_text::{self, LocaleText, Texts, drop_blank};
use crate::admin_fields::{RequiredTextField, TextRules};
use crate::admin_form::{FieldKind, FormField};
use crate::config::website_locales::WebsiteLocales;

/// The title of one Website Locale as the form submits it.
#[laravel::input]
#[derive(Debug, Default, Clone)]
pub struct TitleInput {
    #[validate(max_length(255))]
    pub title: Option<String>,
}

impl LocaleText for TitleInput {
    fn is_blank(&self) -> bool {
        drop_blank(self.title.as_deref()).is_none()
    }

    fn excludes_from_search_engines(&self) -> bool {
        false
    }
}

/// What a section does with a Secondary Locale title left empty.
pub(crate) enum SecondaryTitle {
    /// Omitted keeps the stored title, blank removes it.
    Optional,
    /// Refused with the message of the section's title field.
    Required(RequiredTextField),
}

impl SecondaryTitle {
    pub fn form_field(&self) -> FormField {
        let title = FormField::new("title", "field.title", FieldKind::Input);
        match self {
            Self::Optional => title.required().per_locale(),
            Self::Required(_) => title.required_in_each_locale(),
        }
    }

    pub fn rules(&self, rules: Rules) -> Rules {
        match self {
            Self::Required(field) if laravel::config().section::<WebsiteLocales>().is_multilingual() => {
                rules.field("secondary.title", field.rules())
            }
            _ => rules,
        }
    }

    pub fn texts<'a>(
        &self,
        primary: String,
        secondary: Option<TitleInput>,
        locales: &'a WebsiteLocales,
    ) -> laravel::Result<Texts<'a, TitleInput>> {
        let secondary = match (self, locales.secondary()) {
            (Self::Optional, _) => secondary,
            (Self::Required(_), None) => None,
            (Self::Required(field), Some(_)) => {
                let title = field.require("secondary.title", drop_blank(secondary.and_then(|text| text.title)))?;
                Some(TitleInput { title: Some(title) })
            }
        };

        translated_text::texts(TitleInput { title: Some(primary) }, secondary, locales)
    }
}

pub(crate) fn secondary_title_value(title: Option<String>) -> Map<String, Value> {
    Map::from_iter([("secondary".into(), json!({ "title": title.unwrap_or_default() }))])
}

/// Declares the translated titles of a record: its translation model and whether the Secondary Locale title is required.
///
/// The record needs a `translations` relation, and the translation model a `locale` and a `title`.
macro_rules! translated_title {
    (
        record: $record:ident,
        translation: $translation:ident,
        secondary_title: $secondary_title:expr,
    ) => {
        impl $record {
            pub(super) const SECONDARY_TITLE: $crate::models::translated_title::SecondaryTitle = $secondary_title;

            pub(super) fn loaded_title_in(&self, locale: &str) -> Option<&str> {
                self.translations
                    .iter()
                    .find(|text| text.locale == locale)
                    .map(|text| text.title.as_str())
            }

            async fn translation_in(&self, locale: &str) -> laravel::Result<Option<$translation>> {
                self.translations()
                    .filter($translation::locale.eq(locale))
                    .first()
                    .await
            }

            pub(super) async fn save_title(&self, locale: &str, title: String) -> laravel::Result<()> {
                match self.translation_in(locale).await? {
                    Some(mut translation) => laravel::model::update!(translation { title: title }).await,
                    None => laravel::model::create!(self.translations() { locale: locale, title: title })
                        .await
                        .map(drop),
                }
            }

            /// Writes the submitted titles and deletes an explicitly cleared optional translation in the caller's transaction.
            async fn save_titles(
                &self,
                texts: &$crate::models::translated_text::Texts<'_, $crate::models::translated_title::TitleInput>,
            ) -> laravel::Result<()> {
                for (locale, text) in &texts.written {
                    self.save_title(locale, text.title.clone().unwrap_or_default()).await?;
                }
                if let Some(locale) = texts.removed
                    && let Some(translation) = self.translation_in(locale).await?
                {
                    translation.delete().await?;
                }

                Ok(())
            }

            /// On a multilingual installation, `secondary`: blank when the record has no title there.
            async fn title_form_values(
                record: Option<&Self>,
            ) -> laravel::Result<serde_json::Map<String, serde_json::Value>> {
                let config = laravel::config();
                let locales = config.section::<$crate::config::website_locales::WebsiteLocales>();
                let Some(locale) = locales.secondary() else {
                    return Ok(serde_json::Map::new());
                };
                let title = match record {
                    Some(record) if record.translations.is_loaded() => record.loaded_title_in(locale).map(str::to_owned),
                    Some(record) => record.translation_in(locale).await?.map(|text| text.title),
                    None => None,
                };

                Ok($crate::models::translated_title::secondary_title_value(title))
            }
        }
    };
}

pub(super) use translated_title;
