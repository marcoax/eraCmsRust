use app::models::{
    Article, ArticleInput, ArticleTextInput, Category, CategoryTranslation, Tag, TagTranslation, TranslationBuilder,
};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::validation::Sometimes::Present;

async fn tag(titles: &[(&str, &str)]) -> laravel::Result<u64> {
    let tag = create!(Tag {}).await?;
    for (locale, title) in titles {
        create!(tag.translations() { locale: *locale, title: *title }).await?;
    }

    Ok(tag.id)
}

#[laravel::test]
async fn titles_are_in_the_primary_locale_by_title_then_id_and_leave_out_the_untitled(
    _app: Application,
) -> laravel::Result<()> {
    let (primary, secondary) = ("en", "it");

    let second = tag(&[(primary, "Beta"), (secondary, "Aaa")]).await?;
    let first = tag(&[(primary, "Alfa")]).await?;
    let twin = tag(&[(primary, "Beta")]).await?;
    tag(&[(secondary, "Only secondary")]).await?;
    tag(&[]).await?;

    assert_eq!(
        Tag::query().titles().await?,
        [(first, "Alfa".into()), (second, "Beta".into()), (twin, "Beta".into())]
    );

    Ok(())
}

#[laravel::test]
async fn titles_apply_the_callers_filters_and_limit(_app: Application) -> laravel::Result<()> {
    let mut ids = Vec::new();
    for title in ["Delta", "Alfa casa", "Charlie casa", "Bravo casa"] {
        ids.push(tag(&[("en", title)]).await?);
    }

    let titles = Tag::query()
        .filter(TagTranslation::title.contains("casa"))
        .filter(Tag::id.ne(ids[1]))
        .limit(1)
        .titles()
        .await?;

    assert_eq!(titles, [(ids[3], "Bravo casa".into())]);

    Ok(())
}

#[laravel::test]
async fn titles_with_reads_the_named_columns_after_the_title(_app: Application) -> laravel::Result<()> {
    let text = |title: &str| ArticleInput {
        title: Some(title.into()),
        secondary: Some(
            [(
                "it".into(),
                ArticleTextInput {
                    title: Present(Some("Other".into())),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..Default::default()
    };
    let parent = Article::compose(text("Alfa")).await?;
    let child = Article::compose(ArticleInput {
        parent_id: Some(parent.id),
        ..text("Beta")
    })
    .await?;

    assert_eq!(
        Article::query()
            .titles_with((Article::parent_id, Article::sort))
            .await?,
        [
            (parent.id, "Alfa".into(), None, parent.sort),
            (child.id, "Beta".into(), Some(parent.id), child.sort),
        ]
    );

    let root = create!(Category { is_active: true }).await?;
    create!(root.translations() { locale: "en", title: "Root" }).await?;

    assert_eq!(
        Category::query()
            .filter(CategoryTranslation::title.eq("Root"))
            .titles_with(Category::parent_id)
            .await?,
        [(root.id, "Root".into(), None)]
    );

    Ok(())
}

#[laravel::test]
async fn availability_matches_rust_trim_without_a_slug_or_language_fallback(_app: Application) -> laravel::Result<()> {
    use app::models::{Faq, FaqTranslation, Translation, TranslationQuery};

    let faq = create!(Faq {}).await?;
    create!(faq.translations() { locale: "en", title: "Answer" }).await?;
    let missing = Faq::query().with_locale("it").find_or_fail(faq.id).await?;
    assert!(missing.localized_translation.is_none());
    assert!(!Faq::query().has_translation("it").exists().await?);

    for title in [
        "",
        " ",
        "\t",
        "\r\n",
        "\u{b}\u{c}\u{85}\u{a0}\u{1680}\u{2002}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}",
        "\u{200b}",
        "  Risposta\t",
    ] {
        let faq = create!(Faq {}).await?;
        let text = create!(faq.translations() { locale: "it", title: title }).await?;
        let expected = !title.trim().is_empty();
        assert_eq!(text.is_available(), expected);
        assert_eq!(
            FaqTranslation::query()
                .for_locale("it")
                .available()
                .filter(FaqTranslation::id.eq(text.id))
                .exists()
                .await?,
            expected
        );
        assert_eq!(
            Faq::query()
                .has_translation("it")
                .filter(Faq::id.eq(faq.id))
                .exists()
                .await?,
            expected
        );
        let loaded = Faq::query().with_locale("it").find_or_fail(faq.id).await?;
        assert_eq!(loaded.localized_translation.as_ref().unwrap().title, title);
    }
    Ok(())
}

#[laravel::test]
async fn a_tag_slug_belongs_to_the_record_even_without_translations(_app: Application) -> laravel::Result<()> {
    use app::models::SlugBuilder;
    let tag = create!(Tag { slug: "city" }).await?;
    assert_eq!(Tag::query().by_slug("city").first().await?.unwrap().id, tag.id);
    assert!(!Tag::query().by_slug("city").has_translation("en").exists().await?);
    Ok(())
}
