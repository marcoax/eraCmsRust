import { createInstance } from 'i18next';
import en from './en/website.json';
import it from './it/website.json';

const resources = { en: { website: en }, it: { website: it } };

export type WebsiteLocale = keyof typeof resources;

export function createWebsiteI18n(locale: WebsiteLocale, primary: WebsiteLocale) {
    const instance = createInstance();
    // Bundled Labels must be ready on the first render, including SSR.
    void instance.init({
        resources,
        lng: locale,
        fallbackLng: primary,
        ns: ['website'],
        initAsync: false,
        interpolation: { escapeValue: false },
    });
    return instance;
}
