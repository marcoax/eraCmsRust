use laravel::db;
use laravel::model::{Fill, create, update};
use laravel::time::civil::Date;
use laravel::validation::{InvalidInput, Sometimes};
use serde_json::{Map, Value};

use super::{Widget, WidgetInput, WidgetTextInput};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{self, AdminForm, AdminFormProcessor, AdminSection, FieldKind, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::date_fields::{parse_date, parse_optional};
use crate::models::translated_text::Texts;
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

    async fn create_record(input: WidgetInput, actor: &AdminUser) -> laravel::Result<Self> {
        Self::process_create(input, actor).await
    }

    async fn update_record(self, input: WidgetInput, actor: &AdminUser) -> laravel::Result<()> {
        self.process_update(input, actor).await
    }
}

#[derive(Fill)]
#[fills(Widget)]
pub struct WidgetValues {
    code: Option<String>,
    date_start: Option<Date>,
    date_end: Option<Date>,
    icon: Option<String>,
    image_media_id: Option<u64>,
    is_one_time: bool,
    is_active: bool,
    sort: Option<i32>,
    #[fill(skip)]
    texts: Texts<WidgetTextInput>,
}

impl AdminFormProcessor for Widget {
    type Prepared = WidgetValues;

    /// Only `su` changes the `code` of a saved widget; any other save keeps the stored one.
    async fn prepare(
        record: Option<&Self>,
        mut input: WidgetInput,
        actor: &AdminUser,
    ) -> laravel::Result<WidgetValues> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let stored_code = record.and_then(|widget| widget.code.clone());
        let code = if record.is_none() || actor.is_su() {
            resolve_text(input.code, stored_code)
        } else {
            stored_code
        };
        let stored_start = record.and_then(|widget| widget.date_start);
        let stored_end = record.and_then(|widget| widget.date_end);

        Ok(WidgetValues {
            code,
            date_start: resolve_optional(parse_optional(&input.date_start, parse_date)?, stored_start),
            date_end: resolve_optional(parse_optional(&input.date_end, parse_date)?, stored_end),
            icon: resolve_text(input.icon, record.and_then(|widget| widget.icon.clone())),
            image_media_id: resolve_optional(input.image_media_id, record.and_then(|widget| widget.image_media_id)),
            is_one_time: input.is_one_time,
            is_active: input.is_active,
            sort: resolve_optional(input.sort, record.and_then(|widget| widget.sort)),
            texts,
        })
    }

    fn media_claims(values: &WidgetValues) -> Vec<(&'static str, Option<u64>)> {
        vec![("image_media_id", values.image_media_id)]
    }

    async fn insert(values: &WidgetValues) -> laravel::Result<Self> {
        create!(Widget { ..values }).await.map_err(reject_taken_code)
    }

    async fn change(&mut self, values: &WidgetValues) -> laravel::Result<()> {
        update!(self { ..values }).await.map_err(reject_taken_code)
    }

    async fn write_dependents(&self, values: &WidgetValues) -> laravel::Result<()> {
        self.save_texts(&values.texts).await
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
