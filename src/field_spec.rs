use std::collections::HashMap;

use crate::admin_fields::{DecimalField, IntegerField, RequiredTextField, TextField, TextRules, TransformedText};
use crate::admin_form::{FieldKind, FormField};
use crate::config::website_locales::WebsiteLocales;
use crate::models::coordinates::{Latitude, Longitude};
use crate::models::date_fields::{FormDate, OnOrAfterDate};
use crate::models::{AdminUser, UploadField};
use laravel::str::Str;
use laravel::validation::{Rule, Rules};

mod compound;
pub use compound::{Coordinates, DateRange};

enum Definition {
    Upload(fn(&'static str) -> UploadField),
    DateRange {
        end: &'static str,
    },
    Coordinates {
        lng: &'static str,
    },
    RequiredText(RequiredTextField, Option<fn(&str) -> String>),
    Text(TextField),
    Textarea(TextField),
    Integer(IntegerField),
    Decimal(DecimalField),
    Checkbox(bool),
    /// A relation's identity and requiredness. Its options and values are read when the form is populated.
    Relation {
        required: bool,
    },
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
    seo_kind: Option<fn() -> FieldKind>,
    extra_msg: Option<&'static str>,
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
            seo_kind: None,
            extra_msg: None,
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
        Self::new(key, Definition::Upload(factory))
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

    pub fn textarea(key: &'static str, field: TextField) -> Self {
        Self::new(key, Definition::Textarea(field))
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
        Self::new(key, Definition::Relation { required })
    }

    fn base_control(&self) -> Option<FormField> {
        let key = self.key;
        let label = self.label_or_default();
        let mut control = match &self.field {
            Definition::RequiredText(text, _) => FormField::text(key, label, FieldKind::Input, text),
            Definition::Text(text) => FormField::text(key, label, FieldKind::Input, text),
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
            // eraCms PHP `GeoMap` `cssClassElement`.
            Definition::Coordinates { lng } => {
                FormField::new(key, label, crate::admin_form::coordinates(lng)).width("col-span-12 sm:col-span-10")
            }
            Definition::Upload(_) | Definition::Relation { .. } => return None,
        };
        if let Some(kind) = self.seo_kind {
            control.kind = kind();
            control = control.in_seo_tab();
        }
        Some(self.layout(control))
    }

    fn layout(&self, mut control: FormField) -> FormField {
        control.extra_msg = self.extra_msg;
        control.row = self.row;
        control.span = self.row.map(|_| self.span);
        control
    }

    fn seo(mut self, kind: fn() -> FieldKind) -> Self {
        self.seo_kind = Some(kind);
        self
    }

    fn label_or_default(&self) -> String {
        self.label
            .map_or_else(|| format!("field.{}", self.key.camel()), String::from)
    }
}

pub struct Fields;

impl Fields {
    pub fn seo(spec: FieldSpec) -> FieldSpec {
        const TEXT: TextField = TextField { max_length: Some(255) };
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

    fn control(&self, entry: &Field) -> Option<FormField> {
        let mut field = entry.base_control()?;
        field.per_locale = self.is_translatable(entry.key);
        field.required |= entry.requirement != Requirement::Optional;
        field.required_in_secondary = field.per_locale && entry.requirement == Requirement::EachLocale;
        Some(field)
    }

    #[expect(clippy::should_implement_trait, reason = "add follows the field builder vocabulary")]
    pub fn add(mut self, field: Field) -> Self {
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

    pub fn add_date_range(self, range: DateRange) -> Self {
        self.add(Field::date_range(range))
    }

    pub fn add_coordinates(self, coordinates: Coordinates) -> Self {
        self.add(Field::coordinates(coordinates))
    }

    fn find_field(&self, key: &str) -> Option<&Definition> {
        self.declared(key).map(|entry| &entry.field)
    }

    pub fn add_required_text(self, key: &'static str, field: RequiredTextField) -> Self {
        self.add(Field::required_text(key, field))
    }

    pub fn add_transformed_text(self, key: &'static str, text: TransformedText) -> Self {
        self.add(Field::transformed_text(key, text))
    }

    /// An optional one-line text.
    pub fn add_text(self, key: &'static str, field: TextField) -> Self {
        self.add(Field::text(key, field))
    }

    pub fn add_textarea(self, key: &'static str, field: TextField) -> Self {
        self.add(Field::textarea(key, field))
    }

    pub fn add_integer(self, key: &'static str, field: IntegerField) -> Self {
        self.add(Field::integer(key, field))
    }

    pub fn add_decimal(self, key: &'static str, field: DecimalField) -> Self {
        self.add(Field::decimal(key, field))
    }

    pub fn add_checkbox(self, key: &'static str, default: bool) -> Self {
        self.add(Field::checkbox(key, default))
    }

    pub fn add_relation(self, key: &'static str, required: bool) -> Self {
        self.add(Field::relation(key, required))
    }

    pub(crate) fn protected_translations(&self, actor: &AdminUser) -> Vec<&'static str> {
        self.translated_attributes
            .iter()
            .copied()
            .filter(|key| !self.can_write(key, actor))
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

    /// Restricts who is shown the last field and its value. The server omits both for anyone else, whatever the layout.
    pub fn readable_by(mut self, allowed: fn(&AdminUser) -> bool) -> Self {
        self.last_field().readable_by = allowed;
        self
    }

    /// Restricts who may change the last field. Showing it never grants the write.
    pub fn writable_by(mut self, allowed: fn(&AdminUser) -> bool) -> Self {
        self.last_field().writable_by = allowed;
        self
    }

    fn last_field(&mut self) -> &mut Field {
        self.fields.last_mut().expect("an access rule requires a field")
    }

    fn declared(&self, key: &str) -> Option<&Field> {
        self.by_key.get(key).map(|&index| &self.fields[index])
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
        let Definition::Relation { required } = entry.field else {
            panic!("{key} is not a relation in {}", self.section)
        };
        let field = entry.layout(FormField::new(key, entry.label_or_default(), kind));

        if required { field.required() } else { field }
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
                    if self.is_translatable(key)
                        && let Some(secondary) = values.get_mut("secondary").and_then(serde_json::Value::as_object_mut)
                    {
                        secondary.remove(key);
                    }
                }
            }
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.fields.last_mut().expect("a label requires a field").label = Some(label);
        self
    }

    pub fn form_fields(&self) -> Vec<FormField> {
        self.fields.iter().filter_map(|entry| self.control(entry)).collect()
    }

    pub fn form_field(&self, key: &str) -> FormField {
        self.declared(key)
            .and_then(|entry| self.control(entry))
            .unwrap_or_else(|| panic!("missing control {key} in {}", self.section))
    }

    pub fn seo_fields(&self) -> Vec<FormField> {
        self.fields
            .iter()
            .filter(|entry| entry.seo_kind.is_some())
            .filter_map(|entry| self.control(entry))
            .collect()
    }

    pub fn rules(&self, mut rules: Rules, current_id: Option<u64>) -> Rules {
        for entry in &self.fields {
            let key = entry.key;
            let field = &entry.field;
            if entry.requirement != Requirement::Optional && !matches!(field, Definition::RequiredText(..)) {
                rules = rules.field(key, [Rule::required()]);
            }
            if entry.requirement == Requirement::EachLocale
                && self.is_translatable(key)
                && laravel::config().section::<WebsiteLocales>().is_multilingual()
            {
                let secondary = format!("secondary.{key}");
                rules = match field {
                    Definition::RequiredText(text, _) => {
                        rules.field(secondary, [Rule::required().message(text.required_message)])
                    }
                    _ => rules.field(secondary, [Rule::required()]),
                };
            }
            match field {
                Definition::RequiredText(text, _) => rules = rules.field(key, text.rules_for(current_id)),
                Definition::Text(text) | Definition::Textarea(text) => rules = rules.field(key, text.rules()),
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
                Definition::Upload(_) | Definition::Checkbox(_) | Definition::Relation { .. } => {}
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
            Definition::Upload(upload) => Some(upload(self.section)),
            _ => None,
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
            .add_checkbox("is_active", true)
            .add_decimal("local_tax", country::VAT)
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
        let spec = FieldSpec::new("countries").add_decimal("vat", country::VAT);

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
            .add_required_text("name", country::NAME);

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
            .add_relation("parent_id", false)
            .label("field.parent")
            .add_relation("role", true);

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
    #[should_panic(expected = "missing relation role in pages")]
    fn a_relation_field_refuses_an_undeclared_key() {
        let _ = FieldSpec::new("pages").relation_field("role", FieldKind::Input);
    }

    #[test]
    #[should_panic(expected = "duplicate field key role in pages")]
    fn add_relation_refuses_a_duplicate_key() {
        let _ = FieldSpec::new("pages")
            .add_relation("role", true)
            .add_relation("role", false);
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
            .add_required_text("name", country::NAME);
    }
}
