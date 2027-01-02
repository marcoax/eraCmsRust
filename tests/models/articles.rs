use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};

use crate::common::{self, primary_italian};
use app::models::{
    Article, ArticleBuilder, ArticleHasChildren, ArticleHomeProtected, ArticleInput, ArticleTextInput,
    ArticleTranslation, ArticleTranslationBuilder, Example, ExampleInput, SlugBuilder, StatusBuilder,
    TranslationBuilder, TranslationQuery, TreeBuilder, sent,
};
use app::testing::on_committed_database;
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::validation::InvalidInput;
use laravel::validation::Sometimes::Present;

fn rejections<T: std::fmt::Debug>(result: laravel::Result<T>) -> Vec<(String, Vec<String>)> {
    let error = result.expect_err("the input should be rejected");
    let invalid = error
        .downcast_ref::<InvalidInput>()
        .unwrap_or_else(|| panic!("expected a validation error, got: {error}"));

    invalid
        .errors()
        .iter()
        .map(|(field, messages)| (field.clone(), messages.clone()))
        .collect()
}

fn rejected_fields<T: std::fmt::Debug>(result: laravel::Result<T>) -> Vec<String> {
    rejections(result).into_iter().map(|(field, _)| field).collect()
}

#[laravel::test]
async fn an_article_created_with_only_a_title_has_its_english_translation(_app: Application) -> laravel::Result<()> {
    let created = Article::compose(ArticleInput::titled("Chi siamo")).await?;

    let article = Article::query().with_translation().find_or_fail(created.id).await?;

    assert_eq!(article.translation.title, "Chi siamo");
    assert_eq!(article.translation.locale, "en");
    assert!(!article.is_active);

    Ok(())
}

#[laravel::test]
async fn an_article_without_a_title_is_rejected_and_nothing_is_saved(app: Application) {
    let result = Article::compose(ArticleInput::titled("")).await;

    assert_eq!(rejected_fields(result), ["title"]);
    app.assert_database_empty("articles").await;
    app.assert_database_empty("article_translations").await;
}

fn secondary_text(title: &str, slug: Option<&str>) -> ArticleTextInput {
    ArticleTextInput {
        title: Present(Some(title.into())),
        slug: Present(slug.map(str::to_owned)),
        ..Default::default()
    }
}

#[laravel::test]
async fn article_input_reports_primary_and_other_validation_errors_together(app: Application) {
    let input = ArticleInput {
        color: sent("red"),
        image_media_id: Some(999_999),
        slug: sent("Invalid slug"),
        secondary: Some([("it".into(), secondary_text("", Some("Non valido")))].into()),
        ..ArticleInput::titled("")
    };
    let expected = [
        "color",
        "image_media_id",
        "secondary.it.slug",
        "secondary.it.title",
        "slug",
        "title",
    ];

    let mut fields = rejected_fields(Article::compose(input).await);
    fields.sort_unstable();
    assert_eq!(fields, expected);

    app.assert_database_empty("articles").await;
    app.assert_database_empty("article_translations").await;
}

#[laravel::test]
async fn the_secondary_locale_text_does_not_replace_required_primary_text(app: Application) {
    let result = Article::compose(ArticleInput {
        secondary: Some([("it".into(), secondary_text("Testo italiano", None))].into()),
        ..Default::default()
    })
    .await;

    assert_eq!(rejected_fields(result), ["title"]);
    app.assert_database_empty("articles").await;
    app.assert_database_empty("article_translations").await;
}

#[laravel::test]
async fn the_article_writer_can_add_and_revise_secondary_locale_text(app: Application) -> laravel::Result<()> {
    let mut article = Article::compose(ArticleInput::titled("English text")).await?;
    assert!(article.translation_in("it").await?.is_none());

    article
        .revise(ArticleInput {
            secondary: Some(
                [(
                    "it".into(),
                    ArticleTextInput {
                        r#abstract: Present(Some("<p>In breve</p><script>discarded()</script>".into())),
                        ..secondary_text("Caffè e tè", None)
                    },
                )]
                .into(),
            ),
            ..ArticleInput::titled("English text")
        })
        .await?;
    let added = article
        .translation_in("it")
        .await?
        .expect("Secondary Locale text was added");
    assert_eq!(added.title, "Caffè e tè");
    assert_eq!(added.slug.as_deref(), Some("caffe-e-te"));
    assert_eq!(added.r#abstract.as_deref(), Some("<p>In breve</p>"));

    article
        .revise(ArticleInput {
            secondary: Some(
                [(
                    "it".into(),
                    ArticleTextInput {
                        description: Present(Some("<p>Nuovo testo</p><script>discarded()</script>".into())),
                        ..secondary_text("Testo rivisto", Some("caffe-e-te"))
                    },
                )]
                .into(),
            ),
            ..ArticleInput::titled("English text")
        })
        .await?;
    article.revise(ArticleInput::titled("Updated English text")).await?;

    let revised = article
        .translation_in("it")
        .await?
        .expect("Secondary Locale text was kept");
    assert_eq!(revised.id, added.id);
    assert_eq!(revised.title, "Testo rivisto");
    assert_eq!(revised.slug.as_deref(), Some("caffe-e-te"));
    assert_eq!(revised.description.as_deref(), Some("<p>Nuovo testo</p>"));
    app.assert_database_count("article_translations", 2).await;
    Ok(())
}

#[laravel::test]
async fn slug_generation_and_uniqueness_are_scoped_to_the_text_locale(app: Application) -> laravel::Result<()> {
    let article = Article::compose(ArticleInput {
        secondary: Some([("it".into(), secondary_text("Shared", None))].into()),
        ..ArticleInput::titled("Shared")
    })
    .await?;
    for locale in ["en", "it"] {
        let text = article
            .translation_in(locale)
            .await?
            .expect("text in the requested locale");
        assert_eq!(text.slug.as_deref(), Some("shared"));
    }

    let mut other = Article::compose(ArticleInput {
        secondary: Some([("it".into(), secondary_text("Shared", None))].into()),
        ..ArticleInput::titled("Another English title")
    })
    .await?;
    assert_eq!(
        other.translation_in("it").await?.unwrap().slug.as_deref(),
        Some("shared-2")
    );

    let conflict = other
        .revise(ArticleInput {
            is_active: true,
            secondary: Some([("it".into(), secondary_text("Same Italian slug", Some("shared")))].into()),
            ..ArticleInput::titled("Must not be saved")
        })
        .await;
    assert_eq!(rejected_fields(conflict), ["secondary.it.slug"]);
    let saved = Article::query().with_translation().find_or_fail(other.id).await?;
    assert!(!saved.is_active);
    assert_eq!(saved.translation.title, "Another English title");
    assert_eq!(
        saved.translation_in("it").await?.unwrap().slug.as_deref(),
        Some("shared-2")
    );
    app.assert_database_count("article_translations", 4).await;
    Ok(())
}

#[laravel::test]
async fn the_secondary_locale_has_the_same_title_and_slug_rules(app: Application) {
    for (text, field) in [
        (
            ArticleTextInput {
                subtitle: Present(Some("Sottotitolo".into())),
                ..secondary_text("", None)
            },
            "secondary.it.title",
        ),
        (
            ArticleTextInput {
                r#abstract: Present(Some("<p>In breve</p>".into())),
                ..secondary_text("", None)
            },
            "secondary.it.title",
        ),
        (
            secondary_text("Testo italiano", Some("Non valido")),
            "secondary.it.slug",
        ),
    ] {
        let result = Article::compose(ArticleInput {
            secondary: Some([("it".into(), text)].into()),
            ..ArticleInput::titled("English text")
        })
        .await;
        assert_eq!(rejected_fields(result), [field]);
    }
    app.assert_database_empty("articles").await;
    app.assert_database_empty("article_translations").await;
}

#[laravel::test(app = primary_italian)]
async fn the_configured_primary_locale_is_written_and_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let article = Article::compose(ArticleInput {
        secondary: Some([("en".into(), secondary_text("English text", None))].into()),
        ..ArticleInput::titled("Testo italiano")
    })
    .await?;
    let article = Article::query().with_translation().find_or_fail(article.id).await?;
    assert_eq!(article.translation.locale, "it");
    assert_eq!(article.translation.title, "Testo italiano");
    assert!((*article.translation).clone().delete().await.is_err());
    article.translation_in("en").await?.unwrap().delete().await?;
    assert!(article.translation_in("it").await?.is_some());
    assert!(article.translation_in("en").await?.is_none());
    app.assert_database_count("article_translations", 1).await;
    Ok(())
}

fn no_secondary_locale() -> Application {
    app::testing::configure()
        .with_env("ERACMS_LANG_ENABLED", "false")
        .create()
}

#[laravel::test(app = no_secondary_locale)]
async fn the_article_writer_rejects_secondary_text_when_no_secondary_locale_is_configured(app: Application) {
    let result = Article::compose(ArticleInput {
        secondary: Some([("it".into(), secondary_text("Testo italiano", None))].into()),
        ..ArticleInput::titled("English text")
    })
    .await;
    assert_eq!(rejected_fields(result), ["secondary"]);
    app.assert_database_empty("articles").await;
}

#[laravel::test]
async fn a_title_may_be_at_most_255_characters(_app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput::titled(&"a".repeat(255))).await?;

    let result = Article::compose(ArticleInput::titled(&"a".repeat(256))).await;

    assert_eq!(rejected_fields(result), ["title"]);

    Ok(())
}

#[laravel::test]
async fn a_color_is_accepted_only_as_rrggbb(_app: Application) -> laravel::Result<()> {
    let colored = |color: &str| ArticleInput {
        color: sent(color),
        ..ArticleInput::titled("Chi siamo")
    };

    let article = Article::compose(colored("#1E90ff")).await?;
    assert_eq!(article.color.as_deref(), Some("#1E90ff"));

    for color in ["#fff", "1e90ff", "#1e90fg", "#1e90ff00", "red"] {
        let result = Article::compose(colored(color)).await;

        assert_eq!(rejected_fields(result), ["color"], "{color}");
    }

    Ok(())
}

const INCOMPLETE_OR_UNSAFE_ADDRESSES: [&str; 6] = [
    "example.com",
    "/chi-siamo",
    "//example.com",
    "https://",
    "ftp://example.com/file",
    "javascript:alert(1)",
];

#[laravel::test]
async fn a_link_is_accepted_as_a_complete_http_address_or_an_article_id(_app: Application) -> laravel::Result<()> {
    let linked = |link: &str| ArticleInput {
        link: sent(link),
        ..ArticleInput::titled("Chi siamo")
    };

    let target = Article::compose(ArticleInput::titled("Contatti")).await?;
    let target_id = target.id.to_string();
    for link in ["http://example.com", "https://example.com/chi-siamo?x=1", &target_id] {
        let article = Article::compose(linked(link)).await?;

        assert_eq!(article.link.as_deref(), Some(link));
    }

    for link in INCOMPLETE_OR_UNSAFE_ADDRESSES {
        let result = Article::compose(linked(link)).await;

        assert_eq!(rejected_fields(result), ["link"], "{link}");
    }

    let missing = (target.id + 1000).to_string();
    let result = Article::compose(linked(&missing)).await;
    assert_eq!(rejected_fields(result), ["link"]);

    Ok(())
}

#[laravel::test]
async fn a_video_is_any_text_that_fits_its_column(_app: Application) -> laravel::Result<()> {
    let with_video = |video: &str| ArticleInput {
        video: sent(video),
        ..ArticleInput::titled("Chi siamo")
    };

    for video in ["dQw4w9WgXcQ", "https://example.com/watch?v=abc"] {
        let article = Article::compose(with_video(video)).await?;

        assert_eq!(article.video.as_deref(), Some(video));
    }

    let result = Article::compose(with_video(&"a".repeat(256))).await;
    assert_eq!(rejected_fields(result), ["video"]);

    Ok(())
}

#[laravel::test]
async fn revising_without_the_menu_and_slug_choices_keeps_them(_app: Application) -> laravel::Result<()> {
    let mut article = Article::compose(ArticleInput::titled("Storia")).await?;
    assert_eq!((article.footer_menu, article.ignore_slug_translation), (false, false));

    article
        .revise(ArticleInput {
            footer_menu: Some(true),
            ignore_slug_translation: Some(true),
            ..ArticleInput::titled("Storia")
        })
        .await?;
    article.revise(ArticleInput::titled("La nostra storia")).await?;
    let stored = Article::find_or_fail(article.id).await?;
    assert_eq!((stored.footer_menu, stored.ignore_slug_translation), (true, true));

    Ok(())
}

#[laravel::test]
async fn revising_without_a_menu_choice_keeps_the_saved_setting(_app: Application) -> laravel::Result<()> {
    let mut article = Article::compose(ArticleInput {
        top_menu: Some(false),
        ..ArticleInput::titled("Storia")
    })
    .await?;
    article.revise(ArticleInput::titled("La nostra storia")).await?;
    assert!(!Article::find_or_fail(article.id).await?.top_menu);
    Ok(())
}

#[laravel::test]
async fn a_sort_is_accepted_only_from_zero_upwards(_app: Application) -> laravel::Result<()> {
    let sorted = |sort: i32| ArticleInput {
        sort: Some(sort),
        ..ArticleInput::titled("Chi siamo")
    };

    assert_eq!(Article::compose(sorted(0)).await?.sort, 0);
    assert_eq!(Article::compose(sorted(7)).await?.sort, 7);

    let result = Article::compose(sorted(-1)).await;

    assert_eq!(rejected_fields(result), ["sort"]);

    Ok(())
}

fn with_slug(title: &str, slug: &str) -> ArticleInput {
    ArticleInput {
        slug: sent(slug),
        ..ArticleInput::titled(title)
    }
}

#[laravel::test]
async fn two_articles_cannot_share_a_slug(_app: Application) -> laravel::Result<()> {
    Article::compose(with_slug("Chi siamo", "chi-siamo")).await?;

    let result = Article::compose(with_slug("Chi siamo, di nuovo", "chi-siamo")).await;

    assert_eq!(rejected_fields(result), ["slug"]);

    Ok(())
}

async fn slug_of(article: &Article) -> laravel::Result<Option<String>> {
    let article = Article::query().with_translation().find_or_fail(article.id).await?;

    Ok(article.translation.slug.clone())
}

#[laravel::test]
async fn an_article_created_without_a_slug_gets_one_from_its_title(_app: Application) -> laravel::Result<()> {
    let article = Article::compose(ArticleInput::titled("Chi siamo")).await?;

    assert_eq!(slug_of(&article).await?.as_deref(), Some("chi-siamo"));

    for (title, blank, slug) in [("Dove siamo", "", "dove-siamo"), ("Contatti", "  ", "contatti")] {
        let article = Article::compose(with_slug(title, blank)).await?;

        assert_eq!(slug_of(&article).await?.as_deref(), Some(slug), "{blank:?}");
    }

    Ok(())
}

#[laravel::test]
async fn a_generated_slug_has_only_lowercase_letters_digits_and_single_hyphens(
    _app: Application,
) -> laravel::Result<()> {
    let titles = [
        ("Perché è così: la Città!", "perche-e-cosi-la-citta"),
        ("  Novità   2026  ", "novita-2026"),
        ("CHI SIAMO", "chi-siamo"),
        ("«Più» qualità, meno... prezzo?", "piu-qualita-meno-prezzo"),
        ("Su - e -- giù", "su-e-giu"),
    ];

    for (title, slug) in titles {
        let article = Article::compose(ArticleInput::titled(title)).await?;

        assert_eq!(slug_of(&article).await?.as_deref(), Some(slug), "{title}");
    }

    Ok(())
}

#[laravel::test]
async fn articles_with_the_same_title_get_numbered_slugs(_app: Application) -> laravel::Result<()> {
    let first = Article::compose(ArticleInput::titled("Chi siamo")).await?;
    let second = Article::compose(ArticleInput::titled("Chi siamo")).await?;
    let third = Article::compose(ArticleInput::titled("Chi siamo")).await?;

    assert_eq!(slug_of(&first).await?.as_deref(), Some("chi-siamo"));
    assert_eq!(slug_of(&second).await?.as_deref(), Some("chi-siamo-2"));
    assert_eq!(slug_of(&third).await?.as_deref(), Some("chi-siamo-3"));

    Ok(())
}

#[laravel::test]
async fn a_generated_slug_skips_a_number_taken_by_a_slug_written_by_hand(_app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput::titled("Chi siamo")).await?;
    Article::compose(with_slug("La nostra storia", "chi-siamo-2")).await?;

    let article = Article::compose(ArticleInput::titled("Chi siamo")).await?;

    assert_eq!(slug_of(&article).await?.as_deref(), Some("chi-siamo-3"));

    Ok(())
}

#[laravel::test]
async fn articles_with_the_same_255_character_title_get_distinct_slugs_that_fit(
    _app: Application,
) -> laravel::Result<()> {
    let title = "a".repeat(255);

    let first = Article::compose(ArticleInput::titled(&title)).await?;
    let second = Article::compose(ArticleInput::titled(&title)).await?;

    assert_eq!(slug_of(&first).await?, Some(title.clone()));
    assert_eq!(slug_of(&second).await?, Some(format!("{}-2", "a".repeat(253))));

    Ok(())
}

#[laravel::test]
async fn a_slug_shortened_to_fit_its_number_does_not_end_its_base_with_a_hyphen(
    _app: Application,
) -> laravel::Result<()> {
    let title = format!("{} bc", "a".repeat(252));

    Article::compose(ArticleInput::titled(&title)).await?;
    let second = Article::compose(ArticleInput::titled(&title)).await?;

    assert_eq!(slug_of(&second).await?, Some(format!("{}-2", "a".repeat(252))));

    Ok(())
}

#[laravel::test]
async fn revising_with_a_blank_slug_generates_it_again_from_the_current_title(
    _app: Application,
) -> laravel::Result<()> {
    Article::compose(ArticleInput::titled("La nostra storia")).await?;
    let mut article = Article::compose(ArticleInput {
        secondary: Some([("it".into(), secondary_text("Chi siamo", None))].into()),
        ..ArticleInput::titled("Chi siamo")
    })
    .await?;

    article
        .revise(ArticleInput {
            slug: Present(None),
            secondary: Some([("it".into(), secondary_text("Chi siamo oggi", Some(" ")))].into()),
            ..ArticleInput::titled("La nostra storia")
        })
        .await?;
    assert_eq!(slug_of(&article).await?.as_deref(), Some("la-nostra-storia-2"));
    let secondary = article.translation_in("it").await?.unwrap();
    assert_eq!(secondary.slug.as_deref(), Some("chi-siamo-oggi"));

    article.revise(with_slug("La nostra storia", "")).await?;
    assert_eq!(
        slug_of(&article).await?.as_deref(),
        Some("la-nostra-storia-2"),
        "its own slug does not count as taken"
    );

    Ok(())
}

#[laravel::test]
async fn revising_with_an_entirely_empty_secondary_locale_text_deletes_it(app: Application) -> laravel::Result<()> {
    let mut article = Article::compose(ArticleInput {
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    subtitle: Present(Some("Sottotitolo".into())),
                    description: Present(Some("<p>Testo</p>".into())),
                    ..secondary_text("Chi siamo", Some("chi-siamo"))
                },
            )]
            .into(),
        ),
        ..ArticleInput::titled("About us")
    })
    .await?;

    article
        .revise(ArticleInput {
            secondary: Some(
                [(
                    "it".into(),
                    ArticleTextInput {
                        title: Present(Some("  ".into())),
                        slug: Present(Some(String::new())),
                        ..Default::default()
                    },
                )]
                .into(),
            ),
            ..with_slug("About us", "about-us")
        })
        .await?;

    assert!(article.translation_in("it").await?.is_none());
    assert_eq!(article.translation_in("en").await?.unwrap().title, "About us");
    app.assert_database_count("article_translations", 1).await;

    article
        .revise(ArticleInput {
            secondary: Some([("it".into(), ArticleTextInput::default())].into()),
            ..with_slug("About us", "about-us")
        })
        .await?;
    app.assert_database_count("article_translations", 1).await;

    Ok(())
}

#[laravel::test]
async fn revising_without_any_secondary_locale_text_keeps_it(app: Application) -> laravel::Result<()> {
    let mut article = Article::compose(ArticleInput {
        secondary: Some([("it".into(), secondary_text("Chi siamo", Some("chi-siamo")))].into()),
        ..ArticleInput::titled("About us")
    })
    .await?;

    article.revise(with_slug("About us, revised", "about-us")).await?;

    let kept = article.translation_in("it").await?.expect("Secondary Locale text kept");
    assert_eq!(kept.title, "Chi siamo");
    app.assert_database_count("article_translations", 2).await;

    Ok(())
}

#[laravel::test]
async fn an_entirely_empty_secondary_locale_text_creates_no_text_in_that_locale(
    app: Application,
) -> laravel::Result<()> {
    let article = Article::compose(ArticleInput {
        secondary: Some([("it".into(), ArticleTextInput::default())].into()),
        ..ArticleInput::titled("About us")
    })
    .await?;

    assert!(article.translation_in("it").await?.is_none());
    app.assert_database_count("article_translations", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_slug_written_by_hand_is_saved_as_it_is(_app: Application) -> laravel::Result<()> {
    let mut article = Article::compose(with_slug("Chi siamo", "la-nostra-storia")).await?;
    assert_eq!(slug_of(&article).await?.as_deref(), Some("la-nostra-storia"));

    article.revise(with_slug("Chi siamo", "storia-2026")).await?;
    assert_eq!(slug_of(&article).await?.as_deref(), Some("storia-2026"));

    Ok(())
}

#[laravel::test]
async fn a_slug_written_by_hand_is_rejected_outside_lowercase_letters_digits_and_hyphens(
    _app: Application,
) -> laravel::Result<()> {
    let mut article = Article::compose(ArticleInput::titled("Contatti")).await?;

    for slug in [
        "Chi-Siamo",
        "chi siamo",
        "chi_siamo",
        "chi-siamo!",
        "città",
        "chi/siamo",
        " chi-siamo",
    ] {
        let result = Article::compose(with_slug("Chi siamo", slug)).await;
        assert_eq!(rejected_fields(result), ["slug"], "creating with {slug:?}");

        let result = article.revise(with_slug("Contatti", slug)).await;
        assert_eq!(rejected_fields(result), ["slug"], "revising to {slug:?}");
    }

    assert_eq!(slug_of(&article).await?.as_deref(), Some("contatti"));

    Ok(())
}

#[laravel::test]
async fn a_slug_written_by_hand_is_rejected_when_another_article_has_it(_app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput::titled("Chi siamo")).await?;
    let mut contacts = Article::compose(ArticleInput::titled("Contatti")).await?;

    let result = Article::compose(with_slug("Chi siamo, di nuovo", "chi-siamo")).await;
    assert_eq!(rejected_fields(result), ["slug"]);

    let result = contacts.revise(with_slug("Contatti", "chi-siamo")).await;
    assert_eq!(rejected_fields(result), ["slug"]);

    assert_eq!(slug_of(&contacts).await?.as_deref(), Some("contatti"));

    Ok(())
}

#[laravel::test(app = crate::common::single_website_locale)]
async fn a_slug_that_another_website_address_owns_is_rejected_or_never_generated(
    _app: Application,
) -> laravel::Result<()> {
    let mut contacts = Article::compose(ArticleInput::titled("Contatti")).await?;

    for slug in ["admin-era", "up", "api", "build", "storage", "broadcasting"] {
        let result = Article::compose(with_slug("Chi siamo", slug)).await;
        assert_eq!(rejected_fields(result), ["slug"], "creating with {slug:?}");

        let result = contacts.revise(with_slug("Contatti", slug)).await;
        assert_eq!(rejected_fields(result), ["slug"], "revising to {slug:?}");
    }
    assert_eq!(slug_of(&contacts).await?.as_deref(), Some("contatti"));

    let up = Article::compose(ArticleInput::titled("Up")).await?;
    let admin = Article::compose(ArticleInput::titled("Admin Era")).await?;
    assert_eq!(slug_of(&up).await?.as_deref(), Some("up-2"));
    assert_eq!(slug_of(&admin).await?.as_deref(), Some("admin-era-2"));

    Ok(())
}

#[laravel::test]
async fn retrying_a_revision_after_a_duplicate_slug_publishes_the_article(_app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput::titled("Chi siamo")).await?;
    let mut article = Article::compose(ArticleInput::titled("Bozza")).await?;

    let result = article
        .revise(ArticleInput {
            is_active: true,
            ..with_slug("Contatti", "chi-siamo")
        })
        .await;

    assert_eq!(rejected_fields(result), ["slug"]);
    assert!(!article.is_active);

    article
        .revise(ArticleInput {
            is_active: true,
            ..with_slug("Contatti", "contatti")
        })
        .await?;

    let saved = Article::query()
        .with_translation()
        .active()
        .find_or_fail(article.id)
        .await?;
    assert_eq!(saved.translation.title, "Contatti");
    assert_eq!(saved.translation.slug.as_deref(), Some("contatti"));

    Ok(())
}

#[laravel::test]
async fn revising_an_article_with_its_own_slug_is_accepted(_app: Application) -> laravel::Result<()> {
    let mut article = Article::compose(ArticleInput::titled("Chi siamo")).await?;

    article.revise(with_slug("La nostra storia", "chi-siamo")).await?;

    let article = Article::query().with_translation().find_or_fail(article.id).await?;
    assert_eq!(article.translation.slug.as_deref(), Some("chi-siamo"));
    assert_eq!(article.translation.title, "La nostra storia");

    Ok(())
}

#[laravel::test]
async fn a_title_with_no_usable_characters_asks_for_a_slug(app: Application) -> laravel::Result<()> {
    for title in ["!!!", "«» — …", "???  ///"] {
        let result = Article::compose(ArticleInput::titled(title)).await;

        assert_eq!(
            rejections(result),
            [("slug".to_string(), vec!["form.slugNotGenerated".to_string()])],
            "{title}"
        );
    }
    app.assert_database_empty("articles").await;

    let article = Article::compose(with_slug("!!!", "esclamazioni")).await?;
    assert_eq!(slug_of(&article).await?.as_deref(), Some("esclamazioni"));

    Ok(())
}

#[laravel::test]
async fn a_failed_translation_leaves_no_article_behind(app: Application) -> laravel::Result<()> {
    Article::compose(with_slug("Chi siamo", "chi-siamo")).await?;

    let result = Article::compose(with_slug("Chi siamo, di nuovo", "chi-siamo")).await;

    assert!(result.is_err());

    app.assert_database_count("articles", 1).await;
    app.assert_database_count("article_translations", 1).await;

    Ok(())
}

#[laravel::test]
async fn revising_an_article_changes_it_and_its_translation_together(_app: Application) -> laravel::Result<()> {
    let mut article = Article::compose(ArticleInput::titled("Chi siamo")).await?;

    article
        .revise(ArticleInput {
            color: sent("#112233"),
            subtitle: sent("Dal 1990"),
            ..ArticleInput::titled("La nostra storia")
        })
        .await?;

    let article = Article::query().with_translation().find_or_fail(article.id).await?;

    assert_eq!(article.color.as_deref(), Some("#112233"));
    assert_eq!(article.translation.title, "La nostra storia");
    assert_eq!(article.translation.subtitle.as_deref(), Some("Dal 1990"));

    Ok(())
}

#[laravel::test]
async fn only_published_articles_are_read_as_published(_app: Application) -> laravel::Result<()> {
    Article::compose(ArticleInput::titled("Bozza")).await?;
    Article::compose(ArticleInput {
        is_active: true,
        ..ArticleInput::titled("Chi siamo")
    })
    .await?;

    let published = Article::query().with_translation().published("en").get().await?;

    let titles: Vec<&str> = published
        .iter()
        .map(|article| article.translation.title.as_str())
        .collect();
    assert_eq!(titles, ["Chi siamo"]);

    Ok(())
}

#[laravel::test]
async fn an_article_cannot_have_two_translations_in_the_same_language(app: Application) -> laravel::Result<()> {
    let article = Article::compose(ArticleInput::titled("Chi siamo")).await?;

    let second: laravel::Result<ArticleTranslation> = laravel::db::transaction(async |_| {
        create!(article.translations() { locale: "en", title: "Chi siamo, di nuovo" }).await
    })
    .await;

    assert!(second.is_err());
    app.assert_database_count("article_translations", 1).await;

    Ok(())
}

#[laravel::test]
async fn deleting_an_article_removes_its_translation(app: Application) -> laravel::Result<()> {
    let article = Article::compose(ArticleInput::titled("Chi siamo")).await?;

    article.delete().await?;

    app.assert_database_empty("articles").await;
    app.assert_database_empty("article_translations").await;

    Ok(())
}

#[laravel::test]
async fn the_english_translation_cannot_be_deleted_on_its_own(app: Application) -> laravel::Result<()> {
    let created = Article::compose(ArticleInput::titled("Chi siamo")).await?;
    let article = Article::query().with_translation().find_or_fail(created.id).await?;
    let translation: ArticleTranslation = (*article.translation).clone();

    let result = translation.delete().await;

    assert!(result.is_err());
    app.assert_database_count("article_translations", 1).await;

    Ok(())
}

fn under(parent: &Article, title: &str) -> ArticleInput {
    ArticleInput {
        parent_id: Some(parent.id),
        ..ArticleInput::titled(title)
    }
}

async fn child_titles(parent: Option<&Article>) -> laravel::Result<Vec<String>> {
    let siblings = match parent {
        Some(parent) => Article::query().children_of(parent.id),
        None => Article::query().roots(),
    };
    let children = siblings.in_reading_order().with_translation().get().await?;

    Ok(children
        .iter()
        .map(|article| article.translation.title.clone())
        .collect())
}

#[laravel::test]
async fn an_article_created_under_a_parent_is_among_its_children(_app: Application) -> laravel::Result<()> {
    let company = Article::compose(ArticleInput::titled("Azienda")).await?;
    let products = Article::compose(ArticleInput::titled("Prodotti")).await?;
    Article::compose(under(&company, "Chi siamo")).await?;
    Article::compose(under(&products, "Catalogo")).await?;

    assert_eq!(child_titles(Some(&company)).await?, ["Chi siamo"]);
    assert_eq!(child_titles(Some(&products)).await?, ["Catalogo"]);

    Ok(())
}

#[laravel::test]
async fn a_parent_that_does_not_exist_is_rejected(app: Application) -> laravel::Result<()> {
    let mut article = Article::compose(ArticleInput::titled("Chi siamo")).await?;
    let under_nobody = |title: &str| ArticleInput {
        parent_id: Some(article.id + 1000),
        ..ArticleInput::titled(title)
    };

    let result = Article::compose(under_nobody("Contatti")).await;
    assert_eq!(rejected_fields(result), ["parent_id"]);

    let result = article.revise(under_nobody("Chi siamo")).await;
    assert_eq!(rejected_fields(result), ["parent_id"]);

    app.assert_database_count("articles", 1).await;
    assert_eq!(child_titles(None).await?, ["Chi siamo"]);

    Ok(())
}

#[laravel::test]
async fn an_article_cannot_sit_under_itself_or_one_of_its_descendants(_app: Application) -> laravel::Result<()> {
    let mut company = Article::compose(ArticleInput::titled("Azienda")).await?;
    let history = Article::compose(under(&company, "Storia")).await?;
    let founders = Article::compose(under(&history, "Fondatori")).await?;

    for parent in [&company.clone(), &history, &founders] {
        let result = company.revise(under(parent, "Azienda")).await;

        assert_eq!(rejected_fields(result), ["parent_id"], "under {}", parent.id);
    }

    assert_eq!(child_titles(None).await?, ["Azienda"]);
    assert_eq!(child_titles(Some(&company)).await?, ["Storia"]);
    assert_eq!(child_titles(Some(&history)).await?, ["Fondatori"]);

    Ok(())
}

#[laravel::test]
async fn an_article_can_move_to_another_branch(_app: Application) -> laravel::Result<()> {
    let company = Article::compose(ArticleInput::titled("Azienda")).await?;
    let products = Article::compose(ArticleInput::titled("Prodotti")).await?;
    let history = Article::compose(under(&company, "Storia")).await?;
    let mut founders = Article::compose(under(&history, "Fondatori")).await?;

    founders.revise(under(&products, "Fondatori")).await?;

    assert_eq!(child_titles(Some(&products)).await?, ["Fondatori"]);
    assert_eq!(child_titles(Some(&history)).await?, Vec::<String>::new());

    founders.revise(under(&company, "Fondatori")).await?;

    assert_eq!(child_titles(Some(&company)).await?, ["Storia", "Fondatori"]);

    Ok(())
}

#[laravel::test]
async fn an_article_with_children_cannot_be_deleted(_app: Application) -> laravel::Result<()> {
    let company = Article::compose(ArticleInput::titled("Azienda")).await?;
    Article::compose(under(&company, "Storia")).await?;

    let error = company
        .clone()
        .delete()
        .await
        .expect_err("the deletion should be refused");

    assert!(
        error.downcast_ref::<ArticleHasChildren>().is_some(),
        "expected ArticleHasChildren, got: {error}"
    );
    assert_eq!(child_titles(None).await?, ["Azienda"]);
    assert_eq!(child_titles(Some(&company)).await?, ["Storia"]);

    Ok(())
}

#[laravel::test]
async fn an_article_without_children_can_be_deleted(_app: Application) -> laravel::Result<()> {
    let company = Article::compose(ArticleInput::titled("Azienda")).await?;
    let history = Article::compose(under(&company, "Storia")).await?;

    history.delete().await?;
    assert_eq!(child_titles(Some(&company)).await?, Vec::<String>::new());

    company.delete().await?;
    assert_eq!(child_titles(None).await?, Vec::<String>::new());

    Ok(())
}

fn sorted_under(parent: Option<&Article>, title: &str, sort: i32) -> ArticleInput {
    ArticleInput {
        parent_id: parent.map(|parent| parent.id),
        sort: Some(sort),
        ..ArticleInput::titled(title)
    }
}

#[laravel::test]
async fn a_new_article_goes_after_the_last_of_its_siblings(_app: Application) -> laravel::Result<()> {
    let company = Article::compose(ArticleInput::titled("Azienda")).await?;

    assert_eq!(Article::compose(under(&company, "Storia")).await?.sort, 0);
    assert_eq!(Article::compose(under(&company, "Sedi")).await?.sort, 1);
    assert_eq!(Article::compose(under(&company, "Persone")).await?.sort, 2);

    Article::compose(sorted_under(Some(&company), "Valori", 9)).await?;
    Article::compose(sorted_under(Some(&company), "Premi", 4)).await?;

    assert_eq!(Article::compose(under(&company, "Lavora con noi")).await?.sort, 10);

    Ok(())
}

#[laravel::test]
async fn automatic_sort_reports_when_siblings_have_no_larger_value(app: Application) -> laravel::Result<()> {
    Article::compose(sorted_under(None, "Ultimo posto", i32::MAX)).await?;

    let result = Article::compose(ArticleInput::titled("Nuovo Article")).await;

    assert_eq!(rejected_fields(result), ["sort"]);
    app.assert_database_count("articles", 1).await;

    Ok(())
}

#[laravel::test]
async fn children_of_another_parent_do_not_affect_the_sort(_app: Application) -> laravel::Result<()> {
    let company = Article::compose(ArticleInput::titled("Azienda")).await?;
    let products = Article::compose(ArticleInput::titled("Prodotti")).await?;
    Article::compose(sorted_under(Some(&company), "Storia", 5)).await?;
    let offices = Article::compose(under(&company, "Sedi")).await?;

    assert_eq!(offices.sort, 6);
    assert_eq!(Article::compose(under(&products, "Catalogo")).await?.sort, 0);
    assert_eq!(Article::compose(under(&products, "Novità")).await?.sort, 1);
    assert_eq!(Article::compose(under(&offices, "Milano")).await?.sort, 0);

    Ok(())
}

#[laravel::test]
async fn articles_without_a_parent_are_sorted_among_themselves(_app: Application) -> laravel::Result<()> {
    let company = Article::compose(ArticleInput::titled("Azienda")).await?;
    Article::compose(sorted_under(Some(&company), "Storia", 20)).await?;

    assert_eq!(company.sort, 0);
    assert_eq!(Article::compose(ArticleInput::titled("Prodotti")).await?.sort, 1);

    Article::compose(sorted_under(None, "Contatti", 7)).await?;

    assert_eq!(Article::compose(ArticleInput::titled("Notizie")).await?.sort, 8);

    Ok(())
}

#[laravel::test]
async fn children_are_read_by_sort_and_then_in_order_of_creation(_app: Application) -> laravel::Result<()> {
    let company = Article::compose(ArticleInput::titled("Azienda")).await?;

    for parent in [Some(&company), None] {
        Article::compose(sorted_under(parent, "Terzo", 30)).await?;
        Article::compose(sorted_under(parent, "Secondo, creato prima", 20)).await?;
        Article::compose(sorted_under(parent, "Primo", 10)).await?;
        Article::compose(sorted_under(parent, "Secondo, creato dopo", 20)).await?;
    }

    let in_order = ["Primo", "Secondo, creato prima", "Secondo, creato dopo", "Terzo"];
    assert_eq!(child_titles(Some(&company)).await?, in_order);
    assert_eq!(child_titles(None).await?[1..], in_order);

    Ok(())
}

fn described(description: &str) -> ArticleInput {
    ArticleInput {
        description: sent(description),
        ..ArticleInput::titled("Chi siamo")
    }
}

async fn description_of(article: &Article) -> laravel::Result<Option<String>> {
    let article = Article::query().with_translation().find_or_fail(article.id).await?;

    Ok(article.translation.description.clone())
}

async fn saved_description(description: &str) -> laravel::Result<Option<String>> {
    let article = Article::compose(described(description)).await?;

    description_of(&article).await
}

#[laravel::test]
async fn a_script_is_removed_from_the_description_with_its_content(_app: Application) -> laravel::Result<()> {
    let saved = saved_description("<p>Benvenuti</p><script>alert('xss')</script>").await?;

    assert_eq!(saved.as_deref(), Some("<p>Benvenuti</p>"));

    Ok(())
}

#[laravel::test]
async fn an_event_attribute_is_removed_and_the_rest_of_the_tag_stays(_app: Application) -> laravel::Result<()> {
    let saved = saved_description(
        r#"<p onclick="alert(1)">Benvenuti</p><img src="https://example.com/foto.jpg" onerror="alert(1)">"#,
    )
    .await?;

    assert_eq!(
        saved.as_deref(),
        Some(r#"<p>Benvenuti</p><img src="https://example.com/foto.jpg">"#)
    );

    Ok(())
}

#[laravel::test]
async fn a_link_with_a_javascript_address_loses_its_address(_app: Application) -> laravel::Result<()> {
    let saved = saved_description(r#"<a href="javascript:alert(1)">Scopri</a>"#).await?;

    assert_eq!(saved.as_deref(), Some(r#"<a rel="noopener noreferrer">Scopri</a>"#));

    Ok(())
}

#[laravel::test]
async fn an_iframe_is_removed(_app: Application) -> laravel::Result<()> {
    let saved = saved_description(r#"<p>Video</p><iframe src="https://example.com/embed"></iframe>"#).await?;

    assert_eq!(saved.as_deref(), Some("<p>Video</p>"));

    Ok(())
}

#[laravel::test]
async fn a_style_attribute_is_removed(_app: Application) -> laravel::Result<()> {
    let saved = saved_description(r#"<p style="position:fixed">Benvenuti</p>"#).await?;

    assert_eq!(saved.as_deref(), Some("<p>Benvenuti</p>"));

    Ok(())
}

#[laravel::test]
async fn a_link_with_an_https_address_stays_and_does_not_expose_the_opener(_app: Application) -> laravel::Result<()> {
    let saved = saved_description(r#"<a href="https://example.com/">Sito</a>"#).await?;

    assert_eq!(
        saved.as_deref(),
        Some(r#"<a href="https://example.com/" rel="noopener noreferrer">Sito</a>"#)
    );

    Ok(())
}

const FORMATTED_TEXT: &str = concat!(
    "<h2>La nostra storia</h2>",
    "<p>Nati nel <strong>1980</strong>, cresciuti <em>insieme</em>.</p>",
    "<ul><li>Milano</li><li>Roma</li></ul>",
    "<ol><li>Primo</li><li>Secondo</li></ol>",
    "<table><thead><tr><th>Anno</th></tr></thead><tbody><tr><td>1980</td></tr></tbody></table>",
    r#"<img src="https://example.com/sede.jpg" alt="La sede">"#,
);

#[laravel::test]
async fn formatted_text_is_saved_as_it_is(_app: Application) -> laravel::Result<()> {
    let saved = saved_description(FORMATTED_TEXT).await?;

    assert_eq!(saved.as_deref(), Some(FORMATTED_TEXT));

    Ok(())
}

#[laravel::test]
async fn the_abstract_is_cleaned_like_the_description(_app: Application) -> laravel::Result<()> {
    let created = Article::compose(ArticleInput {
        r#abstract: sent(r#"<p onclick="alert(1)">In breve</p><script>alert(1)</script>"#),
        ..ArticleInput::titled("Chi siamo")
    })
    .await?;

    let article = Article::query().with_translation().find_or_fail(created.id).await?;

    assert_eq!(article.translation.r#abstract.as_deref(), Some("<p>In breve</p>"));

    Ok(())
}

#[laravel::test]
async fn the_titles_are_plain_text_saved_as_they_are_written(_app: Application) -> laravel::Result<()> {
    let written = ArticleInput {
        title: Some("<b>Chi</b> siamo <script>alert(1)</script>".into()),
        menu_title: sent(r#"<a href="javascript:alert(1)">Chi siamo</a>"#),
        subtitle: sent(r#"<p onclick="alert(1)">Dal 1980</p>"#),
        slug: sent("chi-siamo"),
        ..Default::default()
    };
    let mut created = Article::compose(written.clone()).await?;

    let article = Article::query().with_translation().find_or_fail(created.id).await?;

    assert_eq!(Some(&article.translation.title), written.title.as_ref());
    assert_eq!(
        article.translation.menu_title.as_deref(),
        written.menu_title.present().and_then(Option::as_deref)
    );
    assert_eq!(
        article.translation.subtitle.as_deref(),
        written.subtitle.present().and_then(Option::as_deref)
    );

    let rewritten = ArticleInput {
        title: Some(r#"<i>Dove</i> siamo <iframe src="https://example.com/"></iframe>"#.into()),
        menu_title: sent(r#"<img src="x" onerror="alert(1)">Dove siamo"#),
        subtitle: sent(r#"<p style="position:fixed">Dal 1990</p>"#),
        ..written
    };
    created.revise(rewritten.clone()).await?;

    let article = Article::query().with_translation().find_or_fail(created.id).await?;

    assert_eq!(Some(&article.translation.title), rewritten.title.as_ref());
    assert_eq!(
        article.translation.menu_title.as_deref(),
        rewritten.menu_title.present().and_then(Option::as_deref)
    );
    assert_eq!(
        article.translation.subtitle.as_deref(),
        rewritten.subtitle.present().and_then(Option::as_deref)
    );

    Ok(())
}

#[laravel::test]
async fn a_description_with_nothing_allowed_is_saved_empty(_app: Application) -> laravel::Result<()> {
    let saved = saved_description(r#"<script>alert(1)</script><iframe src="https://example.com/"></iframe>"#).await?;

    assert_eq!(saved.as_deref(), Some(""));

    Ok(())
}

#[laravel::test]
async fn revising_an_article_cleans_its_abstract_and_description(_app: Application) -> laravel::Result<()> {
    let mut article = Article::compose(described("<p>Benvenuti</p>")).await?;

    article
        .revise(ArticleInput {
            r#abstract: sent(r#"<p style="position:fixed">In breve</p>"#),
            ..described(r#"<p>Bentornati</p><script>alert(1)</script><a href="javascript:alert(1)">Scopri</a>"#)
        })
        .await?;

    let article = Article::query().with_translation().find_or_fail(article.id).await?;

    assert_eq!(article.translation.r#abstract.as_deref(), Some("<p>In breve</p>"));
    assert_eq!(
        article.translation.description.as_deref(),
        Some(r#"<p>Bentornati</p><a rel="noopener noreferrer">Scopri</a>"#)
    );

    Ok(())
}

#[laravel::test]
async fn saving_cleaned_text_again_does_not_change_it(_app: Application) -> laravel::Result<()> {
    let written = format!(r#"{FORMATTED_TEXT}<a href="https://example.com/" onclick="alert(1)">Sito</a>"#);
    let mut article = Article::compose(ArticleInput {
        r#abstract: Present(Some(written.clone())),
        ..described(&written)
    })
    .await?;
    let cleaned = Article::query()
        .with_translation()
        .find_or_fail(article.id)
        .await?
        .translation;
    let cleaned_again = |title: &str| ArticleInput {
        r#abstract: Present(cleaned.r#abstract.clone()),
        description: Present(cleaned.description.clone()),
        ..ArticleInput::titled(title)
    };

    // An update where nothing changed runs no hook, so the title changes...
    article.revise(cleaned_again("Dove siamo")).await?;
    let revised = Article::query().with_translation().find_or_fail(article.id).await?;

    assert_eq!(revised.translation.title, "Dove siamo");
    assert_eq!(revised.translation.r#abstract, cleaned.r#abstract);
    assert_eq!(revised.translation.description, cleaned.description);

    let composed = Article::compose(cleaned_again("Contatti")).await?;
    let composed = Article::query().with_translation().find_or_fail(composed.id).await?;

    assert_eq!(composed.translation.r#abstract, cleaned.r#abstract);
    assert_eq!(composed.translation.description, cleaned.description);

    Ok(())
}

#[laravel::test]
async fn a_translation_created_outside_compose_is_cleaned(_app: Application) -> laravel::Result<()> {
    let article = Article::factory().create().await?;

    let created = create!(article.translations() {
        locale: "it",
        title: "Chi siamo",
        r#abstract: "<p>In breve</p><script>alert(1)</script>",
        description: r#"<p onclick="alert(1)">Benvenuti</p>"#,
    })
    .await?;

    let translation = ArticleTranslation::find_or_fail(created.id).await?;

    assert_eq!(translation.r#abstract.as_deref(), Some("<p>In breve</p>"));
    assert_eq!(translation.description.as_deref(), Some("<p>Benvenuti</p>"));

    Ok(())
}

#[laravel::test]
async fn the_database_rejects_a_negative_article_sort(_app: Application) {
    let error = create!(Article::factory() { sort: -1 }).await.unwrap_err();
    assert!(error.to_string().contains("articles_sort_non_negative"), "{error}");
}

#[laravel::test]
async fn the_article_scopes_keep_the_filters_already_on_the_query(_app: Application) -> laravel::Result<()> {
    let company = Article::compose(ArticleInput::titled("Company")).await?;
    let history = Article::compose(ArticleInput {
        is_active: true,
        ..under(&company, "History")
    })
    .await?;
    Article::compose(under(&company, "Team")).await?;

    let published = Article::query().active().children_of(company.id).get().await?;
    assert_eq!(
        published.iter().map(|article| article.id).collect::<Vec<_>>(),
        [history.id]
    );
    assert_eq!(Article::query().children_of(company.id).count().await?, 2);

    let of_company = ArticleTranslation::query()
        .filter(ArticleTranslation::article_id.eq(company.id))
        .by_slug("history")
        .first()
        .await?;
    assert!(of_company.is_none());

    let unpublished = ArticleTranslation::query()
        .filter(ArticleTranslation::article_id.eq(company.id))
        .for_locale("en")
        .published()
        .first()
        .await?;
    assert!(unpublished.is_none());

    Ok(())
}

async fn published_with_italian(title: &str, slug: &str, italian_slug: Option<&str>) -> laravel::Result<Article> {
    Article::compose(ArticleInput {
        is_active: true,
        slug: Present(Some(slug.into())),
        secondary: italian_slug.map(|slug| {
            [(
                "it".to_owned(),
                ArticleTextInput {
                    title: Present(Some(title.into())),
                    slug: Present(Some(slug.into())),
                    ..Default::default()
                },
            )]
            .into()
        }),
        ..ArticleInput::titled(title)
    })
    .await
}

#[laravel::test]
async fn a_page_found_by_its_primary_slug_is_the_text_of_that_article(_app: Application) -> laravel::Result<()> {
    let company = published_with_italian("Company", "company", Some("azienda")).await?;
    published_with_italian("Other", "other", Some("company")).await?;
    published_with_italian("Alone", "alone", None).await?;

    let italian = ArticleTranslation::resolve_primary_path("it", "company")
        .await?
        .expect("the Italian text of the Article");
    assert_eq!(
        (italian.article_id, italian.slug.as_deref()),
        (company.id, Some("azienda"))
    );
    assert!(ArticleTranslation::resolve_primary_path("it", "alone").await?.is_none());
    assert!(
        ArticleTranslation::resolve_primary_path("en", "azienda")
            .await?
            .is_none()
    );

    Ok(())
}

static COMMITTED_DATABASE: LazyLock<String> = LazyLock::new(common::database_name);

fn with_committed_articles() -> Application {
    on_committed_database(&COMMITTED_DATABASE).create()
}

#[laravel::test(app = with_committed_articles)]
async fn a_cancelled_article_write_is_tried_three_times_taking_the_lock_each_time(
    app: Application,
) -> laravel::Result<()> {
    common::on_created_database(
        &COMMITTED_DATABASE,
        Box::pin(async {
            app.command("migrate --force").await.assert_successful();
            let article = Article::compose(ArticleInput::titled("Company")).await?;
            db::query!(
                "CREATE FUNCTION cancel() RETURNS trigger LANGUAGE plpgsql AS \
                 $$ BEGIN RAISE EXCEPTION 'cancelled' USING ERRCODE = '40001'; END $$"
            )
            .statement()
            .await?;
            db::query!("CREATE TRIGGER cancel BEFORE INSERT ON examples FOR EACH ROW EXECUTE FUNCTION cancel()")
                .statement()
                .await?;
            db::query!("CREATE TRIGGER cancel BEFORE INSERT ON articles FOR EACH ROW EXECUTE FUNCTION cancel()")
                .statement()
                .await?;
            let locks = Arc::new(AtomicUsize::new(0));
            let counter = Arc::clone(&locks);
            db::listen(move |query| {
                if query.sql.starts_with("LOCK TABLE \"articles\"") {
                    counter.fetch_add(1, Ordering::SeqCst);
                }
            });

            assert!(Article::compose(ArticleInput::titled("Team")).await.is_err());
            assert_eq!(locks.swap(0, Ordering::SeqCst), 3);

            let example = ExampleInput {
                article_2_id: Some(article.id),
                ..ExampleInput::titled("Example")
            };
            assert!(Example::save_form(None, example).await.is_err());
            assert_eq!(locks.load(Ordering::SeqCst), 3);

            Ok(())
        }),
    )
    .await
}

#[laravel::test]
async fn filtering_and_loading_are_independent_and_batch_the_requested_locale(
    _app: Application,
) -> laravel::Result<()> {
    let first = published_with_italian("Company", "company", Some("azienda")).await?;
    published_with_italian("History", "history", Some("storia")).await?;
    published_with_italian("English", "english", None).await?;
    let count = Arc::new(AtomicUsize::new(0));
    let queries = count.clone();
    db::listen(move |_| {
        queries.fetch_add(1, Ordering::Relaxed);
    });
    let filtered = Article::query().published("it").get().await?;
    assert_eq!(filtered.len(), 2);
    assert_eq!(count.swap(0, Ordering::Relaxed), 1);
    for size in [1, 2] {
        let rows = Article::query()
            .published("it")
            .with_locale("it")
            .order_by(Article::id)
            .limit(size)
            .get()
            .await?;
        assert_eq!(rows.len(), size as usize);
        assert_eq!(rows[0].localized_translation.as_ref().unwrap().locale, "it");
        assert_eq!(count.swap(0, Ordering::Relaxed), 2);
    }
    let record = Article::query()
        .with_locale("it")
        .with_translation()
        .with(Article::translations)
        .find_or_fail(first.id)
        .await?;
    assert_eq!(record.translation.locale, "en");
    assert_eq!(record.localized_translation.as_ref().unwrap().locale, "it");
    assert_eq!(record.translations.len(), 2);
    assert_eq!(count.swap(0, Ordering::Relaxed), 4);
    let direct = ArticleTranslation::query()
        .for_locale("it")
        .by_slug("azienda")
        .published()
        .first()
        .await?
        .unwrap();
    assert_eq!(direct.article_id, first.id);
    assert_eq!(count.swap(0, Ordering::Relaxed), 1);
    let localized = ArticleTranslation::resolve_primary_path("it", "company")
        .await?
        .unwrap();
    assert_eq!(localized.id, direct.id);
    // One lookup for the only segment of the primary path, one for the text in the requested locale.
    assert_eq!(count.load(Ordering::Relaxed), 2);
    Ok(())
}

#[laravel::test(app = primary_italian)]
async fn primary_slug_uses_the_configured_language_even_when_another_article_has_the_same_leaf(
    _app: Application,
) -> laravel::Result<()> {
    let company = Article::compose(ArticleInput {
        is_active: true,
        secondary: Some([("en".into(), secondary_text("Company", Some("company")))].into()),
        ..ArticleInput::titled("Azienda")
    })
    .await?;
    Article::compose(ArticleInput {
        is_active: true,
        secondary: Some([("en".into(), secondary_text("Other", Some("azienda")))].into()),
        ..ArticleInput::titled("Altro")
    })
    .await?;
    let text = ArticleTranslation::resolve_primary_path("en", "azienda")
        .await?
        .unwrap();
    assert_eq!(text.article_id, company.id);
    assert_eq!(text.slug.as_deref(), Some("company"));
    Ok(())
}

#[laravel::test]
async fn a_published_article_without_a_slug_is_readable_by_id_but_has_no_page(
    _app: Application,
) -> laravel::Result<()> {
    let article = create!(Article::factory() { is_active: true }).await?;
    create!(article.translations() { locale: "it", title: "Testo" }).await?;
    let found = Article::query()
        .published("it")
        .with_locale("it")
        .find_or_fail(article.id)
        .await?;
    assert!(
        found
            .localized_translation
            .as_ref()
            .unwrap()
            .page_path()
            .await?
            .is_none()
    );
    Ok(())
}

#[laravel::test]
async fn loading_a_locale_keeps_missing_and_blank_translations(_app: Application) -> laravel::Result<()> {
    let missing = published_with_italian("Alone", "alone", None).await?;
    let blank = published_with_italian("Blank", "blank", Some("vuoto")).await?;
    let mut text = blank.translation_in("it").await?.unwrap();
    update!(text { title: " \t" }).await?;

    let loaded = Article::query().with_locale("it").order_by(Article::id).get().await?;

    assert_eq!(
        loaded.iter().map(|article| article.id).collect::<Vec<_>>(),
        [missing.id, blank.id]
    );
    assert!(loaded[0].localized_translation.is_none());
    assert_eq!(loaded[1].localized_translation.as_ref().unwrap().title, " \t");
    Ok(())
}

#[laravel::test]
async fn a_blank_primary_title_still_identifies_the_article_in_another_language(
    _app: Application,
) -> laravel::Result<()> {
    let privacy = published_with_italian("Privacy", "privacy", Some("riservatezza")).await?;
    let mut text = privacy.translation_in("en").await?.unwrap();
    update!(text { title: "  " }).await?;

    let italian = ArticleTranslation::resolve_primary_path("it", "privacy").await?;
    assert_eq!(italian.and_then(|text| text.slug).as_deref(), Some("riservatezza"));
    assert!(
        ArticleTranslation::resolve_primary_path("en", "privacy")
            .await?
            .is_none()
    );
    Ok(())
}

fn slugged(parent: Option<&Article>, title: &str, slug: &str) -> ArticleInput {
    ArticleInput {
        parent_id: parent.map(|parent| parent.id),
        slug: sent(slug),
        ..ArticleInput::titled(title)
    }
}

fn in_italian(input: ArticleInput, slug: &str) -> ArticleInput {
    ArticleInput {
        secondary: Some([("it".into(), secondary_text(slug, Some(slug)))].into()),
        ..input
    }
}

async fn copied_parents(article: &Article) -> laravel::Result<Vec<Option<u64>>> {
    let texts = ArticleTranslation::query()
        .filter(ArticleTranslation::article_id.eq(article.id))
        .order_by(ArticleTranslation::locale)
        .get()
        .await?;

    Ok(texts.into_iter().map(|text| text.parent_id).collect())
}

#[laravel::test]
async fn a_slug_repeats_in_another_branch_but_not_between_siblings_or_roots(_app: Application) -> laravel::Result<()> {
    let company = Article::compose(slugged(None, "Company", "company")).await?;
    let services = Article::compose(slugged(None, "Services", "services")).await?;
    Article::compose(slugged(Some(&company), "History", "history")).await?;
    Article::compose(slugged(Some(&services), "History", "history")).await?;
    Article::compose(slugged(None, "History", "history")).await?;

    for parent in [Some(&company), None] {
        let result = Article::compose(slugged(parent, "Again", "history")).await;
        assert_eq!(rejected_fields(result), ["slug"]);
    }
    let generated = Article::compose(ArticleInput {
        parent_id: Some(services.id),
        ..ArticleInput::titled("History")
    })
    .await?;
    let text = ArticleTranslation::query()
        .filter(ArticleTranslation::article_id.eq(generated.id))
        .first()
        .await?
        .expect("a primary text");
    assert_ne!(text.slug.as_deref(), Some("history"));

    Ok(())
}

#[laravel::test]
async fn the_database_refuses_the_same_slug_between_siblings_and_between_roots(
    _app: Application,
) -> laravel::Result<()> {
    let company = Article::compose(slugged(None, "Company", "company")).await?;
    let first = Article::compose(slugged(Some(&company), "First", "first")).await?;
    Article::compose(slugged(Some(&company), "Second", "second")).await?;
    let root = Article::compose(slugged(None, "Root", "root")).await?;

    for (article, slug) in [(&first, "second"), (&root, "company")] {
        let write = db::transaction(async |_| {
            db::table("article_translations")
                .filter(db::col("article_id").eq(article.id))
                .update(db::values! { slug: slug })
                .await
        })
        .await;
        assert!(write.is_err(), "{slug} was written twice");
    }

    Ok(())
}

#[laravel::test]
async fn a_move_carries_the_parent_to_every_translation(_app: Application) -> laravel::Result<()> {
    let company = Article::compose(slugged(None, "Company", "company")).await?;
    let mut history = Article::compose(in_italian(slugged(None, "History", "history"), "storia")).await?;
    assert_eq!(copied_parents(&history).await?, [None, None]);

    history.revise(slugged(Some(&company), "History", "history")).await?;

    assert_eq!(copied_parents(&history).await?, [Some(company.id), Some(company.id)]);

    Ok(())
}

#[laravel::test]
async fn a_move_taken_in_a_locale_the_input_leaves_out_is_refused_and_changes_nothing(
    _app: Application,
) -> laravel::Result<()> {
    let company = Article::compose(slugged(None, "Company", "company")).await?;
    Article::compose(in_italian(slugged(Some(&company), "Old", "old"), "storia")).await?;
    let mut history = Article::compose(in_italian(slugged(None, "History", "history"), "storia")).await?;

    let result = history.revise(slugged(Some(&company), "History", "history")).await;

    assert_eq!(rejected_fields(result), ["secondary.it.slug"]);
    assert_eq!(Article::find_or_fail(history.id).await?.parent_id, None);
    assert_eq!(copied_parents(&history).await?, [None, None]);

    Ok(())
}

#[laravel::test]
async fn an_active_home_cannot_be_deactivated_moved_renamed_chosen_as_parent_or_deleted(
    _app: Application,
) -> laravel::Result<()> {
    let company = Article::compose(slugged(None, "Company", "company")).await?;
    let mut home = Article::compose(in_italian(slugged(None, "Home", "home"), "home")).await?;

    home.revise(ArticleInput {
        is_active: true,
        ..slugged(None, "Home", "home")
    })
    .await?;
    assert!(Article::find_or_fail(home.id).await?.is_active);

    for (input, field) in [
        (slugged(None, "Home", "home"), "is_active"),
        (
            ArticleInput {
                is_active: true,
                ..slugged(Some(&company), "Home", "home")
            },
            "parent_id",
        ),
        (
            ArticleInput {
                is_active: true,
                ..slugged(None, "Home", "start")
            },
            "slug",
        ),
        (
            ArticleInput {
                is_active: true,
                ..in_italian(slugged(None, "Home", "home"), "inizio")
            },
            "secondary.it.slug",
        ),
    ] {
        let mut stored = Article::find_or_fail(home.id).await?;
        assert_eq!(rejected_fields(stored.revise(input).await), [field]);
    }
    let child = Article::compose(slugged(Some(&home), "Team", "team")).await;
    assert_eq!(rejected_fields(child), ["parent_id"]);

    let error = Article::find_or_fail(home.id)
        .await?
        .delete()
        .await
        .expect_err("Home stays");
    assert!(error.is::<ArticleHomeProtected>(), "{error}");

    Ok(())
}

#[laravel::test]
async fn an_article_already_under_home_can_be_edited_there_or_moved_away_but_not_back(
    _app: Application,
) -> laravel::Result<()> {
    let home = Article::compose(slugged(None, "Home", "home")).await?;
    let team = Article::compose(slugged(None, "Team", "team")).await?;
    // The form refuses Home as a parent: this child is one saved before it did.
    for (table, key) in [("articles", "id"), ("article_translations", "article_id")] {
        db::table(table)
            .filter(db::col(key).eq(team.id))
            .update(db::values! { parent_id: home.id })
            .await?;
    }

    Article::find_or_fail(team.id)
        .await?
        .revise(slugged(Some(&home), "Our team", "team"))
        .await?;
    assert_eq!(Article::find_or_fail(team.id).await?.parent_id, Some(home.id));

    Article::find_or_fail(team.id)
        .await?
        .revise(slugged(None, "Our team", "team"))
        .await?;
    let back = Article::find_or_fail(team.id)
        .await?
        .revise(slugged(Some(&home), "Our team", "team"))
        .await;
    assert_eq!(rejected_fields(back), ["parent_id"]);

    Ok(())
}

static TWINS_DATABASE: LazyLock<String> = LazyLock::new(common::database_name);

fn with_committed_twins() -> Application {
    on_committed_database(&TWINS_DATABASE).create()
}

#[laravel::test(app = with_committed_twins)]
async fn two_siblings_saved_at_once_with_one_slug_leave_one(app: Application) -> laravel::Result<()> {
    common::on_created_database(
        &TWINS_DATABASE,
        Box::pin(async {
            app.command("migrate --force").await.assert_successful();
            let (first, second) = tokio::join!(
                Article::compose(slugged(None, "First", "twin")),
                Article::compose(slugged(None, "Second", "twin")),
            );
            assert!(first.is_ok() != second.is_ok());

            Ok(())
        }),
    )
    .await
}

#[laravel::test(app = crate::common::single_website_locale)]
async fn a_nested_article_with_a_reserved_slug_cannot_move_to_the_root(_app: Application) -> laravel::Result<()> {
    let company = Article::compose(slugged(None, "Company", "company")).await?;
    let mut api = Article::compose(slugged(Some(&company), "Api", "api")).await?;

    let result = api.revise(slugged(None, "Api", "api")).await;

    assert_eq!(rejected_fields(result), ["slug"]);
    assert_eq!(Article::find_or_fail(api.id).await?.parent_id, Some(company.id));

    Ok(())
}

#[laravel::test]
async fn home_rejects_a_different_slug_even_when_generated_for_a_new_locale(_app: Application) -> laravel::Result<()> {
    let mut home = Article::compose(slugged(None, "Home", "home")).await?;
    let result = home
        .revise(ArticleInput {
            secondary: Some(
                [(
                    "it".into(),
                    ArticleTextInput {
                        title: sent("Benvenuti"),
                        ..Default::default()
                    },
                )]
                .into(),
            ),
            ..slugged(None, "Home", "home")
        })
        .await;
    assert_eq!(rejected_fields(result), ["secondary.it.slug"]);
    assert_eq!(copied_parents(&home).await?, [None]);

    home.revise(in_italian(slugged(None, "Home", "home"), "home")).await?;
    let result = home
        .revise(ArticleInput {
            secondary: Some(
                [(
                    "it".into(),
                    ArticleTextInput {
                        slug: Present(None),
                        ..Default::default()
                    },
                )]
                .into(),
            ),
            ..slugged(None, "Home", "home")
        })
        .await;
    assert_eq!(rejected_fields(result), ["secondary.it.slug"]);
    Ok(())
}

#[laravel::test]
async fn the_parent_backfill_restores_every_existing_locale_once(app: Application) -> laravel::Result<()> {
    let root = Article::compose(slugged(None, "Company", "company")).await?;
    let child = Article::compose(in_italian(slugged(Some(&root), "History", "history"), "storia")).await?;
    db::query!("UPDATE article_translations SET parent_id = NULL")
        .update()
        .await?;

    for count in [2, 0] {
        app.command("eracms:backfill-article-parents")
            .await
            .assert_successful()
            .assert_output_contains(&format!("Article translations updated: {count}"));
        assert_eq!(copied_parents(&child).await?, [Some(root.id); 2]);
        assert_eq!(copied_parents(&root).await?, [None]);
    }
    Ok(())
}
