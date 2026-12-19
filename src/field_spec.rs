use crate::models::UploadField;

#[derive(Default)]
pub struct FieldSpec {
    fields: Vec<(&'static str, UploadField)>,
}

impl FieldSpec {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(mut self, key: &'static str, field: UploadField) -> Self {
        self.fields.push((key, field));

        self
    }

    pub fn get(&self, key: &str) -> Option<UploadField> {
        self.fields
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, field)| *field)
    }
}
