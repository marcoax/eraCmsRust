//! What an upload may be, after eraCms PHP `config/eraCms/media.php` and `MediaUploadConstraints`.

/// The type, size and, for an image, the dimensions an upload field accepts.
#[derive(Debug, Clone, Copy)]
pub struct UploadLimits {
    /// Checked on the file's content, never on its name.
    pub extensions: &'static [&'static str],
    pub max_kilobytes: usize,
    /// The longest side an image may have, in pixels; `None` for a field that takes no image.
    pub max_dimension: Option<u32>,
}

impl UploadLimits {
    /// The MIME types of `extensions` the browser may report, each once, as eraCms PHP `MediaUploadConstraints::accept`.
    pub fn accept(&self) -> Vec<&'static str> {
        let mut accept = Vec::new();
        for mime_type in self.extensions.iter().flat_map(|extension| mime_types(extension)) {
            if !accept.contains(mime_type) {
                accept.push(*mime_type);
            }
        }
        accept
    }
}

/// The MIME types a browser may report for each extension an upload field can take.
const MIME_TYPES: [(&str, &[&str]); 8] = [
    ("jpeg", &["image/jpeg"]),
    ("jpg", &["image/jpeg"]),
    ("png", &["image/png"]),
    ("gif", &["image/gif"]),
    ("webp", &["image/webp"]),
    ("pdf", &["application/pdf"]),
    ("zip", &["application/zip", "application/x-zip-compressed"]),
    ("doc", &["application/msword"]),
];

/// Refuses an extension no upload field can take, as eraCms PHP "Unsupported media extension".
pub fn mime_types(extension: &str) -> &'static [&'static str] {
    MIME_TYPES
        .iter()
        .find(|(known, _)| *known == extension)
        .map(|(_, mime_types)| *mime_types)
        .unwrap_or_else(|| panic!("unsupported media extension {extension}"))
}

pub const DOCUMENTS: UploadLimits = UploadLimits {
    extensions: &["pdf", "zip", "doc"],
    max_kilobytes: 2048,
    max_dimension: None,
};

pub const IMAGES: UploadLimits = UploadLimits {
    extensions: &["jpeg", "jpg", "png", "gif", "webp"],
    max_kilobytes: 2048,
    max_dimension: Some(3000),
};

/// An image variant the admin or the website shows, after a preset of eraCms PHP `config/eraCms/image.php`: always a
/// JPEG on a white matte, never larger than the original.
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

/// The image the preview dialog shows, and the featured News card.
pub const MEDIUM: ImagePreset = ImagePreset {
    name: "medium",
    width: 1024,
    height: None,
    quality: 60,
};

/// The image of a News card, the `defaults` preset of eraCms PHP.
pub const CARD: ImagePreset = ImagePreset {
    name: "card",
    width: 640,
    height: Some(480),
    quality: 70,
};

/// The thumbnail of the latest News beside a News.
pub const SMALL: ImagePreset = ImagePreset {
    name: "small",
    width: 128,
    height: Some(96),
    quality: 60,
};

/// The image at the top of a News.
pub const LARGE: ImagePreset = ImagePreset {
    name: "large",
    width: 1920,
    height: None,
    quality: 60,
};

/// An image of a page's grid.
pub const THUMBNAIL: ImagePreset = ImagePreset {
    name: "thumbnail",
    width: 600,
    height: Some(400),
    quality: 70,
};

/// Every preset an image may have a cached variant of, all deleted with it.
pub const IMAGE_PRESETS: [ImagePreset; 6] = [ADMIN, MEDIUM, CARD, SMALL, LARGE, THUMBNAIL];
