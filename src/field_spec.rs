use crate::models::UploadField;

pub struct FieldSpec {
    fields: Vec<(&'static str, UploadField)>,
    section: &'static str,
}

impl FieldSpec {
    pub fn new(section: &'static str) -> Self {
        Self {
            section,
            fields: Vec::new(),
        }
    }

    pub fn add(mut self, key: &'static str, factory: fn(&'static str) -> UploadField) -> Self {
        let field = factory(self.section);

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
