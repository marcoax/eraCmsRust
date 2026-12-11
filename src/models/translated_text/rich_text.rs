//! The sanitizer of the HTML written in the admin's rich text editor: ammonia's default allowlist, plus what the
//! editor's toolbar writes as eraCms PHP's TinyMCE does, alignment and indent as block styles and the page break as
//! the `<!-- pagebreak -->` comment the website splits the page on. RichTextEditor.tsx mirrors it.

use std::borrow::Cow;
use std::sync::LazyLock;

/// The blocks the toolbar aligns and indents.
const STYLED_BLOCKS: [&str; 11] = [
    "p",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "div",
    "blockquote",
    "pre",
    "li",
];

const PAGE_BREAK: &str = "<!-- pagebreak -->";

static SANITIZER: LazyLock<ammonia::Builder<'static>> = LazyLock::new(|| {
    let mut builder = ammonia::Builder::default();
    for block in STYLED_BLOCKS {
        builder.add_tag_attributes(block, &["style"]);
    }
    builder
        .attribute_filter(|element, attribute, value| {
            if attribute == "style" && STYLED_BLOCKS.contains(&element) {
                toolbar_declarations(value)
            } else {
                Some(value.into())
            }
        })
        .strip_comments(false);
    builder
});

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
