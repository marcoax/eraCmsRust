//! What the website draws of a record's media, after eraCms PHP `app/View/Components/Website/Media/`.

use serde::Serialize;

use crate::config::media::{MEDIUM, THUMBNAIL};
use crate::models::{
    DOCS, Domain, IMAGE_CATEGORY_DOMAIN, IMAGES, MEDIA_GALLERY_CATEGORY, Media, MediaTranslation, drop_blank,
    gallery_of,
};

/// The single media of the side column.
#[derive(Default)]
pub(crate) struct SideMedia {
    pub video: Option<String>,
    pub carousel: Vec<Slide>,
    pub image: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct Slide {
    src: String,
    alt: String,
}

#[derive(Serialize)]
pub(crate) struct GalleryImage {
    src: String,
    thumbnail: String,
    title: Option<String>,
    alt: String,
}

#[derive(Serialize)]
pub(crate) struct DocumentLink {
    href: String,
    extension: String,
    title: String,
    description: Option<String>,
}

/// The active Gallery Media of one record in their saved order, with their texts in one Website Locale alone.
pub(crate) struct Gallery {
    media: Vec<Media>,
    locale: String,
}

impl Gallery {
    pub(crate) async fn of(section: &str, record: u64, locale: &str) -> laravel::Result<Self> {
        let mut media = gallery_of(section, record)
            .filter(Media::is_active.eq(true))
            .with(Media::translations)
            .get()
            .await?;
        media.sort_by_key(|media| (media.sort, media.id));

        Ok(Self {
            media,
            locale: locale.to_owned(),
        })
    }

    /// Every image, whatever its category, as a slide of the carousel.
    pub(crate) async fn slides(&self) -> laravel::Result<Vec<Slide>> {
        let mut slides = Vec::new();
        for media in self.images() {
            if let Some(src) = media.variant_url(MEDIUM).await {
                slides.push(Slide {
                    src,
                    alt: self.alt(media),
                });
            }
        }

        Ok(slides)
    }

    /// The images of the `media gallery` category, none when the category does not exist.
    pub(crate) async fn grid(&self) -> laravel::Result<Vec<GalleryImage>> {
        let category = Domain::query()
            .filter(Domain::domain.eq(IMAGE_CATEGORY_DOMAIN) & Domain::value.eq(MEDIA_GALLERY_CATEGORY))
            .first()
            .await?;
        let Some(category) = category else {
            return Ok(Vec::new());
        };
        let mut images = Vec::new();
        for media in self
            .images()
            .filter(|media| media.media_category_id == Some(category.id))
        {
            if let Some(thumbnail) = media.variant_url(THUMBNAIL).await {
                images.push(GalleryImage {
                    src: media.url().await?,
                    thumbnail,
                    title: self.title(media),
                    alt: self.alt(media),
                });
            }
        }

        Ok(images)
    }

    /// The documents meant for this Website Locale or for all of them.
    pub(crate) async fn documents(&self) -> laravel::Result<Vec<DocumentLink>> {
        let mut documents = Vec::new();
        let listed = self.media.iter().filter(|media| {
            media.collection_name == DOCS && media.lang.as_ref().is_none_or(|lang| *lang == self.locale)
        });
        for media in listed {
            documents.push(DocumentLink {
                href: media.url().await?,
                extension: media.file_ext.clone(),
                title: self.title(media).unwrap_or_else(|| media.name().to_owned()),
                description: self
                    .text(media)
                    .and_then(|text| drop_blank(text.description.as_deref()))
                    .map(str::to_owned),
            });
        }

        Ok(documents)
    }

    fn images(&self) -> impl Iterator<Item = &Media> {
        self.media.iter().filter(|media| media.collection_name == IMAGES)
    }

    fn text<'a>(&self, media: &'a Media) -> Option<&'a MediaTranslation> {
        media.translations.iter().find(|text| text.locale == self.locale)
    }

    fn title(&self, media: &Media) -> Option<String> {
        drop_blank(self.text(media).map(|text| text.title.as_str())).map(str::to_owned)
    }

    fn alt(&self, media: &Media) -> String {
        self.text(media)
            .and_then(|text| drop_blank(text.alt.as_deref()))
            .unwrap_or_default()
            .to_owned()
    }
}
