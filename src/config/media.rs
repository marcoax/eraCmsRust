//! What an upload may be, after eraCms PHP `config/eraCms/media.php` and `MediaUploadConstraints`.

/// The type, size and, for an image, the dimensions an upload field accepts.
#[derive(Debug, Clone, Copy)]
pub struct UploadLimits {
    /// Checked on the file's content, never on its name.
    pub extensions: &'static [&'static str],
    /// The MIME types of `extensions` the browser may report, as eraCms PHP `MediaUploadConstraints::accept`.
    pub accept: &'static [&'static str],
    pub max_kilobytes: usize,
    /// The longest side an image may have, in pixels; `None` for a field that takes no image.
    pub max_dimension: Option<u32>,
}

pub const DOCUMENTS: UploadLimits = UploadLimits {
    extensions: &["pdf", "zip", "doc"],
    accept: &[
        "application/pdf",
        "application/zip",
        "application/x-zip-compressed",
        "application/msword",
    ],
    max_kilobytes: 2048,
    max_dimension: None,
};

pub const IMAGES: UploadLimits = UploadLimits {
    extensions: &["jpeg", "jpg", "png", "gif", "webp"],
    accept: &["image/jpeg", "image/png", "image/gif", "image/webp"],
    max_kilobytes: 2048,
    max_dimension: Some(3000),
};
