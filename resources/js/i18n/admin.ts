import { createInstance } from 'i18next';
import en from './en/admin.json';
import it from './it/admin.json';

const resources = { en: { admin: en }, it: { admin: it } };

export type AdminSectionKey = keyof typeof en.section;
export type AdminLocale = keyof typeof resources;

// The Admin Locale has no behaviour yet (spec #21): the admin speaks English, the PHP admin's default `APP_LOCALE`.
export function createAdminI18n(locale: AdminLocale = 'en') {
    const instance = createInstance();
    // Bundled Labels must be ready on the first render, including SSR.
    void instance.init({
        resources,
        lng: locale,
        fallbackLng: 'en',
        ns: ['admin'],
        defaultNS: 'admin',
        initAsync: false,
        interpolation: { escapeValue: false },
    });
    return instance;
}
