import { describe, expect, it } from 'vitest';
import { SANITIZER_URL, URL_SCHEMES } from './richTextAllowlist';

describe('the URLs the rich text editor accepts', () => {
    it.each(URL_SCHEMES)('accepts the sanitizer scheme %s', (scheme) => {
        expect(SANITIZER_URL.test(`${scheme}:example`)).toBe(true);
    });

    it.each(['/page', 'page.html', '#top', '?q=1', '//example.com/a'])('accepts the relative URL %s', (url) => {
        expect(SANITIZER_URL.test(url)).toBe(true);
    });

    it.each([
        'javascript:alert(1)',
        'JavaScript:alert(1)',
        ' javascript:alert(1)',
        'java\tscript:alert(1)',
        '\x01javascript:alert(1)',
        'data:text/html,<script>alert(1)</script>',
        'vbscript:msgbox(1)',
        'file:///etc/passwd',
    ])('rejects %j, whose scheme the sanitizer drops', (url) => {
        expect(SANITIZER_URL.test(url)).toBe(false);
    });
});
