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

/// An image variant the admin shows, after a preset of eraCms PHP `config/eraCms/image.php`: always a JPEG on a white
/// matte, never larger than the original.
#[derive(Debug, Clone, Copy)]
pub struct ImagePreset {
    /// Names the cached file, as `<name>-<preset>.jpg`.
    pub name: &'static str,
    pub width: u32,
    /// With a height the image covers the whole box, cropped around its centre; without one it keeps its proportions.
    pub height: Option<u32>,
    pub quality: u8,
}

/// The thumbnail of a stored image on the edit form.
pub const ADMIN: ImagePreset = ImagePreset {
    name: "admin",
    width: 100,
    height: Some(100),
    quality: 50,
};

/// The image the preview dialog shows.
pub const MEDIUM: ImagePreset = ImagePreset {
    name: "medium",
    width: 1024,
    height: None,
    quality: 60,
};

/// Every preset an image may have a cached variant of, all deleted with it.
pub const IMAGE_PRESETS: [ImagePreset; 2] = [ADMIN, MEDIUM];
