use laravel::db::Builder;
use laravel::model::{Fill, create, update};
use laravel::validation::{InvalidInput, Sometimes};
use serde_json::{Map, Value, json};

use super::tree::sort_after_children_of;
use super::{Article, ArticleInput, ArticleTranslation, HOME_SLUG, TEMPLATE_DOMAIN, with_article_write_lock};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{
    self, AdminForm, AdminFormProcessor, AdminSection, FieldKind, FormField, FormTexts, RelationOption,
};
use crate::config::website_locales::WebsiteLocales;
use crate::models::translated_text::{LocaleText, slug_field};
use crate::models::{AdminUser, Domain, DomainBuilder, HasTree, TranslationBuilder};

impl AdminForm for Article {
    type Input = ArticleInput;

    async fn fields(article: Option<&Article>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let spec = Self::field_spec();
        let parents = super::tree::parent_tree(article.map(|article| article.id)).await?;
        let templates = templates()
            .titles()
            .await?
            .into_iter()
            .map(|(value, label)| RelationOption { value, label })
            .collect();
        let mut populated = vec![
            ("parent_id", parents),
            ("template_id", FieldKind::Select { options: templates }),
        ];
        populated.extend(admin_form::media_uploads(article).await?);

        Ok(spec.form_fields_with(populated))
    }

    /// The per-locale fields come from the translated text block: `translation` must be loaded.
    async fn extra_values(article: Option<&Article>) -> laravel::Result<Map<String, Value>> {
        let mut values = Article::text_form_values(article).await?;
        if article.is_none() {
            let spec = Self::field_spec();
            for key in ["top_menu", "footer_menu", "ignore_slug_translation"] {
                values.insert(key.into(), json!(spec.checkbox_default(key)));
            }
        }

        Ok(values)
    }

    async fn preview(&self) -> laravel::Result<admin_form::FormPreview> {
        let addresses = self.localized_addresses().await?;
        let config = laravel::config();
        let primary = &config.section::<WebsiteLocales>().primary;
        let page_url = addresses
            .get(primary)
            .and_then(|address| address.path.as_ref())
            .map(|path| format!("{}{path}", config.app.url));
        let mut warnings: Vec<_> = addresses
            .into_iter()
            .filter(|(_, address)| address.translated && address.path.is_none())
            .map(|(locale, _)| admin_form::FormWarning::new("form.noAddress").with("locale", locale))
            .collect();
        warnings.sort_by(|left, right| left.params["locale"].cmp(&right.params["locale"]));

        Ok(admin_form::FormPreview { page_url, warnings })
    }
}

#[derive(Fill)]
#[fills(Article)]
pub struct ArticleValues {
    parent_id: Option<u64>,
    template_id: Sometimes<Option<u64>>,
    color: Sometimes<Option<String>>,
    link: Sometimes<Option<String>>,
    video: Sometimes<Option<String>>,
    image_media_id: Option<u64>,
    doc_media_id: Option<u64>,
    is_active: bool,
    top_menu: Sometimes<bool>,
    footer_menu: Sometimes<bool>,
    ignore_slug_translation: Sometimes<bool>,
    /// `None` keeps the stored position, and puts a new Article after the last of its siblings.
    #[fill(skip)]
    sort: Option<i32>,
}

impl ArticleValues {
    /// A checkbox left out keeps its stored value, and takes the default of the field spec in a new Article.
    async fn new(is_new: bool, input: ArticleInput) -> laravel::Result<Self> {
        let spec = Article::field_spec();
        let checkbox = |key, submitted: Option<bool>| match submitted {
            Some(value) => Sometimes::Present(value),
            None if is_new => Sometimes::Present(spec.checkbox_default(key)),
            None => Sometimes::Missing,
        };

        Ok(Self {
            parent_id: input.parent_id,
            template_id: input.template_id,
            color: input.color,
            link: input.link,
            video: input.video,
            image_media_id: input.image_media_id,
            doc_media_id: input.doc_media_id,
            is_active: input.is_active,
            top_menu: checkbox("top_menu", input.top_menu),
            footer_menu: checkbox("footer_menu", input.footer_menu),
            ignore_slug_translation: checkbox("ignore_slug_translation", input.ignore_slug_translation),
            sort: input.sort,
        })
    }
}

/// `insert` and `change` run under `with_article_write_lock`.
impl AdminFormProcessor for Article {
    type Prepared = ArticleValues;

    const TEXTS: Option<FormTexts<Self>> = Some(FormTexts::FORM);

    async fn prepare(record: Option<&Self>, input: ArticleInput, _: &AdminUser) -> laravel::Result<ArticleValues> {
        ArticleValues::new(record.is_none(), input).await
    }

    async fn insert(values: &ArticleValues) -> laravel::Result<Self> {
        Article::reject_invalid_parent(None, values.parent_id).await?;
        Article::reject_home_parent(values.parent_id).await?;
        validate_template(None, values.template_id).await?;
        let sort = match values.sort {
            Some(sort) => sort,
            None => sort_after_children_of(values.parent_id).await?,
        };
        create!(Article { sort: sort, ..values }).await
    }

    async fn change(&mut self, values: &ArticleValues) -> laravel::Result<()> {
        Article::reject_invalid_parent(Some(self.id), values.parent_id).await?;
        if values.parent_id != self.parent_id {
            Article::reject_home_parent(values.parent_id).await?;
        }
        validate_template(self.template_id, values.template_id).await?;
        self.reject_reserved_at_root(values.parent_id).await?;
        update!(self {
            sort: values.sort.unwrap_or(self.sort),
            ..values
        })
        .await
    }

    async fn write_dependents(&self, values: &ArticleValues) -> laravel::Result<()> {
        self.sync_translation_parents(values.parent_id).await
    }

    async fn create_record(input: ArticleInput, _: &AdminUser) -> laravel::Result<Self> {
        Article::save_form(None, input).await
    }

    async fn update_record(self, input: ArticleInput, _: &AdminUser) -> laravel::Result<()> {
        Article::save_form(Some(&self), input).await.map(drop)
    }
}

impl Article {
    /// Validates the input and creates an Article with its text.
    ///
    /// Generates the slug from the title when none is given and puts the Article after the last of its siblings.
    pub async fn compose(input: ArticleInput) -> laravel::Result<Article> {
        input.validate_own_fields(None).await?;
        Self::save_form(None, input).await
    }

    /// Validates the input and updates an Article and its text together.
    ///
    /// Rejects a parent that is the Article itself or one of its descendants.
    /// The slug never follows a changed title: only a blank one is generated again, from the current title.
    pub async fn revise(&mut self, input: ArticleInput) -> laravel::Result<()> {
        input.validate_own_fields(Some(self.id)).await?;
        *self = Self::save_form(Some(self), input).await?;
        Ok(())
    }

    /// A saved `record` comes back with its Primary Locale text.
    async fn save_form(record: Option<&Article>, input: ArticleInput) -> laravel::Result<Article> {
        let id = record.map(|article| article.id);
        let submitted = input.clone();
        let save = Self::prepare_save_with(input, |input| ArticleValues::new(id.is_none(), input)).await?;
        with_article_write_lock(async || match id {
            Some(id) => {
                let mut article = Article::find_or_fail(id).await?;
                article.reject_home_slug_changes(&submitted).await?;
                article.write_changes(&save).await?;
                Article::query().with_translation().find_or_fail(id).await
            }
            None => Article::write_new(&save).await,
        })
        .await
    }

    async fn reject_home_slug_changes(&self, input: &ArticleInput) -> laravel::Result<()> {
        if !self.is_home().await? {
            return Ok(());
        }
        let texts = ArticleTranslation::query()
            .filter(ArticleTranslation::article_id.eq(self.id))
            .get()
            .await?;
        let stored = |locale: &str| {
            texts
                .iter()
                .find(|text| text.locale == locale)
                .and_then(|text| text.slug.as_deref())
        };
        let primary = laravel::config().section::<WebsiteLocales>().primary.clone();
        guard_home_slug(&input.slug, stored(&primary), &slug_field(&primary), false)?;
        for (locale, panel) in input.secondary.iter().flatten() {
            let existing = stored(locale);
            let removing = panel.is_blank() && (existing.is_none() || !panel.title.is_missing());
            guard_home_slug(&panel.slug, existing, &slug_field(locale), removing)?;
        }

        Ok(())
    }
}

fn guard_home_slug(
    submitted: &Sometimes<Option<String>>,
    stored: Option<&str>,
    field: &str,
    removing: bool,
) -> laravel::Result<()> {
    // An omitted slug keeps an existing value but generates one from the title for a new translation.
    if submitted.is_missing() && stored.is_some() {
        return Ok(());
    }
    let given = submitted
        .present()
        .and_then(Option::as_deref)
        .map(str::trim)
        .filter(|slug| !slug.is_empty());
    let kept = match (stored, given) {
        (Some(existing), Some(new)) => existing == new,
        (Some(_), None) => removing,
        (None, Some(new)) => new == HOME_SLUG,
        (None, None) => removing,
    };
    if kept {
        Ok(())
    } else {
        Err(InvalidInput::new().with(field, "form.homeSlugProtected").into())
    }
}

/// The Published Domain Values an Article may take as its template.
fn templates() -> Builder<Domain> {
    Domain::query().by_domain(TEMPLATE_DOMAIN)
}

/// Checks only a newly assigned template: the one an Article already has stays, even if no longer Published.
async fn validate_template(current: Option<u64>, submitted: Sometimes<Option<u64>>) -> laravel::Result<()> {
    let selected = resolve_optional(submitted, current);
    let Some(template_id) = selected.filter(|_| selected != current) else {
        return Ok(());
    };

    if !templates().filter(Domain::id.eq(template_id)).exists().await? {
        return Err(InvalidInput::new().with("template_id", "form.invalidTemplate").into());
    }

    Ok(())
}
