use super::{
    date_fields::{FormDate, date_text, parse_date, parse_optional},
    translated_text::{TITLE, drop_blank, translated_fields},
};
use crate::admin_fields::{SORT, resolve_optional, serialize_optional};
use crate::admin_form::AdminSection;
use crate::config::website_locales::WebsiteLocales;
use laravel::db;
use laravel::http::Request;
use laravel::model::{BelongsTo, Changes, Draft, Faker, HasMany, HasOne, IntoCreate, create, factory, model, update};
use laravel::time::{Timestamp, civil::Date};
use laravel::validation::{DatabaseRules, InvalidInput, Rule, Rules, Sometimes, Validate, ValidatesRequest};
use serde::Serialize;

mod builder;
mod form;
mod list;

#[model]
pub struct Widget {
    pub id: u64,
    pub code: Option<String>,
    pub image_media_id: Option<u64>,
    pub icon: Option<String>,
    #[default]
    pub is_active: bool,
    #[default]
    pub is_one_time: bool,
    pub date_start: Option<Date>,
    pub date_end: Option<Date>,
    pub sort: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<WidgetTranslation>,
    #[has_one(filter = WidgetTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<WidgetTranslation>,
}

translated_fields! {
    record: Widget,
    translation: WidgetTranslation(widget_id, widget),
    text_input: WidgetTextInput,
    input: WidgetInput,
    text_fields: {
        #[validate(max_length(255))]
        subtitle,
        #[validate(max_length(255))]
        btn_title,
        description,
        #[validate(max_length(255))]
        link,
    },
    slug_and_seo: slug(None),
    rich_text: [description],
}

#[laravel::input]
#[derive(Default, Serialize)]
pub struct WidgetInput {
    #[serde(serialize_with = "serialize_optional")]
    #[validate(max_length(255))]
    pub code: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(FormDate)]
    pub date_start: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(FormDate)]
    pub date_end: Sometimes<Option<String>>,
    #[validate(required.message("list.titleRequired"), max_length(255))]
    pub title: String,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(max_length(255))]
    pub subtitle: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(max_length(255))]
    pub btn_title: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub description: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(max_length(255))]
    pub icon: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(max_length(255))]
    pub link: Sometimes<Option<String>>,
    pub is_one_time: bool,
    pub is_active: bool,
    #[serde(serialize_with = "serialize_optional")]
    pub sort: Sometimes<Option<i32>>,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(regex(r"\A[a-z0-9-]+\z"), max_length(255))]
    pub slug: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(max_length(255))]
    pub seo_title: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    #[validate(max_length(255))]
    pub seo_description: Sometimes<Option<String>>,
    #[serde(skip_serializing)]
    pub seo_no_index: Sometimes<bool>,
    /// Shown by the form through `extra_values`, never from the record alone.
    #[serde(skip_serializing)]
    pub secondary: Option<WidgetTextInput>,
}

impl From<&Widget> for WidgetInput {
    /// The translated text comes from `extra_values`; the record's own fields are shown here.
    fn from(widget: &Widget) -> Self {
        Self {
            code: Sometimes::Present(widget.code.clone()),
            date_start: Sometimes::Present(date_text(widget.date_start)),
            date_end: Sometimes::Present(date_text(widget.date_end)),
            icon: Sometimes::Present(widget.icon.clone()),
            is_one_time: widget.is_one_time,
            is_active: widget.is_active,
            sort: Sometimes::Present(widget.sort),
            ..Self::default()
        }
    }
}

impl ValidatesRequest for WidgetInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let current_id = request.route("widget").and_then(|id| id.parse::<u64>().ok());

        Ok(Widget::field_spec()
            .rules(rules, current_id)
            .field(
                "code",
                [Rule::from(
                    Rule::unique(Widget::code).ignore(current_id).message("list.codeTaken"),
                )],
            )
            .field("sort", SORT.rules()))
    }
}

impl Widget {
    /// Creates or updates a Widget and its translated text together. `code` changes on an existing record only for
    /// `su`; any other save keeps the stored one.
    pub async fn save_form(
        id: Option<u64>,
        mut input: WidgetInput,
        actor: &crate::models::AdminUser,
    ) -> laravel::Result<Widget> {
        let config = laravel::config();
        let texts = input.take_validated_texts(config.section::<WebsiteLocales>()).await?;
        let code = input.code;
        let date_start = parse_optional(&input.date_start, parse_date)?;
        let date_end = parse_optional(&input.date_end, parse_date)?;
        let icon = input.icon;
        let is_one_time = input.is_one_time;
        let is_active = input.is_active;
        let sort = input.sort;

        db::transaction(async |_| {
            let widget = match id {
                Some(id) => {
                    let mut record = Widget::find_or_fail(id).await?;
                    let code = if actor.is_su() {
                        resolve_text(code, record.code.clone())
                    } else {
                        record.code.clone()
                    };
                    let date_start = resolve_optional(date_start, record.date_start);
                    let date_end = resolve_optional(date_end, record.date_end);
                    let icon = resolve_text(icon, record.icon.clone());
                    let sort = resolve_sort(sort, record.sort).await?;
                    update!(record {
                        code: code,
                        date_start: date_start,
                        date_end: date_end,
                        icon: icon,
                        is_one_time: is_one_time,
                        is_active: is_active,
                        sort: sort
                    })
                    .await
                    .map_err(reject_taken_code)?;
                    record
                }
                None => {
                    let code = resolve_text(code, None);
                    let date_start = resolve_optional(date_start, None);
                    let date_end = resolve_optional(date_end, None);
                    let icon = resolve_text(icon, None);
                    let sort = resolve_sort(sort, None).await?;
                    create!(Widget {
                        code: code,
                        date_start: date_start,
                        date_end: date_end,
                        icon: icon,
                        is_one_time: is_one_time,
                        is_active: is_active,
                        sort: sort
                    })
                    .await
                    .map_err(reject_taken_code)?
                }
            };
            widget.save_texts(&texts).await?;

            Ok(widget)
        })
        .await
    }
}

fn resolve_text(input: Sometimes<Option<String>>, current: Option<String>) -> Option<String> {
    match input {
        Sometimes::Missing => current,
        Sometimes::Present(value) => drop_blank(value),
    }
}

async fn resolve_sort(input: Sometimes<Option<i32>>, current: Option<i32>) -> laravel::Result<Option<i32>> {
    let value = match input {
        Sometimes::Missing => current,
        Sometimes::Present(value) => value,
    };
    SORT.validate("sort", value).await?;

    Ok(value)
}

fn reject_taken_code(error: laravel::Error) -> laravel::Error {
    if !db::is_unique_violation(&error) {
        return error;
    }

    InvalidInput::new().with("code", "list.codeTaken").into()
}

#[factory(Widget)]
pub struct WidgetFactory;

impl WidgetFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Widget> {
        create!(Widget {
            code: Some(fake.unique().word()),
            is_active: fake.boolean(50),
            sort: Some(fake.number(0..=9)),
            translation: WidgetTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
                subtitle: Some(fake.sentence()),
                description: Some(fake.paragraph()),
            },
        })
    }
}
