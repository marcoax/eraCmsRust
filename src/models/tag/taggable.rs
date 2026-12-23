use laravel::validation::{Field, Rule, RuleError, Rules, Sometimes, ValidationRule};

use super::{Tag, TagTranslation};
use crate::admin_form::RelationOption;
use crate::admin_list::FilterOption;
use crate::models::{HasTranslations, TranslationBuilder};

/// The tags of a model with a `tags` relation, as the eraCms PHP trait `Taggable`: the titles its list shows, the ids
/// its form shows and their save.
macro_rules! taggable {
    ($record:ident) => {
        impl $record {
            fn tag_titles(&self) -> String {
                let mut tags: Vec<_> = self.tags.iter().collect();
                tags.sort_by_key(|tag| tag.id);
                let titles: Vec<_> = tags
                    .into_iter()
                    .map($crate::models::HasTranslations::primary_title)
                    .collect();

                titles.join(" ")
            }

            async fn tag_ids(record: Option<&Self>) -> laravel::Result<Vec<u64>> {
                use $crate::models::Tag;
                match record {
                    Some(record) => record.tags().query().order_by(Tag::id).pluck(Tag::id).await,
                    None => Ok(Vec::new()),
                }
            }

            /// Omitted keeps the stored tags, an empty list removes them. Runs in the caller's transaction.
            async fn save_tags(&self, tags: &laravel::validation::Sometimes<Vec<u64>>) -> laravel::Result<()> {
                if let laravel::validation::Sometimes::Present(ids) = tags {
                    self.tags().sync(ids).await?;
                }

                Ok(())
            }
        }
    };
}
pub(in crate::models) use taggable;

impl Tag {
    /// The tags a form offers, by title in the Primary Locale. As in eraCms PHP, a tag without that title is left out.
    pub(in crate::models) async fn options() -> laravel::Result<Vec<RelationOption>> {
        let tags = Tag::query()
            .join_translation()
            .order_by(TagTranslation::title)
            .order_by(Tag::id)
            .get()
            .await?;

        Ok(tags
            .iter()
            .map(|tag| RelationOption {
                value: tag.id,
                label: tag.primary_title().to_owned(),
            })
            .collect())
    }

    /// The same tags in the same order, for a list filter.
    pub(in crate::models) async fn filter_options() -> laravel::Result<Vec<FilterOption>> {
        let options = Self::options().await?;

        Ok(options
            .into_iter()
            .map(|RelationOption { value, label }| FilterOption {
                value: value.to_string(),
                label,
            })
            .collect())
    }

    /// Refuses a `tags` field that names an unknown tag.
    pub(in crate::models) fn existing_tags(rules: Rules, tags: &Sometimes<Vec<u64>>) -> Rules {
        match tags {
            Sometimes::Present(chosen) => rules.field("tags", [Rule::custom(ExistingTags(chosen.clone()))]),
            Sometimes::Missing => rules,
        }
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
