import { Link, usePage } from '@inertiajs/react';
import { useEffect, useMemo, type ReactNode } from 'react';
import { I18nextProvider, useTranslation } from 'react-i18next';
import { createWebsiteI18n, type WebsiteLocale } from '../i18n/website';

type WebsiteProps = {
    websiteLocale: WebsiteLocale;
    websitePrimaryLocale: WebsiteLocale;
    websiteLocales?: { locale: WebsiteLocale; href: string }[];
};

export default function WebsiteLayout({ children }: { children: ReactNode }) {
    const { websiteLocale, websitePrimaryLocale } = usePage<WebsiteProps>().props;
    const i18n = useMemo(
        () => createWebsiteI18n(websiteLocale, websitePrimaryLocale),
        [websiteLocale, websitePrimaryLocale],
    );

    useEffect(() => {
        document.documentElement.lang = websiteLocale;
    }, [websiteLocale]);

    return (
        <I18nextProvider i18n={i18n}>
            <WebsiteHeader />
            {children}
        </I18nextProvider>
    );
}

function WebsiteHeader() {
    const { websiteLocale, websiteLocales } = usePage<WebsiteProps>().props;
    const { t } = useTranslation('website');

    return (
        websiteLocales && (
            <header className="absolute top-0 right-0 rounded-bl-lg bg-white px-6 py-3 text-sm text-ink uppercase">
                <nav aria-label={t('layout.languageSelector')} className="flex gap-3">
                    {websiteLocales.map(({ locale, href }) =>
                        locale === websiteLocale ? (
                            <span key={locale} lang={locale} aria-current="true" className="font-bold">
                                {locale}
                            </span>
                        ) : (
                            <Link key={locale} href={href} hrefLang={locale} lang={locale} className="underline">
                                {locale}
                            </Link>
                        ),
                    )}
                </nav>
            </header>
        )
    );
}
