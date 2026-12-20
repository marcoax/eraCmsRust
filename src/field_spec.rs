use crate::admin_fields::{DecimalField, IntegerField, RequiredTextField, TextField, TextRules, TransformedText};
use crate::admin_form::{FieldKind, FormField};
use crate::models::{AdminUser, UploadField};
use laravel::str::Str;
use laravel::validation::Rules;

enum Field {
    Upload(UploadField),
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

struct DeclaredField {
    key: &'static str,
    field: Field,
    label: Option<&'static str>,
    readable_by: fn(&AdminUser) -> bool,
    writable_by: fn(&AdminUser) -> bool,
}

fn everyone(_: &AdminUser) -> bool {
    true
}

impl DeclaredField {
    fn label_or_default(&self) -> String {
        self.label
            .map_or_else(|| format!("field.{}", self.key.camel()), String::from)
    }
}

pub struct FieldSpec {
    fields: Vec<DeclaredField>,
    section: &'static str,
}

impl FieldSpec {
    pub fn new(section: &'static str) -> Self {
        Self {
            section,
            fields: Vec::new(),
        }
    }

    fn insert(mut self, key: &'static str, field: Field) -> Self {
        assert!(
            self.find_field(key).is_none(),
            "duplicate field key {key} in {}",
            self.section
        );

        self.fields.push(DeclaredField {
            key,
            field,
            label: None,
            readable_by: everyone,
            writable_by: everyone,
        });

        self
    }

    fn find_field(&self, key: &str) -> Option<&Field> {
        self.fields
            .iter()
            .find(|entry| entry.key == key)
            .map(|entry| &entry.field)
    }

    pub fn add(self, key: &'static str, factory: fn(&'static str) -> UploadField) -> Self {
        let field = factory(self.section);
        self.insert(key, Field::Upload(field))
    }

    pub fn add_required_text(self, key: &'static str, field: RequiredTextField) -> Self {
        self.insert(key, Field::RequiredText(field, None))
    }

    pub fn add_transformed_text(self, key: &'static str, text: TransformedText) -> Self {
        self.insert(key, Field::RequiredText(text.field, Some(text.transform)))
    }

    pub(crate) fn prepare_form(&self, request: &mut laravel::http::Request) {
        for &DeclaredField { key, ref field, .. } in &self.fields {
            if let Field::RequiredText(_, Some(transform)) = *field {
                request.transform_input(move |input| {
                    if let Some(serde_json::Value::String(text)) = input.get_mut(key) {
                        *text = transform(text);
                    }
                });
            }
        }
    }

    /// An optional one-line text.
    pub fn add_text(self, key: &'static str, field: TextField) -> Self {
        self.insert(key, Field::Text(field))
    }

    pub fn add_textarea(self, key: &'static str, field: TextField) -> Self {
        self.insert(key, Field::Textarea(field))
    }

    pub fn add_integer(self, key: &'static str, field: IntegerField) -> Self {
        self.insert(key, Field::Integer(field))
    }

    pub fn add_decimal(self, key: &'static str, field: DecimalField) -> Self {
        self.insert(key, Field::Decimal(field))
    }

    pub fn add_checkbox(self, key: &'static str, default: bool) -> Self {
        self.insert(key, Field::Checkbox(default))
    }

    pub fn checkbox_default(&self, key: &str) -> bool {
        match self.find_field(key) {
            Some(Field::Checkbox(default)) => *default,
            _ => panic!("missing checkbox {key} in {}", self.section),
        }
    }

    pub fn add_relation(self, key: &'static str, required: bool) -> Self {
        self.insert(key, Field::Relation { required })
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

    fn last_field(&mut self) -> &mut DeclaredField {
        self.fields.last_mut().expect("an access rule requires a field")
    }

    fn declared(&self, key: &str) -> Option<&DeclaredField> {
        self.fields.iter().find(|entry| entry.key == key)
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
        let Field::Relation { required } = entry.field else {
            panic!("{key} is not a relation in {}", self.section)
        };
        let field = FormField::new(key, entry.label_or_default(), kind);

        if required { field.required() } else { field }
    }

    /// Drops what `actor` may not read from the form's `fields` and `values`: the control, its options and previews,
    /// and the stored value, on every page including the one after a refused save.
    pub fn omit_unreadable(&self, actor: &AdminUser, fields: &mut Vec<FormField>, values: &mut serde_json::Value) {
        for entry in self.fields.iter().filter(|entry| !(entry.readable_by)(actor)) {
            fields.retain(|field| field.key != entry.key);
            if let Some(values) = values.as_object_mut() {
                values.remove(entry.key);
            }
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.fields.last_mut().expect("a label requires a field").label = Some(label);
        self
    }

    pub fn form_fields(&self) -> Vec<FormField> {
        self.fields
            .iter()
            .filter_map(|entry| {
                let key = entry.key;
                let label = entry.label_or_default();
                Some(match &entry.field {
                    Field::RequiredText(text, _) => FormField::text(key, label, FieldKind::Input, text),
                    Field::Text(text) => FormField::text(key, label, FieldKind::Input, text),
                    Field::Textarea(text) => FormField::text(key, label, FieldKind::Textarea, text),
                    Field::Integer(integer) => FormField::integer(key, label, integer),
                    Field::Decimal(decimal) => FormField::decimal(key, label, decimal),
                    Field::Checkbox(_) => FormField::new(key, label, FieldKind::Checkbox),
                    Field::Upload(_) | Field::Relation { .. } => return None,
                })
            })
            .collect()
    }

    pub fn rules(&self, mut rules: Rules, current_id: Option<u64>) -> Rules {
        for &DeclaredField { key, ref field, .. } in &self.fields {
            match field {
                Field::RequiredText(text, _) => rules = rules.field(key, text.rules_for(current_id)),
                Field::Text(text) | Field::Textarea(text) => rules = rules.field(key, text.rules()),
                Field::Integer(integer) => rules = rules.field(key, integer.rules()),
                Field::Decimal(decimal) => rules = rules.field(key, decimal.rules()),
                Field::Upload(_) | Field::Checkbox(_) | Field::Relation { .. } => {}
            }
        }
        rules
    }

    pub fn required_text(&self, key: &str) -> Option<&RequiredTextField> {
        match self.find_field(key)? {
            Field::RequiredText(text, _) => Some(text),
            _ => None,
        }
    }

    pub fn text(&self, key: &str) -> Option<&TextField> {
        match self.find_field(key)? {
            Field::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn textarea(&self, key: &str) -> Option<&TextField> {
        match self.find_field(key)? {
            Field::Textarea(textarea) => Some(textarea),
            _ => None,
        }
    }

    pub fn integer(&self, key: &str) -> Option<&IntegerField> {
        match self.find_field(key)? {
            Field::Integer(integer) => Some(integer),
            _ => None,
        }
    }

    pub fn decimal(&self, key: &str) -> Option<&DecimalField> {
        match self.find_field(key)? {
            Field::Decimal(decimal) => Some(decimal),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<UploadField> {
        match self.find_field(key)? {
            Field::Upload(upload) => Some(*upload),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FieldSpec;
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
            .add("image_media_id", UploadField::image)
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
            .add("image_media_id", UploadField::image)
            .add("image_media_id", UploadField::image);
    }

    #[test]
    #[should_panic(expected = "duplicate field key name in banners")]
    fn required_text_refuses_a_key_already_used_by_an_upload() {
        let _ = FieldSpec::new("banners")
            .add("name", UploadField::image)
            .add_required_text("name", country::NAME);
    }
}
