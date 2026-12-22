use laravel::db;
use laravel::model::{create, update};
use laravel::validation::{InvalidInput, Sometimes};
use serde_json::{Map, Value};

use super::{Widget, WidgetInput};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{self, AdminForm, AdminSection, FieldKind, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::date_fields::{parse_date, parse_optional};
use crate::models::media::claim_media;
use crate::models::{AdminUser, drop_blank};

impl AdminForm for Widget {
    type Input = WidgetInput;

    /// `code` is read-only on an existing record for anyone but `su`, as eraCms PHP `Widget::getFieldSpec()`.
    async fn fields(record: Option<&Self>, actor: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let spec = Self::field_spec();
        let stored = record.and_then(|widget| widget.image_media_id);
        let image = admin_form::media_upload(Self::SECTION, "image_media_id", &spec, stored).await?;
        let mut fields = spec.form_fields_with([("image_media_id", image)]);
        if record.is_some() && !actor.is_su() {
            for code in fields.iter_mut().filter(|field| field.key == "code") {
                code.kind = FieldKind::ReadOnly;
            }
        }

        Ok(fields)
    }

    async fn extra_values(widget: Option<&Widget>) -> laravel::Result<Map<String, Value>> {
        Widget::text_form_values(widget).await
    }

    async fn create_record(mut input: WidgetInput, _: &AdminUser) -> laravel::Result<Self> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let code = resolve_text(input.code, None);
        let date_start = resolve_optional(parse_optional(&input.date_start, parse_date)?, None);
        let date_end = resolve_optional(parse_optional(&input.date_end, parse_date)?, None);
        let icon = resolve_text(input.icon, None);
        let image = resolve_optional(input.image_media_id, None);
        let sort = resolve_optional(input.sort, None);

        db::transaction(async |_| {
            claim_media::<Self>(None, &[("image_media_id", image)]).await?;
            let widget = create!(Widget {
                code: code.clone(),
                date_start: date_start,
                date_end: date_end,
                icon: icon.clone(),
                image_media_id: image,
                is_one_time: input.is_one_time,
                is_active: input.is_active,
                sort: sort,
            })
            .await
            .map_err(reject_taken_code)?;
            widget.save_texts(&texts).await?;

            Ok(widget)
        })
        .await
    }

    /// Only `su` changes `code`; any other save keeps the stored one.
    async fn update_record(mut self, mut input: WidgetInput, actor: &AdminUser) -> laravel::Result<()> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let code = if actor.is_su() {
            resolve_text(input.code, self.code.clone())
        } else {
            self.code.clone()
        };
        let date_start = resolve_optional(parse_optional(&input.date_start, parse_date)?, self.date_start);
        let date_end = resolve_optional(parse_optional(&input.date_end, parse_date)?, self.date_end);
        let icon = resolve_text(input.icon, self.icon.clone());
        let image = resolve_optional(input.image_media_id, self.image_media_id);
        let sort = resolve_optional(input.sort, self.sort);

        db::transaction(async |_| {
            claim_media::<Self>(Some(self.id), &[("image_media_id", image)]).await?;
            update!(self {
                code: code.clone(),
                date_start: date_start,
                date_end: date_end,
                icon: icon.clone(),
                image_media_id: image,
                is_one_time: input.is_one_time,
                is_active: input.is_active,
                sort: sort,
            })
            .await
            .map_err(reject_taken_code)?;
            self.save_texts(&texts).await
        })
        .await
    }
}

fn resolve_text(input: Sometimes<Option<String>>, stored: Option<String>) -> Option<String> {
    match input {
        Sometimes::Missing => stored,
        Sometimes::Present(value) => drop_blank(value),
    }
}

fn reject_taken_code(error: laravel::Error) -> laravel::Error {
    if !db::is_unique_violation(&error) {
        return error;
    }

    InvalidInput::new().with("code", "list.codeTaken").into()
}
