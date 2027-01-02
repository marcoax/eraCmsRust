//! The translated text block an Admin Section shares: the record's text in each Website Locale, with its title, slug,
//! the section's own text fields, and its SEO title, description and exclusion, read, validated and saved the same way.

use laravel::db;
use laravel::validation::{InvalidInput, Sometimes};
use std::collections::BTreeMap;

use super::slug::slug_from_title;
use crate::config::website_locales::WebsiteLocales;

mod rich_text;

pub(crate) const TITLE: crate::admin_fields::RequiredTextField = crate::admin_fields::RequiredTextField {
    max_length: Some(255),
    required_message: "list.titleRequired",
    unique: None,
};

/// The translation of a record: its model, its link to the record and its hooks. `translated_fields!` includes it and adds
/// what a form saves.
macro_rules! translation_model {
    (
        record: $record:ident,
        translation: $translation:ident ($owner_key:ident, $owner:ident),
        text_fields: { $($field:ident,)* },
        $(slug_and_seo: $slug:ident $(, parent: $parent:ident)?,)?
        $(rich_text: [$($rich:ident),+ $(,)?],)?
    ) => {
        #[model(hooks)]
        pub struct $translation {
            pub id: u64,
            pub $owner_key: u64,
            $($(pub $parent: Option<u64>,)?)?
            pub locale: String,
            pub title: String,
            $(pub $field: Option<String>,)*
            $(
                pub $slug: Option<String>,
                pub seo_title: Option<String>,
                pub seo_description: Option<String>,
                #[default]
                pub seo_no_index: bool,
            )?
            pub created_at: Timestamp,
            pub updated_at: Timestamp,
            #[belongs_to]
            pub $owner: BelongsTo<$record>,
        }

        impl $crate::models::Translation for $translation {
            fn locale_column() -> laravel::model::Column<Self, String> { Self::locale }
            fn title_column() -> laravel::model::Column<Self, String> { Self::title }
            fn title(&self) -> &str { &self.title }
        }

        impl $crate::models::HasTranslations for $record {
            type Translation = $translation;

            fn available_in(locale: &str) -> laravel::db::Condition {
                use laravel::model::Relation;
                use $crate::models::Translation;
                Self::translations.exists_where($translation::locale.eq(locale) & $translation::available_title())
            }

            fn translation_link(locale: &str) -> laravel::db::Condition {
                $translation::$owner_key.eq(Self::id) & $translation::locale.eq(locale)
            }

            fn load_primary_translation(query: laravel::db::Builder<Self>) -> laravel::db::Builder<Self> {
                query.with(Self::translation)
            }

            fn key_column() -> laravel::model::Column<Self, u64> {
                Self::id
            }

            fn primary_title(&self) -> &str {
                let text: Option<&$translation> = (&*self.translation).into();
                text.map_or("", |text| &text.title)
            }
        }

        /// Rich text is sanitized here, on every create and update of a translation.
        /// The copy of the record's parent stays current on every write of a translation model whose slug declares a `parent`.
        ///
        /// Writes that skip hooks (`insert`, `upsert`, `update!` on a query) would save the HTML as it is.
        impl laravel::model::Hooks for $translation {
            async fn creating(text: &mut laravel::model::Draft<Self>) -> laravel::Result<()> {
                let _ = &text;
                $(
                    for column in [$(Self::$rich),+] {
                        if let Some(cleaned) = text.get(column).map($crate::models::translated_text::clean_html) {
                            text.set(column, cleaned);
                        }
                    }
                )?
                $($(
                    let owner_id = text.get(Self::$owner_key).copied().unwrap_or_default();
                    let parent_id = $record::find_or_fail(owner_id).await?.$parent;
                    text.set(Self::$parent, parent_id);
                )?)?

                Ok(())
            }

            async fn updating(&mut self, _changes: &laravel::model::Changes<Self>) -> laravel::Result<()> {
                $(
                    $(
                        self.$rich = $crate::models::translated_text::clean_html(&self.$rich);
                    )+
                )?
                $($(
                    self.$parent = $record::find_or_fail(self.$owner_key).await?.$parent;
                )?)?

                Ok(())
            }

            async fn deleting(&self) -> laravel::Result<()> {
                laravel::abort_if(self.locale == laravel::config().section::<WebsiteLocales>().primary, 409)
            }
        }
    };
}
pub(super) use translation_model;

/// The same identifiers bind the translation columns, locale input and form values.
/// The slug and SEO group is present only on translation tables with those columns, `rich_text` only on those with
/// texts to sanitize: each is declared without the other.
///
/// `generated_when_blank` names the text fields a save fills when it would leave them blank, each with an
/// `async fn(&Record, locale: &str, slug: &str) -> laravel::Result<Option<String>>`, called with the slug being saved. A
/// field with a value is never generated again; `None` leaves it blank until the next save.
///
/// Each text field declares its `label`, the name `lang/it.json` translates: without one the messages would name it by
/// its whole path, `secondary.<locale>.<field>`, different in every Website Locale.
///
/// The section's own input declares the Primary Locale text fields itself, as `Sometimes` like the Secondary Locale's, with the rules `text_fields` gives them:
/// Laravel's Validate derive takes every field type of an input from the same place, so they cannot come from here.
macro_rules! translated_fields {
    (
        record: $record:ident,
        translation: $translation:ident ($owner_key:ident, $owner:ident),
        $(localized: $localized:ident,)?
        text_input: $text_input:ident,
        input: $input:ident,
        text_fields: { $($(#[$rule:meta])* $field:ident,)* },
        $(
            slug_and_seo: $slug:ident($reserved_slug:expr $(, parent: $parent:ident)?),
            $(generated_when_blank: { $($generated:ident: $generate:expr),+ $(,)? },)?
        )?
        $(rich_text: [$($rich:ident),+ $(,)?],)?
    ) => {
        $crate::models::translated_text::translation_model! {
            record: $record,
            translation: $translation($owner_key, $owner),
            text_fields: { $($field,)* },
            $(slug_and_seo: $slug $(, parent: $parent)?,)?
            $(rich_text: [$($rich),+],)?
        }

        $(
            impl $crate::models::HasLocalizedTranslation for $record {
                fn load_locale(query: laravel::db::Builder<Self>, locale: &str) -> laravel::db::Builder<Self> {
                    query.with_where(Self::$localized, $translation::locale.eq(locale))
                }
            }
        )?

        #[laravel::input(fills = $translation)]
        #[derive(Debug, Default, Clone)]
        pub struct $text_input {
            #[fill(skip)]
            #[validate(
                Rule::required_with(<[&'static str]>::iter(&[
                    $($crate::models::translated_text::attribute_key(stringify!($field)),)*
                    $(stringify!($slug), "seo_title", "seo_description",)?
                ]).copied()),
                max_length(255),
                label = "title"
            )]
            pub title: laravel::validation::Sometimes<Option<String>>,
            $(
                $(#[$rule])*
                pub $field: laravel::validation::Sometimes<Option<String>>,
            )*
            $(
            #[validate(regex(r"\A[a-z0-9-]+\z"), max_length(255), label = "slug")]
            pub $slug: laravel::validation::Sometimes<Option<String>>,
            #[validate(max_length(255), label = "seo title")]
            pub seo_title: laravel::validation::Sometimes<Option<String>>,
            #[validate(max_length(255), label = "seo description")]
            pub seo_description: laravel::validation::Sometimes<Option<String>>,
            #[validate(label = "seo no index")]
            pub seo_no_index: laravel::validation::Sometimes<bool>,
            )?
        }

        impl $input {
            async fn validated_texts(&self, locales: &WebsiteLocales)
                -> laravel::Result<$crate::models::translated_text::Texts<$text_input>> {
                self.validate().await?;
                use laravel::validation::Sometimes::Present;
                let primary = $text_input {
                    title: Present(self.title.clone().into()),
                    $($field: self.$field.clone(),)*
                    $(
                        $slug: self.$slug.clone(),
                        seo_title: self.seo_title.clone(),
                        seo_description: self.seo_description.clone(),
                        seo_no_index: self.seo_no_index,
                    )?
                };
                $crate::models::translated_text::texts(primary, self.secondary.clone(), locales)
            }
        }

        impl $crate::admin_form::TranslatedRecord for $record {
            type TextInput = $input;
            type Texts = $crate::models::translated_text::Texts<$text_input>;

            async fn read_texts(input: &$input) -> laravel::Result<Self::Texts> {
                let config = laravel::config();
                input.validated_texts(config.section::<WebsiteLocales>()).await
            }

            async fn write_texts(&self, texts: &Self::Texts) -> laravel::Result<()> {
                self.save_texts(texts).await
            }
        }

        impl $crate::models::translated_text::LocaleText for $text_input {
            fn is_blank(&self) -> bool {
                [&self.title, $(&self.$field,)* $(&self.$slug, &self.seo_title, &self.seo_description,)?]
                    .into_iter()
                    .all(|field| $crate::models::translated_text::drop_blank(field.present().and_then(Option::as_deref)).is_none())
            }

            $(fn excludes_from_search_engines(&self) -> bool {
                let Self { $slug: _, seo_no_index, .. } = self;
                matches!(seo_no_index, laravel::validation::Sometimes::Present(true))
            })?
        }

        impl $record {
            pub const TRANSLATED_ATTRIBUTES: &'static [&'static str] = &[
                "title", $($crate::models::translated_text::attribute_key(stringify!($field)),)*
                $(stringify!($slug), "seo_title", "seo_description", "seo_no_index",)?
            ];

            pub async fn translation_in(&self, locale: &str) -> laravel::Result<Option<$translation>> {
                self.translations().filter($translation::locale.eq(locale)).first().await
            }

            /// Runs in the caller's transaction, so the record and its texts are saved together or not at all.
            async fn save_texts(&self, texts: &$crate::models::translated_text::Texts<$text_input>) -> laravel::Result<()> {
                use $crate::models::translated_text::{LocaleText, is_primary};
                for (locale, text) in &texts.written {
                    let translation = self.translation_in(locale).await?;
                    // An omitted title stands for the stored one, so the panel still has a title and is not blank.
                    let keeps_title = text.title.is_missing() && translation.is_some();
                    if !is_primary(locale) && !keeps_title && text.is_blank() {
                        if text.excludes_from_search_engines() {
                            return Err($crate::models::translated_text::missing_seo_title(locale));
                        }
                        if let Some(translation) = translation {
                            translation.delete().await?;
                        }
                        continue;
                    }
                    $translation::save(self, locale, text.clone(), translation).await?;
                }
                Ok(())
            }

            async fn text_form_values(record: Option<&Self>) -> laravel::Result<serde_json::Map<String, serde_json::Value>> {
                let primary: Option<&$translation> = record.and_then(|record| (&*record.translation).into());
                let mut values = $translation::form_values(primary);
                if primary.is_none() {
                    values.insert("title".into(), serde_json::json!(""));
                }
                let mut panels = serde_json::Map::new();
                for locale in laravel::config().section::<WebsiteLocales>().secondary() {
                    let text = match record {
                        Some(record) if record.translations.is_loaded() => {
                            record.translations.iter().find(|text| text.locale == locale).cloned()
                        }
                        Some(record) => record.translation_in(locale).await?,
                        None => None,
                    };
                    panels.insert(locale.into(), serde_json::Value::Object($translation::form_values(text.as_ref())));
                }
                if !panels.is_empty() {
                    values.insert("secondary".into(), serde_json::Value::Object(panels));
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
                use $crate::models::translated_text::{TITLE, title_field};
                use laravel::validation::Sometimes;
                let own = translation.as_ref();
                let title = match std::mem::take(&mut text.title) {
                    Sometimes::Missing => own.map(|row| row.title.clone()),
                    Sometimes::Present(title) => title,
                };
                let title = TITLE.require(&title_field(locale), title)?;
                $(
                    #[allow(unused_mut, unused_assignments)]
                    let mut parent_id: Option<u64> = None;
                    $( parent_id = record.$parent; )?
                    let slug_field = $crate::models::translated_text::slug_field(locale);
                    if own.is_none() || !text.$slug.is_missing() {
                        let given = $crate::models::translated_text::value_or_none(std::mem::take(&mut text.$slug));
                        let reserved_slug: Option<fn(Option<u64>, &str) -> bool> = $reserved_slug;
                        let $slug = match reserved_slug {
                            Some(is_reserved) => Some(
                                $crate::models::translated_text::chosen_slug(
                                    given,
                                    &title,
                                    &slug_field,
                                    own.and_then(|own| own.$slug.as_deref()),
                                    |slug| is_reserved(parent_id, slug),
                                    |slug| async move {
                                        $translation::query()
                                            .filter($translation::locale.eq(locale) & $translation::$slug.eq(slug))
                                            $(.filter(match parent_id {
                                                Some(id) => $translation::$parent.eq(id),
                                                None => $translation::$parent.is_null(),
                                            }))?
                                            .filter(own.map(|own| $translation::id.ne(own.id)))
                                            .exists()
                                            .await
                                    },
                                )
                                .await?,
                            ),
                            None => None,
                        };

                        text.$slug = Sometimes::Present($slug);
                    }
                    $($(
                        let kept = $crate::models::translated_text::saved_value(
                            &text.$generated,
                            own.and_then(|own| own.$generated.as_deref()),
                        );
                        let slug = $crate::models::translated_text::saved_value(
                            &text.$slug,
                            own.and_then(|own| own.$slug.as_deref()),
                        );
                        if kept.is_none() && let Some(slug) = slug {
                            text.$generated = Sometimes::Present($generate(record, locale, slug).await?);
                        }
                    )+)?
                    for seo in [&mut text.seo_title, &mut text.seo_description] {
                        if let Sometimes::Present(value) = seo {
                            *value = $crate::models::translated_text::drop_blank(value.take());
                        }
                    }
                )?
                let result = if let Some(mut translation) = translation {
                    laravel::model::update!(translation { title: title, ..text }).await
                } else {
                    laravel::model::create!(record.translations() {
                        locale: locale, title: title, ..text
                    }).await.map(drop)
                };
                $(
                    let _ = stringify!($slug);
                    let result = result.map_err(|error| $crate::models::translated_text::reject_taken_slug(error, &slug_field));
                )?
                result
            }

            fn form_values(text: Option<&Self>) -> serde_json::Map<String, serde_json::Value> {
                serde_json::Map::from_iter([
                    ("title".into(), serde_json::json!(text.map(|text| &text.title))),
                    $(
                        ($crate::models::translated_text::attribute_key(stringify!($field)).into(), serde_json::json!(text.and_then(|text| text.$field.as_ref()))),
                    )*
                    $(
                    (stringify!($slug).into(), serde_json::json!(text.and_then(|text| text.$slug.as_ref()))),
                    ("seo_title".into(), serde_json::json!(text.and_then(|text| text.seo_title.as_ref()))),
                    ("seo_description".into(), serde_json::json!(text.and_then(|text| text.seo_description.as_ref()))),
                    ("seo_no_index".into(), serde_json::json!(text.is_some_and(|text| text.seo_no_index))),
                    )?
                ])
            }
        }
    };
}
pub(super) use translated_fields;

/// The attribute name of a field identifier: `r#abstract` is the `abstract` attribute.
pub const fn attribute_key(identifier: &'static str) -> &'static str {
    match identifier.as_bytes() {
        [b'r', b'#', ..] => identifier.split_at(2).1,
        _ => identifier,
    }
}

/// A text field the request sends, for inputs built outside a request.
pub fn sent(text: &str) -> Sometimes<Option<String>> {
    Sometimes::Present(Some(text.into()))
}

/// The value a field sends; one the request leaves out holds none.
pub(crate) fn value_or_none<T>(field: Sometimes<Option<T>>) -> Option<T> {
    match field {
        Sometimes::Missing => None,
        Sometimes::Present(value) => value,
    }
}

/// The value a save leaves in a field: the one sent, or the stored one when the request leaves it out. Blank is none.
pub(crate) fn saved_value<'a>(sent: &'a Sometimes<Option<String>>, stored: Option<&'a str>) -> Option<&'a str> {
    drop_blank(match sent {
        Sometimes::Missing => stored,
        Sometimes::Present(value) => value.as_deref(),
    })
}

/// One locale's text as the form submits it.
pub(crate) trait LocaleText {
    /// Every field the text sends is empty: a field it leaves out does not count.
    fn is_blank(&self) -> bool;
    fn excludes_from_search_engines(&self) -> bool {
        false
    }
}

/// The texts an input writes, each with its locale.
pub struct Texts<T> {
    pub written: Vec<(String, T)>,
}

/// The Primary Locale text and, for each panel the input carries, that Secondary Locale one.
///
/// `save_texts` applies the rules to each Secondary Locale panel: an omitted panel or field keeps what is stored, a panel
/// whose sent fields are all empty, its title among them, removes the translation, and the SEO exclusion alone needs
/// a title.
pub(crate) fn texts<T: LocaleText>(
    primary: T,
    secondary: Option<BTreeMap<String, T>>,
    locales: &WebsiteLocales,
) -> laravel::Result<Texts<T>> {
    let mut written = vec![(locales.primary.clone(), primary)];
    for (locale, text) in secondary.into_iter().flatten() {
        if locales.secondary().any(|known| known == locale) {
            written.push((locale, text));
        } else if !text.is_blank() || text.excludes_from_search_engines() {
            return Err(InvalidInput::new().with("secondary", "form.noSecondaryLocale").into());
        }
    }
    Ok(Texts { written })
}

pub(crate) fn missing_seo_title(locale: &str) -> laravel::Error {
    InvalidInput::new()
        .with(format!("secondary.{locale}.seo_no_index"), "seo.noIndexNeedsTitle")
        .into()
}

pub(crate) fn is_primary(locale: &str) -> bool {
    locale == laravel::config().section::<WebsiteLocales>().primary
}

/// The form field a locale's title error is reported on.
pub(crate) fn title_field(locale: &str) -> String {
    if is_primary(locale) {
        "title".into()
    } else {
        format!("secondary.{locale}.title")
    }
}

/// The form field a locale's slug error is reported on.
pub(crate) fn slug_field(locale: &str) -> String {
    if is_primary(locale) {
        "slug".into()
    } else {
        format!("secondary.{locale}.slug")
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
    is_reserved: impl Fn(&str) -> bool + Sync,
    is_taken: impl Fn(String) -> F + Sync,
) -> laravel::Result<String> {
    match drop_blank(given) {
        Some(slug) if is_reserved(&slug) && stored != Some(slug.as_str()) => {
            Err(InvalidInput::new().with(slug_field, "form.slugReserved").into())
        }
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
pub(crate) fn no_reserved_slug(_parent_id: Option<u64>, _slug: &str) -> bool {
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

    InvalidInput::new().with(slug_field, "form.slugTaken").into()
}

pub(crate) fn clean_html(html: &Option<String>) -> Option<String> {
    html.as_deref().map(rich_text::clean)
}
