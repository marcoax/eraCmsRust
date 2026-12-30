import { createInstance } from 'i18next';
import type en from './en/website.json';

// A language has website Labels once it has a `website.json`; what it lacks is shown in English.
const catalogs = import.meta.glob<typeof en>('./*/website.json', { eager: true, import: 'default' });
const resources = Object.fromEntries(
    Object.entries(catalogs).map(([path, website]) => [path.split('/')[1], { website }]),
);

export function createWebsiteI18n(locale: string) {
    const instance = createInstance();
    // Bundled Labels must be ready on the first render, including SSR.
    void instance.init({
        resources,
        lng: locale,
        fallbackLng: 'en',
        ns: ['website'],
        initAsync: false,
        interpolation: { escapeValue: false },
    });
    return instance;
}
