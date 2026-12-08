import 'i18next';
import type admin from './en/admin.json';
import type website from './en/website.json';

declare module 'i18next' {
    interface CustomTypeOptions {
        defaultNS: 'website';
        strictKeyChecks: true;
        resources: { website: typeof website; admin: typeof admin };
    }
}
