use serde_json::{Map, Value, json};

use laravel::db;
use laravel::model::{create, update};

use super::{Metric, MetricInput, MetricTextInput, MetricTranslation, TITLE, UNIT, VALUE};
use crate::admin_fields::SORT;
use crate::admin_form::{AdminForm, FieldKind, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;
use crate::models::translated_text::Texts;

/// The width eraCms PHP `NumberObject` gives `value` on the page.
const VALUE_WIDTH: &str = "col-span-12 md:col-span-2";

/// eraCms PHP `Metric::getFieldSpec()`. It opens as a page until the modal of #59.
impl AdminForm for Metric {
    type Input = MetricInput;

    async fn fields(_: Option<&Self>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(vec![
            FormField::text("title", "field.title", FieldKind::Input, &TITLE).per_locale(),
            FormField::integer("value", "field.value", &VALUE).width(VALUE_WIDTH),
            FormField::text("unit", "field.unit", FieldKind::Input, &UNIT),
            FormField::integer("sort", "field.sort", &SORT),
            FormField::new("is_active", "field.isActive", FieldKind::Checkbox),
        ])
    }

    async fn extra_values(metric: Option<&Metric>) -> laravel::Result<Map<String, Value>> {
        let mut values = Map::new();
        if let Some(locale) = laravel::config().section::<WebsiteLocales>().secondary() {
            let title = match metric {
                Some(metric) => metric.translation_in(locale).await?.map(|text| text.title),
                None => None,
            };
            values.insert("secondary".into(), json!({ "title": title.unwrap_or_default() }));
        }

        Ok(values)
    }

    async fn create_record(mut input: MetricInput, _: &AdminUser) -> laravel::Result<Self> {
        let config = laravel::config();
        let texts = input.take_texts(config.section::<WebsiteLocales>())?;
        let value = input.take_value()?;

        db::transaction(async |_| {
            let metric = create!(Metric { value: value, ..input }).await?;
            metric.save_titles(&texts).await?;

            Ok(metric)
        })
        .await
    }

    async fn update_record(mut self, mut input: MetricInput, _: &AdminUser) -> laravel::Result<()> {
        let config = laravel::config();
        let texts = input.take_texts(config.section::<WebsiteLocales>())?;
        let value = input.take_value()?;

        db::transaction(async |_| {
            update!(self { value: value, ..input }).await?;
            self.save_titles(&texts).await
        })
        .await
    }
}

impl Metric {
    pub(super) async fn translation_in(&self, locale: &str) -> laravel::Result<Option<MetricTranslation>> {
        self.translations()
            .filter(MetricTranslation::locale.eq(locale))
            .first()
            .await
    }

    pub(super) async fn save_title(&self, locale: &str, title: String) -> laravel::Result<()> {
        match self.translation_in(locale).await? {
            Some(mut translation) => update!(translation { title: title }).await,
            None => create!(MetricTranslation {
                metric_id: self.id,
                locale: locale,
                title: title,
            })
            .await
            .map(drop),
        }
    }

    async fn save_titles(&self, texts: &Texts<'_, MetricTextInput>) -> laravel::Result<()> {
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
}
