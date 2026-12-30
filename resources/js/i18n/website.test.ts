import { describe, expect, it } from 'vite-plus/test';
import en from './en/website.json';
import { createWebsiteI18n } from './website';

describe('createWebsiteI18n', () => {
    it('shows English Labels for a language without any', () => {
        for (const locale of ['ia', 'iu-Latn']) {
            expect(createWebsiteI18n(locale).t('layout.languageSelector')).toBe(en.layout.languageSelector);
        }
    });

    it('shows the Labels of a language that has them', () => {
        expect(createWebsiteI18n('it').t('layout.languageSelector')).not.toBe(en.layout.languageSelector);
    });
});
