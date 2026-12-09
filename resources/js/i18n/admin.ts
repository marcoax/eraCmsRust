import { createInstance } from 'i18next';
import en from './en/admin.json';
import it from './it/admin.json';

const resources = { en: { admin: en }, it: { admin: it } };

export type AdminLocale = keyof typeof resources;

// The Admin Locale has no behaviour yet (spec #21): the admin speaks Italian, as the PHP admin does.
export function createAdminI18n(locale: AdminLocale = 'it') {
    const instance = createInstance();
    // Bundled Labels must be ready on the first render, including SSR.
    void instance.init({
        resources,
        lng: locale,
        fallbackLng: 'it',
        ns: ['admin'],
        defaultNS: 'admin',
        initAsync: false,
        interpolation: { escapeValue: false },
    });
    return instance;
}
