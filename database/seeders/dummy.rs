//! The Dummy profile: the pages and their menus, the Example, the Socials, the Metrics, the Tags, the Widgets, the
//! FAQs, the News, the home slides, the Categories, the Projects and the Products of eraCms PHP `db/era_install.sql`,
//! limited to what this port offers.

use laravel::db::seeder;
use laravel::model::{create, update};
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
    News, NewsTranslation, Product, ProductTranslation, Project, ProjectTranslation, Setting, Social, Tag,
    TagTranslation, UploadField, Widget, WidgetTranslation, sent, value_or_none,
};
use laravel::time::civil::date;

const INSTALLATION_GUIDE_URL: &str = "https://github.com/marcoax/eraCmsRust/blob/main/docs/installation.md";
/// The only sample image in the repository.
const PLACEHOLDER: &[u8] = include_bytes!("../../public/website/images/placeholder.png");
const PLACEHOLDER_NAME: &str = "placeholder.png";

struct Page {
    en: Text,
    it: Text,
}

struct Text {
    slug: &'static str,
    title: &'static str,
    /// The label in the menu and on a Home button; empty leaves the title.
    menu_title: &'static str,
    subtitle: &'static str,
    description: &'static str,
}

const HOME: Page = Page {
    en: Text {
        slug: HOME_SLUG,
        title: "Welcome to eraCms",
        menu_title: "Home",
        subtitle: "Multilingual websites, one admin panel",
        description: "<p>Build multilingual websites and manage pages, news and media from one admin panel, with a contact form for your visitors.</p><p>This is the sample <strong>Home</strong>: edit it or unpublish it in the admin to see this page change.</p><p><a href=\"https://github.com/marcoax/eraCmsRust/blob/main/docs/installation.md\">Installation Guide →</a></p>",
    },
    it: Text {
        slug: HOME_SLUG,
        title: "Benvenuti in eraCms",
        menu_title: "Home",
        subtitle: "Siti multilingua, un unico pannello",
        description: "<p>Crea siti multilingua e gestisci pagine, news e media da un unico pannello di amministrazione, con un modulo contatti per i visitatori.</p><p>Questa è la <strong>Home</strong> di esempio: modificala o ritira la pubblicazione nell’amministrazione per vedere cambiare la pagina.</p><p><a href=\"https://github.com/marcoax/eraCmsRust/blob/main/docs/installation.md\">Guida all’installazione →</a></p>",
    },
};

const ABOUT: Page = Page {
    en: Text {
        slug: "company",
        title: "About eraCms",
        menu_title: "About eraCms",
        subtitle: "The project",
        description: "<p>eraCms is an open-source foundation for building websites with Laravel for Rust. Use the admin panel to organize pages and subpages and to manage their translations.</p><p>This site shows eraCms in action. Follow the installation guide to get started.</p>",
    },
    it: Text {
        slug: "azienda",
        title: "Il progetto",
        menu_title: "Il progetto",
        subtitle: "eraCms",
        description: "<p>eraCms è una base open source per sviluppare siti con Laravel for Rust. Dal pannello di amministrazione puoi organizzare pagine e sottopagine e gestire le traduzioni.</p><p>Questo sito mostra eraCms in pratica. Segui la guida all’installazione per iniziare.</p>",
    },
};

const GETTING_STARTED: Page = Page {
    en: Text {
        slug: "getting-started",
        title: "Getting started",
        menu_title: "",
        subtitle: "Install eraCms",
        description: "<p>Configure an empty database in <code>.env</code>, then run:</p>\
            <p><code>laravel eracms:install</code></p>\
            <p>The command creates the tables, the First Administrator and, when you choose the Dummy profile, this \
            sample content.</p>",
    },
    it: Text {
        slug: "per-iniziare",
        title: "Per iniziare",
        menu_title: "",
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
        menu_title: "",
        subtitle: "",
        description: "<p>An image is attached to this page: open it in the admin to see it or replace it.</p>",
    },
    it: Text {
        slug: "pagina-con-immagine",
        title: "Pagina con immagine",
        menu_title: "",
        subtitle: "",
        description: "<p>A questa pagina è allegata un’immagine: aprila nell’amministrazione per vederla o \
            sostituirla.</p>",
    },
};

const WITH_DOCUMENT: Page = Page {
    en: Text {
        slug: "page-with-document",
        title: "Page with a document",
        menu_title: "",
        subtitle: "",
        description: "<p>A document is attached to this page: open it in the admin to download it or replace it.</p>",
    },
    it: Text {
        slug: "pagina-con-documento",
        title: "Pagina con documento",
        menu_title: "",
        subtitle: "",
        description: "<p>A questa pagina è allegato un documento: aprila nell’amministrazione per scaricarlo o \
            sostituirlo.</p>",
    },
};

const NEWS: Page = Page {
    en: Text {
        slug: "news",
        title: "News",
        menu_title: "News",
        subtitle: "",
        description: "<p><em>These sample articles show how eraCms organizes and publishes news.</em></p>",
    },
    it: Text {
        slug: "news",
        title: "News",
        menu_title: "News",
        subtitle: "",
        description: "<p><em>Questi articoli dimostrativi mostrano come eraCms organizza e pubblica le notizie.</em></p>",
    },
};

const CONTACTS: Page = Page {
    en: Text {
        slug: "contacts",
        title: "Contacts",
        menu_title: "Contacts",
        subtitle: "",
        description: "<p>Write to us about eraCms: your questions and proposals are welcome.</p>",
    },
    it: Text {
        slug: "contatti",
        title: "Contatti",
        menu_title: "Contatti",
        subtitle: "",
        description: "<p>Scrivici a proposito di eraCms: domande e proposte sono benvenute.</p>",
    },
};

const INSTALLATION_GUIDE: Page = Page {
    en: Text {
        slug: "installation-guide",
        title: "Installation Guide",
        menu_title: "Installation Guide",
        subtitle: "",
        description: "<p>The eraCms installation manual is available online: <a href=\"https://github.com/marcoax/eraCmsRust/blob/main/docs/installation.md\">read it on GitHub</a>.</p>",
    },
    it: Text {
        slug: "guida-installazione",
        title: "Guida all’installazione",
        menu_title: "Guida all’installazione",
        subtitle: "",
        description: "<p>Il manuale di installazione di eraCms è disponibile online: <a href=\"https://github.com/marcoax/eraCmsRust/blob/main/docs/installation.md\">leggilo su GitHub</a>.</p>",
    },
};

const BANNER: Page = Page {
    en: Text {
        slug: "call-to-action-banner",
        title: "Get started with eraCms",
        menu_title: "Contact us",
        subtitle: "Open source",
        description: "<p>Do you have a question or a proposal about eraCms? Write to us.</p>",
    },
    it: Text {
        slug: "call-to-action-banner",
        title: "Inizia con eraCms",
        menu_title: "Contattaci",
        subtitle: "Open source",
        description: "<p>Hai una domanda o una proposta su eraCms? Scrivici.</p>",
    },
};

const PRIVACY: Page = Page {
    en: Text {
        slug: "privacy",
        title: "Privacy Policy",
        menu_title: "",
        subtitle: "",
        description: "<p>This privacy policy describes how this eraCms demo site handles personal data.</p><p><strong>Contact form.</strong> When you send a contact request, the site stores what you enter in the form (name, surname, email address, phone, company, subject and message) and emails it to the owner of the site. The data is used only to answer you.</p><p><strong>Technical data.</strong> The server records technical data such as IP address, browser and requested pages to keep the site secure and working.</p><p><strong>Your rights.</strong> You can ask to access, correct or delete your data at any time by writing to the contact address shown in the footer.</p>",
    },
    it: Text {
        slug: "privacy",
        title: "Informativa sulla privacy",
        menu_title: "",
        subtitle: "",
        description: "<p>Questa informativa descrive come questo sito dimostrativo di eraCms tratta i dati personali.</p><p><strong>Modulo contatti.</strong> Quando invii una richiesta di contatto, il sito conserva quello che inserisci nel modulo (nome, cognome, indirizzo email, telefono, azienda, oggetto e messaggio) e lo invia per email al titolare del sito. I dati servono solo a risponderti.</p><p><strong>Dati tecnici.</strong> Il server registra dati tecnici come indirizzo IP, browser e pagine richieste per mantenere il sito sicuro e funzionante.</p><p><strong>I tuoi diritti.</strong> Puoi chiedere in qualsiasi momento di accedere ai tuoi dati, correggerli o cancellarli scrivendo all’indirizzo di contatto indicato nel footer.</p>",
    },
};

const COOKIE_POLICY: Page = Page {
    en: Text {
        slug: "cookie-policy",
        title: "Cookie Policy",
        menu_title: "",
        subtitle: "",
        description: "<p>This site uses only technical cookies, which are needed for it to work. They do not require consent.</p><ul><li><strong>Session</strong>: ties your requests together while you browse, for example to confirm that your contact request was sent.</li><li><strong>XSRF-TOKEN</strong>: protects forms against cross-site request forgery.</li><li><strong>remember_admin</strong>: set only for an administrator who chooses “Remember me” when signing in.</li></ul><p>This site does not use analytics, advertising or profiling cookies. If its owner turns on Google reCAPTCHA for the contact form, Google sets its own cookies there. You can delete cookies at any time from your browser settings.</p>",
    },
    it: Text {
        slug: "cookie-policy",
        title: "Cookie Policy",
        menu_title: "",
        subtitle: "",
        description: "<p>Questo sito usa solo cookie tecnici, necessari al suo funzionamento. Non richiedono il consenso.</p><ul><li><strong>Sessione</strong>: collega le tue richieste durante la navigazione, per esempio per confermare l’invio della richiesta di contatto.</li><li><strong>XSRF-TOKEN</strong>: protegge i moduli dagli attacchi cross-site request forgery.</li><li><strong>remember_admin</strong>: impostato solo per un amministratore che sceglie “Ricordami” all’accesso.</li></ul><p>Questo sito non usa cookie statistici, pubblicitari o di profilazione. Se il titolare attiva Google reCAPTCHA sul modulo contatti, Google vi imposta i propri cookie. Puoi cancellare i cookie in qualsiasi momento dalle impostazioni del browser.</p>",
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

    let about_image = placeholder(Article::SECTION).await?;
    let about = sample_page(&ABOUT, 100, |input| input.image_media_id = Some(about_image)).await?;
    let getting_started = sample_page(&GETTING_STARTED, 110, |input| input.parent_id = Some(about.id)).await?;

    let image = placeholder(Article::SECTION).await?;
    let with_image = sample_page(&WITH_IMAGE, 120, |input| {
        input.parent_id = Some(about.id);
        input.image_media_id = Some(image);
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

    let (news, guide) = sample_main_pages().await?;

    sample_example(&about, &getting_started, &[&with_image, &with_document]).await?;
    sample_map_position().await?;
    sample_socials().await?;
    sample_metrics().await?;
    sample_tags().await?;
    sample_widgets().await?;
    sample_faqs().await?;
    sample_news().await?;
    sample_hp_sliders(&about, &guide, &news).await?;
    let categories = sample_categories().await?;
    sample_projects(&categories).await?;
    sample_products(&categories).await?;
    sample_galleries(&about).await
}

/// The rest of the main menu, the banner of the Home and the two policies, which only the footer links.
/// Returns the News page and the Installation Guide, which the home slides link to.
async fn sample_main_pages() -> laravel::Result<(Article, Article)> {
    let news = sample_page(&NEWS, 400, |_| {}).await?;
    let contacts = sample_page(&CONTACTS, 600, |_| {}).await?;
    let guide = sample_page(&INSTALLATION_GUIDE, 900, |input| {
        input.link = Present(Some(INSTALLATION_GUIDE_URL.into()));
    })
    .await?;
    let image = placeholder(Article::SECTION).await?;
    sample_page(&BANNER, 500, |input| {
        input.top_menu = Some(false);
        input.link = Present(Some(contacts.id.to_string()));
        input.image_media_id = Some(image);
    })
    .await?;
    sample_page(&COOKIE_POLICY, 2100, |input| {
        input.top_menu = Some(false);
        input.footer_menu = Some(true);
    })
    .await?;
    sample_page(&PRIVACY, 2200, |input| input.top_menu = Some(false)).await?;

    Ok((news, guide))
}

/// The placeholder of the website as a new Media of `section`: each content owns its own.
async fn placeholder(section: &'static str) -> laravel::Result<u64> {
    let media = Media::store_bytes(PLACEHOLDER_NAME, PLACEHOLDER, "image/png", UploadField::image(section)).await?;

    Ok(media.id)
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
    for ((section, table, record), category) in [(page, Some(media_gallery.id)), (page, None), (project, None)] {
        let owner = GalleryUpload {
            section,
            table,
            record,
            category,
        };
        let field = UploadField::image(section);
        Media::store_gallery_bytes(PLACEHOLDER_NAME, PLACEHOLDER, "image/png", field, owner).await?;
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
            menu_title: text.menu_title,
            ..ArticleInput::titled(primary.title)
        }
    }
}

impl Text {
    fn article_text(&self) -> ArticleTextInput {
        ArticleTextInput {
            slug: sent(self.slug),
            title: sent(self.title),
            menu_title: Present((!self.menu_title.is_empty()).then(|| self.menu_title.into())),
            subtitle: Present((!self.subtitle.is_empty()).then(|| self.subtitle.into())),
            description: sent(self.description),
            ..Default::default()
        }
    }
}

async fn sample_example(about: &Article, getting_started: &Article, others: &[&Article]) -> laravel::Result<()> {
    let spec = Example::field_spec();
    let image = placeholder(Example::SECTION).await?;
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
        image_media_id: Some(image),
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

/// The marker of the Contacts map, at the sample coordinates of eraCms PHP.
async fn sample_map_position() -> laravel::Result<()> {
    for (key, sample) in [("LAT", "45.612310"), ("LNG", "9.694187")] {
        if Setting::filled(key).await?.is_none() {
            let mut setting = Setting::query().filter(Setting::key.eq(key)).sole().await?;
            update!(setting { value: sample }).await?;
        }
    }
    Ok(())
}

/// The three Metrics of the PHP dump, titled in each Website Locale.
async fn sample_metrics() -> laravel::Result<()> {
    // A Metric counts whole numbers, so the unit carries the decimals of a version. The versions are those of
    // `Cargo.toml`.
    let metrics = [
        (
            100,
            Some("+"),
            10,
            "websites built with eraCms PHP",
            "siti realizzati con eraCms PHP",
        ),
        (0, Some(".5"), 20, "Laravel for Rust", "Laravel for Rust"),
        (1, Some(".99"), 30, "Rust minimum version", "Versione minima di Rust"),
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

/// The promo Widget of the PHP dump as a sample record: the website shows no popup.
async fn sample_widgets() -> laravel::Result<()> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let widget = create!(Widget {
        code: Some("modal-promo".to_owned()),
        is_active: true,
        is_one_time: true,
        date_start: Some(date(2026, 8, 14)),
        date_end: Some(date(2026, 8, 14)),
        sort: Some(10),
    })
    .await?;
    for locale in &locales.locales {
        let (title, description) = if locale == "it" {
            (
                "Benvenuto nella demo di eraCms",
                "<p>Un Widget di esempio: si modifica da Widget nel pannello.</p>",
            )
        } else {
            (
                "Welcome to the eraCms demo",
                "<p>A sample Widget: edit it from Widgets in the admin panel.</p>",
            )
        };
        create!(WidgetTranslation {
            widget_id: widget.id,
            locale: locale,
            title: title,
            description: description,
        })
        .await?;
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
                "<p>You need Rust and Node.js. Use SQLite for a local trial or connect to a PostgreSQL server. The <a href=\"https://github.com/marcoax/eraCmsRust/blob/main/docs/installation.md\">installation guide</a> explains the steps.</p>",
            ),
            (
                "Quali sono i requisiti per installare eraCms?",
                "<p>Servono Rust e Node.js. Per una prova in locale puoi usare SQLite oppure collegarti a un server PostgreSQL. La <a href=\"https://github.com/marcoax/eraCmsRust/blob/main/docs/installation.md\">guida all’installazione</a> spiega i passaggi.</p>",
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

/// The three News of the PHP dump, tagged as there, the third about the media library instead of the store.
async fn sample_news() -> laravel::Result<()> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let news = [
        (
            date(2026, 11, 10),
            Some(0),
            &[][..],
            (
                "how-the-eracms-homepage-is-built",
                "How the eraCms homepage is built",
                "<p>The homepage of this site is made of reusable parts: a slider, an introduction, metrics, the About section, the latest News and a final banner.</p>\n<p>Each part reads its text from the admin panel: the slider from the Home slider module, metrics from Metrics, the introduction, About and the banner from their pages. Changing a text never requires touching the template.</p>",
            ),
            (
                "come-e-costruita-la-home-di-eracms",
                "Come è costruita la Home di eraCms",
                "<p>La Home di questo sito è composta da parti riutilizzabili: uno slider, un’introduzione, le metriche, la sezione sul progetto, le ultime news e un banner finale.</p>\n<p>Ogni parte prende i testi dal pannello di amministrazione: lo slider dal modulo Slider Home, le metriche da Metriche, l’introduzione, il progetto e il banner dalle loro pagine. Per cambiare un testo non serve toccare il template.</p>",
            ),
        ),
        (
            date(2026, 11, 20),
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
            &["artisan", "php", "tag"][..],
            (
                "the-media-library",
                "The media library: images and documents",
                "<p>Images and documents are uploaded straight from the form of the content that uses them, and a page or a project can also collect several in a gallery.</p>\n<p>The site makes the image sizes it needs from the file you upload, so there is nothing to resize by hand.</p>",
            ),
            (
                "la-libreria-media",
                "La libreria media: immagini e documenti",
                "<p>Immagini e documenti si caricano direttamente dal modulo del contenuto che li usa, e una pagina o un progetto possono anche raccoglierne diversi in una galleria.</p>\n<p>Il sito ricava dal file caricato le dimensioni delle immagini che gli servono: non c’è nulla da ridimensionare a mano.</p>",
            ),
        ),
    ];

    for (published_at, sort, tags, en, it) in news {
        let image_media_id = placeholder(News::SECTION).await?;
        let news = create!(News {
            published_at: Some(published_at),
            image_media_id: Some(image_media_id),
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

/// The home slide of the PHP dump, naming this port, and two more, so that the slider shows its counter and controls.
async fn sample_hp_sliders(about: &Article, guide: &Article, news: &Article) -> laravel::Result<()> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    // Page, then title, description and button in English and in Italian.
    let samples = [
        (
            about,
            (
                "eraCms, the open-source CMS for Laravel for Rust",
                "Open source · Laravel for Rust",
                "About eraCms",
            ),
            (
                "eraCms, il CMS open source per Laravel for Rust",
                "Open source · Laravel for Rust",
                "Il progetto",
            ),
        ),
        (
            guide,
            ("Up and running in minutes", "Installation", "Installation Guide"),
            ("Pronto in pochi minuti", "Installazione", "Guida all’installazione"),
        ),
        (
            news,
            ("News in every language", "Multilingual", "Read the news"),
            ("News in ogni lingua", "Multilingua", "Leggi le news"),
        ),
    ];

    for (sort, (page, en, it)) in (10..).step_by(10).zip(samples) {
        let image = placeholder(HpSlider::SECTION).await?;
        let slide = create!(HpSlider {
            image_media_id: Some(image),
            sort: Some(sort),
            is_active: true,
        })
        .await?;
        for locale in &locales.locales {
            let (title, description, btn_title) = if locale == "it" { it } else { en };
            create!(HpSliderTranslation {
                hp_slider_id: slide.id,
                locale: locale,
                title: title,
                description: description,
                link: Some(page.id.to_string()),
                btn_title: btn_title,
            })
            .await?;
        }
    }

    Ok(())
}

/// The categories of the PHP dump, the last two inactive as there. Only the first three have an image and a text.
async fn sample_categories() -> laravel::Result<Vec<u64>> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let samples = [
        (("website-kits", "Website kits"), ("kit-siti", "Kit per siti"), true),
        (
            ("portfolio-kits", "Portfolio kits"),
            ("kit-portfolio", "Kit portfolio"),
            true,
        ),
        (
            ("catalogue-kits", "Catalogue kits"),
            ("kit-catalogo", "Kit catalogo"),
            true,
        ),
        (("course", "Course"), ("corso", "Corso"), false),
        (("update", "Update"), ("aggiornamento", "Aggiornamento"), false),
    ];

    let mut categories = Vec::new();
    for (sort, (en, it, is_shown)) in (10..).step_by(10).zip(samples) {
        let image_media_id = match is_shown {
            true => Some(placeholder(Category::SECTION).await?),
            false => None,
        };
        let category = create!(Category {
            image_media_id: image_media_id,
            sort: Some(sort),
            is_active: is_shown,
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
                description: is_shown.then(|| description.to_owned()),
            })
            .await?;
        }
        categories.push(category.id);
    }

    Ok(categories)
}

/// The projects of the PHP dump, without their video.
async fn sample_projects(categories: &[u64]) -> laravel::Result<()> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let projects = [
        (
            Some(categories[0]),
            true,
            &["artisan", "e-commerce", "php", "tag"][..],
            ("fruit-farm-website", "Fruit farm website"),
            ("sito-di-unazienda-agricola", "Sito di un’azienda agricola"),
        ),
        (
            None,
            true,
            &["php", "tag"][..],
            ("cheese-shop-catalogue", "Cheese shop catalogue"),
            ("catalogo-di-un-caseificio", "Catalogo di un caseificio"),
        ),
        (
            None,
            true,
            &["e-commerce"][..],
            ("mountain-hut-portfolio", "Mountain hut portfolio"),
            ("portfolio-di-un-rifugio", "Portfolio di un rifugio"),
        ),
        (
            None,
            false,
            &["e-commerce", "php"][..],
            ("local-news-site", "Local news site"),
            ("sito-di-notizie-locali", "Sito di notizie locali"),
        ),
        (
            Some(categories[1]),
            true,
            &["e-commerce", "php"][..],
            ("delicatessen-website", "Delicatessen website"),
            ("sito-di-una-gastronomia", "Sito di una gastronomia"),
        ),
    ];

    for (sort, (category_id, has_image, tags, en, it)) in (10..).step_by(10).zip(projects) {
        let image_media_id = match has_image {
            true => Some(placeholder(Project::SECTION).await?),
            false => None,
        };
        let project = create!(Project {
            category_id: category_id,
            image_media_id: image_media_id,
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
    en: ProductText,
    it: ProductText,
}

struct ProductText {
    folder: &'static str,
    slug: &'static str,
    title: &'static str,
    summary: &'static str,
}

/// The products of the PHP dump.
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
            en: ProductText {
                folder: "products/catalogue-kits",
                slug: "catalogue-starter-kit",
                title: "Catalogue Starter Kit",
                summary: "A sample product for browsing a catalogue by category.",
            },
            it: ProductText {
                folder: "prodotti/kit-catalogo",
                slug: "starter-kit-catalogo",
                title: "Starter Kit Catalogo",
                summary: "Un prodotto di esempio per sfogliare un catalogo per categorie.",
            },
        },
    ];

    for sample in products {
        let product = create!(Product {
            category_id: Some(sample.category_id),
            code: Some(sample.code.to_owned()),
            price: Some(Decimal::from(sample.price)),
            full_price: sample.full_price.map(Decimal::from),
            image_media_id: Some(placeholder(Product::SECTION).await?),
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
            let (text, subtitle) = if locale == "it" {
                (&sample.it, "Prodotto dimostrativo")
            } else {
                (&sample.en, "Demo product")
            };
            create!(ProductTranslation {
                product_id: product.id,
                locale: locale,
                title: text.title,
                slug: text.slug,
                subtitle: subtitle,
                description: format!("<p>{}</p>", text.summary),
                permalink: format!("{}/{}", text.folder, text.slug),
                seo_title: text.title,
                seo_description: text.summary,
            })
            .await?;
        }
    }

    Ok(())
}
