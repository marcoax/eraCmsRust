//! An image the Admin User cropped in the browser, posted with the save as a data URI, as eraCms PHP
//! `CroppedImageUpload`: nothing is cropped here, the content is only distrusted.

use std::io::Cursor;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use image::{ImageFormat, ImageReader};
use laravel::validation::{Field, RuleError, ValidationRule};
use percent_encoding::percent_decode_str;

use crate::config::media::{self as limits, UploadLimits};

/// The name a crop posted without one is stored under.
const DEFAULT_NAME: &str = "image";
const BASE64_SUFFIX: &str = ";base64";
const NAME_PARAMETER: &str = "name=";

/// A crop whose type, content, size and dimensions agree with the image limits.
#[derive(Debug)]
pub struct CroppedImage {
    /// The name of the file the Admin User cropped, from the data URI's `name` parameter.
    pub name: String,
    pub extension: &'static str,
    pub mime_type: &'static str,
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

impl CroppedImage {
    /// Reads `data:image/<type>[;name=<file name>];base64,<content>`; `None` for anything else, or a content the
    /// `limits` refuse.
    pub fn parse(data: &str, limits: UploadLimits) -> Option<CroppedImage> {
        let (header, content) = data.strip_prefix("data:")?.split_once(',')?;
        let mut parameters = header.strip_suffix(BASE64_SUFFIX)?.split(';');
        let mime_type = parameters.next()?;
        let name = parameters
            .find_map(|parameter| parameter.strip_prefix(NAME_PARAMETER))
            .map(|name| percent_decode_str(name).decode_utf8_lossy().into_owned())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| DEFAULT_NAME.to_owned());

        let format = ImageFormat::from_mime_type(mime_type)?;
        let extension = *format.extensions_str().first()?;
        if !format
            .extensions_str()
            .iter()
            .any(|extension| limits.extensions.contains(extension))
        {
            return None;
        }
        // Base64 takes four characters for three bytes: a content too long is refused before it is decoded.
        if content.len() / 4 * 3 > limits.max_kilobytes * 1024 + 2 {
            return None;
        }
        let bytes = STANDARD.decode(content).ok()?;
        if bytes.len() > limits.max_kilobytes * 1024 || image::guess_format(&bytes).ok()? != format {
            return None;
        }
        let (width, height) = ImageReader::with_format(Cursor::new(&bytes), format)
            .into_dimensions()
            .ok()?;
        if limits
            .max_dimension
            .is_some_and(|max_dimension| width.max(height) > max_dimension)
        {
            return None;
        }

        Some(CroppedImage {
            name,
            extension,
            mime_type: format.to_mime_type(),
            bytes,
            width,
            height,
        })
    }

    /// The crop of an Admin Section's image field, checked against the image limits.
    pub fn of_image(data: &str) -> Option<CroppedImage> {
        Self::parse(data, limits::IMAGES)
    }
}

/// A posted crop that `CroppedImage::of_image` reads.
pub struct ValidCrop;

impl ValidationRule for ValidCrop {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            None => Ok(()),
            Some(data) if CroppedImage::of_image(data).is_some() => Ok(()),
            Some(_) => Err(field.reject("cropper.invalid")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(width: u32, height: u32) -> String {
        let mut bytes = Vec::new();
        image::RgbImage::new(width, height)
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .unwrap();
        format!("data:image/png;name=my%20photo.png;base64,{}", STANDARD.encode(bytes))
    }

    #[test]
    fn reads_a_crop_with_its_name_and_dimensions() {
        let crop = CroppedImage::of_image(&png(40, 30)).unwrap();

        assert_eq!((crop.name.as_str(), crop.extension), ("my photo.png", "png"));
        assert_eq!((crop.width, crop.height), (40, 30));
    }

    #[test]
    fn refuses_a_content_that_is_not_the_declared_image() {
        let jpeg_declared = png(4, 4).replace("image/png", "image/jpeg");
        let text = format!("data:image/png;base64,{}", STANDARD.encode("hello"));

        for data in [
            jpeg_declared.as_str(),
            text.as_str(),
            "data:image/png;base64,***",
            "hello",
        ] {
            assert!(CroppedImage::of_image(data).is_none(), "{data}");
        }
    }

    #[test]
    fn refuses_an_image_over_the_limits() {
        let limits = UploadLimits {
            max_dimension: Some(20),
            ..limits::IMAGES
        };

        assert!(CroppedImage::parse(&png(21, 10), limits).is_none());
        assert!(CroppedImage::parse(&png(20, 10), limits).is_some());
    }
}
