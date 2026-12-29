//! The sanitizer of the HTML written in the admin's rich text editor. It keeps the markup listed in
//! `richTextAllowlist.json`, which RichTextEditor.tsx reads too, and of the toolbar's styles, as TinyMCE wrote them in
//! existing texts, alignment and indent as block styles and the page break as the `<!-- pagebreak -->` comment the
//! website splits the page on.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use serde::Deserialize;

const PAGE_BREAK: &str = "<!-- pagebreak -->";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Allowlist {
    tags: Vec<String>,
    generic_attributes: Vec<String>,
    tag_attributes: HashMap<String, Vec<String>>,
    url_attributes: HashMap<String, String>,
    url_schemes: Vec<String>,
    styled_blocks: Vec<String>,
}

static ALLOWLIST: LazyLock<Allowlist> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../resources/js/components/admin/form/richTextAllowlist.json"
    ))
    .expect("richTextAllowlist.json is valid")
});

static SANITIZER: LazyLock<ammonia::Builder<'static>> = LazyLock::new(|| {
    let allowlist = &*ALLOWLIST;
    let strs = |names: &'static [String]| names.iter().map(String::as_str).collect::<HashSet<_>>();
    let mut tag_attributes: HashMap<&str, HashSet<&str>> = allowlist
        .tag_attributes
        .iter()
        .map(|(tag, attributes)| (tag.as_str(), strs(attributes)))
        .collect();
    for (tag, attribute) in &allowlist.url_attributes {
        tag_attributes.entry(tag).or_default().insert(attribute);
    }
    for block in &allowlist.styled_blocks {
        tag_attributes.entry(block).or_default().insert("style");
    }

    let mut builder = ammonia::Builder::default();
    builder
        .tags(strs(&allowlist.tags))
        .generic_attributes(strs(&allowlist.generic_attributes))
        .tag_attributes(tag_attributes)
        .url_schemes(strs(&allowlist.url_schemes))
        .attribute_filter(|element, attribute, value| {
            if attribute == "style" && is_styled_block(element) {
                toolbar_declarations(value)
            } else {
                Some(value.into())
            }
        })
        .strip_comments(false);
    builder
});

fn is_styled_block(element: &str) -> bool {
    ALLOWLIST.styled_blocks.iter().any(|block| block == element)
}

/// Sanitizes HTML written by an Admin User, so it can be printed as it is.
pub(super) fn clean(html: &str) -> String {
    without_foreign_comments(&SANITIZER.clean(html).to_string())
}

/// Keeps the declarations the toolbar writes, `text-align` and a `padding-left` in px, and the attribute as written when
/// it holds nothing else, so text saved again stays byte-identical.
fn toolbar_declarations(style: &str) -> Option<Cow<'_, str>> {
    let declarations: Vec<&str> = style.split(';').map(str::trim).filter(|d| !d.is_empty()).collect();
    let kept: Vec<&str> = declarations
        .iter()
        .copied()
        .filter(|d| is_toolbar_declaration(d))
        .collect();
    if kept.is_empty() {
        None
    } else if kept.len() == declarations.len() {
        Some(style.into())
    } else {
        Some(format!("{};", kept.join(";")).into())
    }
}

fn is_toolbar_declaration(declaration: &str) -> bool {
    let Some((property, value)) = declaration.split_once(':') else {
        return false;
    };
    let value = value.trim().to_ascii_lowercase();
    match property.trim().to_ascii_lowercase().as_str() {
        "text-align" => matches!(value.as_str(), "left" | "center" | "right" | "justify"),
        "padding-left" => value
            .strip_suffix("px")
            .is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())),
        _ => false,
    }
}

/// Drops every comment but the page break. Ammonia escapes each `<` of text and attribute values, so every `<!--` left in
/// its output opens a comment, which ends at the first `-->`.
fn without_foreign_comments(html: &str) -> String {
    let mut kept = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<!--") {
        kept.push_str(&rest[..start]);
        let comment = &rest[start..];
        let end = comment.find("-->").map_or(comment.len(), |end| end + "-->".len());
        if &comment[..end] == PAGE_BREAK {
            kept.push_str(PAGE_BREAK);
        }
        rest = &comment[end..];
    }
    kept.push_str(rest);
    kept
}
