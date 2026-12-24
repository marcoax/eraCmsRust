//! The text of website HTML, without its markup.

/// The words of this HTML, one space apart, as characters rather than entities.
pub(crate) fn plain_text(html: &str) -> String {
    // Blocks written without a line break between them must not join their words.
    let spaced = ["</p>", "</li>", "</h2>", "</h3>", "</td>", "<br>"]
        .iter()
        .fold(html.to_owned(), |html, tag| html.replace(tag, &format!("{tag} ")));
    let escaped = ammonia::Builder::empty().clean(&spaced).to_string();
    // The serializer escapes only these in a text.
    let text = escaped
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&");

    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
