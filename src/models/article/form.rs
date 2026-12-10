//! The Article's admin form, after eraCms PHP `Article::getFieldSpec`: fields in the same order and rows.

use std::collections::HashMap;

use serde_json::{Value, json};

use super::{Article, ArticleTranslation};
use crate::admin_form::{self, FieldKind, FormField, TreeNode};
use crate::config::website_locales::WebsiteLocales;

/// The lengths search engines show in full, from eraCms PHP `seotools.lara_setting`.
const SEO_TITLE_LENGTH: u16 = 65;
const SEO_DESCRIPTION_LENGTH: u16 = 160;

impl Article {
    /// The form of a new Article, or of the saved `article`.
    pub async fn form_fields(article: Option<&Article>) -> laravel::Result<Vec<FormField>> {
        Ok(vec![
            FormField::new("id", "field.id", FieldKind::ReadOnly).saved_record_only(),
            FormField::new("parent_id", "field.parent", Article::parent_tree(article).await?),
            FormField::new("color", "field.color", FieldKind::Colour),
            FormField::new("menu_title", "field.menuTitle", FieldKind::Input).per_locale(),
            FormField::new("title", "field.title", FieldKind::Input)
                .required()
                .per_locale(),
            FormField::new("subtitle", "field.subtitle", FieldKind::Input)
                .per_locale()
                .width("col-span-12 md:col-span-4")
                .start_row(),
            FormField::new("slug", "field.slug", FieldKind::ClearableInput)
                .per_locale()
                .stop_row()
                .width("col-span-12 md:col-span-4"),
            FormField::new("description", "field.description", FieldKind::RichText).per_locale(),
            FormField::new("abstract", "field.additional", FieldKind::RichText).per_locale(),
            FormField::new("link", "field.extUrl", FieldKind::Link),
            FormField::new("video", "field.video", FieldKind::Input),
            FormField::new("sort", "field.sort", FieldKind::Sort).start_row(),
            FormField::new("is_active", "field.isActive", FieldKind::Checkbox)
                .width("col-span-12 md:col-span-2 justify-end")
                .stop_row(),
            FormField::new(
                "seo_title",
                "seo.title",
                FieldKind::CountedText {
                    recommended_length: SEO_TITLE_LENGTH,
                    lines: None,
                    hint: "seo.titleHint",
                },
            )
            .per_locale()
            .in_seo_tab(),
            FormField::new(
                "seo_description",
                "seo.description",
                FieldKind::CountedText {
                    recommended_length: SEO_DESCRIPTION_LENGTH,
                    lines: Some(8),
                    hint: "seo.descriptionHint",
                },
            )
            .per_locale()
            .in_seo_tab(),
            FormField::new("seo_no_index", "seo.noIndex", FieldKind::Switch)
                .per_locale()
                .in_seo_tab(),
        ])
    }

    /// Every Article titled in the Primary Locale, read with two queries whatever the size of the tree.
    ///
    /// Titles are matched here rather than eager loaded: `with(Article::translation)` grew quadratically past a thousand Articles...
    async fn parent_tree(article: Option<&Article>) -> laravel::Result<FieldKind> {
        let config = laravel::config();
        let primary = &config.section::<WebsiteLocales>().primary;
        let mut titles: HashMap<u64, String> = ArticleTranslation::query()
            .filter(ArticleTranslation::locale.eq(primary))
            .get()
            .await?
            .into_iter()
            .map(|text| (text.article_id, text.title))
            .collect();
        let nodes = Article::query()
            .get()
            .await?
            .into_iter()
            .map(|node| TreeNode {
                id: node.id,
                parent_id: node.parent_id,
                sort: node.sort,
                title: titles.remove(&node.id).unwrap_or_default(),
            })
            .collect();

        Ok(admin_form::parent_tree(nodes, article.map(|article| article.id)))
    }

    /// What the form starts from: every field of `ArticleInput` but `template_id`, which the form never writes.
    ///
    /// Per-locale fields hold the Primary Locale text (`translation` must be loaded) and, on a multilingual installation,
    /// `secondary` holds the Secondary Locale text, blank when the Article has none: the form always posts it back.
    pub async fn form_values(article: Option<&Article>) -> laravel::Result<Value> {
        let config = laravel::config();
        let mut values = Article::own_form_values(article);
        if let Some(locale) = config.section::<WebsiteLocales>().secondary() {
            let text = match article {
                Some(article) => article.translation_in(locale).await?,
                None => None,
            };
            values["secondary"] = secondary_form_values(text.as_ref());
        }
        Ok(values)
    }

    fn own_form_values(article: Option<&Article>) -> Value {
        let Some(article) = article else {
            return json!({
                "parent_id": null,
                "color": null,
                "menu_title": null,
                "title": "",
                "subtitle": null,
                "slug": null,
                "abstract": null,
                "description": null,
                "link": null,
                "video": null,
                "sort": null,
                "is_active": false,
                "seo_title": null,
                "seo_description": null,
                "seo_no_index": false,
            });
        };
        let text = &article.translation;

        json!({
            "id": article.id,
            "parent_id": article.parent_id,
            "color": article.color,
            "menu_title": text.menu_title,
            "title": text.title,
            "subtitle": text.subtitle,
            "slug": text.slug,
            "abstract": text.r#abstract,
            "description": text.description,
            "link": article.link,
            "video": article.video,
            "sort": article.sort,
            "is_active": article.is_active,
            "seo_title": text.seo_title,
            "seo_description": text.seo_description,
            "seo_no_index": text.seo_no_index,
        })
    }
}

fn secondary_form_values(text: Option<&ArticleTranslation>) -> Value {
    json!({
        "title": text.map(|text| &text.title),
        "menu_title": text.and_then(|text| text.menu_title.as_ref()),
        "subtitle": text.and_then(|text| text.subtitle.as_ref()),
        "slug": text.and_then(|text| text.slug.as_ref()),
        "abstract": text.and_then(|text| text.r#abstract.as_ref()),
        "description": text.and_then(|text| text.description.as_ref()),
        "seo_title": text.and_then(|text| text.seo_title.as_ref()),
        "seo_description": text.and_then(|text| text.seo_description.as_ref()),
        "seo_no_index": text.is_some_and(|text| text.seo_no_index),
    })
}
