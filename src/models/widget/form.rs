use serde_json::{Map, Value, json};

use super::{Widget, WidgetInput};
use crate::admin_fields::SORT;
use crate::admin_form::{AdminForm, FieldKind, FormField};
use crate::models::AdminUser;

/// eraCms PHP `Widget::getFieldSpec()`. The image upload waits for #158; the list still draws the stored media.
impl AdminForm for Widget {
    type Input = WidgetInput;

    async fn fields(record: Option<&Self>, actor: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let code_kind = if record.is_some() && !actor.is_su() {
            FieldKind::ReadOnly
        } else {
            FieldKind::Input
        };

        Ok(vec![
            FormField::new("code", "field.code", code_kind).width("col-span-12 md:col-span-4"),
            FormField::new("date_start", "field.dateStart", FieldKind::Date).start_row(),
            FormField::new("date_end", "field.dateEnd", FieldKind::Date).stop_row(),
            FormField::new("title", "field.title", FieldKind::Input)
                .required()
                .per_locale(),
            FormField::new("subtitle", "field.subtitle", FieldKind::Input).per_locale(),
            FormField::new("btn_title", "field.btnTitle", FieldKind::Input).per_locale(),
            FormField::new("description", "field.description", FieldKind::RichText).per_locale(),
            FormField::new("icon", "field.icon", FieldKind::Input),
            FormField::new("link", "field.link", FieldKind::Input)
                .extra_msg("form.linkOrArticleHelp")
                .per_locale(),
            FormField::new("is_one_time", "field.isOneTime", FieldKind::Checkbox),
            FormField::new("is_active", "field.isActive", FieldKind::Checkbox),
            FormField::integer("sort", "field.sort", &SORT),
        ])
    }

    /// The per-locale values come from the translated text block; a new Widget starts active, as PHP.
    async fn extra_values(widget: Option<&Widget>) -> laravel::Result<Map<String, Value>> {
        let mut values = Widget::text_form_values(widget).await?;
        if widget.is_none() {
            values.insert("is_active".into(), json!(true));
        }

        Ok(values)
    }

    async fn create_record(input: WidgetInput, actor: &AdminUser) -> laravel::Result<Self> {
        Widget::save_form(None, input, actor).await
    }

    async fn update_record(self, input: WidgetInput, actor: &AdminUser) -> laravel::Result<()> {
        Widget::save_form(Some(self.id), input, actor).await.map(drop)
    }
}
