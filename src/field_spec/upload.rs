use super::{Definition, Field};
use crate::config::media::{self as defaults, UploadLimits, mime_types};
use crate::models::UploadField;

/// An image upload field: its limits are the image defaults until set.
pub struct ImageUpload {
    key: &'static str,
    label: Option<&'static str>,
    limits: UploadLimits,
}

impl ImageUpload {
    pub fn new(key: &'static str) -> Self {
        Self {
            key,
            label: None,
            limits: defaults::IMAGES,
        }
    }

    /// Refuses a format that is not an image: the server checks every upload of this field is one.
    pub fn formats(mut self, extensions: &'static [&'static str]) -> Self {
        assert!(
            extensions
                .iter()
                .all(|extension| mime_types(extension).iter().all(|mime| mime.starts_with("image/"))),
            "{} takes images only",
            self.key
        );
        self.limits.extensions = formats(self.key, extensions);
        self
    }

    pub fn max_size(mut self, kilobytes: usize) -> Self {
        self.limits.max_kilobytes = kilobytes;
        self
    }

    pub fn max_dimension(mut self, pixels: u32) -> Self {
        self.limits.max_dimension = Some(pixels);
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = Some(label);
        self
    }
}

/// A document upload field: its limits are the document defaults until set. It has no side to limit.
pub struct DocumentUpload {
    key: &'static str,
    label: Option<&'static str>,
    limits: UploadLimits,
}

impl DocumentUpload {
    pub fn new(key: &'static str) -> Self {
        Self {
            key,
            label: None,
            limits: defaults::DOCUMENTS,
        }
    }

    pub fn formats(mut self, extensions: &'static [&'static str]) -> Self {
        self.limits.extensions = formats(self.key, extensions);
        self
    }

    pub fn max_size(mut self, kilobytes: usize) -> Self {
        self.limits.max_kilobytes = kilobytes;
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = Some(label);
        self
    }
}

/// Refuses no format or an unsupported one, as eraCms PHP `MediaUploadConstraints`.
fn formats(key: &str, extensions: &'static [&'static str]) -> &'static [&'static str] {
    assert!(!extensions.is_empty(), "{key} takes no format");
    extensions.iter().for_each(|extension| {
        mime_types(extension);
    });
    extensions
}

impl Field {
    pub fn image(key: &'static str) -> ImageUpload {
        ImageUpload::new(key)
    }

    pub fn document(key: &'static str) -> DocumentUpload {
        DocumentUpload::new(key)
    }
}

impl From<ImageUpload> for Field {
    fn from(upload: ImageUpload) -> Self {
        upload_field(upload.key, upload.label, UploadField::image, upload.limits)
    }
}

impl From<DocumentUpload> for Field {
    fn from(upload: DocumentUpload) -> Self {
        upload_field(upload.key, upload.label, UploadField::document, upload.limits)
    }
}

fn upload_field(
    key: &'static str,
    label: Option<&'static str>,
    factory: fn(&'static str) -> UploadField,
    limits: UploadLimits,
) -> Field {
    let field = Field::new(key, Definition::Upload(factory, Some(limits)));
    match label {
        Some(label) => field.label(label),
        None => field,
    }
}
