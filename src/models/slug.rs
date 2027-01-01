use laravel::db::Builder;
use laravel::model::{Column, Model};
use laravel::str::Str;
use laravel::validation::InvalidInput;

use super::Translation;

pub trait Sluggable: Model {
    fn slug_column() -> Column<Self, Option<String>>;

    fn slug(&self) -> Option<&str>;

    /// The slug a public address can use, `None` while the text is unavailable or the slug is blank.
    fn public_slug(&self) -> Option<&str>
    where
        Self: Translation,
    {
        self.slug()
            .filter(|slug| self.is_available() && !slug.trim().is_empty())
    }
}

pub trait SlugBuilder {
    fn by_slug(self, slug: &str) -> Self;
}

impl<T: Sluggable> SlugBuilder for Builder<T> {
    fn by_slug(self, slug: &str) -> Self {
        self.filter(T::slug_column().eq(slug))
    }
}

const SLUG_MAX_LENGTH: usize = 255;

pub(super) async fn slug_from_title<F: Future<Output = laravel::Result<bool>> + Send>(
    title: &str,
    slug_field: &str,
    first_suffix: u32,
    taken: impl Fn(String) -> F + Sync,
) -> laravel::Result<String> {
    let slug = title.ascii().slug();
    let base = shorten_slug(&slug, SLUG_MAX_LENGTH);

    if base.is_empty() {
        return Err(InvalidInput::new().with(slug_field, "form.slugNotGenerated").into());
    }

    first_available(base, first_suffix, taken, shorten_slug).await
}

pub(super) async fn available_slug<F: Future<Output = laravel::Result<bool>> + Send>(
    base: &str,
    first_suffix: u32,
    taken: impl Fn(String) -> F + Sync,
) -> laravel::Result<String> {
    first_available(base, first_suffix, taken, truncate_slug).await
}

async fn first_available<F: Future<Output = laravel::Result<bool>> + Send>(
    base: &str,
    first_suffix: u32,
    taken: impl Fn(String) -> F + Sync,
    truncate: fn(&str, usize) -> &str,
) -> laravel::Result<String> {
    let mut slug = truncate(base, SLUG_MAX_LENGTH).to_owned();
    let mut number = first_suffix;

    while taken(slug.clone()).await? {
        let suffix = format!("-{number}");
        slug = format!("{}{suffix}", truncate(base, SLUG_MAX_LENGTH - suffix.len()));
        number += 1;
    }

    Ok(slug)
}

fn shorten_slug(slug: &str, max_length: usize) -> &str {
    truncate_slug(slug, max_length).trim_end_matches('-')
}

fn truncate_slug(slug: &str, max_length: usize) -> &str {
    let end = slug
        .char_indices()
        .nth(max_length)
        .map_or(slug.len(), |(index, _)| index);

    &slug[..end]
}
