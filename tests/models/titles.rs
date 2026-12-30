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
