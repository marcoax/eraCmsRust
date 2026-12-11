// What the rich text sanitizer (src/models/translated_text/rich_text.rs) keeps, read from the same richTextAllowlist.json, so
// the editor keeps exactly that markup: the images and tables of texts written with TinyMCE survive editing around them.
import allowlist from './richTextAllowlist.json';

const anyOf = (names: string[]) => new RegExp(`^(${names.join('|')})$`);

export const ALLOWED_TAGS = anyOf(allowlist.tags);
export const GENERIC_ATTRIBUTES: string[] = allowlist.genericAttributes;
export const TAG_ATTRIBUTES: Record<string, string[]> = allowlist.tagAttributes;
/** The attributes the sanitizer keeps only with a value SANITIZER_URL accepts. */
export const URL_ATTRIBUTES: Record<string, string> = allowlist.urlAttributes;
export const URL_SCHEMES: string[] = allowlist.urlSchemes;
/** The blocks whose toolbar alignment and indent styles the sanitizer keeps. */
export const STYLED_BLOCKS = anyOf(allowlist.styledBlocks);

/** A URL the sanitizer keeps: one of its schemes, or none (a relative URL). Like the URL parser it uses, this skips the
 * leading spaces and control characters and the tabs and newlines inside, so `java\tscript:` is a scheme too. It does not
 * parse the rest: a malformed URL with an allowed scheme, such as `https://exa mple.com`, is left to the sanitizer. */
export const SANITIZER_URL = new RegExp(
    `^[\\x00-\\x20]*(?![\\x00-\\x20])(?:(?:${URL_SCHEMES.map((scheme) => scheme.split('').join('[\\t\\n\\r]*')).join('|')})[\\t\\n\\r]*:|(?![a-z][a-z0-9+.\\-\\t\\n\\r]*:))`,
    'i',
);
