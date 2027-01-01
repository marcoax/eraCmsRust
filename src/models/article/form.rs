use laravel::db::Builder;
use laravel::model::{Fill, create, update};
use laravel::validation::{InvalidInput, Sometimes};
use serde_json::{Map, Value, json};

use super::tree::{reject_missing_parent, reject_parent_cycle, sort_after_children_of};
use super::{Article, ArticleInput, TEMPLATE_DOMAIN, with_article_write_lock};
use crate::admin_fields::resolve_optional;
use crate::admin_form::{
    self, AdminForm, AdminFormProcessor, AdminSection, FieldKind, FormField, FormTexts, RelationOption,
};
use crate::models::{AdminUser, Domain, DomainBuilder, TranslationBuilder};

impl AdminForm for Article {
    type Input = ArticleInput;

    async fn fields(article: Option<&Article>, _: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let spec = Self::field_spec();
        let parents = admin_form::parent_tree(Article::tree_nodes().await?, article.map(|article| article.id));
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

    fn page_url(&self) -> Option<String> {
        let path = self.translation.page_path()?;

        Some(format!("{}{path}", laravel::config().app.url))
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
        reject_missing_parent(values.parent_id).await?;
        validate_template(None, values.template_id).await?;
        let sort = match values.sort {
            Some(sort) => sort,
            None => sort_after_children_of(values.parent_id).await?,
        };
        create!(Article { sort: sort, ..values }).await
    }

    async fn change(&mut self, values: &ArticleValues) -> laravel::Result<()> {
        reject_missing_parent(values.parent_id).await?;
        reject_parent_cycle(self.id, values.parent_id).await?;
        validate_template(self.template_id, values.template_id).await?;
        update!(self {
            sort: values.sort.unwrap_or(self.sort),
            ..values
        })
        .await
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
        let save = Self::prepare_save_with(input, |input| ArticleValues::new(id.is_none(), input)).await?;
        with_article_write_lock(async || match id {
            Some(id) => {
                Article::find_or_fail(id).await?.write_changes(&save).await?;
                Article::query().with_translation().find_or_fail(id).await
            }
            None => Article::write_new(&save).await,
        })
        .await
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
