import { Link, usePage } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import type { WebsiteLocale } from '../../i18n/website';

const LANGUAGE_NAMES: Record<WebsiteLocale, string> = { en: 'English', it: 'italiano' };

const ITEM =
    "inline-flex min-h-11 items-center px-1.5 not-first:before:pr-1.5 not-first:before:text-ink-200 not-first:before:content-['/']";

interface Props {
    websiteLocale: WebsiteLocale;
    websiteLocales?: { locale: WebsiteLocale; href: string }[];
}

/** The `.nav-lang` pill of eraCms PHP, with a single Website Locale nothing. */
export default function LanguageSelector({ className = '' }: { className?: string }) {
    const { websiteLocale, websiteLocales } = usePage<Props & Record<string, unknown>>().props;
    const { t } = useTranslation('website');

    return (
        websiteLocales && (
            <nav
                aria-label={t('layout.languageSelector')}
                className={`inline-flex min-h-11 items-center rounded-pill border border-ink-200 px-2.5 font-mono text-[13px] uppercase ${className}`}
            >
                {websiteLocales.map(({ locale, href }) =>
                    locale === websiteLocale ? (
                        <span
                            key={locale}
                            lang={locale}
                            title={LANGUAGE_NAMES[locale]}
                            aria-current="true"
                            className={`${ITEM} text-surface-inverse`}
                        >
                            {locale}
                        </span>
                    ) : (
                        <Link
                            key={locale}
                            href={href}
                            hrefLang={locale}
                            lang={locale}
                            title={LANGUAGE_NAMES[locale]}
                            className={`${ITEM} text-ink-400 hover:text-accent`}
                        >
                            {locale}
                        </Link>
                    ),
                )}
            </nav>
        )
    );
}
