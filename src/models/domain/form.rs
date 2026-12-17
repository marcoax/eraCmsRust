use serde_json::{Map, Value, json};

use laravel::db;
use laravel::model::{create, update};

use super::{Domain, DomainInput, DomainTextInput, DomainTranslation, VALUE};
use crate::admin_form::{AdminForm, FieldKind, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::translated_text::Texts;

impl AdminForm for Domain {
    type Input = DomainInput;

    async fn fields(_record: Option<&Self>, _: &crate::models::AdminUser) -> laravel::Result<Vec<FormField>> {
        Ok(vec![
            FormField::new("domain", "field.domain", FieldKind::Input).required(),
            FormField::new("title", "field.title", FieldKind::Input)
                .required()
                .per_locale(),
            FormField::text("value", "field.value", FieldKind::Input, &VALUE),
            FormField::integer("sort", "field.sort", &super::SORT).start_row(),
            FormField::new("is_active", "field.isActive", FieldKind::Checkbox)
                .width("col-span-12 md:col-span-2 justify-end")
                .stop_row(),
        ])
    }

    async fn extra_values(domain: Option<&Domain>) -> laravel::Result<Map<String, Value>> {
        let mut values = Map::new();
        if let Some(locale) = laravel::config().section::<WebsiteLocales>().secondary() {
            let title = match domain {
                Some(domain) => domain.translation_in(locale).await?.map(|text| text.title),
                None => None,
            };
            values.insert("secondary".into(), json!({ "title": title.unwrap_or_default() }));
        }

        Ok(values)
    }

    async fn create_record(mut input: DomainInput, _: &crate::models::AdminUser) -> laravel::Result<Self> {
        let config = laravel::config();
        let texts = input.take_texts(config.section::<WebsiteLocales>())?;

        let value = VALUE.require("value", input.value.take())?;
        db::transaction(async |_| {
            let domain = create!(Domain {
                domain: input.domain.clone(),
                value: value.clone(),
                sort: input.sort.unwrap_or_default(),
                is_active: input.is_active,
            })
            .await?;
            domain.save_titles(&texts).await?;

            Ok(domain)
        })
        .await
    }

    async fn update_record(mut self, mut input: DomainInput, _: &crate::models::AdminUser) -> laravel::Result<()> {
        let config = laravel::config();
        let texts = input.take_texts(config.section::<WebsiteLocales>())?;
        let sort = input.sort.unwrap_or(self.sort);

        let value = VALUE.require("value", input.value.take())?;
        db::transaction(async |_| {
            update!(self {
                domain: input.domain.clone(),
                value: value.clone(),
                sort: sort,
                is_active: input.is_active,
            })
            .await?;
            self.save_titles(&texts).await
        })
        .await
    }
}

impl Domain {
    async fn translation_in(&self, locale: &str) -> laravel::Result<Option<DomainTranslation>> {
        self.translations()
            .filter(DomainTranslation::locale.eq(locale))
            .first()
            .await
    }

    async fn save_titles(&self, texts: &Texts<'_, DomainTextInput>) -> laravel::Result<()> {
        for (locale, text) in &texts.written {
            let title = text.title.clone().unwrap_or_default();
            match self.translation_in(locale).await? {
                Some(mut translation) => update!(translation { title: title }).await?,
                None => {
                    create!(DomainTranslation {
                        domain_id: self.id,
                        locale: *locale,
                        title: title,
                    })
                    .await?;
                }
            }
        }
        if let Some(locale) = texts.removed
            && let Some(translation) = self.translation_in(locale).await?
        {
            translation.delete().await?;
        }

        Ok(())
    }
}
