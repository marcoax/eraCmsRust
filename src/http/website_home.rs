//! The parts of the Home below and around its Article. Each is read in one Website Locale without fallback: a record
//! without a text there is left out.

use laravel::model::Relation;
use serde::Serialize;

use crate::config::media::{CARD, LARGE};
use crate::config::website_locales::WebsiteLocales;
use crate::http::website_news::{self, NewsCard};
use crate::models::{
    Article, ArticleTranslation, HpSlider, HpSliderTranslation, Media, Metric, News, NewsBuilder, PageLink, Setting,
    SortedBuilder, StatusBuilder, Tag, TranslationBuilder, drop_blank,
};

const SLIDER_TYPE: &str = "HP_SLIDER_TYPE";
const SLIDER_SORT: &str = "home:hpslider.sort";
/// Where the videos of the home are served from.
const VIDEO_REPOSITORY: &str = "/media/video/";
/// These pages are found by their slug in the Primary Locale.
const ABOUT_SLUG_ITALIAN: &str = "azienda";
const ABOUT_SLUG: &str = "company";
const BANNER_SLUG: &str = "call-to-action-banner";
const LATEST_NEWS: u64 = 3;
const NEWS_EXCERPT: usize = 120;

#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "kebab-case")]
enum SliderType {
    KenBurns,
    Swiper,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Slider {
    r#type: SliderType,
    slides: Vec<Slide>,
    #[serde(skip_serializing_if = "Option::is_none")]
    video_url: Option<String>,
}

#[derive(Serialize)]
struct Slide {
    id: u64,
    title: String,
    /// Sanitized rich text.
    description: Option<String>,
    image: Option<String>,
    button: Option<Button>,
}

#[derive(Serialize)]
struct Button {
    href: String,
    /// Without one the page writes its own "Continue".
    label: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct HomeMetric {
    id: u64,
    value: i32,
    unit: Option<String>,
    title: String,
}

/// An Article drawn as a part of the Home: About and the final banner.
#[derive(Serialize)]
pub(crate) struct Feature {
    title: String,
    subtitle: Option<String>,
    /// Sanitized rich text.
    description: Option<String>,
    image: Option<String>,
    button: Option<Button>,
}

/// The active Home Sliders titled in this locale. `home` is the Home Article, whose video every slide links to.
pub(crate) async fn slider(locale: &str, home: u64) -> laravel::Result<Option<Slider>> {
    let sliders = HpSlider::query().active().with(HpSlider::translations).get().await?;
    let mut titled: Vec<(HpSlider, HpSliderTranslation)> = sliders
        .into_iter()
        .filter_map(|slider| {
            let text = slider
                .translations
                .iter()
                .find(|text| text.locale == locale && drop_blank(Some(&text.title)).is_some())?
                .clone();
            Some((slider, text))
        })
        .collect();
    if titled.is_empty() {
        return Ok(None);
    }
    sort_slides(&mut titled, Setting::filled(SLIDER_SORT).await?.as_deref());

    let mut slides = Vec::new();
    for (slider, text) in titled {
        let button = match drop_blank(text.link.as_deref()) {
            Some(link) => PageLink::address(link, locale).await?,
            None => None,
        };
        slides.push(Slide {
            id: slider.id,
            image: image(slider.image_media_id).await?,
            button: button.map(|href| Button {
                href,
                label: drop_blank(text.btn_title.as_deref()).map(str::to_owned),
            }),
            description: drop_blank(text.description.as_deref()).map(str::to_owned),
            title: text.title,
        });
    }

    let video = Article::find(home).await?.and_then(|article| article.video);
    Ok(Some(Slider {
        r#type: match Setting::filled(SLIDER_TYPE).await?.as_deref() {
            Some("swiper") => SliderType::Swiper,
            _ => SliderType::KenBurns,
        },
        slides,
        video_url: drop_blank(video.as_deref()).map(|video| format!("{VIDEO_REPOSITORY}{video}")),
    }))
}

/// By the field the Setting names, ties by id. An unknown name orders by position, a missing one first.
fn sort_slides(slides: &mut [(HpSlider, HpSliderTranslation)], field: Option<&str>) {
    match field {
        Some("id") => slides.sort_by_key(|(slider, _)| slider.id),
        Some("title") => slides.sort_by_cached_key(|(slider, text)| (text.title.to_lowercase(), slider.id)),
        Some("created_at") => slides.sort_by_key(|(slider, _)| (slider.created_at, slider.id)),
        Some("updated_at") => slides.sort_by_key(|(slider, _)| (slider.updated_at, slider.id)),
        _ => slides.sort_by_key(|(slider, _)| (slider.sort, slider.id)),
    }
}

pub(crate) async fn metrics(locale: &str) -> laravel::Result<Vec<HomeMetric>> {
    let metrics = Metric::query()
        .sorted()
        .order_by(Metric::id)
        .with(Metric::translations)
        .get()
        .await?;

    Ok(metrics
        .into_iter()
        .filter_map(|metric| {
            let title = metric.translations.iter().find(|text| text.locale == locale)?;
            Some(HomeMetric {
                id: metric.id,
                value: metric.value,
                title: drop_blank(Some(&title.title))?.to_owned(),
                unit: metric.unit,
            })
        })
        .collect())
}

pub(crate) async fn about(locale: &str) -> laravel::Result<Option<Feature>> {
    let slug = if laravel::config().section::<WebsiteLocales>().primary == "it" {
        ABOUT_SLUG_ITALIAN
    } else {
        ABOUT_SLUG
    };
    let Some(text) = ArticleTranslation::page_by_primary_slug(locale, slug).await? else {
        return Ok(None);
    };
    let href = text.page_path();

    feature(text, href).await.map(Some)
}

/// The button follows the Article's `link`, where About leads to its own page.
pub(crate) async fn banner(locale: &str) -> laravel::Result<Option<Feature>> {
    let Some(text) = ArticleTranslation::page_by_primary_slug(locale, BANNER_SLUG).await? else {
        return Ok(None);
    };
    let link = Article::find(text.article_id).await?.and_then(|article| article.link);
    let href = match drop_blank(link.as_deref()) {
        Some(link) => PageLink::address(link, locale).await?,
        None => None,
    };

    feature(text, href).await.map(Some)
}

async fn feature(text: ArticleTranslation, href: Option<String>) -> laravel::Result<Feature> {
    let article = Article::find(text.article_id).await?;

    Ok(Feature {
        image: image(article.and_then(|article| article.image_media_id)).await?,
        button: href.map(|href| Button {
            href,
            label: drop_blank(text.menu_title.as_deref()).map(str::to_owned),
        }),
        subtitle: drop_blank(text.subtitle.as_deref()).map(str::to_owned),
        description: drop_blank(text.description.as_deref()).map(str::to_owned),
        title: text.title,
    })
}

pub(crate) async fn latest_news(locale: &str) -> laravel::Result<Vec<NewsCard>> {
    let news = News::query()
        .published(locale)?
        .newest_first()
        .with_locale(locale)
        .with(News::tags.with(Tag::translations))
        .limit(LATEST_NEWS)
        .get()
        .await?;

    website_news::cards(&news, locale, |_| (CARD, NEWS_EXCERPT)).await
}

async fn image(id: Option<u64>) -> laravel::Result<Option<String>> {
    let Some(id) = id else { return Ok(None) };

    Ok(match Media::find(id).await? {
        Some(media) => media.variant_url(LARGE).await,
        None => None,
    })
}
