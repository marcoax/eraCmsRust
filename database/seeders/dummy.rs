//! The Dummy profile: the pages, the Example, the Socials, the Metrics, the Tags, the Widgets, the FAQs, the News,
//! the home slide, the Categories, the Projects and the Products of eraCms PHP `db/era_install.sql`, limited to what
//! this port offers.

use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::validation::Sometimes::Present;
use serde::Serialize;
use serde_json::{Value, json};

use super::{GALLERY_CATEGORIES, HOME_TITLE, refuse_production, skeleton};
use crate::admin_form::AdminSection;
use crate::config::website_locales::WebsiteLocales;
use crate::models::{
    Article, ArticleInput, ArticleTextInput, ArticleTranslation, Category, CategoryTranslation, Domain,
    DomainTranslation, Example, ExampleInput, ExampleTextInput, Faq, FaqTranslation, GalleryUpload, HOME_SLUG,
    HpSlider, HpSliderTranslation, IMAGE_CATEGORY_DOMAIN, MEDIA_GALLERY_CATEGORY, Media, Metric, MetricTranslation,
    News, NewsTranslation, Product, ProductTranslation, Project, ProjectTranslation, Social, Tag, TagTranslation,
    UploadField, Widget, WidgetTranslation, sent, value_or_none,
};
use laravel::time::civil::date;

struct Page {
    en: Text,
    it: Text,
}

struct Text {
    slug: &'static str,
    title: &'static str,
    subtitle: &'static str,
    description: &'static str,
}

const HOME: Page = Page {
    en: Text {
        slug: HOME_SLUG,
        title: "Welcome to eraCms",
        subtitle: "Multilingual websites, one admin panel",
        description: "<p>Build multilingual websites and manage pages and media from one admin panel.</p>\
            <p>This is the sample <strong>Home</strong>: edit it or unpublish it in the admin to see this page \
            change.</p>",
    },
    it: Text {
        slug: HOME_SLUG,
        title: "Benvenuti in eraCms",
        subtitle: "Siti multilingua, un unico pannello",
        description: "<p>Crea siti multilingua e gestisci pagine e media da un unico pannello di \
            amministrazione.</p><p>Questa è la <strong>Home</strong> di esempio: modificala o ritira la pubblicazione \
            nell’amministrazione per vedere cambiare la pagina.</p>",
    },
};

const ABOUT: Page = Page {
    en: Text {
        slug: "company",
        title: "About eraCms",
        subtitle: "The project",
        description: "<p>eraCms is an open-source foundation for building websites with Laravel. Use the admin panel \
            to organize pages and subpages and to manage their translations.</p><p>This site shows eraCms in \
            action.</p>",
    },
    it: Text {
        slug: "azienda",
        title: "Il progetto",
        subtitle: "eraCms",
        description: "<p>eraCms è una base open source per sviluppare siti con Laravel. Dal pannello di \
            amministrazione puoi organizzare pagine e sottopagine e gestire le traduzioni.</p><p>Questo sito mostra \
            eraCms in pratica.</p>",
    },
};

const GETTING_STARTED: Page = Page {
    en: Text {
        slug: "getting-started",
        title: "Getting started",
        subtitle: "Install eraCms",
        description: "<p>Configure an empty database in <code>.env</code>, then run:</p>\
            <p><code>laravel eracms:install</code></p>\
            <p>The command creates the tables, the First Administrator and, when you choose the Dummy profile, this \
            sample content.</p>",
    },
    it: Text {
        slug: "per-iniziare",
        title: "Per iniziare",
        subtitle: "Installare eraCms",
        description: "<p>Configura un database vuoto in <code>.env</code>, poi lancia:</p>\
            <p><code>laravel eracms:install</code></p>\
            <p>Il comando crea le tabelle, il primo amministratore e, se scegli il profilo Dummy, questi contenuti di \
            esempio.</p>",
    },
};

const WITH_IMAGE: Page = Page {
    en: Text {
        slug: "page-with-image",
        title: "Page with an image",
        subtitle: "",
        description: "<p>An image is attached to this page: open it in the admin to see it or replace it.</p>",
    },
    it: Text {
        slug: "pagina-con-immagine",
        title: "Pagina con immagine",
        subtitle: "",
        description: "<p>A questa pagina è allegata un’immagine: aprila nell’amministrazione per vederla o \
            sostituirla.</p>",
    },
};

const WITH_DOCUMENT: Page = Page {
    en: Text {
        slug: "page-with-document",
        title: "Page with a document",
        subtitle: "",
        description: "<p>A document is attached to this page: open it in the admin to download it or replace it.</p>",
    },
    it: Text {
        slug: "pagina-con-documento",
        title: "Pagina con documento",
        subtitle: "",
        description: "<p>A questa pagina è allegato un documento: aprila nell’amministrazione per scaricarlo o \
            sostituirlo.</p>",
    },
};

const PRIVACY: Page = Page {
    en: Text {
        slug: "privacy",
        title: "Privacy Policy",
        subtitle: "",
        description: "<p>This is a sample text: replace it with the privacy policy of your site.</p>",
    },
    it: Text {
        slug: "privacy",
        title: "Informativa sulla privacy",
        subtitle: "",
        description: "<p>Questo è un testo di esempio: sostituiscilo con l’informativa del tuo sito.</p>",
    },
};

/// The Dummy profile: Skeleton with its Home filled in and Published, and connected sample content.
#[seeder(without_events)]
pub async fn dummy() -> laravel::Result<()> {
    refuse_production()?;
    skeleton().await?;

    let mut home = untouched_home().await?;
    let input = ArticleInput {
        is_active: true,
        ..HOME.article_input()
    };
    home.revise(input).await?;

    let about = sample_page(&ABOUT, 100, |input| input.top_menu = Some(true)).await?;
    let getting_started = sample_page(&GETTING_STARTED, 110, |input| input.parent_id = Some(about.id)).await?;

    let image = Media::store_bytes(
        "sample-hills.jpg",
        include_bytes!("media/sample-hills.jpg"),
        "image/jpeg",
        UploadField::image("articles"),
    )
    .await?;
    let with_image = sample_page(&WITH_IMAGE, 120, |input| {
        input.parent_id = Some(about.id);
        input.image_media_id = Some(image.id);
    })
    .await?;

    let document = Media::store_bytes(
        "sample-page-document.pdf",
        include_bytes!("media/sample-page-document.pdf"),
        "application/pdf",
        UploadField::document("articles"),
    )
    .await?;
    let with_document = sample_page(&WITH_DOCUMENT, 130, |input| {
        input.parent_id = Some(about.id);
        input.doc_media_id = Some(document.id);
    })
    .await?;

    sample_page(&PRIVACY, 2200, |input| input.top_menu = Some(false)).await?;

    sample_example(&about, &getting_started, &[&with_image, &with_document]).await?;
    sample_socials().await?;
    sample_metrics().await?;
    sample_tags().await?;
    sample_widgets().await?;
    sample_faqs().await?;
    sample_news().await?;
    sample_hp_slider(&about).await?;
    let categories = sample_categories().await?;
    sample_projects(&categories).await?;
    sample_products(&categories).await?;
    sample_galleries(&about).await
}

/// A gallery for one page and one project.
async fn sample_galleries(about: &Article) -> laravel::Result<()> {
    let media_gallery = Domain::query()
        .filter(Domain::domain.eq(IMAGE_CATEGORY_DOMAIN) & Domain::value.eq(MEDIA_GALLERY_CATEGORY))
        .sole()
        .await?;
    let project = Project::query().order_by(Project::id).first_or_fail().await?;
    let page = (Article::SECTION, "articles", about.id);
    let project = (Project::SECTION, "projects", project.id);
    let images: [(_, _, &[u8], _, _); 3] = [
        (
            page,
            "sample-hills.jpg",
            include_bytes!("media/sample-hills.jpg"),
            "image/jpeg",
            Some(media_gallery.id),
        ),
        (
            page,
            "sample-lake.png",
            include_bytes!("media/sample-lake.png"),
            "image/png",
            None,
        ),
        (
            project,
            "sample-lake.png",
            include_bytes!("media/sample-lake.png"),
            "image/png",
            None,
        ),
    ];
    for ((section, table, record), name, bytes, mime_type, category) in images {
        let owner = GalleryUpload {
            section,
            table,
            record,
            category,
        };
        Media::store_gallery_bytes(name, bytes, mime_type, UploadField::image(section), owner).await?;
    }
    for (section, table, record) in [page, project] {
        let owner = GalleryUpload {
            section,
            table,
            record,
            category: None,
        };
        Media::store_gallery_bytes(
            "sample-page-document.pdf",
            include_bytes!("media/sample-page-document.pdf"),
            "application/pdf",
            UploadField::document(section),
            owner,
        )
        .await?;
    }

    Ok(())
}

/// Dummy overwrites the Home, so run by name it must not meet content an operator wrote.
async fn untouched_home() -> laravel::Result<Article> {
    let mut articles = Article::query().get().await?;
    let texts = ArticleTranslation::query().get().await?;
    let mut untouched = articles.len() == 1
        && holds_only(&articles[0], json!({ "sort": 0, "top_menu": true }))?
        && !Example::query().exists().await?
        && !Social::query().exists().await?
        && !Metric::query().exists().await?
        && !Widget::query().exists().await?
        && !News::query().exists().await?
        && !HpSlider::query().exists().await?
        && !Category::query().exists().await?
        && !Project::query().exists().await?
        && !Product::query().exists().await?
        && !Media::query().exists().await?
        && untouched_domains().await?;
    for text in &texts {
        untouched &= holds_only(text, json!({ "title": HOME_TITLE, "slug": HOME_SLUG }))?;
    }
    if !untouched {
        return Err(laravel::Error::msg(
            "the Dummy profile only extends an untouched Skeleton; reinstall with `eracms:install --force`, \
             which deletes the data",
        ));
    }

    Ok(articles.remove(0))
}

/// Whether the only Domain Values are the gallery categories, as Skeleton makes them.
async fn untouched_domains() -> laravel::Result<bool> {
    let domains = Domain::query().order_by(Domain::sort).get().await?;
    if domains.len() != GALLERY_CATEGORIES.len() {
        return Ok(false);
    }
    let locales = laravel::config().section::<WebsiteLocales>().locales.len();
    for (domain, (value, title, sort)) in domains.iter().zip(GALLERY_CATEGORIES) {
        let titles = DomainTranslation::query()
            .filter(DomainTranslation::domain_id.eq(domain.id))
            .pluck(DomainTranslation::title)
            .await?;
        if domain.domain != IMAGE_CATEGORY_DOMAIN
            || domain.value != value
            || domain.sort != sort
            || !domain.is_active
            || titles != vec![title; locales]
        {
            return Ok(false);
        }
    }

    Ok(true)
}

/// Whether `content` are the only values of `record`, every other field being null or `false`. Reading all its fields
/// covers the ones added later too.
fn holds_only(record: &impl Serialize, content: Value) -> laravel::Result<bool> {
    let mut values = serde_json::to_value(record)?;
    if let Some(values) = values.as_object_mut() {
        values.retain(|field, value| {
            !["id", "article_id", "locale", "created_at", "updated_at"].contains(&field.as_str())
                && !matches!(value, Value::Null | Value::Bool(false))
        });
    }

    Ok(values == content)
}

async fn sample_page(page: &Page, sort: i32, change: impl FnOnce(&mut ArticleInput)) -> laravel::Result<Article> {
    let mut input = ArticleInput {
        is_active: true,
        sort: Some(sort),
        ..page.article_input()
    };
    change(&mut input);

    Article::compose(input).await
}

impl Page {
    fn text(&self, locale: &str) -> &Text {
        if locale == "it" { &self.it } else { &self.en }
    }

    fn article_input(&self) -> ArticleInput {
        let config = laravel::config();
        let locales = config.section::<WebsiteLocales>();
        let primary = self.text(&locales.primary);
        let text = primary.article_text();

        ArticleInput {
            slug: text.slug,
            subtitle: text.subtitle,
            description: text.description,
            secondary: locales.secondary().map(|locale| self.text(locale).article_text()),
            ..ArticleInput::titled(primary.title)
        }
    }
}

impl Text {
    fn article_text(&self) -> ArticleTextInput {
        ArticleTextInput {
            slug: sent(self.slug),
            title: sent(self.title),
            subtitle: Present((!self.subtitle.is_empty()).then(|| self.subtitle.into())),
            description: sent(self.description),
            ..Default::default()
        }
    }
}

async fn sample_example(about: &Article, getting_started: &Article, others: &[&Article]) -> laravel::Result<()> {
    let spec = Example::field_spec();
    let image = Media::store_bytes(
        "sample-lake.png",
        include_bytes!("media/sample-lake.png"),
        "image/png",
        spec.get("image_media_id").expect("Example's image field"),
    )
    .await?;
    let document = Media::store_bytes(
        "sample-example-document.pdf",
        include_bytes!("media/sample-example-document.pdf"),
        "application/pdf",
        spec.get("doc_media_id").expect("Example's document field"),
    )
    .await?;
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let primary = example_text(&locales.primary);
    let title = value_or_none(primary.title).expect("sample text has a title");

    let input = ExampleInput {
        article_id: Some(about.id),
        article_2_id: Some(getting_started.id),
        example_articles: [about, getting_started]
            .iter()
            .chain(others)
            .map(|article| article.id)
            .collect(),
        date: sent("03-06-2026"),
        date_start: Some("26-06-2026".into()),
        date_end: Some("30-06-2026".into()),
        time: sent("10:30"),
        lat: Some("45.612310".into()),
        lng: Some("9.694187".into()),
        color: sent("#3b486c"),
        image_media_id: Some(image.id),
        doc_media_id: Some(document.id),
        sort: Some(10),
        is_active: true,
        slug: primary.slug,
        description: primary.description,
        description_2: primary.description_2,
        secondary: locales.secondary().map(example_text),
        ..ExampleInput::titled(&title)
    };
    Example::save_form(None, input).await?;

    Ok(())
}

fn example_text(locale: &str) -> ExampleTextInput {
    let (slug, title, description, description_2) = if locale == "it" {
        (
            "esempio-dei-tipi-di-campo",
            "Esempio dei tipi di campo",
            "Un record di esempio che mostra i tipi di campo dell’amministrazione.",
            "<p>Un secondo campo, di testo formattato.</p>",
        )
    } else {
        (
            "field-types-example",
            "Field types example",
            "An example record that shows the admin field types.",
            "<p>A second field, of rich text.</p>",
        )
    };

    ExampleTextInput {
        slug: sent(slug),
        title: sent(title),
        description: sent(description),
        description_2: sent(description_2),
        ..Default::default()
    }
}

/// The four Socials of the PHP dump, the first two inactive as there.
async fn sample_socials() -> laravel::Result<()> {
    let socials = [
        ("facebook", "facebook", "http://www.facebook.com", 10, false),
        ("Twitter", "twitter", "https://x.com", 20, false),
        (
            "GitHub repository",
            "github",
            "https://github.com/marcoax/eraCmsRust",
            30,
            true,
        ),
        (
            "Bugs and proposals",
            "github-alt",
            "https://github.com/marcoax/eraCmsRust/issues",
            40,
            true,
        ),
    ];
    for (title, icon, link, sort, is_active) in socials {
        create!(Social {
            title: title,
            icon: Some(icon.to_owned()),
            link: Some(link.to_owned()),
            sort: Some(sort),
            is_active: is_active
        })
        .await?;
    }

    Ok(())
}

/// The three Metrics of the PHP dump, titled in each Website Locale.
async fn sample_metrics() -> laravel::Result<()> {
    let metrics = [
        (
            100,
            Some("+"),
            10,
            "websites built with eraCms",
            "siti realizzati con eraCms",
        ),
        (13, None, 20, "Laravel framework", "Framework Laravel"),
        (8, Some(".5"), 30, "PHP minimum version", "Versione minima di PHP"),
    ];
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    for (value, unit, sort, en, it) in metrics {
        let metric = create!(Metric {
            value: value,
            unit: unit.map(str::to_owned),
            sort: Some(sort),
            is_active: true
        })
        .await?;
        for locale in std::iter::once(locales.primary.as_str()).chain(locales.secondary()) {
            create!(MetricTranslation {
                metric_id: metric.id,
                locale: locale,
                title: if locale == "it" { it } else { en }
            })
            .await?;
        }
    }

    Ok(())
}

async fn sample_tags() -> laravel::Result<()> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    for (slug, en, it) in [
        ("tag", "Tag", "Tag"),
        ("php", "PHP", "Php"),
        ("artisan", "Artisan", "Artisan"),
        ("e-commerce", "E-commerce", "E-commerce"),
        ("eracms", "eraCms", "eraCms"),
    ] {
        let tag = create!(Tag {
            slug: Some(slug.to_owned())
        })
        .await?;
        for locale in &locales.locales {
            create!(TagTranslation {
                tag_id: tag.id,
                locale: locale,
                title: if locale == "it" { it } else { en },
            })
            .await?;
        }
    }
    Ok(())
}

/// The three Widgets of the PHP dump, titled in each Website Locale. The sample image `fragole.webp` is not in the
/// dump and the form upload waits for #158, so the first Widget has no image here.
async fn sample_widgets() -> laravel::Result<()> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let widgets = [
        (
            "modal-promo",
            true,
            Some(date(2026, 8, 14)),
            Some(date(2026, 8, 14)),
            10,
            (
                "Welcome to the eraCms demo",
                Some("Demo Store"),
                Some("Discover offer"),
                "<p>This popup appears once per visitor. Manage it from Widgets in the admin panel.</p>",
                Some("5"),
            ),
            (
                "Benvenuto nella demo di eraCms",
                Some("Store demo"),
                Some("Scopri l'offerta"),
                "<p>Questo popup compare una sola volta per visitatore. Si gestisce da Widget nel pannello.</p>",
                Some("5"),
            ),
        ),
        (
            "shop-banner",
            false,
            None,
            None,
            20,
            (
                "Demo store",
                None,
                None,
                "<p>This is a demo store: you can add items to the cart, no real purchases are made.</p>",
                None,
            ),
            (
                "Store demo",
                None,
                None,
                "<p>Questo è uno Store dimostrativo: puoi aggiungere articoli al carrello, nessun acquisto è reale.</p>",
                None,
            ),
        ),
        (
            "min-order-amount-banner",
            false,
            None,
            None,
            30,
            ("Min order amount", None, None, "<p>Min order amount:</p>", None),
            (
                "Minimo import per l'ordine",
                None,
                None,
                "<p>Min importo per l'ordine:</p>",
                None,
            ),
        ),
    ];

    for (code, is_one_time, date_start, date_end, sort, en, it) in widgets {
        let widget = create!(Widget {
            code: Some(code.to_owned()),
            is_active: true,
            is_one_time: is_one_time,
            date_start: date_start,
            date_end: date_end,
            sort: Some(sort),
        })
        .await?;
        for locale in &locales.locales {
            let (title, subtitle, btn_title, description, link) = if locale == "it" { it } else { en };
            create!(WidgetTranslation {
                widget_id: widget.id,
                locale: locale,
                title: title,
                subtitle: subtitle,
                btn_title: btn_title,
                description: description,
                link: link,
            })
            .await?;
        }
    }

    Ok(())
}

/// Two of the four FAQs of the PHP dump, rewritten for this port: the others are about the store and the PHP module
/// generator.
async fn sample_faqs() -> laravel::Result<()> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let faqs = [
        (
            10,
            (
                "What is eraCms used for?",
                "<p>eraCms is a CMS for multilingual websites built with Laravel for Rust. From one admin panel you manage pages, media, translations and SEO data.</p>",
            ),
            (
                "A cosa serve eraCms?",
                "<p>eraCms è un CMS per siti multilingua sviluppati con Laravel for Rust. Da un unico pannello gestisci pagine, media, traduzioni e dati SEO.</p>",
            ),
        ),
        (
            20,
            (
                "What do I need to install eraCms?",
                "<p>You need Rust, Node.js and PostgreSQL. The <a href=\"https://github.com/marcoax/eraCmsRust/blob/main/README.md\">installation guide</a> explains the steps.</p>",
            ),
            (
                "Quali sono i requisiti per installare eraCms?",
                "<p>Servono Rust, Node.js e PostgreSQL. La <a href=\"https://github.com/marcoax/eraCmsRust/blob/main/README.md\">guida all’installazione</a> spiega i passaggi.</p>",
            ),
        ),
    ];

    for (sort, en, it) in faqs {
        let faq = create!(Faq {
            sort: Some(sort),
            is_active: true,
        })
        .await?;
        for locale in &locales.locales {
            let (title, description) = if locale == "it" { it } else { en };
            create!(FaqTranslation {
                faq_id: faq.id,
                locale: locale,
                title: title,
                description: description,
            })
            .await?;
        }
    }

    Ok(())
}

/// The three News of the PHP dump, tagged as there, without their images, which are not in the dump.
async fn sample_news() -> laravel::Result<()> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let news = [
        (
            date(2026, 11, 10),
            None,
            Some(0),
            &[][..],
            (
                "how-the-eracms-homepage-is-built",
                "How the eraCms homepage is built",
                "<p>The homepage of this site is made of reusable parts: a slider, a page introduction, metrics, content blocks, a product carousel and a final banner.</p>\n<p>Each part reads its text from the admin panel: the slider from the Home slider module, metrics from Metrics, the blocks from the Home page. Changing a text never requires touching the template.</p>",
            ),
            (
                "come-e-costruita-la-home-di-eracms",
                "Come è costruita la Home di eraCms",
                "<p>La Home di questo sito è composta da parti riutilizzabili: uno slider, un’introduzione, le metriche, i blocchi di contenuto, un carosello prodotti e un banner finale.</p>\n<p>Ogni parte prende i testi dal pannello di amministrazione: lo slider dal modulo Slider Home, le metriche da Metriche, i blocchi dalla pagina Home. Per cambiare un testo non serve toccare il template.</p>",
            ),
        ),
        (
            date(2026, 11, 20),
            Some("3LXr89pMU2Q"),
            None,
            &["artisan", "php"][..],
            (
                "one-page-two-languages",
                "One page, two languages",
                "<p>Every page in eraCms has one version per language. In the admin panel the language selector switches between English and Italian on the same form.</p>\n<p>Each version has its own title, text, URL and SEO data. The language switcher on the site opens the matching version of the page you are reading.</p>",
            ),
            (
                "una-pagina-in-italiano-e-inglese",
                "Una pagina in italiano e inglese",
                "<p>Ogni pagina di eraCms ha una versione per lingua. Nel pannello di amministrazione il selettore lingua passa dall’inglese all’italiano nello stesso modulo.</p>\n<p>Ogni versione ha titolo, testo, URL e dati SEO propri. Il selettore lingua del sito apre la versione corrispondente della pagina che stai leggendo.</p>",
            ),
        ),
        (
            date(2026, 12, 1),
            None,
            None,
            &["artisan", "php", "tag"][..],
            (
                "from-catalogue-to-cart",
                "From catalogue to cart",
                "<p>The demo store shows the path of a visitor: from a category to a product page, then to the cart.</p>\n<p>Products, categories and prices are managed in the admin panel. In this demo the journey ends at the cart: no real purchases are made.</p>",
            ),
            (
                "dal-catalogo-al-carrello",
                "Dal catalogo al carrello",
                "<p>Lo Store dimostrativo mostra il percorso di un visitatore: da una categoria alla scheda prodotto, poi al carrello.</p>\n<p>Prodotti, categorie e prezzi si gestiscono dal pannello di amministrazione. In questa demo il percorso si ferma al carrello: nessun acquisto è reale.</p>",
            ),
        ),
    ];

    for (published_at, video, sort, tags, en, it) in news {
        let news = create!(News {
            published_at: Some(published_at),
            video: video.map(str::to_owned),
            sort: sort,
            is_active: true,
        })
        .await?;
        for locale in &locales.locales {
            let (slug, title, description) = if locale == "it" { it } else { en };
            create!(NewsTranslation {
                news_id: news.id,
                locale: locale,
                title: title,
                subtitle: if locale == "it" {
                    "Articolo dimostrativo"
                } else {
                    "Sample article"
                },
                slug: slug,
                description: description,
                seo_title: title,
            })
            .await?;
        }
        let tags = Tag::query()
            .filter(Tag::slug.is_in(tags.iter().copied()))
            .pluck(Tag::id)
            .await?;
        news.tags().sync(&tags).await?;
    }

    Ok(())
}

/// The home slide of the PHP dump, naming this port. The dump does not ship its image, so it takes a sample one.
async fn sample_hp_slider(about: &Article) -> laravel::Result<()> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let image = Media::store_bytes(
        "sample-hills.jpg",
        include_bytes!("media/sample-hills.jpg"),
        "image/jpeg",
        UploadField::image(HpSlider::SECTION),
    )
    .await?;
    let slide = create!(HpSlider {
        image_media_id: Some(image.id),
        sort: Some(10),
        is_active: true,
    })
    .await?;

    let en = ("eraCms, the open-source CMS for Laravel", "About eraCms");
    let it = ("eraCms, il CMS open source per Laravel", "Il progetto");
    for locale in &locales.locales {
        let (title, btn_title) = if locale == "it" { it } else { en };
        create!(HpSliderTranslation {
            hp_slider_id: slide.id,
            locale: locale,
            title: title,
            description: "Open source · Laravel for Rust",
            link: Some(about.id.to_string()),
            btn_title: btn_title,
        })
        .await?;
    }

    Ok(())
}

/// The categories of the PHP dump, the last two inactive as there. It names the images of the first three without
/// shipping them, so each one takes a sample.
async fn sample_categories() -> laravel::Result<Vec<u64>> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let samples = [
        (
            ("website-kits", "Website kits"),
            ("kit-siti", "Kit per siti"),
            Some(HILLS),
        ),
        (
            ("portfolio-kits", "Portfolio kits"),
            ("kit-portfolio", "Kit portfolio"),
            Some(LAKE),
        ),
        (
            ("catalogue-kits", "Catalogue kits"),
            ("kit-catalogo", "Kit catalogo"),
            Some(HILLS),
        ),
        (("course", "Course"), ("corso", "Corso"), None),
        (("update", "Update"), ("aggiornamento", "Aggiornamento"), None),
    ];

    let mut categories = Vec::new();
    for (sort, (en, it, image)) in (10..).step_by(10).zip(samples) {
        let category = create!(Category {
            image_media_id: sample_image(Category::SECTION, image).await?,
            sort: Some(sort),
            is_active: image.is_some(),
        })
        .await?;
        for locale in &locales.locales {
            let ((slug, title), description) = if locale == "it" {
                (it, "<p>Categoria dimostrativa.</p>")
            } else {
                (en, "<p>Demo category.</p>")
            };
            create!(CategoryTranslation {
                category_id: category.id,
                locale: locale,
                title: title,
                slug: slug,
                description: image.map(|_| description.to_owned()),
            })
            .await?;
        }
        categories.push(category.id);
    }

    Ok(categories)
}

type SampleImage = (&'static str, &'static [u8], &'static str);

const HILLS: SampleImage = (
    "sample-hills.jpg",
    include_bytes!("media/sample-hills.jpg"),
    "image/jpeg",
);
const LAKE: SampleImage = ("sample-lake.png", include_bytes!("media/sample-lake.png"), "image/png");

async fn sample_image(section: &'static str, image: Option<SampleImage>) -> laravel::Result<Option<u64>> {
    let Some((name, bytes, mime)) = image else {
        return Ok(None);
    };

    Ok(Some(
        Media::store_bytes(name, bytes, mime, UploadField::image(section))
            .await?
            .id,
    ))
}

/// The projects of the PHP dump. It names their images without shipping them, so each one takes a sample.
async fn sample_projects(categories: &[u64]) -> laravel::Result<()> {
    const VIDEO: Option<&str> = Some("3LXr89pMU2Q");

    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let projects = [
        (
            Some(categories[0]),
            Some(HILLS),
            None,
            &["artisan", "e-commerce", "php", "tag"][..],
            ("fruit-farm-website", "Fruit farm website"),
            ("sito-di-unazienda-agricola", "Sito di un’azienda agricola"),
        ),
        (
            None,
            Some(LAKE),
            VIDEO,
            &["php", "tag"][..],
            ("cheese-shop-catalogue", "Cheese shop catalogue"),
            ("catalogo-di-un-caseificio", "Catalogo di un caseificio"),
        ),
        (
            None,
            Some(HILLS),
            None,
            &["e-commerce"][..],
            ("mountain-hut-portfolio", "Mountain hut portfolio"),
            ("portfolio-di-un-rifugio", "Portfolio di un rifugio"),
        ),
        (
            None,
            None,
            VIDEO,
            &["e-commerce", "php"][..],
            ("local-news-site", "Local news site"),
            ("sito-di-notizie-locali", "Sito di notizie locali"),
        ),
        (
            Some(categories[1]),
            Some(LAKE),
            None,
            &["e-commerce", "php"][..],
            ("delicatessen-website", "Delicatessen website"),
            ("sito-di-una-gastronomia", "Sito di una gastronomia"),
        ),
    ];

    for (sort, (category_id, image, video, tags, en, it)) in (10..).step_by(10).zip(projects) {
        let image_media_id = sample_image(Project::SECTION, image).await?;
        let project = create!(Project {
            category_id: category_id,
            image_media_id: image_media_id,
            video: video.map(str::to_owned),
            sort: Some(sort),
            is_active: true,
        })
        .await?;
        for locale in &locales.locales {
            let ((slug, title), folder, subtitle, description) = if locale == "it" {
                (
                    it,
                    "progetti-di-territorio",
                    "Progetto immaginario",
                    "<p>Un progetto immaginario che mostra come eraCms presenta una scheda portfolio.</p>",
                )
            } else {
                (
                    en,
                    "projects",
                    "Fictional project",
                    "<p>A fictional project that shows how eraCms presents a portfolio entry.</p>",
                )
            };
            create!(ProjectTranslation {
                project_id: project.id,
                locale: locale,
                title: title,
                slug: slug,
                subtitle: subtitle,
                description: description,
                permalink: format!("{folder}/{slug}"),
            })
            .await?;
        }
        let tags = Tag::query()
            .filter(Tag::slug.is_in(tags.iter().copied()))
            .pluck(Tag::id)
            .await?;
        project.tags().sync(&tags).await?;
    }

    Ok(())
}

struct SampleProduct {
    category_id: u64,
    code: &'static str,
    price: u32,
    full_price: Option<u32>,
    quantity: i32,
    quantity_step: i32,
    min_quantity: i32,
    max_quantity: Option<i32>,
    sort: i32,
    on_sale: bool,
    image: SampleImage,
    en: ProductText,
    it: ProductText,
}

struct ProductText {
    folder: &'static str,
    slug: &'static str,
    title: &'static str,
    summary: &'static str,
}

/// The products of the PHP dump. As for the projects, each one takes a sample image.
async fn sample_products(categories: &[u64]) -> laravel::Result<()> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let products = [
        SampleProduct {
            category_id: categories[0],
            code: "PRDA",
            price: 10,
            full_price: Some(15),
            quantity: 1,
            quantity_step: 1,
            min_quantity: 1,
            max_quantity: None,
            sort: 20,
            on_sale: true,
            image: HILLS,
            en: ProductText {
                folder: "products/website-kits",
                slug: "business-website-starter-kit",
                title: "Business Website Starter Kit",
                summary: "A sample product for a website with service pages, news and contact information.",
            },
            it: ProductText {
                folder: "prodotti/kit-siti",
                slug: "starter-kit-sito-aziendale",
                title: "Starter Kit Sito Aziendale",
                summary: "Un prodotto di esempio per un sito con pagine servizi, notizie e contatti.",
            },
        },
        SampleProduct {
            category_id: categories[1],
            code: "PRDB",
            price: 20,
            full_price: None,
            quantity: 2,
            quantity_step: 1,
            min_quantity: 1,
            max_quantity: Some(100),
            sort: 30,
            on_sale: false,
            image: LAKE,
            en: ProductText {
                folder: "products/portfolio-kits",
                slug: "portfolio-starter-kit",
                title: "Portfolio Starter Kit",
                summary: "A sample product for presenting projects with individual pages and photo galleries.",
            },
            it: ProductText {
                folder: "prodotti/kit-portfolio",
                slug: "starter-kit-portfolio",
                title: "Starter Kit Portfolio",
                summary: "Un prodotto di esempio per presentare progetti con schede e gallerie fotografiche.",
            },
        },
        SampleProduct {
            category_id: categories[2],
            code: "PRDC",
            price: 30,
            full_price: None,
            quantity: 1,
            quantity_step: 2,
            min_quantity: 2,
            max_quantity: Some(100),
            sort: 10,
            on_sale: true,
            image: HILLS,
            en: ProductText {
                folder: "products/catalogue-kits",
                slug: "catalogue-starter-kit",
                title: "Catalogue Starter Kit",
                summary: "A sample product for exploring categories and trying the cart.",
            },
            it: ProductText {
                folder: "prodotti/kit-catalogo",
                slug: "starter-kit-catalogo",
                title: "Starter Kit Catalogo",
                summary: "Un prodotto di esempio per esplorare le categorie e provare il carrello.",
            },
        },
    ];

    for sample in products {
        let product = create!(Product {
            category_id: Some(sample.category_id),
            code: Some(sample.code.to_owned()),
            price: Some(Decimal::from(sample.price)),
            full_price: sample.full_price.map(Decimal::from),
            image_media_id: sample_image(Product::SECTION, Some(sample.image)).await?,
            quantity: sample.quantity,
            quantity_step: sample.quantity_step,
            min_quantity: sample.min_quantity,
            max_quantity: sample.max_quantity,
            sort: Some(sample.sort),
            on_sale: sample.on_sale,
            is_active: true,
        })
        .await?;
        for locale in &locales.locales {
            let (text, subtitle, notice) = if locale == "it" {
                (
                    &sample.it,
                    "Prodotto dimostrativo",
                    "Store dimostrativo: nessun acquisto è reale.",
                )
            } else {
                (&sample.en, "Demo product", "Demo store: no real purchases are made.")
            };
            create!(ProductTranslation {
                product_id: product.id,
                locale: locale,
                title: text.title,
                slug: text.slug,
                subtitle: subtitle,
                description: format!("<p>{}</p>\n<p>{notice}</p>", text.summary),
                permalink: format!("{}/{}", text.folder, text.slug),
                seo_title: text.title,
                seo_description: text.summary,
            })
            .await?;
        }
    }

    Ok(())
}
