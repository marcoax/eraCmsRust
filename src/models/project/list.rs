use laravel::db::Builder;
use laravel::model::{Column as ModelColumn, Relation};
use serde_json::{Value, json};

use super::{Category, Project, ProjectTranslation, Tag};
use crate::admin_fields::{BooleanField, SortField};
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, NoFilters, SORT, Thumbnails, cell_writer, created_at_column, id_column,
    is_active_column, list_columns, updated_at_column,
};
use crate::field_spec::FieldSpec;
use crate::models::{AdminUser, HasTranslations, Translated, TranslationBuilder};

impl AdminSection for Project {
    const SECTION: &'static str = "projects";
    const PAGE_TITLE: &'static str = "Project";
    const ATTACHED_MEDIA: &'static [ModelColumn<Self, Option<u64>>] = &[Project::image_media_id, Project::doc_media_id];
    const TRANSLATION: Option<Translated<Self>> = Some(Translated::RECORD);

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

    fn id(&self) -> u64 {
        self.id
    }
}

impl AdminList for Project {
    type Filters = NoFilters;
    type Page = Thumbnails;
    const THUMBNAIL: ModelColumn<Self, Option<u64>> = Self::image_media_id;

    fn list_query(_: &AdminUser) -> Builder<Self> {
        Self::query().join_translation().with((
            Self::category.with(Category::translation),
            Self::tags.with(Tag::translation),
        ))
    }

    fn cell(&self, key: &str, thumbnails: &Thumbnails) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "category" => json!(self.category.as_ref().map(HasTranslations::primary_title)),
            "tags" => json!(self.tag_titles()),
            "image" => thumbnails.cell(self),
            "title" => json!(self.translation.title),
            "is_active" => json!(self.is_active),
            "sort" => json!(self.sort),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }
}

impl Project {
    fn tag_titles(&self) -> String {
        let mut tags: Vec<_> = self.tags.iter().collect();
        tags.sort_by_key(|tag| tag.id);
        let titles: Vec<_> = tags.iter().map(|tag| tag.title()).collect();

        titles.join(" ")
    }
}

list_columns!(
    Project,
    id_column!(Project).read_only(),
    Column::new("category", "column.category", ColumnKind::Relation).read_only(),
    Column::new("tags", "column.tags", ColumnKind::Relation).read_only(),
    Column::new("image", "column.image", ColumnKind::Image).read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(ProjectTranslation::title))
        .read_only(),
    is_active_column!(Project).writable(&cell_writer!(Project, is_active, BooleanField)),
    SORT.orderable(|direction| direction.nulls_lowest_int(Project::sort))
        .writable(&cell_writer!(Project, sort, SortField)),
    created_at_column!(Project).read_only(),
    updated_at_column!(Project).read_only(),
);
