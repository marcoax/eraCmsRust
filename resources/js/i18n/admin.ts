import { createInstance } from 'i18next';
import languages from '../../languages.json';
import type en from './en/admin.json';

// The same Admin Locales as the server: the listed two-letter codes that have an admin Label catalog.
const catalogs = import.meta.glob<typeof en>('./*/admin.json', { eager: true, import: 'default' });
const resources = Object.fromEntries(
    languages.flatMap(({ code }) => {
        if (!/^[a-z]{2}$/.test(code)) return [];
        const admin = catalogs[`./${code}/admin.json`];
        return admin ? [[code, { admin }]] : [];
    }),
);

export type AdminSectionKey = keyof typeof en.section;
export type AdminLocale = string;

export function createAdminI18n(locale: AdminLocale = 'en') {
    const instance = createInstance();
    // Bundled Labels must be ready on the first render, including SSR.
    void instance.init({
        resources,
        lng: locale,
        load: 'currentOnly',
        fallbackLng: 'en',
        ns: ['admin'],
        defaultNS: 'admin',
        initAsync: false,
        interpolation: { escapeValue: false },
    });
    return instance;
}
