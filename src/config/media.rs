//! What an upload may be, after eraCms PHP `config/eraCms/media.php`: images are added with their field.

/// The type and size an upload field accepts.
#[derive(Debug, Clone, Copy)]
pub struct UploadLimits {
    /// Checked on the file's content, never on its name.
    pub extensions: &'static [&'static str],
    /// The MIME types of `extensions` the browser may report, as eraCms PHP `MediaUploadConstraints::accept`.
    pub accept: &'static [&'static str],
    pub max_kilobytes: usize,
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
};
