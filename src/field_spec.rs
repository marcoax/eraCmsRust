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
        assert!(
            !self.fields.iter().any(|(name, _)| *name == key),
            "duplicate field key {key} in {}",
            self.section
        );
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

#[cfg(test)]
mod tests {
    use super::FieldSpec;
    use crate::models::UploadField;

    #[test]
    #[should_panic(expected = "duplicate field key image_media_id in banners")]
    fn add_refuses_a_duplicate_key() {
        let _ = FieldSpec::new("banners")
            .add("image_media_id", UploadField::image)
            .add("image_media_id", UploadField::image);
    }
}
