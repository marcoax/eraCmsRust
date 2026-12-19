//! The translated text block an Admin Section shares: the record's text in each Website Locale, with its title, slug,
//! the section's own text fields, and its SEO title, description and exclusion, read, validated and saved the same way.

use laravel::db;
use laravel::validation::InvalidInput;

use super::slug::slug_from_title;
use crate::config::website_locales::WebsiteLocales;

mod rich_text;

/// Declares a section's translated text: its translation model, the input of one locale's text, and how the record
/// reads, validates and writes them.
///
/// `reserved_slug` names the check for the slugs the section may not use, or is `None` for a section whose text has no
/// slug: its column stays empty.
///
/// The section's own input declares the Primary Locale text fields itself, with the rules `text_fields` gives them:
/// Laravel's Validate derive takes every field type of an input from the same place, so they cannot come from here.
macro_rules! translated_text {
    (
        record: $record:ident,
        translation: $translation:ident ($owner_key:ident, $owner:ident),
        text_input: $text_input:ident,
        reserved_slug: $reserved_slug:expr,
        rich_text: [$($rich:ident),+ $(,)?],
        text_fields: { $($(#[$rule:meta])* $field:ident,)+ },
        input: $input:ident,
    ) => {
        #[model(hooks)]
        pub struct $translation {
            pub id: u64,
            pub $owner_key: u64,
            pub locale: String,
            pub title: String,
            pub slug: Option<String>,
            $(pub $field: Option<String>,)+
            pub seo_title: Option<String>,
            pub seo_description: Option<String>,
            #[default]
            pub seo_no_index: bool,
            pub created_at: Timestamp,
            pub updated_at: Timestamp,

            #[belongs_to]
            pub $owner: BelongsTo<$record>,
        }

        /// Optional Secondary Locale input and the text used to write either Website Locale.
        #[laravel::input(fills = $translation)]
        #[derive(Debug, Default, Clone)]
        pub struct $text_input {
            #[fill(skip)]
            #[validate(
                Rule::required_with([
                    "slug",
                    $(stringify!($field).trim_start_matches("r#"),)+
                    "seo_title",
                    "seo_description",
                ]),
                max_length(255)
            )]
            pub title: Option<String>,
            #[fill(skip)]
            #[validate(regex(r"\A[a-z0-9-]+\z"), max_length(255))]
            pub slug: Option<String>,
            $(
                $(#[$rule])*
                pub $field: Option<String>,
            )+
            #[validate(max_length(255))]
            pub seo_title: Option<String>,
            #[validate(max_length(255))]
            pub seo_description: Option<String>,
            #[serde(default)]
            pub seo_no_index: bool,
        }

        impl $input {
            async fn take_validated_texts<'a>(
                &mut self,
                locales: &'a WebsiteLocales,
            ) -> laravel::Result<$crate::models::translated_text::Texts<'a, $text_input>> {
                self.validate().await?;
                let primary = $text_input {
                    title: Some(std::mem::take(&mut self.title)),
                    slug: self.slug.take(),
                    $($field: self.$field.take(),)+
                    seo_title: self.seo_title.take(),
                    seo_description: self.seo_description.take(),
                    seo_no_index: self.seo_no_index,
                };
                $crate::models::translated_text::texts(primary, self.secondary.take(), locales)
            }
        }

        impl $crate::models::translated_text::LocaleText for $text_input {
            fn is_blank(&self) -> bool {
                [&self.title, &self.slug, $(&self.$field,)+ &self.seo_title, &self.seo_description]
                    .into_iter()
                    .all(|field| $crate::models::translated_text::drop_blank(field.as_deref()).is_none())
            }

            fn excludes_from_search_engines(&self) -> bool {
                self.seo_no_index
            }
        }

        impl $record {
            pub async fn translation_in(&self, locale: &str) -> laravel::Result<Option<$translation>> {
                self.translations()
                    .filter($translation::locale.eq(locale))
                    .first()
                    .await
            }

            /// Writes the texts of `texts` and removes the one it leaves out, in the caller's transaction.
            async fn save_texts(
                &self,
                texts: &$crate::models::translated_text::Texts<'_, $text_input>,
            ) -> laravel::Result<()> {
                for (locale, text) in &texts.written {
                    let translation = self.translation_in(locale).await?;
                    $translation::save(self, locale, text.clone(), translation).await?;
                }
                if let Some(locale) = texts.removed
                    && let Some(translation) = self.translation_in(locale).await?
                {
                    translation.delete().await?;
                }

                Ok(())
            }

            /// The per-locale form values: the Primary Locale text (`translation` must be loaded) and, on a
            /// multilingual installation, `secondary`, blank when the record has none: the form always posts it back.
            async fn text_form_values(record: Option<&Self>) -> laravel::Result<Map<String, Value>> {
                let mut values = $translation::form_values(record.map(|record| &*record.translation));
                if record.is_none() {
                    values.insert("title".into(), json!(""));
                }

                if let Some(locale) = laravel::config().section::<WebsiteLocales>().secondary() {
                    let text = match record {
                        Some(record) => record.translation_in(locale).await?,
                        None => None,
                    };
                    values.insert("secondary".into(), Value::Object($translation::form_values(text.as_ref())));
                }

                Ok(values)
            }
        }

        impl $translation {
            async fn save(
                record: &$record,
                locale: &str,
                mut text: $text_input,
                translation: Option<Self>,
            ) -> laravel::Result<()> {
                let slug_field = $crate::models::translated_text::slug_field(locale);
                let title = text.title.take().unwrap_or_default();
                let own = translation.as_ref();
                let given = text.slug.take();
                let reserved_slug: Option<fn(&str) -> bool> = $reserved_slug;
                let slug = match reserved_slug {
                    Some(is_reserved) => Some(
                        $crate::models::translated_text::chosen_slug(
                            given,
                            &title,
                            slug_field,
                            own.and_then(|own| own.slug.as_deref()),
                            is_reserved,
                            |slug| async move {
                                $translation::query()
                                    .filter($translation::locale.eq(locale) & $translation::slug.eq(slug))
                                    .filter(own.map(|own| $translation::id.ne(own.id)))
                                    .exists()
                                    .await
                            },
                        )
                        .await?,
                    ),
                    None => None,
                };

                text.seo_title = $crate::models::translated_text::drop_blank(text.seo_title);
                text.seo_description = $crate::models::translated_text::drop_blank(text.seo_description);

                // Both model writes must run the rich text sanitization hooks.
                if let Some(mut translation) = translation {
                    update!(translation {
                        title: title,
                        slug: slug,
                        ..text
                    })
                    .await
                } else {
                    create!(record.translations() { locale: locale, title: title, slug: slug, ..text })
                        .await
                        .map(drop)
                }
                .map_err(|error| $crate::models::translated_text::reject_taken_slug(error, slug_field))
            }

            fn form_values(text: Option<&Self>) -> Map<String, Value> {
                Map::from_iter([
                    ("title".into(), json!(text.map(|text| &text.title))),
                    ("slug".into(), json!(text.and_then(|text| text.slug.as_ref()))),
                    $(
                        (
                            stringify!($field).trim_start_matches("r#").into(),
                            json!(text.and_then(|text| text.$field.as_ref())),
                        ),
                    )+
                    ("seo_title".into(), json!(text.and_then(|text| text.seo_title.as_ref()))),
                    ("seo_description".into(), json!(text.and_then(|text| text.seo_description.as_ref()))),
                    ("seo_no_index".into(), json!(text.is_some_and(|text| text.seo_no_index))),
                ])
            }
        }

        /// Rich text is sanitized here, on every create and update of a translation.
        ///
        /// Writes that skip hooks (`insert`, `upsert`, `update!` on a query) would save the HTML as it is.
        impl Hooks for $translation {
            async fn creating(text: &mut Draft<Self>) -> laravel::Result<()> {
                for column in [$(Self::$rich),+] {
                    if let Some(cleaned) = text.get(column).map($crate::models::translated_text::clean_html) {
                        text.set(column, cleaned);
                    }
                }

                Ok(())
            }

            async fn updating(&mut self, _changes: &Changes<Self>) -> laravel::Result<()> {
                $(self.$rich = $crate::models::translated_text::clean_html(&self.$rich);)+

                Ok(())
            }

            async fn deleting(&self) -> laravel::Result<()> {
                laravel::abort_if(self.locale == laravel::config().section::<WebsiteLocales>().primary, 409)
            }
        }
    };
}

pub(super) use translated_text;

/// One locale's text as the form submits it.
pub(crate) trait LocaleText {
    fn is_blank(&self) -> bool;
    fn excludes_from_search_engines(&self) -> bool;
}

/// The texts an input writes, each with its locale, and the Secondary Locale whose text it removes.
pub(crate) struct Texts<'a, T> {
    pub written: Vec<(&'a str, T)>,
    pub removed: Option<&'a str>,
}

/// The Secondary Locale panel rules: omitted keeps the translation, completely blank removes it,
/// and with content, the SEO exclusion alone included, it needs a title.
pub(crate) fn texts<T: LocaleText>(
    primary: T,
    secondary: Option<T>,
    locales: &WebsiteLocales,
) -> laravel::Result<Texts<'_, T>> {
    let mut texts = Texts {
        written: vec![(locales.primary.as_str(), primary)],
        removed: None,
    };
    match secondary {
        None => {}
        Some(text) if text.is_blank() => {
            if text.excludes_from_search_engines() {
                return Err(InvalidInput::new()
                    .with("secondary.seo_no_index", "seo.noIndexNeedsTitle")
                    .into());
            }
            texts.removed = locales.secondary();
        }
        Some(text) => {
            let locale = locales
                .secondary()
                .ok_or_else(|| InvalidInput::new().with("secondary", "No Secondary Locale is configured."))?;
            texts.written.push((locale, text));
        }
    }

    Ok(texts)
}

/// The form field a locale's slug error is reported on.
pub(crate) fn slug_field(locale: &str) -> &'static str {
    if locale == laravel::config().section::<WebsiteLocales>().primary {
        "slug"
    } else {
        "secondary.slug"
    }
}

/// The slug given, or one generated from the title when blank: free in its locale and never a reserved one.
///
/// A slug never follows a changed title, and a reserved slug saved before it was reserved stays.
pub(crate) async fn chosen_slug<F: Future<Output = laravel::Result<bool>> + Send>(
    given: Option<String>,
    title: &str,
    slug_field: &str,
    stored: Option<&str>,
    is_reserved: fn(&str) -> bool,
    is_taken: impl Fn(String) -> F + Sync,
) -> laravel::Result<String> {
    match drop_blank(given) {
        Some(slug) if is_reserved(&slug) && stored != Some(slug.as_str()) => Err(InvalidInput::new()
            .with(slug_field, "The slug is the address of another part of the website.")
            .into()),
        Some(slug) => Ok(slug),
        None => {
            slug_from_title(title, slug_field, 2, |slug| {
                let reserved = is_reserved(&slug);
                let taken = is_taken(slug);
                async move { Ok(reserved || taken.await?) }
            })
            .await
        }
    }
}

/// Sections whose slugs share no address with the rest of the website reserve none.
pub(crate) fn no_reserved_slug(_slug: &str) -> bool {
    false
}

/// Blank means absent: a text left empty or made only of spaces counts as not written.
pub(crate) fn drop_blank<T: AsRef<str>>(text: Option<T>) -> Option<T> {
    text.filter(|text| !text.as_ref().trim().is_empty())
}

pub(crate) fn reject_taken_slug(error: laravel::Error, slug_field: &str) -> laravel::Error {
    if !db::is_unique_violation(&error) {
        return error;
    }

    InvalidInput::new()
        .with(slug_field, "The slug has already been taken.")
        .into()
}

pub(crate) fn clean_html(html: &Option<String>) -> Option<String> {
    html.as_deref().map(rich_text::clean)
}
