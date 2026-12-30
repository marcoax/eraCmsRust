import { expect, test } from 'vitest';
import { createAdminI18n } from './admin';

test('admin catalogs use only two-letter language codes', () => {
    const i18n = createAdminI18n();
    expect(i18n.hasResourceBundle('en', 'admin')).toBe(true);
    expect(i18n.hasResourceBundle('it', 'admin')).toBe(true);
    expect(i18n.hasResourceBundle('fr-CA', 'admin')).toBe(false);
    expect(i18n.hasResourceBundle('ace', 'admin')).toBe(false);
});
