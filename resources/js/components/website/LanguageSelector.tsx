import { Link, usePage } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';

const JOINED_ITEM =
    "inline-flex min-h-11 items-center px-1.5 not-first:before:pr-1.5 not-first:before:text-ink-200 not-first:before:content-['/']";
const JOINED = 'min-h-11 rounded-pill border px-2.5 text-[13px]';

/** The looks of the selector: `.nav-lang`, the same with `.nav-lang-dark`, and `.nav-lang-pills.nav-lang-dark`. */
const LOOKS = {
    light: {
        nav: `${JOINED} border-ink-200`,
        current: `${JOINED_ITEM} text-surface-inverse`,
        other: `${JOINED_ITEM} text-ink-400 hover:text-accent`,
    },
    dark: {
        nav: `${JOINED} border-white/40`,
        current: `${JOINED_ITEM} text-surface-inverse-foreground`,
        other: `${JOINED_ITEM} text-ink-400 hover:text-accent`,
    },
    lightPills: {
        nav: 'gap-1 text-xs md:text-[13px]',
        current:
            'inline-flex min-h-11 min-w-11 items-center justify-center rounded-pill bg-surface-inverse px-3 text-surface-inverse-foreground',
        other: 'inline-flex min-h-11 min-w-11 items-center justify-center rounded-pill px-3 hover:text-accent',
    },
    darkPills: {
        nav: 'gap-1 text-xs md:text-[13px]',
        current:
            'inline-flex min-h-11 min-w-11 items-center justify-center rounded-pill bg-surface px-3 text-surface-foreground',
        other: 'inline-flex min-h-11 min-w-11 items-center justify-center rounded-pill px-3 hover:text-accent',
    },
};

interface Props {
    error?: { status: number };
    websiteLocale: string;
    websiteLocales?: { locale: string; name: string; href: string }[];
}

/** With a single Website Locale, nothing. */
export default function LanguageSelector({
    look = 'light',
    className = '',
}: {
    look?: keyof typeof LOOKS;
    className?: string;
}) {
    const { websiteLocale, websiteLocales, error } = usePage<Props & Record<string, unknown>>().props;
    const missing = error?.status === 404;
    const { t } = useTranslation('website');

    return (
        websiteLocales && (
            <nav
                aria-label={t('layout.languageSelector')}
                className={`inline-flex flex-wrap items-center font-mono uppercase ${LOOKS[look].nav} ${className}`}
            >
                {websiteLocales.map(({ locale, name, href }) =>
                    locale === websiteLocale && !missing ? (
                        <span
                            key={locale}
                            lang={locale}
                            title={name}
                            aria-current="true"
                            className={LOOKS[look].current}
                        >
                            {locale}
                        </span>
                    ) : (
                        <Link
                            key={locale}
                            href={href}
                            hrefLang={missing ? undefined : locale}
                            lang={locale}
                            title={name}
                            aria-current={locale === websiteLocale ? 'true' : undefined}
                            className={locale === websiteLocale ? LOOKS[look].current : LOOKS[look].other}
                        >
                            {locale}
                        </Link>
                    ),
                )}
            </nav>
        )
    );
}
