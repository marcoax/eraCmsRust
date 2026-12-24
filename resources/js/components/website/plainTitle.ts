export const TITLE_LINE_BREAK = /<br\s*\/?>/i;

/** The title on one line, as eraCms PHP `plainTitle()` turns a `<br>` into a space. */
export function plainTitle(title: string) {
    return title.split(TITLE_LINE_BREAK).join(' ');
}
