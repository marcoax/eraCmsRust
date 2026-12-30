use laravel::db;
use laravel::model::update;
use laravel::validation::{InvalidInput, Sometimes};
use serde_json::{Value, json};

use super::{Media, MediaInput, check_image_category, image_categories};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{FieldKind, FormField, RelationOption};
use crate::config::website_locales::WebsiteLocales;
use crate::languages::{Language, find_language};
use crate::models::drop_blank;

impl Media {
    /// The fields of the edit form. A hidden category and a locale no longer offered stay selectable while in use.
    pub async fn form_fields(&self) -> laravel::Result<Vec<FormField>> {
        let categories = image_categories()
            .await?
            .into_iter()
            .filter(|(id, _, active)| *active || self.media_category_id == Some(*id))
            .map(|(value, label, _)| RelationOption { value, label })
            .collect();
        let config = laravel::config();
        let mut locales = config.section::<WebsiteLocales>().locales.clone();
        if let Some(lang) = self.lang.as_ref().filter(|lang| !locales.contains(lang)) {
            locales.push(lang.clone());
        }
        let locales = locales
            .into_iter()
            .map(|locale| RelationOption {
                label: find_language(&locale).map_or_else(|| locale.clone(), Language::title),
                value: locale,
            })
            .collect();

        Ok(Self::field_spec().form_fields_with([
            ("media_category_id", FieldKind::Select { options: categories }),
            ("lang", FieldKind::TextSelect { options: locales }),
        ]))
    }

    /// The values the edit form starts from; `translation` must be loaded.
    pub async fn form_values(&self) -> laravel::Result<Value> {
        let mut values = Self::text_form_values(Some(self)).await?;
        values.extend([
            ("file_name".into(), json!(self.name())),
            ("media_category_id".into(), json!(self.media_category_id)),
            ("lang".into(), json!(self.lang)),
            ("sort".into(), json!(self.sort)),
            ("is_active".into(), json!(self.is_active)),
        ]);

        Ok(Value::Object(values))
    }

    /// Saves the metadata with its texts, or nothing at all.
    pub async fn update_metadata(mut self, input: MediaInput) -> laravel::Result<()> {
        let config = laravel::config();
        let locales = config.section::<WebsiteLocales>();
        let texts = input.validated_texts(locales).await?;

        let category = resolve_optional(input.media_category_id, self.media_category_id);
        if let Some(category) = category.filter(|_| category != self.media_category_id) {
            check_image_category("media_category_id", category).await?;
        }
        let lang = drop_blank(resolve_optional(input.lang, self.lang.clone()));
        if lang != self.lang && lang.as_ref().is_some_and(|lang| !locales.locales.contains(lang)) {
            return Err(InvalidInput::new().with("lang", "form.invalidLocale").into());
        }
        let sort = resolve_optional(input.sort, self.sort);
        let is_active = match input.is_active {
            Sometimes::Present(is_active) => is_active,
            Sometimes::Missing => self.is_active,
        };

        db::transaction(async |_| {
            update!(self {
                media_category_id: category,
                lang: lang.clone(),
                sort: sort,
                is_active: is_active,
            })
            .await?;
            self.save_texts(&texts).await
        })
        .await
    }
}
