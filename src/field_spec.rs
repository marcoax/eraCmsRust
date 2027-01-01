use std::collections::HashMap;

use crate::admin_fields::{
    DecimalField, IntegerField, RequiredTextField, SORT, TEXT, TextField, TextRules, TransformedText, UniqueText,
};
use crate::admin_form::{FieldKind, FormField, SORT_CLASS, WHOLE_ROW};
use crate::config::media::UploadLimits;
use crate::config::website_locales::WebsiteLocales;
use crate::models::coordinates::{Latitude, Longitude};
use crate::models::date_fields::{ClockTime, FormDate, OnOrAfterDate};
use crate::models::media::AttachableMedia;
use crate::models::{AdminUser, UploadField};
use laravel::db::Value;
use laravel::model::{Column, Model};
use laravel::str::Str;
use laravel::validation::{DatabaseRules, Rule, Rules};
use serde::de::DeserializeOwned;

mod compound;
pub use compound::{Coordinates, DateRange};
mod submitted;
mod upload;
pub use upload::{DocumentUpload, ImageUpload};

enum Definition {
    Upload(fn(&'static str) -> UploadField, Option<UploadLimits>),
    DateRange {
        end: &'static str,
    },
    Coordinates {
        lng: &'static str,
    },
    RequiredText(RequiredTextField, Option<fn(&str) -> String>),
    Text(TextField),
    UniqueText(UniqueText),
    Textarea(TextField),
    Integer(IntegerField),
    Decimal(DecimalField),
    Checkbox(bool),
    /// A relation's identity and requiredness. Its options and values are read when the form is populated.
    Relation {
        required: bool,
        /// Refuses a missing relation with this message. Without it the section checks the relation itself.
        missing_message: Option<&'static str>,
        /// Refuses a chosen record that does not exist. Without it the section checks the choice itself.
        exists: Option<Rule>,
    },
    Date {
        /// Refuses a missing date with this message. Without it the date is optional.
        missing_message: Option<&'static str>,
    },
    Time,
    /// A cropped image, its stored crop read when the form is populated.
    ImageCrop,
    /// An absolute `http` or `https` address.
    Link,
    /// A `#RRGGBB` colour.
    Colour,
    /// Lowercase letters, digits and hyphens.
    Slug,
    /// A control of a fixed Field Kind with no rules.
    Control(fn() -> FieldKind),
}

impl Definition {
    /// Whether the control's Field Kind is built when the form is populated, for the record and the actor.
    fn is_populated(&self) -> bool {
        matches!(self, Self::Upload(..) | Self::Relation { .. } | Self::ImageCrop)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Requirement {
    Optional,
    Primary,
    EachLocale,
}

pub struct Field {
    requirement: Requirement,
    row: Option<usize>,
    span: u8,
    kind: Option<fn() -> FieldKind>,
    seo: bool,
    extra_msg: Option<&'static str>,
    tip: Option<&'static str>,
    width: Option<&'static str>,
    class: Option<&'static str>,
    saved_record_only: bool,
    key: &'static str,
    field: Definition,
    label: Option<&'static str>,
    readable_by: fn(&AdminUser) -> bool,
    writable_by: fn(&AdminUser) -> bool,
}

fn everyone(_: &AdminUser) -> bool {
    true
}

impl Field {
    fn new(key: &'static str, field: Definition) -> Self {
        Self {
            key,
            field,
            requirement: Requirement::Optional,
            row: None,
            span: 12,
            label: None,
            kind: None,
            seo: false,
            extra_msg: None,
            tip: None,
            width: None,
            class: None,
            saved_record_only: false,
            readable_by: everyone,
            writable_by: everyone,
        }
    }

    fn keys(&self) -> impl Iterator<Item = &'static str> {
        let second = match self.field {
            Definition::DateRange { end } => Some(end),
            Definition::Coordinates { lng } => Some(lng),
            _ => None,
        };
        std::iter::once(self.key).chain(second)
    }

    pub fn upload(key: &'static str, factory: fn(&'static str) -> UploadField) -> Self {
        Self::new(key, Definition::Upload(factory, None))
    }

    pub fn date_range(range: DateRange) -> Self {
        Self::new(range.start, Definition::DateRange { end: range.end }).label("field.dateStart")
    }

    pub fn coordinates(position: Coordinates) -> Self {
        Self::new(position.lat, Definition::Coordinates { lng: position.lng }).label("field.position")
    }

    pub fn span(mut self, span: u8) -> Self {
        assert!((1..=12).contains(&span), "span must be between 1 and 12");
        self.span = span;
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = Some(label);
        self
    }

    pub fn extra_msg(mut self, message: &'static str) -> Self {
        self.extra_msg = Some(message);
        self
    }

    pub fn tip(mut self, tip: &'static str) -> Self {
        self.tip = Some(tip);
        self
    }

    /// The grid width of the control (`cssClassElement`), in place of its Field Kind's.
    pub fn width(mut self, width: &'static str) -> Self {
        self.width = Some(width);
        self
    }

    /// CSS classes added to the control itself, inside its grid width.
    pub fn class(mut self, class: &'static str) -> Self {
        self.class = Some(class);
        self
    }

    pub fn saved_record_only(mut self) -> Self {
        self.saved_record_only = true;
        self
    }

    /// Draws the field with another Field Kind, keeping its definition and rules.
    pub fn kind(mut self, kind: fn() -> FieldKind) -> Self {
        self.kind = Some(kind);
        self
    }

    pub fn readable_by(mut self, allowed: fn(&AdminUser) -> bool) -> Self {
        self.readable_by = allowed;
        self
    }

    pub fn writable_by(mut self, allowed: fn(&AdminUser) -> bool) -> Self {
        self.writable_by = allowed;
        self
    }

    pub fn required_text(key: &'static str, field: RequiredTextField) -> Self {
        Self::new(key, Definition::RequiredText(field, None))
    }

    /// A required translation is mandatory only in the Primary Locale by default.
    pub fn required(mut self) -> Self {
        self.requirement = Requirement::Primary;
        self
    }

    pub fn required_in_each_locale(mut self) -> Self {
        self.requirement = Requirement::EachLocale;
        self
    }

    pub fn transformed_text(key: &'static str, text: TransformedText) -> Self {
        Self::new(key, Definition::RequiredText(text.field, Some(text.transform)))
    }

    /// An optional one-line text.
    pub fn text(key: &'static str, field: TextField) -> Self {
        Self::new(key, Definition::Text(field))
    }

    /// An optional one-line text no other record may have.
    pub fn unique_text(key: &'static str, field: UniqueText) -> Self {
        Self::new(key, Definition::UniqueText(field))
    }

    pub fn textarea(key: &'static str, field: TextField) -> Self {
        Self::new(key, Definition::Textarea(field))
    }

    /// The position of the record: key `sort`, rule `SORT`, an input as wide as the one in the lists. Its cell takes the
    /// whole row, so an error is not squeezed under the input. With another key or rule, use [`Field::integer`].
    pub fn sort() -> Self {
        Self::integer("sort", SORT).width(WHOLE_ROW).class(SORT_CLASS)
    }

    pub fn integer(key: &'static str, field: IntegerField) -> Self {
        Self::new(key, Definition::Integer(field))
    }

    pub fn decimal(key: &'static str, field: DecimalField) -> Self {
        Self::new(key, Definition::Decimal(field))
    }

    pub fn checkbox(key: &'static str, default: bool) -> Self {
        Self::new(key, Definition::Checkbox(default))
    }

    pub fn relation(key: &'static str, required: bool) -> Self {
        Self::new(
            key,
            Definition::Relation {
                required,
                missing_message: None,
                exists: None,
            },
        )
    }

    /// A relation the rules refuse when missing, with `message`.
    pub fn required_relation(key: &'static str, message: &'static str) -> Self {
        Self::new(
            key,
            Definition::Relation {
                required: true,
                missing_message: Some(message),
                exists: None,
            },
        )
    }

    /// Refuses, with `message`, a chosen record whose `column` value is not stored. For a relation of one record.
    pub fn exists<M, T>(mut self, column: Column<M, T>, message: &'static str) -> Self
    where
        M: Model,
        T: DeserializeOwned + Into<Value<'static>>,
    {
        let Definition::Relation { exists, .. } = &mut self.field else {
            panic!("{} is not a relation", self.key)
        };
        *exists = Some(Rule::exists(column).message(message).into());
        self
    }

    /// A date typed or picked as `DD-MM-YYYY`.
    pub fn date(key: &'static str) -> Self {
        Self::new(key, Definition::Date { missing_message: None })
    }

    /// A date the rules refuse when missing, with `message`.
    pub fn required_date(key: &'static str, message: &'static str) -> Self {
        Self::new(
            key,
            Definition::Date {
                missing_message: Some(message),
            },
        )
    }

    /// Hours and minutes on the 24-hour clock.
    pub fn time(key: &'static str) -> Self {
        Self::new(key, Definition::Time)
    }

    pub fn image_crop(key: &'static str) -> Self {
        Self::new(key, Definition::ImageCrop)
    }

    pub fn link(key: &'static str) -> Self {
        Self::new(key, Definition::Link)
    }

    pub fn colour(key: &'static str) -> Self {
        Self::new(key, Definition::Colour)
    }

    pub fn slug(key: &'static str) -> Self {
        Self::new(key, Definition::Slug)
    }

    /// A control of a fixed Field Kind with no rules, such as a value the form shows but never saves: `required` only
    /// draws the asterisk.
    pub fn control(key: &'static str, kind: fn() -> FieldKind) -> Self {
        Self::new(key, Definition::Control(kind))
    }

    /// The control, drawn with the `populated` Field Kind when its definition is built at population.
    fn base_control(&self, populated: Option<FieldKind>) -> Option<FormField> {
        let key = self.key;
        let label = self.label_or_default();
        let mut control = match &self.field {
            Definition::RequiredText(text, _) => FormField::text(key, label, FieldKind::Input, text),
            Definition::Text(text) => FormField::text(key, label, FieldKind::Input, text),
            Definition::UniqueText(unique) => FormField::text(key, label, FieldKind::Input, &unique.text),
            Definition::Textarea(text) => FormField::text(key, label, FieldKind::Textarea, text),
            Definition::Integer(integer) => FormField::integer(key, label, integer),
            Definition::Decimal(decimal) => FormField::decimal(key, label, decimal),
            Definition::Checkbox(_) => FormField::new(key, label, FieldKind::Checkbox),
            Definition::DateRange { end } => FormField::new(
                key,
                label,
                FieldKind::DateRange {
                    end,
                    end_label: "field.dateEnd",
                },
            ),
            Definition::Coordinates { lng } => {
                FormField::new(key, label, crate::admin_form::coordinates(lng)).width("col-span-12 sm:col-span-10")
            }
            Definition::Date { missing_message } => FormField {
                required: missing_message.is_some(),
                ..FormField::new(key, label, FieldKind::Date)
            },
            Definition::Time => FormField::new(key, label, FieldKind::Time),
            Definition::Link => FormField::new(key, label, FieldKind::Link),
            Definition::Colour => FormField::new(key, label, FieldKind::Colour),
            Definition::Slug => FormField::new(key, label, FieldKind::ClearableInput),
            Definition::Control(kind) => FormField::new(key, label, kind()),
            Definition::Relation { required, .. } => FormField {
                required: *required,
                ..FormField::new(key, label, populated?)
            },
            Definition::Upload(..) | Definition::ImageCrop => FormField::new(key, label, populated?),
        };
        if let Some(kind) = self.kind {
            control.kind = kind();
        }
        if self.seo {
            control = control.in_seo_tab();
        }
        Some(self.layout(control))
    }

    fn layout(&self, mut control: FormField) -> FormField {
        control.extra_msg = self.extra_msg;
        control.tip = self.tip.or(control.tip);
        control.width = self.width.or(control.width);
        control.class = self.class;
        control.saved_record_only = self.saved_record_only;
        control.row = self.row;
        control.span = self.row.map(|_| self.span);
        control
    }

    fn seo(mut self, kind: fn() -> FieldKind) -> Self {
        self.seo = true;
        self.kind(kind)
    }

    fn label_or_default(&self) -> String {
        self.label
            .map_or_else(|| format!("field.{}", self.key.camel()), String::from)
    }
}

pub struct Fields;

impl Fields {
    pub fn seo(spec: FieldSpec) -> FieldSpec {
        spec.add(
            Field::text("seo_title", TEXT)
                .label("seo.title")
                .seo(|| FieldKind::CountedText {
                    recommended_length: 65,
                    lines: None,
                    hint: "seo.titleHint",
                }),
        )
        .add(
            Field::textarea("seo_description", TEXT)
                .label("seo.description")
                .seo(|| FieldKind::CountedText {
                    recommended_length: 160,
                    lines: Some(8),
                    hint: "seo.descriptionHint",
                }),
        )
        .add(
            Field::checkbox("seo_no_index", false)
                .label("seo.noIndex")
                .seo(|| FieldKind::Switch),
        )
    }
}

pub struct FieldSpec {
    translated_attributes: &'static [&'static str],
    fields: Vec<Field>,
    by_key: HashMap<&'static str, usize>,
    section: &'static str,
}

impl FieldSpec {
    pub fn new(section: &'static str) -> Self {
        Self::translated(section, &[])
    }

    pub fn translated(section: &'static str, translated_attributes: &'static [&'static str]) -> Self {
        Self {
            translated_attributes,
            section,
            fields: Vec::new(),
            by_key: HashMap::new(),
        }
    }

    pub fn is_translatable(&self, key: &str) -> bool {
        self.translated_attributes.contains(&key)
    }

    fn control(&self, entry: &Field, populated: Option<FieldKind>) -> Option<FormField> {
        let mut field = entry.base_control(populated)?;
        field.per_locale = self.is_translatable(entry.key);
        field.required |= entry.requirement != Requirement::Optional;
        field.required_in_secondary = field.per_locale && entry.requirement == Requirement::EachLocale;
        Some(field)
    }

    #[expect(clippy::should_implement_trait, reason = "add follows the field builder vocabulary")]
    pub fn add(mut self, field: impl Into<Field>) -> Self {
        let field = field.into();
        for key in field.keys() {
            assert!(
                self.by_key.insert(key, self.fields.len()).is_none(),
                "duplicate field key {key} in {}",
                self.section
            );
        }
        self.fields.push(field);
        self
    }

    pub fn row<const N: usize>(self, fields: [Field; N]) -> Self {
        let row = self.fields.len();
        fields.into_iter().fold(self, |spec, mut field| {
            field.row = Some(row);
            spec.add(field)
        })
    }

    pub fn group(self, apply: impl FnOnce(Self) -> Self) -> Self {
        apply(self)
    }

    fn find_field(&self, key: &str) -> Option<&Definition> {
        self.declared(key).map(|entry| &entry.field)
    }

    /// Drops every key `actor` may not change from the request, every locale panel included.
    pub(crate) fn drop_protected(&self, actor: &AdminUser, request: &mut laravel::http::Request) {
        let protected = self.protected_keys(actor);
        if protected.is_empty() {
            return;
        }
        request.transform_input(move |input| {
            for &key in &protected {
                input.remove(key);
                remove_from_panels(input, key);
            }
        });
    }

    /// Every key `actor` may not change, each key of a compound field included: the form request drops them before
    /// validation, so the section's input must keep the stored value of an omitted key.
    fn protected_keys(&self, actor: &AdminUser) -> Vec<&'static str> {
        self.fields
            .iter()
            .filter(|entry| !(entry.writable_by)(actor))
            .flat_map(Field::keys)
            .collect()
    }

    pub(crate) fn prepare_form(&self, request: &mut laravel::http::Request) {
        if !self.translated_attributes.is_empty() && !laravel::config().section::<WebsiteLocales>().is_multilingual() {
            request.transform_input(|input| {
                input.remove("secondary");
            });
        }
        for &Field { key, ref field, .. } in &self.fields {
            if let Definition::RequiredText(_, Some(transform)) = *field {
                request.transform_input(move |input| {
                    if let Some(serde_json::Value::String(text)) = input.get_mut(key) {
                        *text = transform(text);
                    }
                });
            }
        }
    }

    pub fn checkbox_default(&self, key: &str) -> bool {
        match self.find_field(key) {
            Some(Definition::Checkbox(default)) => *default,
            _ => panic!("missing checkbox {key} in {}", self.section),
        }
    }

    fn declared(&self, key: &str) -> Option<&Field> {
        self.by_key.get(key).map(|&index| &self.fields[index])
    }

    pub(crate) fn declares(&self, key: &str) -> bool {
        self.by_key.contains_key(key)
    }

    /// Whether `actor` may be shown the field and its value. An undeclared key is not restricted.
    pub fn can_read(&self, key: &str, actor: &AdminUser) -> bool {
        self.declared(key).is_none_or(|entry| (entry.readable_by)(actor))
    }

    /// Whether `actor` may change the field. A direct request is judged by this, never by what the form showed.
    pub fn can_write(&self, key: &str, actor: &AdminUser) -> bool {
        self.declared(key).is_none_or(|entry| (entry.writable_by)(actor))
    }

    /// The form control of a declared relation, drawn with the `kind` the population built.
    pub fn relation_field(&self, key: &'static str, kind: FieldKind) -> FormField {
        let Some(entry) = self.declared(key) else {
            panic!("missing relation {key} in {}", self.section)
        };
        assert!(
            matches!(entry.field, Definition::Relation { .. }),
            "{key} is not a relation in {}",
            self.section
        );
        entry
            .base_control(Some(kind))
            .expect("a relation is drawn with its populated kind")
    }

    /// Marks every translated control of the form, whether FieldSpec or the section's own `fields` laid it out.
    pub(crate) fn apply_locales(&self, fields: &mut [FormField]) {
        for field in fields {
            field.per_locale = self.is_translatable(field.key);
        }
    }

    /// Drops what `actor` may not read from the form's `fields` and `values`: the control, its options and previews,
    /// and the stored value, on every page including the one after a refused save.
    pub fn omit_unreadable(&self, actor: &AdminUser, fields: &mut Vec<FormField>, values: &mut serde_json::Value) {
        for entry in self.fields.iter().filter(|entry| !(entry.readable_by)(actor)) {
            fields.retain(|field| field.key != entry.key);
            if let Some(values) = values.as_object_mut() {
                for key in entry.keys() {
                    values.remove(key);
                    if self.is_translatable(key) {
                        remove_from_panels(values, key);
                    }
                }
            }
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.fields.last_mut().expect("a label requires a field").label = Some(label);
        self
    }

    /// The controls of a form that populates nothing: relations, uploads and crops are left out.
    pub fn form_fields(&self) -> Vec<FormField> {
        self.fields
            .iter()
            .filter(|entry| !entry.field.is_populated())
            .filter_map(|entry| self.control(entry, None))
            .collect()
    }

    /// Every control in declaration order, each relation, upload and crop drawn with the Field Kind the form
    /// `populated` for the record and the actor.
    pub fn form_fields_with(&self, populated: impl IntoIterator<Item = (&'static str, FieldKind)>) -> Vec<FormField> {
        let mut populated: HashMap<_, _> = populated.into_iter().collect();
        let mut fields = Vec::with_capacity(self.fields.len());
        for entry in &self.fields {
            let kind = populated.remove(entry.key);
            assert_eq!(
                kind.is_some(),
                entry.field.is_populated(),
                "{} in {} must be populated exactly when its definition is built at population",
                entry.key,
                self.section
            );
            fields.extend(self.control(entry, kind));
        }
        if let Some(key) = populated.keys().next() {
            panic!("populated {key} is not declared in {}", self.section)
        }
        fields
    }

    pub fn form_field(&self, key: &str) -> FormField {
        self.declared(key)
            .and_then(|entry| self.control(entry, None))
            .unwrap_or_else(|| panic!("missing control {key} in {}", self.section))
    }

    pub fn seo_fields(&self) -> Vec<FormField> {
        self.fields
            .iter()
            .filter(|entry| entry.seo)
            .filter_map(|entry| self.control(entry, None))
            .collect()
    }

    pub fn rules(&self, mut rules: Rules, current_id: Option<u64>) -> Rules {
        for entry in &self.fields {
            let key = entry.key;
            let field = &entry.field;
            if entry.requirement != Requirement::Optional
                && !matches!(field, Definition::RequiredText(..) | Definition::Control(_))
            {
                rules = rules.field(key, [Rule::required()]);
            }
            if entry.requirement == Requirement::EachLocale && self.is_translatable(key) {
                for locale in laravel::config().section::<WebsiteLocales>().secondary() {
                    let secondary = format!("secondary.{locale}.{key}");
                    rules = match field {
                        Definition::RequiredText(text, _) => {
                            rules.field(secondary, [Rule::required().message(text.required_message)])
                        }
                        _ => rules.field(secondary, [Rule::required()]),
                    };
                }
            }
            match field {
                Definition::RequiredText(text, _) => rules = rules.field(key, text.rules_for(current_id)),
                Definition::Text(text) | Definition::Textarea(text) => rules = rules.field(key, text.rules()),
                Definition::UniqueText(unique) => rules = rules.field(key, unique.rules_for(current_id)),
                Definition::Integer(integer) => rules = rules.field(key, integer.rules()),
                Definition::Decimal(decimal) => rules = rules.field(key, decimal.rules()),
                Definition::DateRange { end } => {
                    let paired = |other| Rule::required_with([other]).message("form.dateRangeIncomplete");
                    rules = rules.field(key, [paired(*end), Rule::custom(FormDate)]).field(
                        *end,
                        [paired(key), Rule::custom(FormDate), Rule::custom(OnOrAfterDate(key))],
                    );
                }
                Definition::Coordinates { lng } => {
                    let paired = |other| Rule::required_with([other]).message("form.coordinatesIncomplete");
                    rules = rules
                        .field(key, [paired(*lng), Rule::custom(Latitude)])
                        .field(*lng, [paired(key), Rule::custom(Longitude)]);
                }
                Definition::Relation {
                    missing_message,
                    exists,
                    ..
                } => {
                    if let Some(message) = missing_message {
                        rules = rules.field(key, [Rule::required().message(*message)]);
                    }
                    if let Some(exists) = exists {
                        rules = rules.field(key, [exists.clone()]);
                    }
                }
                Definition::Date { missing_message } => {
                    if let Some(message) = missing_message {
                        rules = rules.field(key, [Rule::required().message(*message)]);
                    }
                    rules = rules.field(key, [Rule::custom(FormDate)]);
                }
                Definition::Time => rules = rules.field(key, [Rule::custom(ClockTime)]),
                Definition::Link => rules = rules.field(key, [Rule::url(["http", "https"]), Rule::max_length(255)]),
                Definition::Colour => rules = rules.field(key, [pattern(r"\A#[0-9a-fA-F]{6}\z")]),
                Definition::Slug => rules = rules.field(key, [pattern(r"\A[a-z0-9-]+\z"), Rule::max_length(255)]),
                Definition::Upload(..) => {
                    let attachable = AttachableMedia {
                        section: self.section,
                        record: current_id,
                    };
                    rules = rules.field(key, [Rule::custom(attachable)]);
                }
                Definition::Checkbox(_) | Definition::ImageCrop | Definition::Control(_) => {}
            }
        }
        rules
    }

    pub fn required_text(&self, key: &str) -> Option<&RequiredTextField> {
        match self.find_field(key)? {
            Definition::RequiredText(text, _) => Some(text),
            _ => None,
        }
    }

    pub fn text(&self, key: &str) -> Option<&TextField> {
        match self.find_field(key)? {
            Definition::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn textarea(&self, key: &str) -> Option<&TextField> {
        match self.find_field(key)? {
            Definition::Textarea(textarea) => Some(textarea),
            _ => None,
        }
    }

    pub fn integer(&self, key: &str) -> Option<&IntegerField> {
        match self.find_field(key)? {
            Definition::Integer(integer) => Some(integer),
            _ => None,
        }
    }

    pub fn decimal(&self, key: &str) -> Option<&DecimalField> {
        match self.find_field(key)? {
            Definition::Decimal(decimal) => Some(decimal),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<UploadField> {
        match self.find_field(key)? {
            Definition::Upload(upload, limits) => {
                let field = upload(self.section);
                Some(UploadField {
                    limits: limits.unwrap_or(field.limits),
                    ..field
                })
            }
            _ => None,
        }
    }
}

fn pattern(regex: &str) -> Rule {
    Rule::regex(regex).expect("a valid field pattern")
}

/// Removes `key` from the panel of every Secondary Locale.
fn remove_from_panels(form: &mut serde_json::Map<String, serde_json::Value>, key: &str) {
    if let Some(panels) = form.get_mut("secondary").and_then(serde_json::Value::as_object_mut) {
        for panel in panels.values_mut().filter_map(serde_json::Value::as_object_mut) {
            panel.remove(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Field, FieldSpec};
    use crate::admin_form::FieldKind;
    use crate::models::{UploadField, country};

    #[test]
    fn the_form_follows_declaration_order_and_uses_the_local_label_when_given() {
        let fields = FieldSpec::new("countries")
            .add(Field::checkbox("is_active", true))
            .add(Field::decimal("local_tax", country::VAT))
            .label("field.vat")
            .form_fields();

        assert_eq!(fields.len(), 2);
        assert_eq!(fields[0].key, "is_active");
        assert_eq!(fields[0].label, "field.isActive");
        assert_eq!(fields[1].key, "local_tax");
        assert_eq!(fields[1].label, "field.vat");
    }

    #[test]
    fn a_spec_preserves_the_decimal_constraints_for_country_vat() {
        let spec = FieldSpec::new("countries").add(Field::decimal("vat", country::VAT));

        let vat = spec.decimal("vat").unwrap();
        assert!(vat.required);
        assert_eq!(vat.precision, 4);
        assert_eq!(vat.scale, 1);
        assert_eq!(vat.min, Some(0));
    }

    #[test]
    fn a_spec_resolves_an_upload_and_required_text_by_key() {
        let spec = FieldSpec::new("banners")
            .add(Field::upload("image_media_id", UploadField::image))
            .add(Field::required_text("name", country::NAME));

        assert_eq!(spec.get("image_media_id").unwrap().folder, "banners");
        assert_eq!(
            spec.required_text("name").unwrap().required_message,
            "list.nameRequired"
        );
        assert!(spec.get("name").is_none());
    }

    #[test]
    fn a_relation_resolves_by_key_without_options_and_takes_the_local_label() {
        let spec = FieldSpec::new("pages")
            .add(Field::relation("parent_id", false))
            .label("field.parent")
            .add(Field::relation("role", true));

        let parent = spec.relation_field("parent_id", FieldKind::Input);
        assert_eq!(
            (parent.key, parent.label.as_ref(), parent.required),
            ("parent_id", "field.parent", false)
        );
        let role = spec.relation_field("role", FieldKind::Input);
        assert_eq!((role.label.as_ref(), role.required), ("field.role", true));
        assert!(spec.form_fields().is_empty() && spec.get("role").is_none());
    }

    #[test]
    fn populated_kinds_take_their_declared_place_and_requiredness() {
        let spec = FieldSpec::new("banners")
            .add(Field::control("code", || FieldKind::CodeGenerator).required())
            .add(Field::relation("article_id", true).label("field.article"))
            .add(Field::image_crop("crop_media_id"))
            .add(Field::date("date").tip("field.dateTip"))
            .add(Field::control("created_at", || FieldKind::ReadOnly).saved_record_only());

        let fields = spec.form_fields_with([
            ("crop_media_id", FieldKind::Input),
            ("article_id", FieldKind::Select { options: Vec::new() }),
        ]);

        let keys: Vec<_> = fields.iter().map(|field| field.key).collect();
        assert_eq!(keys, ["code", "article_id", "crop_media_id", "date", "created_at"]);
        assert!(fields[0].required && fields[1].required);
        assert!(matches!(fields[1].kind, FieldKind::Select { .. }));
        assert_eq!(fields[3].tip, Some("field.dateTip"));
        assert!(fields[4].saved_record_only);
    }

    #[test]
    #[should_panic(expected = "article_id in banners must be populated")]
    fn a_populating_form_must_populate_every_relation() {
        let _ = FieldSpec::new("banners")
            .add(Field::relation("article_id", false))
            .add(Field::upload("image_media_id", UploadField::image))
            .form_fields_with([("image_media_id", FieldKind::Input)]);
    }

    #[test]
    #[should_panic(expected = "code in banners must be populated")]
    fn a_populated_kind_for_a_fixed_control_is_refused() {
        let _ = FieldSpec::new("banners")
            .add(Field::control("code", || FieldKind::CodeGenerator))
            .form_fields_with([("code", FieldKind::Input)]);
    }

    #[test]
    #[should_panic(expected = "populated title is not declared in banners")]
    fn a_populated_kind_for_an_undeclared_key_is_refused() {
        let _ = FieldSpec::new("banners").form_fields_with([("title", FieldKind::Input)]);
    }

    #[test]
    #[should_panic(expected = "missing relation role in pages")]
    fn a_relation_field_refuses_an_undeclared_key() {
        let _ = FieldSpec::new("pages").relation_field("role", FieldKind::Input);
    }

    #[test]
    #[should_panic(expected = "duplicate field key image_media_id in banners")]
    fn add_refuses_a_duplicate_key() {
        let _ = FieldSpec::new("banners")
            .add(Field::upload("image_media_id", UploadField::image))
            .add(Field::upload("image_media_id", UploadField::image));
    }

    #[test]
    #[should_panic(expected = "duplicate field key name in banners")]
    fn required_text_refuses_a_key_already_used_by_an_upload() {
        let _ = FieldSpec::new("banners")
            .add(Field::upload("name", UploadField::image))
            .add(Field::required_text("name", country::NAME));
    }
}
