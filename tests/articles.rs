use app::models::{Article, ArticleInput, ArticleTranslation};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::validation::InvalidInput;

fn titled(title: &str) -> ArticleInput {
    ArticleInput {
        title: title.into(),
        ..Default::default()
    }
}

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
async fn an_article_created_with_only_a_title_has_its_italian_translation(_app: Application) -> laravel::Result<()> {
    let created = Article::compose(titled("Chi siamo")).await?;

    let article = Article::with_translation().find_or_fail(created.id).await?;

    assert_eq!(article.translation.title, "Chi siamo");
    assert_eq!(article.translation.locale, "it");
    assert!(!article.is_active);

    Ok(())
}

#[laravel::test]
async fn an_article_without_a_title_is_rejected_and_nothing_is_saved(app: Application) {
    let result = Article::compose(titled("")).await;

    assert_eq!(rejected_fields(result), ["title"]);
    app.assert_database_empty("articles").await;
    app.assert_database_empty("article_translations").await;
}

#[laravel::test]
async fn a_title_may_be_at_most_255_characters(_app: Application) -> laravel::Result<()> {
    Article::compose(titled(&"a".repeat(255))).await?;

    let result = Article::compose(titled(&"a".repeat(256))).await;

    assert_eq!(rejected_fields(result), ["title"]);

    Ok(())
}

#[laravel::test]
async fn a_color_is_accepted_only_as_rrggbb(_app: Application) -> laravel::Result<()> {
    let colored = |color: &str| ArticleInput {
        color: Some(color.into()),
        ..titled("Chi siamo")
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
async fn a_link_is_accepted_only_as_a_complete_http_address(_app: Application) -> laravel::Result<()> {
    let linked = |link: &str| ArticleInput {
        link: Some(link.into()),
        ..titled("Chi siamo")
    };

    for link in ["http://example.com", "https://example.com/chi-siamo?x=1"] {
        let article = Article::compose(linked(link)).await?;

        assert_eq!(article.link.as_deref(), Some(link));
    }

    for link in INCOMPLETE_OR_UNSAFE_ADDRESSES {
        let result = Article::compose(linked(link)).await;

        assert_eq!(rejected_fields(result), ["link"], "{link}");
    }

    Ok(())
}

#[laravel::test]
async fn a_video_is_accepted_only_as_a_complete_http_address(_app: Application) -> laravel::Result<()> {
    let with_video = |video: &str| ArticleInput {
        video: Some(video.into()),
        ..titled("Chi siamo")
    };

    for video in ["http://example.com/v.mp4", "https://example.com/watch?v=abc"] {
        let article = Article::compose(with_video(video)).await?;

        assert_eq!(article.video.as_deref(), Some(video));
    }

    for video in INCOMPLETE_OR_UNSAFE_ADDRESSES {
        let result = Article::compose(with_video(video)).await;

        assert_eq!(rejected_fields(result), ["video"], "{video}");
    }

    Ok(())
}

#[laravel::test]
async fn a_sort_is_accepted_only_from_zero_upwards(_app: Application) -> laravel::Result<()> {
    let sorted = |sort: i32| ArticleInput {
        sort: Some(sort),
        ..titled("Chi siamo")
    };

    assert_eq!(Article::compose(sorted(0)).await?.sort, 0);
    assert_eq!(Article::compose(sorted(7)).await?.sort, 7);

    let result = Article::compose(sorted(-1)).await;

    assert_eq!(rejected_fields(result), ["sort"]);

    Ok(())
}

fn with_slug(title: &str, slug: &str) -> ArticleInput {
    ArticleInput {
        slug: Some(slug.into()),
        ..titled(title)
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
    let article = Article::with_translation().find_or_fail(article.id).await?;

    Ok(article.translation.slug.clone())
}

#[laravel::test]
async fn an_article_created_without_a_slug_gets_one_from_its_title(_app: Application) -> laravel::Result<()> {
    let article = Article::compose(titled("Chi siamo")).await?;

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
        let article = Article::compose(titled(title)).await?;

        assert_eq!(slug_of(&article).await?.as_deref(), Some(slug), "{title}");
    }

    Ok(())
}

#[laravel::test]
async fn articles_with_the_same_title_get_numbered_slugs(_app: Application) -> laravel::Result<()> {
    let first = Article::compose(titled("Chi siamo")).await?;
    let second = Article::compose(titled("Chi siamo")).await?;
    let third = Article::compose(titled("Chi siamo")).await?;

    assert_eq!(slug_of(&first).await?.as_deref(), Some("chi-siamo"));
    assert_eq!(slug_of(&second).await?.as_deref(), Some("chi-siamo-2"));
    assert_eq!(slug_of(&third).await?.as_deref(), Some("chi-siamo-3"));

    Ok(())
}

#[laravel::test]
async fn a_generated_slug_skips_a_number_taken_by_a_slug_written_by_hand(_app: Application) -> laravel::Result<()> {
    Article::compose(titled("Chi siamo")).await?;
    Article::compose(with_slug("La nostra storia", "chi-siamo-2")).await?;

    let article = Article::compose(titled("Chi siamo")).await?;

    assert_eq!(slug_of(&article).await?.as_deref(), Some("chi-siamo-3"));

    Ok(())
}

#[laravel::test]
async fn articles_with_the_same_255_character_title_get_distinct_slugs_that_fit(
    _app: Application,
) -> laravel::Result<()> {
    let title = "a".repeat(255);

    let first = Article::compose(titled(&title)).await?;
    let second = Article::compose(titled(&title)).await?;

    assert_eq!(slug_of(&first).await?, Some(title.clone()));
    assert_eq!(slug_of(&second).await?, Some(format!("{}-2", "a".repeat(253))));

    Ok(())
}

#[laravel::test]
async fn a_slug_shortened_to_fit_its_number_does_not_end_its_base_with_a_hyphen(
    _app: Application,
) -> laravel::Result<()> {
    let title = format!("{} bc", "a".repeat(252));

    Article::compose(titled(&title)).await?;
    let second = Article::compose(titled(&title)).await?;

    assert_eq!(slug_of(&second).await?, Some(format!("{}-2", "a".repeat(252))));

    Ok(())
}

#[laravel::test]
async fn revising_the_title_keeps_the_slug(_app: Application) -> laravel::Result<()> {
    let mut article = Article::compose(titled("Chi siamo")).await?;

    article.revise(titled("La nostra storia")).await?;

    assert_eq!(slug_of(&article).await?.as_deref(), Some("chi-siamo"));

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
    let mut article = Article::compose(titled("Contatti")).await?;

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
    Article::compose(titled("Chi siamo")).await?;
    let mut contacts = Article::compose(titled("Contatti")).await?;

    let result = Article::compose(with_slug("Chi siamo, di nuovo", "chi-siamo")).await;
    assert_eq!(rejected_fields(result), ["slug"]);

    let result = contacts.revise(with_slug("Contatti", "chi-siamo")).await;
    assert_eq!(rejected_fields(result), ["slug"]);

    assert_eq!(slug_of(&contacts).await?.as_deref(), Some("contatti"));

    Ok(())
}

#[laravel::test]
async fn revising_an_article_with_its_own_slug_is_accepted(_app: Application) -> laravel::Result<()> {
    let mut article = Article::compose(titled("Chi siamo")).await?;

    article.revise(with_slug("La nostra storia", "chi-siamo")).await?;

    let article = Article::with_translation().find_or_fail(article.id).await?;
    assert_eq!(article.translation.slug.as_deref(), Some("chi-siamo"));
    assert_eq!(article.translation.title, "La nostra storia");

    Ok(())
}

#[laravel::test]
async fn a_title_with_no_usable_characters_asks_for_a_slug(app: Application) -> laravel::Result<()> {
    for title in ["!!!", "«» — …", "???  ///"] {
        let result = Article::compose(titled(title)).await;

        assert_eq!(
            rejections(result),
            [(
                "slug".to_string(),
                vec!["The slug cannot be generated from the title, please enter one.".to_string()]
            )],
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
    let mut article = Article::compose(titled("Chi siamo")).await?;

    article
        .revise(ArticleInput {
            color: Some("#112233".into()),
            subtitle: Some("Dal 1990".into()),
            ..titled("La nostra storia")
        })
        .await?;

    let article = Article::with_translation().find_or_fail(article.id).await?;

    assert_eq!(article.color.as_deref(), Some("#112233"));
    assert_eq!(article.translation.title, "La nostra storia");
    assert_eq!(article.translation.subtitle.as_deref(), Some("Dal 1990"));

    Ok(())
}

#[laravel::test]
async fn only_published_articles_are_read_as_published(_app: Application) -> laravel::Result<()> {
    Article::compose(titled("Bozza")).await?;
    Article::compose(ArticleInput {
        is_active: true,
        ..titled("Chi siamo")
    })
    .await?;

    let published = Article::published().get().await?;

    let titles: Vec<&str> = published
        .iter()
        .map(|article| article.translation.title.as_str())
        .collect();
    assert_eq!(titles, ["Chi siamo"]);

    Ok(())
}

#[laravel::test]
async fn an_article_cannot_have_two_translations_in_the_same_language(app: Application) -> laravel::Result<()> {
    let article = Article::compose(titled("Chi siamo")).await?;

    let second: laravel::Result<ArticleTranslation> = laravel::db::transaction(async |_| {
        create!(article.translations() { locale: "it", title: "Chi siamo, di nuovo" }).await
    })
    .await;

    assert!(second.is_err());
    app.assert_database_count("article_translations", 1).await;

    Ok(())
}

#[laravel::test]
async fn deleting_an_article_removes_its_translation(app: Application) -> laravel::Result<()> {
    let article = Article::compose(titled("Chi siamo")).await?;

    article.delete().await?;

    app.assert_database_empty("articles").await;
    app.assert_database_empty("article_translations").await;

    Ok(())
}

#[laravel::test]
async fn the_italian_translation_cannot_be_deleted_on_its_own(app: Application) -> laravel::Result<()> {
    let created = Article::compose(titled("Chi siamo")).await?;
    let article = Article::with_translation().find_or_fail(created.id).await?;
    let translation: ArticleTranslation = (*article.translation).clone();

    let result = translation.delete().await;

    assert!(result.is_err());
    app.assert_database_count("article_translations", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_factory_creates_an_article_with_its_translation(_app: Application) -> laravel::Result<()> {
    let created = Article::factory().create().await?;

    let article = Article::with_translation().find_or_fail(created.id).await?;

    assert_eq!(article.translation.locale, "it");
    assert!(!article.translation.title.is_empty());
    assert!(!article.is_active);

    Ok(())
}

#[laravel::test]
async fn the_factory_can_create_a_published_article(_app: Application) -> laravel::Result<()> {
    Article::factory().create().await?;
    let published = Article::factory().published().create().await?;

    let ids: Vec<u64> = Article::published()
        .get()
        .await?
        .iter()
        .map(|article| article.id)
        .collect();

    assert_eq!(ids, [published.id]);

    Ok(())
}
