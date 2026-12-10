use laravel::str::Str;
use laravel::validation::InvalidInput;

const SLUG_MAX_LENGTH: usize = 255;

pub(super) async fn slug_from_title<F: Future<Output = laravel::Result<bool>> + Send>(
    title: &str,
    slug_field: &str,
    taken: impl Fn(String) -> F + Sync,
) -> laravel::Result<String> {
    let slug = title.ascii().slug();
    let base = shorten_slug(&slug, SLUG_MAX_LENGTH);

    if base.is_empty() {
        return Err(InvalidInput::new()
            .with(
                slug_field,
                "The slug cannot be generated from the title, please enter one.",
            )
            .into());
    }

    let mut slug = base.to_string();
    let mut number = 2;

    while taken(slug.clone()).await? {
        let suffix = format!("-{number}");
        slug = format!("{}{suffix}", shorten_slug(base, SLUG_MAX_LENGTH - suffix.len()));
        number += 1;
    }

    Ok(slug)
}

fn shorten_slug(slug: &str, max_length: usize) -> &str {
    let end = slug
        .char_indices()
        .nth(max_length)
        .map_or(slug.len(), |(index, _)| index);

    slug[..end].trim_end_matches('-')
}
