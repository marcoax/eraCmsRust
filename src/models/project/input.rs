use laravel::http::Request;
use laravel::validation::{DatabaseRules, Field, Rule, RuleError, Rules, Sometimes, ValidatesRequest, ValidationRule};
use serde::Serialize;

use super::{Category, Project, ProjectTextInput, Tag};
use crate::admin_fields::{RequiredTextField, serialize_optional};
use crate::admin_form::AdminSection;

#[laravel::input]
#[derive(Serialize)]
pub struct ProjectInput {
    /// Omitted keeps the stored tags, an empty list removes them. Shown by the form through `extra_values`.
    #[serde(skip_serializing)]
    pub tags: Sometimes<Vec<u64>>,
    #[serde(serialize_with = "serialize_optional")]
    pub category_id: Sometimes<Option<u64>>,
    #[serde(serialize_with = "RequiredTextField::serialize")]
    pub title: Option<String>,
    /// Omitted keeps the stored slug, blank generates it from the title.
    #[serde(serialize_with = "serialize_optional")]
    pub slug: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub subtitle: Sometimes<Option<String>>,
    /// Its own name in the messages: `lang/it.json` names `abstract` as Article does, with another Label.
    #[validate(label = "project abstract")]
    #[serde(serialize_with = "serialize_optional")]
    pub r#abstract: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub description: Sometimes<Option<String>>,
    /// Omitted keeps the stored file, `null` detaches it, as for `doc_media_id`.
    #[serde(serialize_with = "serialize_optional")]
    pub image_media_id: Sometimes<Option<u64>>,
    #[serde(serialize_with = "serialize_optional")]
    pub permalink: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub doc_media_id: Sometimes<Option<u64>>,
    #[serde(serialize_with = "serialize_optional")]
    pub video: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub sort: Sometimes<Option<i32>>,
    pub is_active: bool,
    #[serde(serialize_with = "serialize_optional")]
    pub seo_title: Sometimes<Option<String>>,
    #[serde(serialize_with = "serialize_optional")]
    pub seo_description: Sometimes<Option<String>>,
    #[serde(skip_serializing)]
    pub seo_no_index: Sometimes<bool>,
    /// Shown by the form through `extra_values`, never from the record alone.
    #[serde(skip_serializing)]
    pub secondary: Option<ProjectTextInput>,
}

/// What Create shows.
impl Default for ProjectInput {
    fn default() -> Self {
        Self {
            tags: Sometimes::default(),
            category_id: Sometimes::default(),
            title: None,
            slug: Sometimes::default(),
            subtitle: Sometimes::default(),
            r#abstract: Sometimes::default(),
            description: Sometimes::default(),
            image_media_id: Sometimes::default(),
            permalink: Sometimes::default(),
            doc_media_id: Sometimes::default(),
            video: Sometimes::default(),
            sort: Sometimes::default(),
            is_active: Project::field_spec().checkbox_default("is_active"),
            seo_title: Sometimes::default(),
            seo_description: Sometimes::default(),
            seo_no_index: Sometimes::default(),
            secondary: None,
        }
    }
}

impl From<&Project> for ProjectInput {
    /// The translated text and the tags come from `extra_values`; the record's own fields are shown here.
    fn from(project: &Project) -> Self {
        Self {
            category_id: Sometimes::Present(project.category_id),
            image_media_id: Sometimes::Present(project.image_media_id),
            doc_media_id: Sometimes::Present(project.doc_media_id),
            video: Sometimes::Present(project.video.clone()),
            sort: Sometimes::Present(project.sort),
            is_active: project.is_active,
            ..Self::default()
        }
    }
}

impl ValidatesRequest for ProjectInput {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    /// The spec has no existence rule for the chosen category and tags: the input appends them.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let current_id = request.route("project").and_then(|id| id.parse().ok());
        let category_exists: Rule = Rule::exists(Category::id).message("form.invalidCategory").into();
        let rules = Project::field_spec()
            .rules(rules, current_id)
            .field("category_id", [category_exists]);

        Ok(match &self.tags {
            Sometimes::Present(chosen) => rules.field("tags", [Rule::custom(ExistingTags(chosen.clone()))]),
            Sometimes::Missing => rules,
        })
    }
}

/// Passes when every chosen tag exists.
struct ExistingTags(Vec<u64>);

impl ValidationRule for ExistingTags {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let mut chosen = self.0.clone();
        chosen.sort_unstable();
        chosen.dedup();
        // The database refuses a number beyond its integers instead of finding nothing.
        let storable = chosen.iter().all(|&id| i64::try_from(id).is_ok());
        if storable && Tag::query().filter(Tag::id.is_in(&chosen)).count().await? as usize == chosen.len() {
            Ok(())
        } else {
            Err(field.reject("form.invalidTags"))
        }
    }
}
